pub mod handshake;

use std::io::{self, ErrorKind, Read};

// 全フレームを分割せずに送るので、先頭バイトの FIN は常に 1。
pub const TEXT: u8 = 0x81;
pub const CLOSE: u8 = 0x88;
pub const PING: u8 = 0x89;
pub const PONG: u8 = 0x8a;
pub const NORMAL_CLOSE: [u8; 2] = 1000u16.to_be_bytes();
const MASK: u8 = 0x80;

fn apply_mask(payload: &mut [u8], key: [u8; 4]) {
    for (i, byte) in payload.iter_mut().enumerate() {
        *byte ^= key[i % 4];
    }
}

fn validate(kind: u8, payload: &[u8]) -> io::Result<()> {
    let valid = match kind {
        TEXT => std::str::from_utf8(payload).is_ok(),
        PING | PONG => true,
        CLOSE => payload.is_empty() || payload == NORMAL_CLOSE,
        _ => false,
    };
    if !valid || payload.len() > 125 {
        return Err(io::Error::new(ErrorKind::InvalidData, "unsupported frame"));
    }
    Ok(())
}

pub fn encode(kind: u8, payload: &[u8], key: Option<[u8; 4]>) -> io::Result<Vec<u8>> {
    validate(kind, payload)?;
    let mut frame = vec![kind, payload.len() as u8];
    if let Some(key) = key {
        frame[1] |= MASK;
        frame.extend_from_slice(&key);
        frame.extend_from_slice(payload);
        apply_mask(&mut frame[6..], key);
    } else {
        frame.extend_from_slice(payload);
    }
    Ok(frame)
}

pub fn read_frame(reader: &mut impl Read, from_client: bool) -> io::Result<(u8, Vec<u8>)> {
    let mut header = [0; 2];
    reader.read_exact(&mut header)?;
    let masked = header[1] & MASK != 0;
    let len = header[1] & 0x7f;
    if masked != from_client || len > 125 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "invalid mask or length",
        ));
    }

    let mut key = [0; 4];
    if masked {
        reader.read_exact(&mut key)?;
    }
    let mut payload = vec![0; len as usize];
    reader.read_exact(&mut payload)?;
    if masked {
        apply_mask(&mut payload, key);
    }
    validate(header[0], &payload)?;
    Ok((header[0], payload))
}

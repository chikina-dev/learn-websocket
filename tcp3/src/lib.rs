use std::io::{self, ErrorKind, Read};

const TEXT: u8 = 0x81; // FIN=1, opcode=1
const MASK: u8 = 0x80;

// 同じキーで再度 XOR すると元の本文に戻る。
fn apply_mask(payload: &mut [u8], key: [u8; 4]) {
    for (i, byte) in payload.iter_mut().enumerate() {
        *byte ^= key[i % 4];
    }
}

pub fn encode_text(text: &str, key: [u8; 4]) -> io::Result<Vec<u8>> {
    if text.len() > 125 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "text exceeds 125 bytes",
        ));
    }

    let mut frame = vec![TEXT, MASK | text.len() as u8];
    frame.extend_from_slice(&key);
    frame.extend_from_slice(text.as_bytes());
    apply_mask(&mut frame[6..], key);
    Ok(frame)
}

pub fn read_text(reader: &mut impl Read) -> io::Result<Option<String>> {
    let mut header = [0; 2];
    // フレームの途中で切断された場合は read_exact がエラーを返す。
    if reader.read(&mut header[..1])? == 0 {
        return Ok(None);
    }
    reader.read_exact(&mut header[1..])?;
    let len = header[1] & 0x7f;
    if header[0] != TEXT || header[1] & MASK == 0 || len > 125 {
        return Err(io::Error::new(ErrorKind::InvalidData, "unsupported frame"));
    }

    let mut key = [0; 4];
    let mut payload = vec![0; len as usize];
    reader.read_exact(&mut key)?;
    reader.read_exact(&mut payload)?;
    apply_mask(&mut payload, key);
    let text = String::from_utf8(payload).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
    Ok(Some(text))
}

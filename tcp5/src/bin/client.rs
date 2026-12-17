use learn_tcp5::{CLOSE, NORMAL_CLOSE, PING, PONG, TEXT, encode, read_frame};
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = BufReader::new(TcpStream::connect("172.16.5.2:8080")?);
    let mut random = File::open("/dev/urandom")?;
    let mut nonce = [0; 16];
    random.read_exact(&mut nonce)?;
    learn_tcp5::handshake::client(&mut stream, nonce)?;
    println!("101 Switching Protocols: Sec-WebSocket-Accept OK");

    for command in io::stdin().lines() {
        let (kind, payload): (u8, &[u8]) = match command?.as_str() {
            "ping" => (PING, b"abc"),
            "send" => (TEXT, b"Hello, TCP!"),
            "close" => (CLOSE, &NORMAL_CLOSE),
            _ => continue,
        };
        let mut key = [0; 4];
        random.read_exact(&mut key)?;
        stream
            .get_mut()
            .write_all(&encode(kind, payload, Some(key))?)?;

        if kind == TEXT {
            continue;
        }
        let (reply, body) = read_frame(&mut stream, false)?;
        let expected = if kind == PING { PONG } else { CLOSE };
        if reply != expected || body != payload {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected reply",
            ));
        }
        if reply == PONG {
            println!("Pong: abc");
        } else {
            println!("Close: 1000");
            // サーバーの FIN を受け取ってから、この接続を閉じる。
            if stream.read(&mut [0])? != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "data after Close",
                ));
            }
            break;
        }
    }
    Ok(())
}

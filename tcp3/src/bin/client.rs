use learn_tcp3::encode_text;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("172.16.2.2:8080")?;
    let mut random = File::open("/dev/urandom")?;

    for trigger in io::stdin().lines() {
        trigger?;
        let mut key = [0; 4];
        random.read_exact(&mut key)?;
        let frame = encode_text("Hello, TCP!", key)?;
        stream.write_all(&frame)?;
    }
    Ok(())
}

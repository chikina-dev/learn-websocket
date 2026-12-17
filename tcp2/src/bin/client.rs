use std::io::{self, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("172.16.1.2:8080")?;

    for trigger in io::stdin().lines() {
        trigger?;
        stream.write_all(b"Hello, TCP!\n")?;
    }
    Ok(())
}

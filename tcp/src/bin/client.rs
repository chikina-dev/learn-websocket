use std::io::{self, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("172.16.0.2:8080")?;
    writeln!(stream, "Hello, TCP!")
}

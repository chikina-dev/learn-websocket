use std::io::{self, BufRead, BufReader};
use std::net::TcpListener;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("172.16.0.2:8080")?;

    loop {
        let (stream, addr) = listener.accept()?;
        let mut message = String::new();
        BufReader::new(stream).read_line(&mut message)?;
        print!("{addr} -> {message}");
    }
}

use std::io::{self, BufRead, BufReader};
use std::net::TcpListener;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("172.16.1.2:8080")?;

    loop {
        let (stream, addr) = listener.accept()?;
        for line in BufReader::new(stream).lines() {
            println!("{addr} -> {}", line?);
        }
    }
}

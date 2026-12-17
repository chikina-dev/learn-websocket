use learn_tcp3::read_text;
use std::io::{self, BufReader};
use std::net::{TcpListener, TcpStream};

fn receive(stream: TcpStream) -> io::Result<()> {
    let addr = stream.peer_addr()?;
    let mut reader = BufReader::new(stream);
    while let Some(text) = read_text(&mut reader)? {
        println!("{addr} -> {text}");
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("172.16.2.2:8080")?;
    for stream in listener.incoming() {
        if let Err(error) = receive(stream?) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

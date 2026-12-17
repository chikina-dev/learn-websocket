use learn_tcp4::{CLOSE, PING, PONG, TEXT, encode, read_frame};
use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};

fn receive(mut stream: TcpStream) -> io::Result<()> {
    println!("Connected: {}", stream.peer_addr()?);
    loop {
        let (kind, payload) = read_frame(&mut stream, true)?;
        match kind {
            PING => {
                println!("Ping -> Pong: {}", String::from_utf8_lossy(&payload));
                stream.write_all(&encode(PONG, &payload, None)?)?;
            }
            TEXT => println!("Text: {}", String::from_utf8_lossy(&payload)),
            CLOSE => {
                println!("Close -> Close: {payload:02x?}");
                stream.write_all(&encode(CLOSE, &payload, None)?)?;
                return Ok(());
            }
            PONG => println!("Pong: {:?}", payload),
            _ => unreachable!(),
        }
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("172.16.4.2:8080")?;
    for stream in listener.incoming() {
        if let Err(error) = receive(stream?) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

use learn_tcp3_2::{ATTACKER, OTHER, Request, SCRIPT, TARGET, invalid, read_head, send_script};
use learn_tcp5::{CLOSE, TEXT, encode, handshake, read_frame};
use std::io::{self, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn serve(stream: TcpStream, site: &str) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    let head = read_head(&mut stream)?;
    let req = Request::parse(&head)?;
    if req.host != site {
        return Err(invalid());
    }
    println!("GET {site}{}", req.target);
    if matches!(req.path(), SCRIPT | OTHER) {
        let body = format!("// {site}{}\n", req.target);
        return send_script(stream.get_ref(), &body, "ORIGIN");
    }

    if site != ATTACKER || req.target != "/ws" {
        return Err(invalid());
    }
    let reply = handshake::response(&mut head.as_bytes())?;
    stream.get_mut().write_all(reply.as_bytes())?;
    println!("101 Switching Protocols");

    let message = b"// Simulated replacement from attacker.test";
    stream.get_mut().write_all(&encode(TEXT, message, None)?)?;
    let (kind, code) = read_frame(&mut stream, true)?;
    if kind != CLOSE {
        return Err(invalid());
    }
    stream.get_mut().write_all(&encode(CLOSE, &code, None)?)
}

fn main() -> io::Result<()> {
    let site = match std::env::args().nth(1).as_deref() {
        Some("a") => TARGET,
        Some("b") => ATTACKER,
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    for stream in TcpListener::bind("0.0.0.0:80")?.incoming() {
        if let Err(error) = serve(stream?, site) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

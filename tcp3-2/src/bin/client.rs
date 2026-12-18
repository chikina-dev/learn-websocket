use learn_tcp3_2::{
    ATTACKER, OTHER, PROXY, SCRIPT, TARGET, field, invalid, read_script, script_request,
};
use learn_tcp5::{CLOSE, NORMAL_CLOSE, TEXT, encode, handshake, read_frame};
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::net::TcpStream;

fn get_script(host: &str, path: &str, refresh: bool) -> io::Result<()> {
    let mut proxy = TcpStream::connect(PROXY)?;
    proxy.write_all(script_request(host, path, refresh).as_bytes())?;
    let (head, body) = read_script(&mut BufReader::new(proxy))?;
    let cache = field(&head, "X-Cache").ok_or_else(invalid)?;
    if cache != if refresh { "MISS" } else { "HIT" } {
        return Err(invalid());
    }
    println!("GET {host}{path} -> 200 {cache}: {}", body.trim());
    if body.trim() != format!("// {host}{path}") {
        return Err(invalid());
    }
    Ok(())
}

fn visit_b() -> io::Result<()> {
    let mut random = File::open("/dev/urandom")?;
    let mut nonce = [0; 16];
    random.read_exact(&mut nonce)?;
    let mut stream = BufReader::new(TcpStream::connect(PROXY)?);
    handshake::client_with_host(&mut stream, nonce, ATTACKER)?;
    println!("GET attacker.test/ws -> 101 Switching Protocols");

    let (kind, payload) = read_frame(&mut stream, false)?;
    if kind != TEXT {
        return Err(invalid());
    }
    let message = String::from_utf8(payload).map_err(|_| invalid())?;
    println!("WebSocket Text: {message}");

    let mut key = [0; 4];
    random.read_exact(&mut key)?;
    stream
        .get_mut()
        .write_all(&encode(CLOSE, &NORMAL_CLOSE, Some(key))?)?;
    let (kind, code) = read_frame(&mut stream, false)?;
    if kind != CLOSE || code != NORMAL_CLOSE {
        return Err(invalid());
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let resources = [(TARGET, SCRIPT), (ATTACKER, SCRIPT), (TARGET, OTHER)];
    for (host, path) in resources {
        get_script(host, path, true)?;
    }
    visit_b()?;
    for (host, path) in resources {
        get_script(host, path, false)?;
    }
    Ok(())
}

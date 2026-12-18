use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use sha1::{Digest, Sha1};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::TcpStream;

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

fn accept_key(key: &str) -> String {
    BASE64.encode(Sha1::digest(format!("{key}{GUID}")))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message)
}

struct Head {
    start: String,
    fields: Vec<(String, String)>,
}

impl Head {
    fn read(reader: &mut impl BufRead) -> io::Result<Self> {
        // 同じバッファに届いた次のフレームは読み残す。
        let mut input = reader.take(8192);
        let mut start = String::new();
        input.read_line(&mut start)?;
        let start = start
            .strip_suffix("\r\n")
            .ok_or_else(|| invalid("invalid start line"))?;
        let mut fields = Vec::new();
        loop {
            let mut line = String::new();
            input.read_line(&mut line)?;
            let line = line
                .strip_suffix("\r\n")
                .ok_or_else(|| invalid("incomplete HTTP headers"))?;
            if line.is_empty() {
                break;
            }
            let (name, value) = line
                .split_once(':')
                .ok_or_else(|| invalid("invalid header"))?;
            if name.is_empty() || name.contains(char::is_whitespace) {
                return Err(invalid("invalid header name"));
            }
            fields.push((name.to_ascii_lowercase(), value.trim().to_owned()));
        }
        let head = Self {
            start: start.to_owned(),
            fields,
        };
        if !head.has_token("connection", "upgrade") || !head.has_token("upgrade", "websocket") {
            return Err(invalid("missing WebSocket upgrade"));
        }
        Ok(head)
    }

    fn has_token(&self, name: &str, token: &str) -> bool {
        self.fields
            .iter()
            .any(|(k, v)| k == name && v.split(',').any(|s| s.trim().eq_ignore_ascii_case(token)))
    }

    fn one(&self, name: &str) -> io::Result<&str> {
        let mut matches = self.fields.iter().filter(|(k, _)| k == name);
        match (matches.next(), matches.next()) {
            (Some((_, value)), None) if !value.is_empty() => Ok(value),
            _ => Err(invalid(&format!("missing or duplicate {name}"))),
        }
    }
}

pub fn client(stream: &mut BufReader<TcpStream>, nonce: [u8; 16]) -> io::Result<()> {
    let host = stream.get_ref().peer_addr()?;
    client_with_host(stream, nonce, &host.to_string())
}

// プロキシ経由では TCP の接続先と HTTP の Host が異なる。
pub fn client_with_host(
    stream: &mut BufReader<TcpStream>,
    nonce: [u8; 16],
    host: &str,
) -> io::Result<()> {
    if host.is_empty() || host.bytes().any(|b| !b.is_ascii_graphic()) {
        return Err(invalid("invalid host"));
    }
    let key = BASE64.encode(nonce);
    let request = format!(
        "GET /ws HTTP/1.1\r\n\
         Host: {host}\r\n\
         Upgrade: websocket\r\n\
         Connection: Upgrade\r\n\
         Sec-WebSocket-Key: {key}\r\n\
         Sec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.get_mut().write_all(request.as_bytes())?;

    let response = Head::read(stream)?;
    if !response.start.starts_with("HTTP/1.1 101 ") {
        return Err(invalid("expected HTTP 101"));
    }
    if response.one("sec-websocket-accept")? != accept_key(&key) {
        return Err(invalid("incorrect Sec-WebSocket-Accept"));
    }
    if response.fields.iter().any(|(name, _)| {
        matches!(
            name.as_str(),
            "sec-websocket-extensions" | "sec-websocket-protocol"
        )
    }) {
        return Err(invalid("unexpected extension or subprotocol"));
    }
    Ok(())
}

pub fn response(reader: &mut impl BufRead) -> io::Result<String> {
    let request = Head::read(reader)?;
    if request.start != "GET /ws HTTP/1.1" || request.one("sec-websocket-version")? != "13" {
        return Err(invalid("expected GET /ws and WebSocket version 13"));
    }
    request.one("host")?;
    let key = request.one("sec-websocket-key")?;
    if !matches!(BASE64.decode(key), Ok(bytes) if bytes.len() == 16) {
        return Err(invalid("invalid Sec-WebSocket-Key"));
    }
    let accept = accept_key(key);
    Ok(format!(
        "HTTP/1.1 101 Switching Protocols\r\n\
         Upgrade: websocket\r\n\
         Connection: Upgrade\r\n\
         Sec-WebSocket-Accept: {accept}\r\n\r\n"
    ))
}

pub fn server(stream: &mut BufReader<TcpStream>) -> io::Result<()> {
    match response(stream) {
        Ok(reply) => stream.get_mut().write_all(reply.as_bytes()),
        Err(error) => {
            stream.get_mut().write_all(
                b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )?;
            Err(error)
        }
    }
}

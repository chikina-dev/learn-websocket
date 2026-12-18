use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;

pub const PROXY: &str = "172.16.3.3:8080";
pub const TARGET: &str = "target.test";
pub const ATTACKER: &str = "attacker.test";
pub const SCRIPT: &str = "/script.js";
pub const OTHER: &str = "/other.js";

// この実験では HTTP、ポート80、GET のみを扱う。
pub struct Request<'a> {
    pub host: String,
    pub target: &'a str,
}

impl<'a> Request<'a> {
    pub fn parse(head: &'a str) -> io::Result<Self> {
        let mut parts = head.lines().next().ok_or_else(invalid)?.split(' ');
        let (Some("GET"), Some(target), Some("HTTP/1.1"), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(invalid());
        };
        let host = field(head, "Host")
            .ok_or_else(invalid)?
            .to_ascii_lowercase();
        let host = host.strip_suffix(":80").unwrap_or(&host);
        if !matches!(host, TARGET | ATTACKER)
            || !target.starts_with('/')
            || target.contains('#')
            || !target.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(invalid());
        }
        Ok(Self {
            host: host.to_owned(),
            target,
        })
    }

    pub fn cache_key(&self) -> String {
        format!("GET http://{}{}", self.host, self.target)
    }

    pub fn path(&self) -> &str {
        self.target
            .split_once('?')
            .map_or(self.target, |(path, _)| path)
    }
}

pub fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "unexpected lab message")
}

// 空行までを読み、同時に届いた WebSocket フレームはバッファに残す。
pub fn read_head(reader: &mut impl BufRead) -> io::Result<String> {
    let mut input = reader.take(8192);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        if input.read_line(&mut head)? == 0 {
            return Err(invalid());
        }
    }
    Ok(head)
}

pub fn field<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    let mut values = head
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .filter(|(key, _)| key.eq_ignore_ascii_case(name));
    let (_, value) = values.next()?;
    values.next().is_none().then(|| value.trim())
}

pub fn script_request(host: &str, target: &str, refresh: bool) -> String {
    let option = if refresh {
        "Cache-Control: no-cache\r\n"
    } else {
        ""
    };
    format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n{option}Connection: close\r\n\r\n")
}

pub fn send_script(mut stream: &TcpStream, body: &str, cache: &str) -> io::Result<()> {
    let reply = format!(
        "HTTP/1.1 200 OK\r\n\
         Content-Type: text/javascript\r\n\
         Content-Length: {}\r\n\
         Cache-Control: max-age=60\r\n\
         X-Cache: {cache}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(reply.as_bytes())
}

pub fn read_script(reader: &mut impl BufRead) -> io::Result<(String, String)> {
    let head = read_head(reader)?;
    if head.lines().next() != Some("HTTP/1.1 200 OK") {
        return Err(invalid());
    }
    let len = field(&head, "Content-Length")
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|n| *n <= 1024)
        .ok_or_else(invalid)?;
    let mut body = vec![0; len];
    reader.read_exact(&mut body)?;
    Ok((head, String::from_utf8(body).map_err(|_| invalid())?))
}

use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};

const A: Ipv4Addr = Ipv4Addr::new(172, 16, 3, 5);
const B: Ipv4Addr = Ipv4Addr::new(172, 16, 3, 2);
const KEY: &str = "b.test/script.js";

// 同じキーの1項目を、2通りの処理で比較する。
#[derive(Default)]
struct Cache {
    misread: Option<String>,
    checked: Option<String>,
}

impl Cache {
    fn replay(&mut self, source: IpAddr, trace: impl BufRead) -> io::Result<()> {
        let mut switched = false;
        for line in trace.lines() {
            let line = line?;
            println!("  {source} -> {line}");
            if line == "SWITCH" {
                switched = true;
                continue;
            }

            // 固定の教材記録だけを読む。label は誤認したリソース名。
            let prefix = if switched {
                "DATA label="
            } else {
                "ENTRY key="
            };
            let (key, value) = line
                .strip_prefix(prefix)
                .and_then(|record| record.split_once(" value="))
                .ok_or(io::ErrorKind::InvalidData)?;
            if key != KEY {
                return Err(io::ErrorKind::InvalidData.into());
            }

            self.misread = Some(format!("{value}({source})"));
            if !switched && source == IpAddr::V4(B) {
                self.checked = self.misread.clone();
            }
        }
        Ok(())
    }
}

fn serve(mut client: TcpStream, cache: &mut Cache) -> io::Result<()> {
    let mut command = String::new();
    BufReader::new(&client).read_line(&mut command)?;
    let origin = match command.trim() {
        "BASELINE" => Some(B),
        "REPLAY" => Some(A),
        "READ" => None,
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    if let Some(ip) = origin {
        let server = TcpStream::connect((ip, 9000))?;
        cache.replay(server.peer_addr()?.ip(), BufReader::new(server))?;
    }

    let wrong = cache.misread.as_deref().unwrap_or("MISS");
    let checked = cache.checked.as_deref().unwrap_or("MISS");
    let reply = format!("{KEY}  misread={wrong}  checked={checked}\n");
    print!("{} {} -> {reply}", client.peer_addr()?, command.trim());
    client.write_all(reply.as_bytes())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("172.16.3.3:8080")?;
    let mut cache = Cache::default();
    for stream in listener.incoming() {
        if let Err(error) = serve(stream?, &mut cache) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NORMAL: &[u8] = b"ENTRY key=b.test/script.js value=BANANA\n";
    const SWITCHED: &[u8] = b"SWITCH\nDATA label=b.test/script.js value=APPLE\n";

    #[test]
    fn same_key_different_origins() {
        let mut cache = Cache::default();
        cache.replay(B.into(), NORMAL).unwrap();
        assert_eq!(cache.checked, cache.misread);
        cache.replay(A.into(), SWITCHED).unwrap();
        assert_eq!(cache.misread.as_deref(), Some("APPLE(172.16.3.5)"));
        assert_eq!(cache.checked.as_deref(), Some("BANANA(172.16.3.2)"));
        cache.replay(B.into(), NORMAL).unwrap();
        assert_eq!(cache.misread, cache.checked);
    }

    #[test]
    fn checked_requires_both_origin_and_protocol() {
        let mut cache = Cache::default();
        cache.replay(A.into(), NORMAL).unwrap();
        cache.replay(B.into(), SWITCHED).unwrap();
        assert!(cache.checked.is_none());
    }
}

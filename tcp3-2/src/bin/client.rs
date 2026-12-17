use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    // 最後の READ は別の利用者を想定し、毎回新しい接続で読む。
    for command in ["BASELINE", "READ", "REPLAY", "READ"] {
        let mut proxy = TcpStream::connect("172.16.3.3:8080")?;
        proxy.write_all(format!("{command}\n").as_bytes())?;
        let mut reply = String::new();
        BufReader::new(proxy).read_line(&mut reply)?;
        print!("{command:<8} {reply}");
    }
    Ok(())
}

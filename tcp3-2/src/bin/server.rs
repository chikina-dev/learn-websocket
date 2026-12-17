use std::io::{self, Write};
use std::net::TcpListener;

fn main() -> io::Result<()> {
    // 2台が返す固定の教材データ。SWITCH はプロトコル切り替えを表す。
    let trace = match std::env::args().nth(1).as_deref() {
        Some("a") => "SWITCH\nDATA label=b.test/script.js value=APPLE\n",
        Some("b") => "ENTRY key=b.test/script.js value=BANANA\n",
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    let listener = TcpListener::bind("0.0.0.0:9000")?;
    for stream in listener.incoming() {
        let mut stream = stream?;
        print!("{} -> {trace}", stream.local_addr()?);
        if let Err(error) = stream.write_all(trace.as_bytes()) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

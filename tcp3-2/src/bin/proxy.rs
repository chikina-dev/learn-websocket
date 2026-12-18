use learn_tcp3_2::{
    ATTACKER, OTHER, PROXY, Request, SCRIPT, field, read_head, read_script, script_request,
    send_script,
};
use std::collections::HashMap;
use std::io::{self, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::{Duration, Instant};

type Cache = HashMap<String, (Instant, String)>;

fn connect(host: &str) -> io::Result<TcpStream> {
    // コンテナのリゾルバが Host を DNS で解決する。
    let stream = TcpStream::connect((host, 80))?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    println!("DNS {host} -> {}", stream.peer_addr()?);
    Ok(stream)
}

fn script(client: &TcpStream, req: &Request, refresh: bool, cache: &mut Cache) -> io::Result<()> {
    let key = req.cache_key();
    cache.retain(|_, (saved, _)| saved.elapsed() < Duration::from_secs(60));
    if !refresh && let Some((_, body)) = cache.get(&key) {
        println!("HIT  {key}");
        return send_script(client, body, "HIT");
    }

    println!("MISS {key}");
    let mut origin = connect(&req.host)?;
    origin.write_all(script_request(&req.host, req.target, false).as_bytes())?;
    let (headers, body) = read_script(&mut BufReader::new(origin))?;
    send_script(client, &body, "MISS")?;
    if field(&headers, "Cache-Control") == Some("max-age=60") {
        cache.insert(key, (Instant::now(), body));
    }
    Ok(())
}

// 101 応答後は HTTP キャッシュを介さず、接続の両方向を中継する。
fn upgrade(mut client: BufReader<&TcpStream>, host: &str, request: &str) -> io::Result<()> {
    let mut upstream = connect(host)?;
    upstream.write_all(request.as_bytes())?;
    let mut server = BufReader::new(&upstream);
    let reply = read_head(&mut server)?;
    let mut downstream = *client.get_ref();
    downstream.write_all(reply.as_bytes())?;
    if reply.lines().next() != Some("HTTP/1.1 101 Switching Protocols") {
        return Ok(());
    }
    println!("{host} -> 101 Switching Protocols");
    std::thread::scope(|scope| {
        let upload = scope.spawn(|| {
            io::copy(&mut client, &mut &upstream)?;
            upstream.shutdown(Shutdown::Write)
        });
        io::copy(&mut server, &mut downstream)?;
        downstream.shutdown(Shutdown::Write)?;
        upload
            .join()
            .map_err(|_| io::Error::other("relay stopped"))?
    })
}

fn serve(mut stream: TcpStream, cache: &mut Cache) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(&stream);
    let head = read_head(&mut reader)?;
    let Ok(req) = Request::parse(&head) else {
        return stream.write_all(
            b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
    };
    match req.path() {
        SCRIPT | OTHER => script(
            &stream,
            &req,
            field(&head, "Cache-Control") == Some("no-cache"),
            cache,
        ),
        "/ws" if req.host == ATTACKER && req.target == "/ws" => upgrade(reader, &req.host, &head),
        _ => stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
    }
}

fn main() -> io::Result<()> {
    let mut cache = Cache::new();
    for stream in TcpListener::bind(PROXY)?.incoming() {
        if let Err(error) = serve(stream?, &mut cache) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

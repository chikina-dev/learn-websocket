use learn_tcp5::{PONG, handshake, read_frame};
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const REQUEST: &str = "GET /ws HTTP/1.1\r\n\
    Host: example.com\r\n\
    Upgrade: WebSocket\r\n\
    Connection: keep-alive, Upgrade\r\n\
    Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
    Sec-WebSocket-Version: 13\r\n\r\n";
const RESPONSE: &str = "HTTP/1.1 101 Switching Protocols\r\n\
    Upgrade: websocket\r\n\
    Connection: Upgrade\r\n\
    Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n";

fn pair() -> (BufReader<TcpStream>, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (socket, _) = listener.accept().unwrap();
    for s in [&socket, &peer] {
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    }
    (BufReader::new(socket), peer)
}

#[test]
fn server_returns_rfc6455_accept() {
    let (mut server, mut peer) = pair();
    peer.write_all(REQUEST.as_bytes()).unwrap();
    handshake::server(&mut server).unwrap();
    let mut reply = [0; RESPONSE.len()];
    peer.read_exact(&mut reply).unwrap();
    assert_eq!(reply, RESPONSE.as_bytes());
}

#[test]
fn invalid_request_gets_400() {
    for request in [
        REQUEST.replace("GET /ws", "GET /other"),
        REQUEST.replace("Host: example.com\r\n", ""),
        REQUEST.replace("WebSocket\r\n", "other\r\n"),
        REQUEST.replace("keep-alive, Upgrade", "keep-alive"),
        REQUEST.replace("Version: 13", "Version: 12"),
        REQUEST.replace("dGhlIHNhbXBsZSBub25jZQ==", "YQ=="),
    ] {
        let (mut server, mut peer) = pair();
        peer.write_all(request.as_bytes()).unwrap();
        assert!(handshake::server(&mut server).is_err());
        let mut status = [0; 12];
        peer.read_exact(&mut status).unwrap();
        assert_eq!(&status, b"HTTP/1.1 400");
    }
}

#[test]
fn bad_accept_closes_without_sending_any_frames() {
    let (mut client, mut peer) = pair();
    let bad = RESPONSE.replace("s3pP", "AAAA");
    peer.write_all(bad.as_bytes()).unwrap();
    let err = handshake::client(&mut client, *b"the sample nonce").unwrap_err();
    assert_eq!(err.to_string(), "incorrect Sec-WebSocket-Accept");
    drop(client);
    let mut sent = String::new();
    peer.read_to_string(&mut sent).unwrap();
    assert!(sent.starts_with("GET /ws HTTP/1.1\r\n"));
    assert_eq!(sent.split_once("\r\n\r\n").unwrap().1, "");
}

#[test]
fn response_and_first_frame_in_one_write() {
    let (mut client, mut peer) = pair();
    let data = [RESPONSE.as_bytes(), b"\x8a\x03abc"].concat();
    peer.write_all(&data).unwrap();
    handshake::client(&mut client, *b"the sample nonce").unwrap();
    assert_eq!(
        read_frame(&mut client, false).unwrap(),
        (PONG, b"abc".to_vec())
    );
}

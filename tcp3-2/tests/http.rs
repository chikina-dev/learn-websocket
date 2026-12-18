use learn_tcp3_2::{field, read_head, read_script, script_request};
use learn_tcp5::{TEXT, read_frame};
use std::io::{BufReader, Cursor};

#[test]
fn requests_same_resource_with_and_without_refresh() {
    for refresh in [false, true] {
        let request = script_request("target.test", "/script.js", refresh);
        assert!(request.starts_with("GET /script.js HTTP/1.1\r\n"));
        assert_eq!(field(&request, "Host"), Some("target.test"));
        assert_eq!(
            field(&request, "Cache-Control"),
            refresh.then_some("no-cache")
        );
        assert!(request.ends_with("\r\n\r\n"));
    }
}

#[test]
fn upgrade_preserves_the_first_frame() {
    let mut input = Cursor::new(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n\x81\x02ok");
    let head = read_head(&mut input).unwrap();
    assert_eq!(field(&head, "upgrade"), Some("websocket"));
    assert_eq!(
        read_frame(&mut input, false).unwrap(),
        (TEXT, b"ok".to_vec())
    );
}

#[test]
fn script_requires_complete_http_response() {
    let data = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nX-Cache: HIT\r\n\r\n// A";
    let mut reader = BufReader::with_capacity(2, &data[..]);
    let (head, body) = read_script(&mut reader).unwrap();
    assert_eq!(field(&head, "X-Cache"), Some("HIT"));
    assert_eq!(body, "// A");
    assert!(read_script(&mut &data[..data.len() - 1]).is_err());
    assert!(read_script(&mut &b"HTTP/1.1 101 Switching Protocols\r\n\r\n"[..]).is_err());
}

#[test]
fn cache_keys_include_host_path_and_query() {
    use learn_tcp3_2::Request;
    let key = |host, target| {
        let head = script_request(host, target, false);
        Request::parse(&head).unwrap().cache_key()
    };
    let original = key("target.test", "/script.js");
    assert_eq!(original, "GET http://target.test/script.js");
    assert_eq!(original, key("TARGET.TEST:80", "/script.js"));
    assert_ne!(original, key("attacker.test", "/script.js"));
    assert_ne!(original, key("target.test", "/other.js"));
    assert_ne!(original, key("target.test", "/script.js?v=1"));
}

#[test]
fn only_unambiguous_lab_requests_are_accepted() {
    use learn_tcp3_2::Request;
    for head in [
        "GET /script.js HTTP/1.1\r\n\r\n",
        "GET /script.js HTTP/1.1\r\nHost: target.test\r\nHost: attacker.test\r\n\r\n",
        "GET /script.js HTTP/1.1\r\nHost: outside.test\r\n\r\n",
        "GET /script.js HTTP/1.1\r\nHost: target.test:9000\r\n\r\n",
        "POST /script.js HTTP/1.1\r\nHost: target.test\r\n\r\n",
    ] {
        assert!(Request::parse(head).is_err());
    }
}

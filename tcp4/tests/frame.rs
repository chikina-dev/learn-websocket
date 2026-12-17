use learn_tcp4::{CLOSE, NORMAL_CLOSE, PING, PONG, TEXT, encode, read_frame};
use std::io::{ErrorKind, Read};

#[test]
fn masked_ping_and_unmasked_pong() {
    let ping = encode(PING, b"abc", Some([1, 2, 3, 4])).unwrap();
    assert_eq!(ping, [0x89, 0x83, 1, 2, 3, 4, 0x60, 0x60, 0x60]);
    let (kind, body) = read_frame(&mut &ping[..], true).unwrap();
    assert_eq!((kind, body.as_slice()), (PING, &b"abc"[..]));
    let pong = encode(PONG, &body, None).unwrap();
    assert_eq!(pong, b"\x8a\x03abc");
    assert_eq!(read_frame(&mut &pong[..], false).unwrap(), (PONG, body));
}

#[test]
fn text_and_close_across_every_split() {
    let mut frames = encode(TEXT, b"Hello, TCP!", Some([1; 4])).unwrap();
    frames.extend(encode(CLOSE, &NORMAL_CLOSE, Some([2; 4])).unwrap());
    for split in 0..=frames.len() {
        let mut input = frames[..split].chain(&frames[split..]);
        assert_eq!(
            read_frame(&mut input, true).unwrap(),
            (TEXT, b"Hello, TCP!".to_vec())
        );
        assert_eq!(read_frame(&mut input, true).unwrap(), (CLOSE, vec![3, 232]));
    }
    assert_eq!(
        encode(CLOSE, &NORMAL_CLOSE, None).unwrap(),
        [0x88, 2, 3, 232]
    );
}

#[test]
fn control_frames_can_contain_binary_data() {
    for len in [0, 125] {
        let payload = vec![0xff; len];
        let frame = encode(PING, &payload, Some([12; 4])).unwrap();
        assert_eq!(read_frame(&mut &frame[..], true).unwrap(), (PING, payload));
    }
    assert!(encode(PING, &[0; 126], None).is_err());
    assert!(encode(TEXT, &[0xff], None).is_err());
}

#[test]
fn rejects_invalid_headers_and_truncation() {
    assert!(read_frame(&mut &[PING, 0][..], true).is_err());
    assert!(read_frame(&mut &[PONG, 0x80, 1, 2, 3, 4][..], false).is_err());
    for bytes in [&[0x09, 0][..], &[0xc9, 0], &[PING, 126], &[CLOSE, 1, 0]] {
        assert_eq!(
            read_frame(&mut &bytes[..], false).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    assert_eq!(
        read_frame(&mut &[PONG, 2, 42][..], false)
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
}

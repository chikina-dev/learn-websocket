use learn_tcp3::{encode_text, read_text};
use std::io::{ErrorKind, Read};

#[test]
fn rfc6455_masked_hello() {
    // RFC 6455 §5.7
    let expected = [
        0x81, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58,
    ];
    assert_eq!(
        encode_text("Hello", [0x37, 0xfa, 0x21, 0x3d]).unwrap(),
        expected
    );
    assert_eq!(read_text(&mut &expected[..]).unwrap().unwrap(), "Hello");
}

#[test]
fn two_frames_with_every_possible_split() {
    let mut data = encode_text("Hello, TCP!", [1, 2, 3, 4]).unwrap();
    assert_eq!(data.len(), 17);
    assert_eq!(&data[..2], &[0x81, 0x8b]);
    data.extend(encode_text("次の本文", [5, 6, 7, 8]).unwrap());

    for split in 0..=data.len() {
        let mut reader = data[..split].chain(&data[split..]);
        assert_eq!(read_text(&mut reader).unwrap().unwrap(), "Hello, TCP!");
        assert_eq!(read_text(&mut reader).unwrap().unwrap(), "次の本文");
        assert_eq!(read_text(&mut reader).unwrap(), None);
    }
}

#[test]
fn short_payload_limits() {
    for size in [0, 125] {
        let text = "a".repeat(size);
        let frame = encode_text(&text, [1; 4]).unwrap();
        assert_eq!(read_text(&mut &frame[..]).unwrap().unwrap(), text);
    }
    assert!(encode_text(&"a".repeat(126), [1; 4]).is_err());
}

#[test]
fn rejects_invalid_or_truncated_frames() {
    for header in [[0x81, 0x01], [0x01, 0x81], [0x82, 0x81], [0x81, 0xfe]] {
        assert_eq!(
            read_text(&mut &header[..]).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    let frame = encode_text("Hello", [1; 4]).unwrap();
    for end in 1..frame.len() {
        assert_eq!(
            read_text(&mut &frame[..end]).unwrap_err().kind(),
            ErrorKind::UnexpectedEof
        );
    }
}

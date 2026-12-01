// Fixture parsing and boundary setup should fail the test immediately when the checked-in data
// or constructed input is invalid; production code remains subject to `expect_used`.
#![allow(clippy::expect_used)]

use peerlink_protocol::{
    MAX_CONTROL_FRAME_BYTES, ProtocolError, decode_frame, encode_frame, generated,
};
use prost::Message;

const FIXTURES: &str = include_str!("fixtures/v1/messages.tsv");

fn client_hello_fixture() -> generated::Envelope {
    generated::Envelope {
        protocol_major: 1,
        protocol_minor: 0,
        message_id: (0u8..16).collect(),
        correlation_id: Vec::new(),
        body: Some(generated::envelope::Body::ClientHello(
            generated::ClientHello {
                min_major: 1,
                max_major: 1,
                max_minor: 0,
                min_minor: 0,
                nonce: vec![0x03; 32],
                crypto_profiles: vec!["peerlink-profile-v1".to_owned()],
                max_control_frame: MAX_CONTROL_FRAME_BYTES as u32,
                pairing_id: Vec::new(),
            },
        )),
    }
}

fn protocol_error_fixture() -> generated::Envelope {
    generated::Envelope {
        protocol_major: 1,
        protocol_minor: 0,
        message_id: (0x10u8..0x20).collect(),
        correlation_id: (0x20u8..0x30).collect(),
        body: Some(generated::envelope::Body::Error(generated::ProtocolError {
            code: generated::ErrorCode::ErrorInvalidMessage as i32,
            correlation_id: (0x20u8..0x30).collect(),
            retryable: false,
            safe_detail_code: "MALFORMED_ENVELOPE".to_owned(),
        })),
    }
}

fn connectivity_probe_fixture() -> generated::Envelope {
    generated::Envelope {
        protocol_major: 1,
        protocol_minor: 0,
        message_id: (0u8..16).collect(),
        correlation_id: Vec::new(),
        body: Some(generated::envelope::Body::ConnectivityProbe(
            generated::ConnectivityProbe {
                probe_id: (0u8..16).collect(),
            },
        )),
    }
}

fn fixture_envelope(name: &str) -> Option<generated::Envelope> {
    match name {
        "client_hello_v1_0" => Some(client_hello_fixture()),
        "protocol_error_v1_0" => Some(protocol_error_fixture()),
        "connectivity_probe_v1_0" => Some(connectivity_probe_fixture()),
        _ => None,
    }
}

fn decode_hex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "fixture hex must have even length");
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).expect("fixture is ASCII");
            u8::from_str_radix(pair, 16).expect("fixture contains valid hex")
        })
        .collect()
}

#[test]
fn golden_serialization_and_deserialization_match_interop_fixtures() {
    let mut records = 0;
    for line in FIXTURES
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let mut columns = line.split('\t');
        let name = columns.next().expect("fixture name");
        let message_type = columns.next().expect("message type");
        let frame_hex = columns.next().expect("framed bytes");
        assert!(
            columns.next().is_none(),
            "fixture has extra columns: {name}"
        );
        let envelope = fixture_envelope(name).unwrap_or_else(|| panic!("unknown fixture: {name}"));
        let actual_type = match envelope.body.as_ref() {
            Some(generated::envelope::Body::ClientHello(_)) => "ClientHello",
            Some(generated::envelope::Body::Error(_)) => "ProtocolError",
            Some(generated::envelope::Body::ConnectivityProbe(_)) => "ConnectivityProbe",
            _ => panic!("unexpected body for fixture {name}"),
        };
        assert_eq!(actual_type, message_type, "fixture type: {name}");

        let expected_frame = decode_hex(frame_hex);
        let encoded = encode_frame(&envelope).expect("fixture message encodes");
        assert_eq!(encoded, expected_frame, "golden serialization: {name}");
        assert_eq!(
            decode_frame(&expected_frame),
            Ok(envelope),
            "golden deserialization: {name}"
        );
        records += 1;
    }
    assert!(
        records >= 3,
        "fixture set must cover representative message types"
    );
}

#[test]
fn protobuf_unknown_optional_fields_are_accepted_and_discarded_by_prost() {
    let envelope = client_hello_fixture();
    let mut frame = encode_frame(&envelope).expect("valid fixture encodes");
    let original_frame = frame.clone();
    // Field 100, wire type 0, value 7. This represents a field added by a newer schema.
    frame.extend_from_slice(&[0xa0, 0x06, 0x07]);
    let new_length = (frame.len() - 4) as u32;
    frame[..4].copy_from_slice(&new_length.to_be_bytes());

    let decoded = decode_frame(&frame).expect("unknown optional field is skipped");
    assert_eq!(decoded, envelope);
    assert_eq!(
        encode_frame(&decoded).expect("decoded message re-encodes"),
        original_frame,
        "prost 0.14.6 does not retain unknown fields during re-serialization"
    );
}

#[test]
fn encoded_frame_at_the_limit_is_accepted_and_one_byte_over_is_rejected() {
    let make_envelope = |detail_length: usize| generated::Envelope {
        protocol_major: 1,
        protocol_minor: 0,
        message_id: vec![0x55; 16],
        correlation_id: Vec::new(),
        body: Some(generated::envelope::Body::Error(generated::ProtocolError {
            code: generated::ErrorCode::ErrorResourceLimit as i32,
            correlation_id: Vec::new(),
            retryable: false,
            safe_detail_code: "x".repeat(detail_length),
        })),
    };

    let mut detail_length = MAX_CONTROL_FRAME_BYTES - 64;
    let exact = loop {
        let envelope = make_envelope(detail_length);
        let encoded_len = envelope.encoded_len();
        if encoded_len == MAX_CONTROL_FRAME_BYTES {
            break envelope;
        }
        detail_length = detail_length
            .checked_add(MAX_CONTROL_FRAME_BYTES.abs_diff(encoded_len))
            .expect("fixture boundary length remains bounded");
    };
    let frame = encode_frame(&exact).expect("exact maximum frame is accepted");
    assert_eq!(frame.len(), MAX_CONTROL_FRAME_BYTES + 4);
    assert_eq!(decode_frame(&frame), Ok(exact.clone()));

    let one_over = make_envelope(detail_length + 1);
    assert_eq!(
        encode_frame(&one_over),
        Err(ProtocolError::FrameTooLarge {
            actual: MAX_CONTROL_FRAME_BYTES + 1,
            limit: MAX_CONTROL_FRAME_BYTES,
        })
    );
}

//! Generated wire messages and bounded protocol framing.
//!
//! This crate does not open sockets, authenticate peers, or establish trust. It accepts only
//! bounded protobuf envelopes and rejects missing envelope metadata before handing them inward.

use prost::Message;
use std::fmt;

/// Maximum encoded protobuf envelope accepted by the initial protocol profile.
pub const MAX_CONTROL_FRAME_BYTES: usize = 1024 * 1024;

/// Canonical protocol major version from the v1 schema.
pub const PROTOCOL_MAJOR: u32 = 1;

/// Initial protocol minor version.
pub const PROTOCOL_MINOR: u32 = 0;

/// Maximum transfer chunk payload in the initial protocol profile.
pub const MAX_TRANSFER_CHUNK_BYTES: usize = 256 * 1024;

/// Generated messages for the canonical `peerlink.protocol.v1` schema.
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/peerlink.protocol.v1.rs"));
}

/// Errors produced by envelope validation and TCP frame parsing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProtocolError {
    /// A frame did not contain its complete four-byte prefix.
    TruncatedPrefix,
    /// The prefix declared an empty protobuf envelope.
    EmptyFrame,
    /// The declared or actual frame size exceeds the configured ceiling.
    FrameTooLarge { actual: usize, limit: usize },
    /// The input ended before the full declared payload arrived.
    TruncatedPayload { expected: usize, actual: usize },
    /// The input contains bytes after the declared payload.
    TrailingBytes,
    /// Protobuf decoding failed.
    DecodeFailed,
    /// The peer selected a protocol version unsupported by this build.
    UnsupportedVersion { major: u32, minor: u32 },
    /// The envelope omitted a required body or identifier.
    InvalidEnvelope(&'static str),
    /// The transfer chunk exceeds the protocol-level chunk ceiling.
    ChunkTooLarge { actual: usize, limit: usize },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TruncatedPrefix => formatter.write_str("frame prefix is incomplete"),
            Self::EmptyFrame => formatter.write_str("frame payload is empty"),
            Self::FrameTooLarge { actual, limit } => {
                write!(formatter, "frame size {actual} exceeds limit {limit}")
            }
            Self::TruncatedPayload { expected, actual } => {
                write!(
                    formatter,
                    "frame payload is truncated ({actual} of {expected} bytes)"
                )
            }
            Self::TrailingBytes => formatter.write_str("frame contains trailing bytes"),
            Self::DecodeFailed => formatter.write_str("protobuf envelope is invalid"),
            Self::UnsupportedVersion { major, minor } => {
                write!(formatter, "unsupported protocol version {major}.{minor}")
            }
            Self::InvalidEnvelope(reason) => write!(formatter, "invalid envelope: {reason}"),
            Self::ChunkTooLarge { actual, limit } => {
                write!(formatter, "chunk size {actual} exceeds limit {limit}")
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Encodes a validated envelope with a fixed-width network-byte-order length prefix.
pub fn encode_frame(envelope: &generated::Envelope) -> Result<Vec<u8>, ProtocolError> {
    validate_envelope(envelope)?;
    let payload = envelope.encode_to_vec();
    if payload.is_empty() {
        return Err(ProtocolError::EmptyFrame);
    }
    if payload.len() > MAX_CONTROL_FRAME_BYTES || payload.len() > u32::MAX as usize {
        return Err(ProtocolError::FrameTooLarge {
            actual: payload.len(),
            limit: MAX_CONTROL_FRAME_BYTES,
        });
    }

    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

/// Decodes exactly one complete frame. It does not read from a socket or allocate from an
/// unchecked length; callers should collect no more than `MAX_CONTROL_FRAME_BYTES + 4` bytes.
pub fn decode_frame(frame: &[u8]) -> Result<generated::Envelope, ProtocolError> {
    if frame.len() < 4 {
        return Err(ProtocolError::TruncatedPrefix);
    }
    let prefix: [u8; 4] = frame[..4]
        .try_into()
        .map_err(|_| ProtocolError::TruncatedPrefix)?;
    let declared = u32::from_be_bytes(prefix) as usize;
    if declared == 0 {
        return Err(ProtocolError::EmptyFrame);
    }
    if declared > MAX_CONTROL_FRAME_BYTES {
        return Err(ProtocolError::FrameTooLarge {
            actual: declared,
            limit: MAX_CONTROL_FRAME_BYTES,
        });
    }

    let actual = frame.len() - 4;
    if actual < declared {
        return Err(ProtocolError::TruncatedPayload {
            expected: declared,
            actual,
        });
    }
    if actual > declared {
        return Err(ProtocolError::TrailingBytes);
    }

    let envelope =
        generated::Envelope::decode(&frame[4..]).map_err(|_| ProtocolError::DecodeFailed)?;
    validate_envelope(&envelope)?;
    Ok(envelope)
}

/// Validates envelope-level invariants before encoding or use.
pub fn validate_envelope(envelope: &generated::Envelope) -> Result<(), ProtocolError> {
    validate_protocol_version(envelope.protocol_major, envelope.protocol_minor)?;
    if envelope.message_id.len() != 16 {
        return Err(ProtocolError::InvalidEnvelope(
            "message_id must contain exactly 16 bytes",
        ));
    }
    if !envelope.correlation_id.is_empty() && envelope.correlation_id.len() != 16 {
        return Err(ProtocolError::InvalidEnvelope(
            "correlation_id must be empty or contain exactly 16 bytes",
        ));
    }
    if envelope.body.is_none() {
        return Err(ProtocolError::InvalidEnvelope("body is required"));
    }
    if let Some(generated::envelope::Body::TransferChunk(chunk)) = envelope.body.as_ref() {
        if chunk.data.len() > MAX_TRANSFER_CHUNK_BYTES {
            return Err(ProtocolError::ChunkTooLarge {
                actual: chunk.data.len(),
                limit: MAX_TRANSFER_CHUNK_BYTES,
            });
        }
    }
    match envelope.body.as_ref() {
        Some(generated::envelope::Body::ConnectivityProbe(probe))
            if probe.probe_id.len() != 16 || envelope.message_id != probe.probe_id =>
        {
            return Err(ProtocolError::InvalidEnvelope(
                "connectivity probe id must be 16 bytes and match message_id",
            ));
        }
        Some(generated::envelope::Body::ConnectivityAck(ack))
            if ack.probe_id.len() != 16 || envelope.correlation_id != ack.probe_id =>
        {
            return Err(ProtocolError::InvalidEnvelope(
                "connectivity ack id must be 16 bytes and match correlation_id",
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Rejects versions outside the protocol version compiled into this implementation.
pub fn validate_protocol_version(major: u32, minor: u32) -> Result<(), ProtocolError> {
    if major != PROTOCOL_MAJOR || minor > PROTOCOL_MINOR {
        return Err(ProtocolError::UnsupportedVersion { major, minor });
    }
    Ok(())
}

#[cfg(test)]
// Setup failures must fail the test immediately; production code remains subject to `expect_used`.
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use generated::{ClientHello, Envelope, envelope::Body};

    fn hello_envelope() -> Envelope {
        Envelope {
            protocol_major: 1,
            protocol_minor: 0,
            message_id: vec![7; 16],
            correlation_id: Vec::new(),
            body: Some(Body::ClientHello(ClientHello {
                min_major: 1,
                max_major: 1,
                max_minor: 0,
                min_minor: 0,
                nonce: vec![3; 32],
                crypto_profiles: vec!["peerlink-profile-v1".to_owned()],
                max_control_frame: MAX_CONTROL_FRAME_BYTES as u32,
                pairing_id: Vec::new(),
            })),
        }
    }

    #[test]
    fn frame_round_trip_preserves_message() {
        let envelope = hello_envelope();
        let frame = encode_frame(&envelope).expect("valid envelope encodes");
        let decoded = decode_frame(&frame).expect("encoded envelope decodes");
        assert_eq!(decoded, envelope);
    }

    #[test]
    fn rejects_incomplete_and_oversized_lengths_before_decode() {
        assert_eq!(decode_frame(&[0, 0]), Err(ProtocolError::TruncatedPrefix));
        assert_eq!(decode_frame(&[0, 0, 0, 0]), Err(ProtocolError::EmptyFrame));
        assert_eq!(
            decode_frame(&((MAX_CONTROL_FRAME_BYTES as u32 + 1).to_be_bytes())),
            Err(ProtocolError::FrameTooLarge {
                actual: MAX_CONTROL_FRAME_BYTES + 1,
                limit: MAX_CONTROL_FRAME_BYTES,
            })
        );
    }

    #[test]
    fn rejects_truncated_payload_and_trailing_bytes() {
        assert_eq!(
            decode_frame(&[0, 0, 0, 2, 8]),
            Err(ProtocolError::TruncatedPayload {
                expected: 2,
                actual: 1,
            })
        );
        assert_eq!(
            decode_frame(&[0, 0, 0, 1, 8, 9]),
            Err(ProtocolError::TrailingBytes)
        );
    }

    #[test]
    fn requires_envelope_identifiers_and_body() {
        let mut envelope = hello_envelope();
        envelope.message_id.clear();
        assert_eq!(
            validate_envelope(&envelope),
            Err(ProtocolError::InvalidEnvelope(
                "message_id must contain exactly 16 bytes"
            ))
        );
        let mut envelope = hello_envelope();
        envelope.body = None;
        assert_eq!(
            validate_envelope(&envelope),
            Err(ProtocolError::InvalidEnvelope("body is required"))
        );
    }

    #[test]
    fn rejects_oversized_transfer_chunk() {
        let envelope = Envelope {
            body: Some(Body::TransferChunk(generated::TransferChunk {
                transfer_id: vec![1; 16],
                offset: 0,
                data: vec![0; MAX_TRANSFER_CHUNK_BYTES + 1],
                chunk_digest_sha256: vec![0; 32],
            })),
            ..hello_envelope()
        };
        assert_eq!(
            validate_envelope(&envelope),
            Err(ProtocolError::ChunkTooLarge {
                actual: MAX_TRANSFER_CHUNK_BYTES + 1,
                limit: MAX_TRANSFER_CHUNK_BYTES,
            })
        );
    }

    #[test]
    fn accepts_only_the_compiled_protocol_version() {
        assert_eq!(validate_protocol_version(1, 0), Ok(()));
        assert_eq!(
            validate_protocol_version(2, 0),
            Err(ProtocolError::UnsupportedVersion { major: 2, minor: 0 })
        );
        assert_eq!(
            validate_protocol_version(1, 1),
            Err(ProtocolError::UnsupportedVersion { major: 1, minor: 1 })
        );
    }

    #[test]
    fn rejects_malformed_protobuf_payload() {
        let frame = [0, 0, 0, 1, 0x0a];
        assert_eq!(decode_frame(&frame), Err(ProtocolError::DecodeFailed));
    }
}

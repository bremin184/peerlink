//! Protocol-independent boundaries for future connection orchestration.
//!
//! This module defines contracts only. It contains no network, cryptographic, trust-persistence,
//! or authorization implementation. In particular, a discovery candidate or open transport is
//! never an authenticated identity or a trusted peer.

use crate::{DeviceId, DiscoveredCandidate};
use std::time::SystemTime;

/// Enumerates expiring unauthenticated candidates. Implementations must not attach trust.
pub trait DiscoveryPort {
    /// Returns currently known candidates; the caller filters stale observations at `now`.
    fn candidates(&self, now: SystemTime) -> Result<Vec<DiscoveredCandidate>, DiscoveryError>;
}

/// Establishes a byte channel to an untrusted candidate.
pub trait TransportConnector {
    /// Opaque connection/channel implementation owned by the adapter.
    type Channel;

    /// Opens a transport only; success does not assert peer identity or trust.
    fn connect(&self, candidate: &DiscoveredCandidate) -> Result<Self::Channel, TransportError>;
}

/// Input to a future identity verifier, independent of protobuf-generated types.
#[derive(Clone, Copy, Debug)]
pub struct IdentityProofInput<'a> {
    /// Identity claimed by the peer; verifier must derive and compare it from the public key.
    pub claimed_device_id: DeviceId,
    /// Bounded DER certificate bytes supplied by the transport/profile adapter.
    pub certificate_der: &'a [u8],
    /// Exact canonical transcript bytes after profile-specific validation.
    pub canonical_transcript: &'a [u8],
    /// Signature over the complete canonical transcript using the certificate key.
    pub transcript_signature: &'a [u8],
    /// Optional pinned identity from the QR or existing trust record.
    pub expected_device_id: Option<DeviceId>,
}

/// Verifies peer proof and identity; it does not consult trust or grant permissions.
pub trait IdentityProofVerifier {
    /// Returns the verified identity only after certificate, key, transcript and signature checks.
    fn verify(&self, proof: IdentityProofInput<'_>) -> Result<DeviceId, AuthenticationError>;
}

/// Read-only trust lookup; an authenticated identity is not implicitly trusted.
pub trait TrustLookup {
    /// Reports whether the verified device identity is currently trusted locally.
    fn is_trusted(&self, device_id: DeviceId) -> Result<bool, TrustStoreError>;
}

/// Per-operation authorization; trust alone does not grant feature access.
pub trait FeatureAuthorizer {
    /// Checks the locally granted feature and operation for this verified peer.
    fn authorize(
        &self,
        device_id: DeviceId,
        feature_id: &str,
        operation_id: &str,
    ) -> Result<(), AuthorizationError>;
}

/// Safe failure from candidate enumeration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscoveryError {
    /// The platform discovery provider is unavailable or stopped.
    Unavailable,
    /// A configured bound prevented candidate enumeration.
    ResourceLimit,
}

/// Safe failure from opening an unauthenticated byte channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportError {
    /// The endpoint could not be reached or refused the connection.
    Unavailable,
    /// The endpoint expired before connection establishment.
    CandidateExpired,
    /// A configured connection/resource bound prevented the attempt.
    ResourceLimit,
}

/// Safe failure from cryptographic identity verification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthenticationError {
    /// Certificate or key material is malformed or outside the supported profile.
    InvalidIdentityProof,
    /// Claimed and verified identity IDs do not match.
    IdentityMismatch,
    /// Transcript signature is invalid for the identity public key.
    InvalidSignature,
    /// Transcript does not bind this connection and negotiated protocol correctly.
    TranscriptMismatch,
}

/// Safe failure from local trust lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrustStoreError {
    /// Trust storage could not be queried safely.
    Unavailable,
}

/// Safe denial from local feature authorization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorizationError {
    /// The peer has no current grant for this operation.
    NotGranted,
    /// Current user approval is required.
    UserApprovalRequired,
    /// A local policy or resource limit denies the operation.
    PolicyDenied,
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{
        CandidateId, ConnectionAttempt, ConnectionAttemptId, ConnectionAttemptState, ConnectionId,
        DeviceSnapshot, Reachability, SessionStatus, TrustStatus,
    };
    use std::net::SocketAddr;
    use std::time::Duration;

    struct TestOnlyDiscovery(DiscoveredCandidate);

    impl DiscoveryPort for TestOnlyDiscovery {
        fn candidates(&self, _now: SystemTime) -> Result<Vec<DiscoveredCandidate>, DiscoveryError> {
            Ok(vec![self.0.clone()])
        }
    }

    struct TestOnlyChannel;

    struct TestOnlyTransport;

    impl TransportConnector for TestOnlyTransport {
        type Channel = TestOnlyChannel;

        fn connect(
            &self,
            _candidate: &DiscoveredCandidate,
        ) -> Result<Self::Channel, TransportError> {
            Ok(TestOnlyChannel)
        }
    }

    struct RejectAllTestIdentityProofs;

    impl IdentityProofVerifier for RejectAllTestIdentityProofs {
        fn verify(&self, _proof: IdentityProofInput<'_>) -> Result<DeviceId, AuthenticationError> {
            Err(AuthenticationError::InvalidSignature)
        }
    }

    #[test]
    fn test_only_transport_and_rejecting_verifier_never_create_trust_or_session() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let candidate = DiscoveredCandidate::new(
            CandidateId::new(1),
            SocketAddr::from(([192, 0, 2, 10], 1234)),
            now,
            now + Duration::from_secs(30),
        )
        .expect("valid candidate");
        let discovery = TestOnlyDiscovery(candidate.clone());
        let observed = discovery.candidates(now).expect("test discovery succeeds");
        let channel = TestOnlyTransport
            .connect(&observed[0])
            .expect("test transport opens an unauthenticated channel");
        let _channel_is_only_a_transport_channel = channel;

        let proof = IdentityProofInput {
            claimed_device_id: DeviceId::from_bytes([7; 32]),
            certificate_der: &[],
            canonical_transcript: &[],
            transcript_signature: &[],
            expected_device_id: None,
        };
        assert_eq!(
            RejectAllTestIdentityProofs.verify(proof),
            Err(AuthenticationError::InvalidSignature)
        );

        let mut attempt =
            ConnectionAttempt::new(ConnectionAttemptId::new(1), candidate.clone(), now)
                .expect("candidate starts pending");
        attempt.begin(now).expect("attempt begins");
        attempt
            .mark_transport_connected(ConnectionId::new(1))
            .expect("transport opens before authentication");
        let snapshot = DeviceSnapshot::from_candidate(&candidate);
        assert_eq!(
            attempt.state(),
            ConnectionAttemptState::TransportConnected {
                connection_id: ConnectionId::new(1)
            }
        );
        assert_eq!(snapshot.device_id(), None);
        assert_eq!(snapshot.trust(), TrustStatus::Unknown);
        assert_eq!(snapshot.reachability(), Reachability::Unknown);
        assert_eq!(snapshot.session(), SessionStatus::None);
    }
}

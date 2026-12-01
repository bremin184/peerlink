//! Platform-independent PeerLink domain models.
//!
//! This crate deliberately does not establish trust or authenticate peers. A transport connection
//! is only an unauthenticated byte channel until a reviewed security layer proves identity.

use std::net::SocketAddr;
use std::time::SystemTime;

/// Protocol-independent ports that keep discovery, transport, identity and policy separate.
pub mod ports;

/// Stable PeerLink identifier derived from a verified public identity by the security layer.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DeviceId([u8; 32]);

impl DeviceId {
    /// Creates an identifier value from its fixed-size wire representation.
    ///
    /// This validates only the byte length. It does not verify that a public key owns the ID.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns the fixed-size representation.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Opaque local identifier for a discovery observation; it is not a device identity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CandidateId(u64);

impl CandidateId {
    /// Creates a local candidate identifier.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the numeric value for local map/index use.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Identifier for one local connection attempt.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConnectionAttemptId(u64);

impl ConnectionAttemptId {
    /// Creates a local connection-attempt identifier.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the numeric value for local map/index use.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Identifier for an established transport connection, before peer authentication.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConnectionId(u64);

impl ConnectionId {
    /// Creates a local transport-connection identifier.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the numeric value for local map/index use.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Identifier for an authenticated application session.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SessionId(u128);

impl SessionId {
    /// Creates a session identifier supplied by the future authenticated session layer.
    #[must_use]
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    /// Returns the numeric value for local map/index use.
    #[must_use]
    pub const fn value(self) -> u128 {
        self.0
    }
}

/// An unauthenticated discovery observation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredCandidate {
    id: CandidateId,
    endpoint: SocketAddr,
    observed_at: SystemTime,
    expires_at: SystemTime,
}

impl DiscoveredCandidate {
    /// Creates a candidate with an explicit observation and expiry time.
    pub fn new(
        id: CandidateId,
        endpoint: SocketAddr,
        observed_at: SystemTime,
        expires_at: SystemTime,
    ) -> Result<Self, DomainError> {
        if expires_at <= observed_at {
            return Err(DomainError::InvalidCandidateLifetime);
        }
        Ok(Self {
            id,
            endpoint,
            observed_at,
            expires_at,
        })
    }

    /// Returns the local candidate identifier.
    #[must_use]
    pub const fn id(&self) -> CandidateId {
        self.id
    }

    /// Returns the untrusted network locator.
    #[must_use]
    pub const fn endpoint(&self) -> SocketAddr {
        self.endpoint
    }

    /// Returns when discovery observed the candidate.
    #[must_use]
    pub const fn observed_at(&self) -> SystemTime {
        self.observed_at
    }

    /// Returns when the observation becomes stale.
    #[must_use]
    pub const fn expires_at(&self) -> SystemTime {
        self.expires_at
    }

    /// Returns whether this observation is still eligible at `now`.
    #[must_use]
    pub fn is_fresh_at(&self, now: SystemTime) -> bool {
        now < self.expires_at
    }
}

/// Independent trust information for a known identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrustStatus {
    /// No trusted identity has been recorded for this peer.
    Unknown,
    /// A prior, completed authentication ceremony recorded the identity as trusted.
    Trusted,
    /// Trust was revoked locally.
    Revoked,
}

/// Independent reachability information; it is not a trust or session signal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reachability {
    /// No current reachability conclusion is available.
    Unknown,
    /// The endpoint was reachable at the given time.
    Reachable { observed_at: SystemTime },
    /// A prior reachability check failed at the given time.
    Unreachable { observed_at: SystemTime },
}

/// Discovery dimension of a device snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscoveryStatus {
    /// No current candidate is associated with this identity.
    NotDiscovered,
    /// An untrusted discovery candidate was observed.
    Observed {
        candidate_id: CandidateId,
        observed_at: SystemTime,
        expires_at: SystemTime,
    },
}

/// Authentication/session dimension of a device snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionStatus {
    /// No session is established.
    None,
    /// A peer handshake is in progress; the session is not yet authenticated.
    Authenticating { connection_id: ConnectionId },
    /// A reviewed authentication layer established this session.
    Authenticated { session_id: SessionId },
}

/// Recovery state kept separate from discovery, connection and session state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryState {
    /// No recovery work is scheduled.
    Idle,
    /// A bounded retry is scheduled.
    RetryScheduled { attempt: u32, at: SystemTime },
    /// The configured retry budget has been exhausted.
    Exhausted,
}

/// Immutable view that keeps identity, discovery, trust, reachability, transport, session and
/// recovery as independent facts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeviceSnapshot {
    device_id: Option<DeviceId>,
    discovery: DiscoveryStatus,
    trust: TrustStatus,
    reachability: Reachability,
    connection: Option<ConnectionAttemptState>,
    session: SessionStatus,
    recovery: RecoveryState,
}

impl DeviceSnapshot {
    /// Creates an unresolved snapshot from an unauthenticated discovery candidate.
    #[must_use]
    pub fn from_candidate(candidate: &DiscoveredCandidate) -> Self {
        Self {
            device_id: None,
            discovery: DiscoveryStatus::Observed {
                candidate_id: candidate.id(),
                observed_at: candidate.observed_at(),
                expires_at: candidate.expires_at(),
            },
            trust: TrustStatus::Unknown,
            reachability: Reachability::Unknown,
            connection: None,
            session: SessionStatus::None,
            recovery: RecoveryState::Idle,
        }
    }

    /// Returns the device ID only when an identity layer has associated one.
    #[must_use]
    pub const fn device_id(&self) -> Option<DeviceId> {
        self.device_id
    }

    /// Returns discovery state without treating it as identity or trust.
    #[must_use]
    pub const fn discovery(&self) -> DiscoveryStatus {
        self.discovery
    }

    /// Returns the independently tracked trust status.
    #[must_use]
    pub const fn trust(&self) -> TrustStatus {
        self.trust
    }

    /// Returns the independently tracked reachability status.
    #[must_use]
    pub const fn reachability(&self) -> Reachability {
        self.reachability
    }

    /// Returns transport-attempt state, if one exists.
    #[must_use]
    pub const fn connection(&self) -> Option<ConnectionAttemptState> {
        self.connection
    }

    /// Returns authenticated session state independently of transport state.
    #[must_use]
    pub const fn session(&self) -> SessionStatus {
        self.session
    }

    /// Returns recovery state independently of current reachability.
    #[must_use]
    pub const fn recovery(&self) -> RecoveryState {
        self.recovery
    }
}

/// Current connection attempt state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionAttemptState {
    /// Attempt exists but has not started.
    Pending,
    /// Attempt is opening a transport.
    Connecting,
    /// A byte transport is open; no peer identity has been authenticated.
    TransportConnected { connection_id: ConnectionId },
    /// An authentication handshake is in progress; no session is active yet.
    Authenticating { connection_id: ConnectionId },
    /// Attempt ended with a typed failure.
    Failed(ConnectionFailure),
    /// Attempt was cancelled.
    Cancelled,
}

/// Safe connection failure categories; no peer-controlled text is stored here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionFailure {
    /// The candidate expired before it could be used.
    CandidateExpired,
    /// The network could not be reached.
    NetworkUnavailable,
    /// A stage deadline elapsed.
    TimedOut,
    /// The transport could not be opened or was interrupted.
    TransportFailed,
    /// Authentication rejected the peer.
    AuthenticationRejected,
    /// A trusted identity no longer matches the presented key.
    IdentityMismatch,
    /// Local trust was revoked.
    TrustRevoked,
    /// A configured resource limit prevented progress.
    ResourceLimit,
}

/// A connection attempt enforces legal transitions without granting trust.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectionAttempt {
    id: ConnectionAttemptId,
    candidate: DiscoveredCandidate,
    state: ConnectionAttemptState,
}

impl ConnectionAttempt {
    /// Creates a pending attempt for a currently fresh discovery candidate.
    pub fn new(
        id: ConnectionAttemptId,
        candidate: DiscoveredCandidate,
        now: SystemTime,
    ) -> Result<Self, DomainError> {
        if !candidate.is_fresh_at(now) {
            return Err(DomainError::CandidateExpired);
        }
        Ok(Self {
            id,
            candidate,
            state: ConnectionAttemptState::Pending,
        })
    }

    /// Returns this attempt's identifier.
    #[must_use]
    pub const fn id(&self) -> ConnectionAttemptId {
        self.id
    }

    /// Returns its current state.
    #[must_use]
    pub const fn state(&self) -> ConnectionAttemptState {
        self.state
    }

    /// Returns the unauthenticated discovery candidate.
    #[must_use]
    pub const fn candidate(&self) -> &DiscoveredCandidate {
        &self.candidate
    }

    /// Begins transport connection if the candidate is still fresh.
    pub fn begin(&mut self, now: SystemTime) -> Result<(), DomainError> {
        if self.is_terminal() {
            return Err(DomainError::TerminalAttempt);
        }
        self.require_state(ConnectionAttemptState::Pending)?;
        if !self.candidate.is_fresh_at(now) {
            self.state = ConnectionAttemptState::Failed(ConnectionFailure::CandidateExpired);
            return Err(DomainError::CandidateExpired);
        }
        self.state = ConnectionAttemptState::Connecting;
        Ok(())
    }

    /// Records transport establishment. This does not authenticate or trust the peer.
    pub fn mark_transport_connected(
        &mut self,
        connection_id: ConnectionId,
    ) -> Result<(), DomainError> {
        self.require_state(ConnectionAttemptState::Connecting)?;
        self.state = ConnectionAttemptState::TransportConnected { connection_id };
        Ok(())
    }

    /// Enters authentication without asserting that authentication succeeded.
    pub fn begin_authentication(&mut self) -> Result<(), DomainError> {
        let ConnectionAttemptState::TransportConnected { connection_id } = self.state else {
            return Err(DomainError::InvalidTransition);
        };
        self.state = ConnectionAttemptState::Authenticating { connection_id };
        Ok(())
    }

    /// Fails closed when authentication rejects a peer.
    pub fn reject_authentication(&mut self) -> Result<(), DomainError> {
        self.require_state_matches_authenticating()?;
        self.state = ConnectionAttemptState::Failed(ConnectionFailure::AuthenticationRejected);
        Ok(())
    }

    /// Records a safe transport or policy failure from an owning service.
    pub fn fail(&mut self, failure: ConnectionFailure) -> Result<(), DomainError> {
        if self.is_terminal() {
            return Err(DomainError::TerminalAttempt);
        }
        self.state = ConnectionAttemptState::Failed(failure);
        Ok(())
    }

    /// Cancels a non-terminal attempt.
    pub fn cancel(&mut self) -> Result<(), DomainError> {
        if self.is_terminal() {
            return Err(DomainError::TerminalAttempt);
        }
        self.state = ConnectionAttemptState::Cancelled;
        Ok(())
    }

    fn require_state(&self, expected: ConnectionAttemptState) -> Result<(), DomainError> {
        if self.state == expected {
            Ok(())
        } else {
            Err(DomainError::InvalidTransition)
        }
    }

    fn require_state_matches_authenticating(&self) -> Result<(), DomainError> {
        if matches!(self.state, ConnectionAttemptState::Authenticating { .. }) {
            Ok(())
        } else {
            Err(DomainError::InvalidTransition)
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(
            self.state,
            ConnectionAttemptState::Failed(_) | ConnectionAttemptState::Cancelled
        )
    }
}

/// Pairing progress only; no state here creates a trusted-device record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairingState {
    /// Pairing has not started.
    Pending,
    /// The initiated pairing is awaiting peer proof.
    AwaitingPeerProof,
    /// Proof was received and the UI is awaiting local user confirmation.
    AwaitingLocalConfirmation,
    /// Pairing was cancelled.
    Cancelled,
    /// Pairing expired.
    Expired,
    /// Pairing failed with a safe category.
    Failed(ConnectionFailure),
}

/// Pairing attempt state container. Successful trust completion is intentionally not exposed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairingAttempt {
    state: PairingState,
}

impl PairingAttempt {
    /// Starts a new pending pairing state machine.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: PairingState::Pending,
        }
    }

    /// Returns the current pairing state.
    #[must_use]
    pub const fn state(self) -> PairingState {
        self.state
    }

    /// Begins proof exchange.
    pub fn begin(&mut self) -> Result<(), DomainError> {
        if self.state != PairingState::Pending {
            return Err(DomainError::InvalidTransition);
        }
        self.state = PairingState::AwaitingPeerProof;
        Ok(())
    }

    /// Cancels a non-terminal pairing attempt.
    pub fn cancel(&mut self) -> Result<(), DomainError> {
        if matches!(
            self.state,
            PairingState::Cancelled | PairingState::Expired | PairingState::Failed(_)
        ) {
            return Err(DomainError::TerminalAttempt);
        }
        self.state = PairingState::Cancelled;
        Ok(())
    }

    /// Records a fail-closed pairing error.
    pub fn fail(&mut self, failure: ConnectionFailure) -> Result<(), DomainError> {
        if matches!(
            self.state,
            PairingState::Cancelled | PairingState::Expired | PairingState::Failed(_)
        ) {
            return Err(DomainError::TerminalAttempt);
        }
        self.state = PairingState::Failed(failure);
        Ok(())
    }

    /// Marks a non-terminal pairing attempt expired.
    pub fn expire(&mut self) -> Result<(), DomainError> {
        if matches!(
            self.state,
            PairingState::Cancelled | PairingState::Expired | PairingState::Failed(_)
        ) {
            return Err(DomainError::TerminalAttempt);
        }
        self.state = PairingState::Expired;
        Ok(())
    }
}

impl Default for PairingAttempt {
    fn default() -> Self {
        Self::new()
    }
}

/// Domain errors for rejected or invalid lifecycle operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DomainError {
    /// Candidate expiry must follow its observation time.
    InvalidCandidateLifetime,
    /// A candidate was stale when the connection was requested.
    CandidateExpired,
    /// The requested transition is not valid in the current state.
    InvalidTransition,
    /// A terminal attempt cannot be modified again.
    TerminalAttempt,
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidCandidateLifetime => "candidate expiry must be after observation",
            Self::CandidateExpired => "discovery candidate has expired",
            Self::InvalidTransition => "invalid connection-domain state transition",
            Self::TerminalAttempt => "connection attempt is already terminal",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for DomainError {}

#[cfg(test)]
// Setup failures must fail the test immediately; production code remains subject to `expect_used`.
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn candidate(now: SystemTime) -> DiscoveredCandidate {
        DiscoveredCandidate::new(
            CandidateId::new(7),
            SocketAddr::from(([192, 0, 2, 1], 44_444)),
            now,
            now + std::time::Duration::from_secs(30),
        )
        .expect("valid test candidate")
    }

    #[test]
    fn discovery_candidate_is_not_an_identity_or_trust_record() {
        let now = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
        let candidate = candidate(now);
        assert_eq!(candidate.id(), CandidateId::new(7));
        assert!(candidate.is_fresh_at(now));
        let snapshot = DeviceSnapshot::from_candidate(&candidate);
        assert_eq!(snapshot.device_id(), None);
        assert_eq!(
            snapshot.discovery(),
            DiscoveryStatus::Observed {
                candidate_id: CandidateId::new(7),
                observed_at: now,
                expires_at: now + std::time::Duration::from_secs(30),
            }
        );
        assert_eq!(snapshot.trust(), TrustStatus::Unknown);
        assert_eq!(snapshot.reachability(), Reachability::Unknown);
        assert_eq!(snapshot.session(), SessionStatus::None);
    }

    #[test]
    fn expired_candidate_cannot_start_an_attempt() {
        let now = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
        let discovered = candidate(now);
        let later = discovered.expires_at();
        assert_eq!(
            ConnectionAttempt::new(ConnectionAttemptId::new(1), discovered, later),
            Err(DomainError::CandidateExpired)
        );
    }

    #[test]
    fn transport_connection_does_not_create_an_authenticated_session() {
        let now = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
        let mut attempt = ConnectionAttempt::new(ConnectionAttemptId::new(1), candidate(now), now)
            .expect("fresh candidate");
        attempt.begin(now).expect("pending attempt starts");
        attempt
            .mark_transport_connected(ConnectionId::new(2))
            .expect("transport may connect before authentication");
        assert_eq!(
            attempt.state(),
            ConnectionAttemptState::TransportConnected {
                connection_id: ConnectionId::new(2)
            }
        );
        attempt
            .begin_authentication()
            .expect("authentication is a distinct step");
        attempt
            .reject_authentication()
            .expect("unverified peer fails closed");
        assert_eq!(
            attempt.state(),
            ConnectionAttemptState::Failed(ConnectionFailure::AuthenticationRejected)
        );
    }

    #[test]
    fn invalid_transition_and_terminal_mutation_are_rejected() {
        let now = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
        let mut attempt = ConnectionAttempt::new(ConnectionAttemptId::new(1), candidate(now), now)
            .expect("fresh candidate");
        assert_eq!(
            attempt.mark_transport_connected(ConnectionId::new(2)),
            Err(DomainError::InvalidTransition)
        );
        attempt.cancel().expect("pending attempt cancels");
        assert_eq!(attempt.begin(now), Err(DomainError::TerminalAttempt));
    }

    #[test]
    fn pairing_starts_without_claiming_peer_proof() {
        let mut pairing = PairingAttempt::new();
        pairing.begin().expect("pairing starts");
        assert_eq!(pairing.state(), PairingState::AwaitingPeerProof);
        pairing
            .cancel()
            .expect("unverified pairing can be cancelled");
        assert_eq!(pairing.state(), PairingState::Cancelled);
    }
}

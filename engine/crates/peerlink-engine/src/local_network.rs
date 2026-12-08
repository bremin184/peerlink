//! Bounded unauthenticated TCP connectivity checks.
//!
//! This module deliberately handles only one small probe/ack exchange. It does not authenticate
//! the remote endpoint, create a trusted session, or accept application commands.

use peerlink_protocol::{MAX_CONTROL_FRAME_BYTES, encode_frame, generated};
use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, watch};
use tokio::task::{JoinHandle, JoinSet};

/// The connectivity probe has a much smaller frame limit than the general protocol ceiling.
pub const MAX_PROBE_FRAME_BYTES: usize = 4096;
const MIN_PROBE_FRAME_BYTES: usize = 64;

/// Validated ceilings and deadlines for the initial unauthenticated transport.
#[derive(Clone, Debug)]
pub struct NetworkConfig {
    /// Maximum simultaneously active inbound probe connections.
    pub max_inbound_connections: usize,
    /// Maximum simultaneously active outbound attempts per client instance.
    pub max_outbound_connections: usize,
    /// TCP connection establishment deadline.
    pub connect_timeout: Duration,
    /// Individual probe read/write deadline.
    pub io_timeout: Duration,
    /// Frame ceiling for this connectivity-only protocol path.
    pub max_frame_bytes: usize,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            max_inbound_connections: 8,
            max_outbound_connections: 8,
            connect_timeout: Duration::from_secs(3),
            io_timeout: Duration::from_secs(5),
            max_frame_bytes: MAX_PROBE_FRAME_BYTES,
        }
    }
}

impl NetworkConfig {
    /// Rejects zero, excessively large, or internally inconsistent limits.
    pub fn validate(&self) -> Result<(), NetworkError> {
        if self.max_inbound_connections == 0
            || self.max_inbound_connections > 64
            || self.max_outbound_connections == 0
            || self.max_outbound_connections > 64
            || self.connect_timeout.is_zero()
            || self.connect_timeout > Duration::from_secs(30)
            || self.io_timeout.is_zero()
            || self.io_timeout > Duration::from_secs(30)
            || self.max_frame_bytes < MIN_PROBE_FRAME_BYTES
            || self.max_frame_bytes > MAX_PROBE_FRAME_BYTES
        {
            return Err(NetworkError::InvalidConfiguration);
        }
        Ok(())
    }
}

/// Socket operation that failed, used to distinguish bind/connect/protocol failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NetworkOperation {
    Bind,
    LocalAddress,
    Connect,
    SetNoDelay,
    PeerAddress,
    WriteFrame,
    ReadFramePrefix,
    ReadFrameBody,
    Shutdown,
    Accept,
}

/// Safe error categories for the connectivity layer, retaining OS socket diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NetworkError {
    /// A resource ceiling or timeout was invalid.
    InvalidConfiguration,
    /// A socket operation failed. Preserve its stage and OS error for diagnosis.
    IoFailure {
        operation: NetworkOperation,
        kind: io::ErrorKind,
        raw_os_error: Option<i32>,
    },
    /// The listener task failed unexpectedly.
    ListenerTaskFailed,
    /// A configured deadline elapsed.
    TimedOut,
    /// The bounded protocol frame or message was invalid.
    InvalidMessage,
    /// The other endpoint did not echo the exact probe identifier.
    ProbeMismatch,
    /// The outbound concurrency ceiling is currently full.
    OutboundLimitReached,
    /// The OS random source could not create a message identifier.
    RandomUnavailable,
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration => f.write_str("network limits are invalid"),
            Self::IoFailure {
                operation,
                kind,
                raw_os_error,
            } => {
                write!(f, "{operation:?} failed ({kind:?}")?;
                if let Some(code) = raw_os_error {
                    write!(f, ", OS error {code}")?;
                }
                f.write_str(")")
            }
            Self::TimedOut => f.write_str("network operation timed out"),
            Self::InvalidMessage => f.write_str("peer sent an invalid connectivity message"),
            Self::ProbeMismatch => f.write_str("peer returned a different connectivity probe"),
            Self::OutboundLimitReached => f.write_str("outbound connection limit reached"),
            Self::RandomUnavailable => f.write_str("system random source is unavailable"),
            Self::ListenerTaskFailed => f.write_str("network listener task failed"),
        }
    }
}

fn io_failure(operation: NetworkOperation, error: io::Error) -> NetworkError {
    NetworkError::IoFailure {
        operation,
        kind: error.kind(),
        raw_os_error: error.raw_os_error(),
    }
}

impl std::error::Error for NetworkError {}

/// A result from a completed, unauthenticated probe exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProbeReceipt {
    /// Socket endpoint reached. This is routing data only.
    pub remote_addr: SocketAddr,
    /// Round-trip time for the probe and acknowledgement.
    pub round_trip: Duration,
}

/// Bounded listener lifecycle notification. Diagnostic events can be dropped if the queue fills.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportEvent {
    /// An unauthenticated TCP connection reached the listener.
    Accepted { remote_addr: SocketAddr },
    /// The one approved connectivity probe was acknowledged.
    ProbeCompleted { remote_addr: SocketAddr },
    /// The socket closed without establishing identity, trust or a session.
    Closed { remote_addr: SocketAddr },
    /// The active inbound connection limit rejected this socket.
    LimitReached { remote_addr: SocketAddr },
    /// A malformed message, I/O error or deadline stopped this connection.
    Failed {
        remote_addr: SocketAddr,
        error: NetworkError,
    },
    /// The OS rejected an accept attempt before a remote endpoint was available.
    AcceptFailed { error: NetworkError },
}

/// Outbound probe client with a bounded number of concurrent attempts.
pub struct ConnectivityClient {
    config: NetworkConfig,
    permits: Arc<Semaphore>,
}

impl ConnectivityClient {
    /// Creates a client after checking its resource limits.
    pub fn new(config: NetworkConfig) -> Result<Self, NetworkError> {
        config.validate()?;
        Ok(Self {
            permits: Arc::new(Semaphore::new(config.max_outbound_connections)),
            config,
        })
    }

    /// Opens TCP to a literal endpoint, performs exactly one probe/ack exchange and closes it.
    pub async fn probe(&self, endpoint: SocketAddr) -> Result<ProbeReceipt, NetworkError> {
        let _permit = self
            .permits
            .clone()
            .try_acquire_owned()
            .map_err(|_| NetworkError::OutboundLimitReached)?;
        let started = tokio::time::Instant::now();
        let mut stream =
            tokio::time::timeout(self.config.connect_timeout, TcpStream::connect(endpoint))
                .await
                .map_err(|_| NetworkError::TimedOut)?
                .map_err(|error| io_failure(NetworkOperation::Connect, error))?;
        stream
            .set_nodelay(true)
            .map_err(|error| io_failure(NetworkOperation::SetNoDelay, error))?;

        let probe_id = random_message_id()?;
        let request = generated::Envelope {
            protocol_major: peerlink_protocol::PROTOCOL_MAJOR,
            protocol_minor: peerlink_protocol::PROTOCOL_MINOR,
            message_id: probe_id.to_vec(),
            correlation_id: Vec::new(),
            body: Some(generated::envelope::Body::ConnectivityProbe(
                generated::ConnectivityProbe {
                    probe_id: probe_id.to_vec(),
                },
            )),
        };
        write_envelope(&mut stream, &request, &self.config).await?;
        let reply = read_envelope(&mut stream, &self.config).await?;
        let matches_probe = matches!(
            reply.body.as_ref(),
            Some(generated::envelope::Body::ConnectivityAck(ack))
                if ack.probe_id.as_slice() == probe_id.as_slice()
        ) && reply.correlation_id.as_slice() == probe_id.as_slice();
        if !matches_probe {
            return Err(NetworkError::ProbeMismatch);
        }
        let remote_addr = stream
            .peer_addr()
            .map_err(|error| io_failure(NetworkOperation::PeerAddress, error))?;
        stream
            .shutdown()
            .await
            .map_err(|error| io_failure(NetworkOperation::Shutdown, error))?;
        Ok(ProbeReceipt {
            remote_addr,
            round_trip: started.elapsed(),
        })
    }
}

/// Managed TCP listener. It accepts only the probe message and closes every connection afterward.
pub struct TcpProbeServer {
    local_addr: SocketAddr,
    shutdown_tx: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
    events: Receiver<TransportEvent>,
    drain_timeout: Duration,
}

impl TcpProbeServer {
    /// Binds a listener and starts the bounded accept loop.
    pub async fn bind(address: SocketAddr, config: NetworkConfig) -> Result<Self, NetworkError> {
        config.validate()?;
        let listener = TcpListener::bind(address)
            .await
            .map_err(|error| io_failure(NetworkOperation::Bind, error))?;
        let local_addr = listener
            .local_addr()
            .map_err(|error| io_failure(NetworkOperation::LocalAddress, error))?;
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let (event_tx, events) = mpsc::sync_channel(64);
        let task = tokio::spawn(accept_loop(listener, config.clone(), shutdown_rx, event_tx));
        Ok(Self {
            local_addr,
            shutdown_tx,
            task: Some(task),
            events,
            drain_timeout: config.io_timeout,
        })
    }

    /// Returns the listener address. A successful bind is not an authenticated session.
    #[must_use]
    pub const fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Receives a bounded diagnostic event without waiting.
    pub fn try_recv_event(&self) -> Result<TransportEvent, TryRecvError> {
        self.events.try_recv()
    }

    /// Stops accepting connections and cancels active probe handlers within a bounded deadline.
    pub async fn shutdown(mut self) -> Result<(), NetworkError> {
        let _ = self.shutdown_tx.send(true);
        if let Some(task) = self.task.take() {
            tokio::time::timeout(self.drain_timeout, task)
                .await
                .map_err(|_| NetworkError::TimedOut)?
                .map_err(|_| NetworkError::ListenerTaskFailed)?;
        }
        Ok(())
    }
}

impl Drop for TcpProbeServer {
    fn drop(&mut self) {
        // A dropped owner must not leave the accept loop running in the background.
        let _ = self.shutdown_tx.send(true);
    }
}

async fn accept_loop(
    listener: TcpListener,
    config: NetworkConfig,
    mut shutdown: watch::Receiver<bool>,
    event_tx: SyncSender<TransportEvent>,
) {
    let permits = Arc::new(Semaphore::new(config.max_inbound_connections));
    let mut connections = JoinSet::new();
    let mut last_accept_error_report = None;
    loop {
        while connections.try_join_next().is_some() {}
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() { break; }
            }
            accepted = listener.accept() => {
                let (stream, remote_addr) = match accepted {
                    Ok(accepted) => accepted,
                    Err(error) => {
                        if last_accept_error_report
                            .is_none_or(|last: tokio::time::Instant| last.elapsed() >= Duration::from_secs(5))
                        {
                            try_emit(&event_tx, TransportEvent::AcceptFailed {
                                error: io_failure(NetworkOperation::Accept, error),
                            });
                            last_accept_error_report = Some(tokio::time::Instant::now());
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        continue;
                    }
                };
                try_emit(&event_tx, TransportEvent::Accepted { remote_addr });
                let Ok(permit) = permits.clone().try_acquire_owned() else {
                    try_emit(&event_tx, TransportEvent::LimitReached { remote_addr });
                    drop(stream);
                    continue;
                };
                let connection_config = config.clone();
                let connection_events = event_tx.clone();
                connections.spawn(async move {
                    let _permit = permit;
                    match serve_probe(stream, &connection_config).await {
                        Ok(()) => try_emit(&connection_events, TransportEvent::ProbeCompleted { remote_addr }),
                        Err(error) => try_emit(&connection_events, TransportEvent::Failed { remote_addr, error }),
                    }
                    try_emit(&connection_events, TransportEvent::Closed { remote_addr });
                });
            }
            completed = connections.join_next(), if !connections.is_empty() => {
                let _ = completed;
            }
        }
    }
    connections.abort_all();
    while connections.join_next().await.is_some() {}
}

fn try_emit(sender: &SyncSender<TransportEvent>, event: TransportEvent) {
    match sender.try_send(event) {
        Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
    }
}

async fn serve_probe(mut stream: TcpStream, config: &NetworkConfig) -> Result<(), NetworkError> {
    stream
        .set_nodelay(true)
        .map_err(|error| io_failure(NetworkOperation::SetNoDelay, error))?;
    let request = read_envelope(&mut stream, config).await?;
    let probe_id = match request.body {
        Some(generated::envelope::Body::ConnectivityProbe(probe))
            if probe.probe_id.len() == 16
                && request.message_id.as_slice() == probe.probe_id.as_slice()
                && request.correlation_id.is_empty() =>
        {
            probe.probe_id
        }
        _ => return Err(NetworkError::InvalidMessage),
    };
    let ack_id = random_message_id()?;
    let reply = generated::Envelope {
        protocol_major: peerlink_protocol::PROTOCOL_MAJOR,
        protocol_minor: peerlink_protocol::PROTOCOL_MINOR,
        message_id: ack_id.to_vec(),
        correlation_id: probe_id.clone(),
        body: Some(generated::envelope::Body::ConnectivityAck(
            generated::ConnectivityAck { probe_id },
        )),
    };
    write_envelope(&mut stream, &reply, config).await?;
    stream
        .shutdown()
        .await
        .map_err(|error| io_failure(NetworkOperation::Shutdown, error))
}

async fn write_envelope(
    stream: &mut TcpStream,
    envelope: &generated::Envelope,
    config: &NetworkConfig,
) -> Result<(), NetworkError> {
    let frame = encode_frame(envelope).map_err(|_| NetworkError::InvalidMessage)?;
    if frame.len() > config.max_frame_bytes.saturating_add(4)
        || frame.len() > MAX_CONTROL_FRAME_BYTES.saturating_add(4)
    {
        return Err(NetworkError::InvalidMessage);
    }
    tokio::time::timeout(config.io_timeout, stream.write_all(&frame))
        .await
        .map_err(|_| NetworkError::TimedOut)?
        .map_err(|error| io_failure(NetworkOperation::WriteFrame, error))
}

async fn read_envelope(
    stream: &mut TcpStream,
    config: &NetworkConfig,
) -> Result<generated::Envelope, NetworkError> {
    let mut prefix = [0_u8; 4];
    tokio::time::timeout(config.io_timeout, stream.read_exact(&mut prefix))
        .await
        .map_err(|_| NetworkError::TimedOut)?
        .map_err(|error| io_failure(NetworkOperation::ReadFramePrefix, error))?;
    let declared = u32::from_be_bytes(prefix) as usize;
    if declared == 0 || declared > config.max_frame_bytes {
        return Err(NetworkError::InvalidMessage);
    }
    let mut frame = Vec::with_capacity(declared.saturating_add(4));
    frame.extend_from_slice(&prefix);
    frame.resize(declared.saturating_add(4), 0);
    tokio::time::timeout(config.io_timeout, stream.read_exact(&mut frame[4..]))
        .await
        .map_err(|_| NetworkError::TimedOut)?
        .map_err(|error| io_failure(NetworkOperation::ReadFrameBody, error))?;
    peerlink_protocol::decode_frame(&frame).map_err(|_| NetworkError::InvalidMessage)
}

fn random_message_id() -> Result<[u8; 16], NetworkError> {
    let mut id = [0_u8; 16];
    getrandom::fill(&mut id).map_err(|_| NetworkError::RandomUnavailable)?;
    Ok(id)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[tokio::test]
    async fn tcp_probe_round_trip_is_bounded_and_unauthenticated() {
        let config = NetworkConfig::default();
        let server =
            TcpProbeServer::bind("127.0.0.1:0".parse().expect("socket addr"), config.clone())
                .await
                .expect("bind loopback listener");
        let client = ConnectivityClient::new(config).expect("client limits valid");
        let receipt = client
            .probe(server.local_addr())
            .await
            .expect("probe succeeds");
        assert_eq!(receipt.remote_addr, server.local_addr());
        assert!(matches!(
            server.try_recv_event(),
            Ok(TransportEvent::Accepted { .. })
        ));
        server.shutdown().await.expect("server shuts down");
    }

    #[tokio::test]
    async fn wildcard_listener_accepts_loopback_probe() {
        let config = NetworkConfig::default();
        let server =
            TcpProbeServer::bind("0.0.0.0:0".parse().expect("socket addr"), config.clone())
                .await
                .expect("bind wildcard listener");
        let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, server.local_addr().port()));
        let client = ConnectivityClient::new(config).expect("client limits valid");
        let receipt = client
            .probe(endpoint)
            .await
            .expect("wildcard listener accepts loopback probe");
        assert_eq!(receipt.remote_addr.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert!(matches!(
            server.try_recv_event(),
            Ok(TransportEvent::Accepted { .. })
        ));
        server.shutdown().await.expect("server shuts down");
    }

    #[tokio::test]
    async fn server_rejects_non_probe_messages() {
        let config = NetworkConfig::default();
        let server = TcpProbeServer::bind("127.0.0.1:0".parse().expect("socket addr"), config)
            .await
            .expect("bind loopback listener");
        let mut socket = TcpStream::connect(server.local_addr())
            .await
            .expect("connect loopback socket");
        let envelope = generated::Envelope {
            protocol_major: peerlink_protocol::PROTOCOL_MAJOR,
            protocol_minor: peerlink_protocol::PROTOCOL_MINOR,
            message_id: vec![1; 16],
            correlation_id: Vec::new(),
            body: Some(generated::envelope::Body::Error(generated::ProtocolError {
                code: generated::ErrorCode::ErrorUnsupportedMessage as i32,
                correlation_id: Vec::new(),
                retryable: false,
                safe_detail_code: "NOT_ALLOWED_IN_CONNECTIVITY_TEST".to_owned(),
            })),
        };
        let frame = encode_frame(&envelope).expect("valid test envelope");
        socket.write_all(&frame).await.expect("send test envelope");
        let mut response = [0_u8; 1];
        let read = tokio::time::timeout(Duration::from_secs(2), socket.read(&mut response))
            .await
            .expect("server closes within deadline")
            .expect("socket read succeeds");
        assert_eq!(
            read, 0,
            "non-probe command receives no application response"
        );
        server.shutdown().await.expect("server shuts down");
    }

    #[tokio::test]
    async fn shutdown_cancels_silent_connections() {
        let server = TcpProbeServer::bind(
            "127.0.0.1:0".parse().expect("socket addr"),
            NetworkConfig::default(),
        )
        .await
        .expect("bind loopback listener");
        let _silent_peer = TcpStream::connect(server.local_addr())
            .await
            .expect("connect loopback socket");
        tokio::time::timeout(Duration::from_secs(2), server.shutdown())
            .await
            .expect("shutdown stays bounded")
            .expect("server shuts down");
    }

    #[tokio::test]
    async fn dropped_server_closes_silent_connections() {
        let server = TcpProbeServer::bind(
            "127.0.0.1:0".parse().expect("socket addr"),
            NetworkConfig::default(),
        )
        .await
        .expect("bind loopback listener");
        let address = server.local_addr();
        let mut peer = TcpStream::connect(address)
            .await
            .expect("connect to listener");
        drop(server);
        let mut byte = [0_u8; 1];
        let closed = matches!(
            tokio::time::timeout(Duration::from_secs(2), peer.read(&mut byte)).await,
            Ok(Ok(0)) | Ok(Err(_))
        );
        assert!(closed, "server drop closes or resets the peer socket");
    }

    #[tokio::test]
    async fn connection_refusal_is_reported_as_io_failure() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("reserve local port");
        let endpoint = listener.local_addr().expect("read reserved endpoint");
        drop(listener);
        let client = ConnectivityClient::new(NetworkConfig::default()).expect("valid config");
        assert!(matches!(
            client.probe(endpoint).await,
            Err(NetworkError::IoFailure {
                operation: NetworkOperation::Connect,
                kind: std::io::ErrorKind::ConnectionRefused,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn silent_peer_times_out() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fake peer");
        let endpoint = listener.local_addr().expect("read fake peer endpoint");
        let accept = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept probe");
            let mut prefix = [0_u8; 4];
            socket
                .read_exact(&mut prefix)
                .await
                .expect("read probe prefix");
            let mut payload = vec![0; u32::from_be_bytes(prefix) as usize];
            socket
                .read_exact(&mut payload)
                .await
                .expect("read probe payload");
            tokio::time::sleep(Duration::from_secs(2)).await;
        });
        let config = NetworkConfig {
            io_timeout: Duration::from_millis(100),
            ..NetworkConfig::default()
        };
        let client = ConnectivityClient::new(config).expect("valid config");
        assert_eq!(client.probe(endpoint).await, Err(NetworkError::TimedOut));
        accept.abort();
    }

    #[tokio::test]
    async fn cancelled_probe_releases_outbound_slot_and_socket() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fake peer");
        let endpoint = listener.local_addr().expect("read fake peer endpoint");
        let (accepted_tx, accepted_rx) = tokio::sync::oneshot::channel();
        let accept = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept probe");
            let mut prefix = [0_u8; 4];
            socket
                .read_exact(&mut prefix)
                .await
                .expect("read probe prefix");
            let mut payload = vec![0; u32::from_be_bytes(prefix) as usize];
            socket
                .read_exact(&mut payload)
                .await
                .expect("read probe payload");
            let _ = accepted_tx.send(());
            let mut byte = [0_u8; 1];
            let _ = socket.read(&mut byte).await;
        });
        let config = NetworkConfig {
            max_outbound_connections: 1,
            io_timeout: Duration::from_secs(3),
            ..NetworkConfig::default()
        };
        let client = Arc::new(ConnectivityClient::new(config).expect("valid config"));
        let first_client = client.clone();
        let first = tokio::spawn(async move { first_client.probe(endpoint).await });
        tokio::time::timeout(Duration::from_secs(2), accepted_rx)
            .await
            .expect("fake peer receives first probe")
            .expect("fake peer notification arrives");
        assert_eq!(
            client.probe(endpoint).await,
            Err(NetworkError::OutboundLimitReached),
            "the in-flight probe consumes the only outbound slot"
        );
        first.abort();
        assert!(
            first
                .await
                .expect_err("probe task was cancelled")
                .is_cancelled()
        );
        accept.await.expect("fake peer closes after cancellation");

        let server = TcpProbeServer::bind(
            "127.0.0.1:0".parse().expect("socket addr"),
            NetworkConfig::default(),
        )
        .await
        .expect("bind valid probe server");
        assert!(
            client.probe(server.local_addr()).await.is_ok(),
            "cancellation returns the outbound permit for reuse"
        );
        server.shutdown().await.expect("server shuts down");
    }

    #[tokio::test]
    async fn interrupted_response_is_reported_as_io_failure() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind fake peer");
        let endpoint = listener.local_addr().expect("read fake peer endpoint");
        let accept = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept probe");
            let mut prefix = [0_u8; 4];
            socket
                .read_exact(&mut prefix)
                .await
                .expect("read probe prefix");
            let mut payload = vec![0; u32::from_be_bytes(prefix) as usize];
            socket
                .read_exact(&mut payload)
                .await
                .expect("read probe payload");
            socket
                .write_all(&[0, 0])
                .await
                .expect("send truncated response");
        });
        let client = ConnectivityClient::new(NetworkConfig::default()).expect("valid config");
        assert!(matches!(
            client.probe(endpoint).await,
            Err(NetworkError::IoFailure {
                operation: NetworkOperation::ReadFramePrefix,
                kind: std::io::ErrorKind::UnexpectedEof,
                ..
            })
        ));
        accept.await.expect("fake peer completes");
    }

    #[test]
    fn io_error_diagnostics_preserve_kind_and_raw_code() {
        let error = io::Error::new(io::ErrorKind::PermissionDenied, "blocked by test policy");
        let network_error = io_failure(NetworkOperation::Connect, error);
        assert_eq!(
            network_error,
            NetworkError::IoFailure {
                operation: NetworkOperation::Connect,
                kind: io::ErrorKind::PermissionDenied,
                raw_os_error: None,
            }
        );
        assert_eq!(
            network_error.to_string(),
            "Connect failed (PermissionDenied)"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_socket_permission_error_retains_winsock_code() {
        let error = io::Error::from_raw_os_error(10013);
        let network_error = io_failure(NetworkOperation::Connect, error);
        assert_eq!(
            network_error,
            NetworkError::IoFailure {
                operation: NetworkOperation::Connect,
                kind: io::ErrorKind::PermissionDenied,
                raw_os_error: Some(10013),
            }
        );
    }

    #[tokio::test]
    async fn oversized_and_malformed_frames_are_rejected_without_response() {
        let server = TcpProbeServer::bind(
            "127.0.0.1:0".parse().expect("socket addr"),
            NetworkConfig::default(),
        )
        .await
        .expect("bind loopback listener");
        for declared_length in [0_u32, (MAX_PROBE_FRAME_BYTES + 1) as u32] {
            let mut peer = TcpStream::connect(server.local_addr())
                .await
                .expect("connect to listener");
            peer.write_all(&declared_length.to_be_bytes())
                .await
                .expect("send invalid frame prefix");
            let mut byte = [0_u8; 1];
            let read = tokio::time::timeout(Duration::from_secs(2), peer.read(&mut byte))
                .await
                .expect("invalid frame is rejected promptly")
                .expect("socket read succeeds");
            assert_eq!(read, 0, "invalid frame has no response");
        }
        server.shutdown().await.expect("server shuts down");
    }

    #[tokio::test]
    async fn inbound_concurrency_limit_rejects_extra_silent_peer() {
        let config = NetworkConfig {
            max_inbound_connections: 1,
            io_timeout: Duration::from_secs(3),
            ..NetworkConfig::default()
        };
        let server = TcpProbeServer::bind("127.0.0.1:0".parse().expect("socket addr"), config)
            .await
            .expect("bind loopback listener");
        let _first = TcpStream::connect(server.local_addr())
            .await
            .expect("first peer connects");
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if matches!(server.try_recv_event(), Ok(TransportEvent::Accepted { .. })) {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("server accepts the first peer");
        let mut second = TcpStream::connect(server.local_addr())
            .await
            .expect("second TCP handshake completes before application rejection");
        let mut byte = [0_u8; 1];
        let read = tokio::time::timeout(Duration::from_secs(2), second.read(&mut byte))
            .await
            .expect("over-limit peer is closed promptly")
            .expect("socket read succeeds");
        assert_eq!(read, 0, "over-limit connection is immediately closed");
        server.shutdown().await.expect("server shuts down");
    }

    #[test]
    fn rejects_zero_and_excessive_limits() {
        let config = NetworkConfig {
            max_inbound_connections: 0,
            ..NetworkConfig::default()
        };
        assert_eq!(config.validate(), Err(NetworkError::InvalidConfiguration));
        let config = NetworkConfig {
            max_inbound_connections: 65,
            ..NetworkConfig::default()
        };
        assert_eq!(config.validate(), Err(NetworkError::InvalidConfiguration));
        let config = NetworkConfig {
            max_frame_bytes: MIN_PROBE_FRAME_BYTES - 1,
            ..NetworkConfig::default()
        };
        assert_eq!(config.validate(), Err(NetworkError::InvalidConfiguration));
    }
}

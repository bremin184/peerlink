//! Headless engine lifecycle and command/event facade.
//!
//! This phase intentionally has no discovery, key-store, authenticated transport, persistence or
//! feature adapters. The engine reports these capabilities unavailable and never creates trust.

use peerlink_core::DeviceSnapshot;
use peerlink_protocol::{PROTOCOL_MAJOR, PROTOCOL_MINOR};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc as async_mpsc;

/// Bounded TCP connectivity tests that never authenticate or trust the remote endpoint.
pub mod local_network;

/// Transport-independent, bounded file-transfer application core. This module has no production
/// network adapter and does not establish authentication, trust, or authorization.
pub mod file_transfer;

/// Durable task history, recovery coordination, and retention for file transfers.
pub mod transfer_management;

/// Rust development-harness DNS-SD discovery adapter for supported desktop targets.
#[cfg(all(feature = "dev-harness", not(target_os = "android")))]
pub mod mdns_discovery;

/// Upper limit for one event queue.
pub const MAX_EVENT_QUEUE_CAPACITY: usize = 1024;

/// Upper limit for simultaneously registered event queues.
pub const MAX_EVENT_SUBSCRIBERS: usize = 64;

/// Runtime options validated before the engine thread is started.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EngineConfig {
    /// Maximum queued host commands.
    pub command_queue_capacity: usize,
    /// Maximum wait for startup to report its non-secure readiness state.
    pub startup_timeout: Duration,
    /// Maximum wait for a read-only command or event-subscription setup.
    pub command_timeout: Duration,
    /// Maximum runtime shutdown wait after the actor has stopped.
    pub shutdown_timeout: Duration,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            command_queue_capacity: 64,
            startup_timeout: Duration::from_secs(5),
            command_timeout: Duration::from_secs(3),
            shutdown_timeout: Duration::from_secs(3),
        }
    }
}

impl EngineConfig {
    /// Checks queue capacities and lifecycle deadlines.
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.command_queue_capacity == 0 {
            return Err(EngineError::InvalidConfiguration(
                "command_queue_capacity must be non-zero",
            ));
        }
        if self.startup_timeout.is_zero() {
            return Err(EngineError::InvalidConfiguration(
                "startup_timeout must be non-zero",
            ));
        }
        if self.command_timeout.is_zero() {
            return Err(EngineError::InvalidConfiguration(
                "command_timeout must be non-zero",
            ));
        }
        if self.shutdown_timeout.is_zero() {
            return Err(EngineError::InvalidConfiguration(
                "shutdown_timeout must be non-zero",
            ));
        }
        Ok(())
    }
}

/// Engine lifecycle state visible to a host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EngineLifecycle {
    /// The actor is running, but secure and platform capabilities are not configured in this phase.
    Degraded,
    /// Engine shutdown has begun.
    ShuttingDown,
    /// The actor has stopped.
    Stopped,
}

/// Current implementation capability availability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EngineCapabilities {
    /// Local discovery adapter availability.
    pub discovery: bool,
    /// Reviewed identity/key provider availability.
    pub identity_provider: bool,
    /// Security-reviewed authenticated transport availability.
    pub authenticated_transport: bool,
    /// Durable metadata storage availability.
    pub persistent_store: bool,
}

/// Immutable state projection. It deliberately contains no peer identity, trust or active session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EngineSnapshot {
    /// Identifier for this in-process engine instance; not an identity or secret.
    pub engine_instance_id: u128,
    /// Monotonic engine event sequence for this instance.
    pub sequence: u64,
    /// Protocol major version compiled into this engine.
    pub protocol_major: u32,
    /// Protocol minor version compiled into this engine.
    pub protocol_minor: u32,
    /// Lifecycle phase.
    pub lifecycle: EngineLifecycle,
    /// Capabilities implemented and configured in this phase.
    pub capabilities: EngineCapabilities,
    /// Number of known trusted devices. Always zero until a reviewed trust store is implemented.
    pub trusted_device_count: usize,
    /// Number of authenticated sessions. Always zero until reviewed authentication exists.
    pub active_session_count: usize,
    /// Number of outstanding engine operations.
    pub outstanding_operation_count: usize,
    /// Known devices. Empty in this phase because discovery is not implemented.
    pub devices: Vec<DeviceSnapshot>,
}

/// Events emitted by engine lifecycle transitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EngineEventKind {
    /// The engine started in a degraded, non-secure state.
    Started,
    /// Graceful shutdown began.
    ShutdownStarted,
    /// The actor completed shutdown.
    ShutdownComplete,
}

/// Ordered engine event. Event sequences may contain gaps for a slow subscriber.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EngineEvent {
    /// Engine instance that emitted this event.
    pub engine_instance_id: u128,
    /// Monotonic sequence within this engine instance.
    pub sequence: u64,
    /// Event kind.
    pub kind: EngineEventKind,
}

/// A bounded event subscription. On lag, query a fresh engine snapshot before relying on events.
pub struct EventSubscription {
    id: u64,
    receiver: Receiver<EngineEvent>,
    lagged: Arc<AtomicBool>,
    initial_snapshot: EngineSnapshot,
    command_tx: SyncSender<Command>,
}

impl Drop for EventSubscription {
    fn drop(&mut self) {
        let _ = self.command_tx.try_send(Command::Unsubscribe(self.id));
    }
}

impl EventSubscription {
    /// Returns the snapshot taken atomically when the subscription was registered.
    #[must_use]
    pub const fn initial_snapshot(&self) -> &EngineSnapshot {
        &self.initial_snapshot
    }

    /// Waits at most `timeout` for one event.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<EngineEvent, mpsc::RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }

    /// Attempts to receive one event without waiting.
    pub fn try_recv(&self) -> Result<EngineEvent, TryRecvError> {
        self.receiver.try_recv()
    }

    /// Reports whether one or more events were dropped since the last check.
    ///
    /// A `true` result requires the host to query `EngineHandle::snapshot` and reconcile state.
    pub fn take_lagged(&self) -> bool {
        self.lagged.swap(false, Ordering::AcqRel)
    }
}

/// Stable error categories at the host API boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EngineError {
    /// An engine option is invalid.
    InvalidConfiguration(&'static str),
    /// The bounded command queue is full.
    CommandQueueFull,
    /// The engine stopped before a command could be delivered.
    EngineStopped,
    /// The requested response did not arrive before the configured deadline.
    CommandTimedOut,
    /// Runtime construction failed.
    RuntimeUnavailable,
    /// The engine worker terminated unexpectedly.
    WorkerFailed,
    /// A subscription requested a zero-sized queue.
    InvalidEventQueueCapacity,
    /// A subscription requested a queue above the hard limit.
    EventQueueCapacityExceeded,
    /// The maximum subscriber count has been reached.
    SubscriberLimitReached,
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration(reason) => {
                write!(formatter, "invalid engine config: {reason}")
            }
            Self::CommandQueueFull => formatter.write_str("engine command queue is full"),
            Self::EngineStopped => formatter.write_str("engine is stopped"),
            Self::CommandTimedOut => formatter.write_str("engine command timed out"),
            Self::RuntimeUnavailable => formatter.write_str("engine runtime could not start"),
            Self::WorkerFailed => formatter.write_str("engine worker failed"),
            Self::InvalidEventQueueCapacity => {
                formatter.write_str("event queue capacity must be non-zero")
            }
            Self::EventQueueCapacityExceeded => {
                formatter.write_str("event queue capacity exceeds the hard limit")
            }
            Self::SubscriberLimitReached => {
                formatter.write_str("event subscriber limit has been reached")
            }
        }
    }
}

impl std::error::Error for EngineError {}

/// Starts a new engine instance with its own Tokio runtime on a dedicated worker thread.
pub struct PeerLinkEngine;

impl PeerLinkEngine {
    /// Validates configuration, starts the worker and waits for the initial degraded snapshot.
    pub fn start(config: EngineConfig) -> Result<EngineHandle, EngineError> {
        config.validate()?;
        let engine_instance_id = next_engine_instance_id();
        let (command_tx, command_rx) = mpsc::sync_channel(config.command_queue_capacity);
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let worker_config = config.clone();
        let worker = thread::Builder::new()
            .name("peerlink-engine".to_owned())
            .spawn(move || worker_main(worker_config, engine_instance_id, command_rx, ready_tx))
            .map_err(|_| EngineError::WorkerFailed)?;

        let initial = match ready_rx.recv_timeout(config.startup_timeout) {
            Ok(Ok(snapshot)) => snapshot,
            Ok(Err(error)) => {
                let _ = worker.join();
                return Err(error);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                drop(command_tx);
                let _ = worker.join();
                return Err(EngineError::CommandTimedOut);
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = worker.join();
                return Err(EngineError::WorkerFailed);
            }
        };

        Ok(EngineHandle {
            command_tx: Some(command_tx),
            worker: Some(worker),
            command_timeout: config.command_timeout,
            shutdown_timeout: config.shutdown_timeout,
            initial_snapshot: initial,
        })
    }
}

/// Synchronous, bounded host facade. It exposes no Tokio types across the boundary.
pub struct EngineHandle {
    command_tx: Option<SyncSender<Command>>,
    worker: Option<JoinHandle<()>>,
    command_timeout: Duration,
    shutdown_timeout: Duration,
    initial_snapshot: EngineSnapshot,
}

impl EngineHandle {
    /// Returns the first snapshot produced during startup.
    #[must_use]
    pub const fn initial_snapshot(&self) -> &EngineSnapshot {
        &self.initial_snapshot
    }

    /// Returns a fresh snapshot from the engine actor.
    pub fn snapshot(&self) -> Result<EngineSnapshot, EngineError> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.send_command(Command::Snapshot(reply_tx))?;
        reply_rx
            .recv_timeout(self.command_timeout)
            .map_err(map_receive_error)?
    }

    /// Registers a bounded event subscriber and atomically captures its initial snapshot.
    pub fn subscribe(&self, capacity: usize) -> Result<EventSubscription, EngineError> {
        if capacity == 0 {
            return Err(EngineError::InvalidEventQueueCapacity);
        }
        if capacity > MAX_EVENT_QUEUE_CAPACITY {
            return Err(EngineError::EventQueueCapacityExceeded);
        }
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let unsubscribe_tx = self
            .command_tx
            .as_ref()
            .ok_or(EngineError::EngineStopped)?
            .clone();
        self.send_command(Command::Subscribe {
            capacity,
            reply: reply_tx,
            unsubscribe_tx,
        })?;
        reply_rx
            .recv_timeout(self.command_timeout)
            .map_err(map_receive_error)?
    }

    /// Gracefully stops the actor/runtime and joins its worker thread.
    pub fn shutdown(&mut self) -> Result<EngineSnapshot, EngineError> {
        let Some(command_tx) = self.command_tx.take() else {
            return Ok(self.stopped_snapshot());
        };
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let send_result = command_tx.send(Command::Shutdown(reply_tx));
        drop(command_tx);

        let reply = match send_result {
            Ok(()) => reply_rx
                .recv_timeout(self.shutdown_timeout)
                .map_err(map_receive_error),
            Err(_) => Err(EngineError::EngineStopped),
        };
        let join = self
            .worker
            .take()
            .map(|worker| worker.join().map_err(|_| EngineError::WorkerFailed))
            .unwrap_or(Ok(()));
        join?;
        reply?
    }

    fn send_command(&self, command: Command) -> Result<(), EngineError> {
        let command_tx = self.command_tx.as_ref().ok_or(EngineError::EngineStopped)?;
        match command_tx.try_send(command) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(EngineError::CommandQueueFull),
            Err(TrySendError::Disconnected(_)) => Err(EngineError::EngineStopped),
        }
    }

    fn stopped_snapshot(&self) -> EngineSnapshot {
        let mut snapshot = self.initial_snapshot.clone();
        snapshot.lifecycle = EngineLifecycle::Stopped;
        snapshot.sequence = snapshot.sequence.saturating_add(2);
        snapshot
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        if self.command_tx.is_some() {
            let _ = self.shutdown();
        }
    }
}

enum Command {
    Snapshot(SyncSender<Result<EngineSnapshot, EngineError>>),
    Subscribe {
        capacity: usize,
        reply: SyncSender<Result<EventSubscription, EngineError>>,
        unsubscribe_tx: SyncSender<Command>,
    },
    Unsubscribe(u64),
    Shutdown(SyncSender<Result<EngineSnapshot, EngineError>>),
}

struct Subscriber {
    id: u64,
    sender: SyncSender<EngineEvent>,
    lagged: Arc<AtomicBool>,
}

struct EngineActor {
    engine_instance_id: u128,
    sequence: u64,
    lifecycle: EngineLifecycle,
    subscribers: Vec<Subscriber>,
    next_subscriber_id: u64,
}

impl EngineActor {
    fn new(engine_instance_id: u128) -> Self {
        Self {
            engine_instance_id,
            sequence: 0,
            lifecycle: EngineLifecycle::Degraded,
            subscribers: Vec::new(),
            next_subscriber_id: 1,
        }
    }

    fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            engine_instance_id: self.engine_instance_id,
            sequence: self.sequence,
            protocol_major: PROTOCOL_MAJOR,
            protocol_minor: PROTOCOL_MINOR,
            lifecycle: self.lifecycle,
            capabilities: EngineCapabilities {
                discovery: false,
                identity_provider: false,
                authenticated_transport: false,
                persistent_store: false,
            },
            trusted_device_count: 0,
            active_session_count: 0,
            outstanding_operation_count: 0,
            devices: Vec::new(),
        }
    }

    fn emit(&mut self, kind: EngineEventKind) {
        self.sequence = self.sequence.saturating_add(1);
        let event = EngineEvent {
            engine_instance_id: self.engine_instance_id,
            sequence: self.sequence,
            kind,
        };
        self.subscribers
            .retain(|subscriber| match subscriber.sender.try_send(event) {
                Ok(()) => true,
                Err(TrySendError::Full(_)) => {
                    subscriber.lagged.store(true, Ordering::Release);
                    true
                }
                Err(TrySendError::Disconnected(_)) => false,
            });
    }
}

fn worker_main(
    config: EngineConfig,
    engine_instance_id: u128,
    commands: Receiver<Command>,
    ready: SyncSender<Result<EngineSnapshot, EngineError>>,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            let _ = ready.send(Err(EngineError::RuntimeUnavailable));
            return;
        }
    };

    let (command_tx, command_rx) = async_mpsc::channel(config.command_queue_capacity);
    let bridge = runtime.spawn_blocking(move || {
        while let Ok(command) = commands.recv() {
            let is_shutdown = matches!(command, Command::Shutdown(_));
            if command_tx.blocking_send(command).is_err() || is_shutdown {
                break;
            }
        }
    });

    let actor = EngineActor::new(engine_instance_id);
    let mut initial_actor = actor;
    initial_actor.emit(EngineEventKind::Started);
    let startup_snapshot = initial_actor.snapshot();
    if ready.send(Ok(startup_snapshot)).is_err() {
        bridge.abort();
        return;
    }

    runtime.block_on(initial_actor.run_started(command_rx));
    let _ = runtime.block_on(bridge);
    runtime.shutdown_timeout(config.shutdown_timeout);
}

impl EngineActor {
    async fn run_started(mut self, mut commands: async_mpsc::Receiver<Command>) {
        while let Some(command) = commands.recv().await {
            match command {
                Command::Snapshot(reply) => {
                    let _ = reply.send(Ok(self.snapshot()));
                }
                Command::Subscribe {
                    capacity,
                    reply,
                    unsubscribe_tx,
                } => {
                    if self.subscribers.len() >= MAX_EVENT_SUBSCRIBERS {
                        let _ = reply.send(Err(EngineError::SubscriberLimitReached));
                        continue;
                    }
                    let (sender, receiver) = mpsc::sync_channel(capacity);
                    let lagged = Arc::new(AtomicBool::new(false));
                    let snapshot = self.snapshot();
                    let subscription_id = self.next_subscriber_id;
                    self.next_subscriber_id = self.next_subscriber_id.saturating_add(1);
                    self.subscribers.push(Subscriber {
                        id: subscription_id,
                        sender,
                        lagged: Arc::clone(&lagged),
                    });
                    let _ = reply.send(Ok(EventSubscription {
                        id: subscription_id,
                        receiver,
                        lagged,
                        initial_snapshot: snapshot,
                        command_tx: unsubscribe_tx,
                    }));
                }
                Command::Unsubscribe(subscription_id) => {
                    if let Some(index) = self
                        .subscribers
                        .iter()
                        .position(|subscriber| subscriber.id == subscription_id)
                    {
                        self.subscribers.remove(index);
                    }
                }
                Command::Shutdown(reply) => {
                    self.lifecycle = EngineLifecycle::ShuttingDown;
                    self.emit(EngineEventKind::ShutdownStarted);
                    self.lifecycle = EngineLifecycle::Stopped;
                    self.emit(EngineEventKind::ShutdownComplete);
                    let _ = reply.send(Ok(self.snapshot()));
                    break;
                }
            }
        }
    }
}

fn map_receive_error(error: mpsc::RecvTimeoutError) -> EngineError {
    match error {
        mpsc::RecvTimeoutError::Timeout => EngineError::CommandTimedOut,
        mpsc::RecvTimeoutError::Disconnected => EngineError::EngineStopped,
    }
}

fn next_engine_instance_id() -> u128 {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let process = u128::from(std::process::id());
    let count = u128::from(COUNTER.fetch_add(1, Ordering::Relaxed));
    timestamp.rotate_left(29) ^ process.rotate_left(73) ^ count
}

#[cfg(test)]
// Setup failures must fail the test immediately; production code remains subject to `expect_used`.
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_configuration_before_startup() {
        let config = EngineConfig {
            command_queue_capacity: 0,
            ..EngineConfig::default()
        };
        assert_eq!(
            PeerLinkEngine::start(config).err(),
            Some(EngineError::InvalidConfiguration(
                "command_queue_capacity must be non-zero"
            ))
        );
    }

    #[test]
    fn starts_degraded_without_claiming_secure_capabilities() {
        let mut engine = PeerLinkEngine::start(EngineConfig::default()).expect("starts");
        let snapshot = engine.snapshot().expect("snapshot");
        assert_eq!(snapshot.lifecycle, EngineLifecycle::Degraded);
        assert!(!snapshot.capabilities.discovery);
        assert!(!snapshot.capabilities.identity_provider);
        assert!(!snapshot.capabilities.authenticated_transport);
        assert_eq!(snapshot.trusted_device_count, 0);
        assert_eq!(snapshot.active_session_count, 0);
        engine.shutdown().expect("stops cleanly");
    }

    #[test]
    fn subscription_snapshot_and_lag_are_explicit() {
        let mut engine = PeerLinkEngine::start(EngineConfig::default()).expect("starts");
        let subscription = engine.subscribe(1).expect("subscription");
        let initial = subscription.initial_snapshot().clone();
        assert_eq!(
            initial.sequence,
            engine.snapshot().expect("snapshot").sequence
        );

        let final_snapshot = engine.shutdown().expect("shutdown");
        assert_eq!(final_snapshot.lifecycle, EngineLifecycle::Stopped);
        assert!(subscription.take_lagged());
    }
}

//! Headless engine lifecycle and command/event facade.
//!
//! The engine owns the transfer-specific SQLite store and its cleanup lifecycle. It has no
//! identity/trust store, key-store, authenticated transport, or production transfer API.
//! Discovery remains isolated in the development harness; the engine never creates trust.

use peerlink_core::DeviceSnapshot;
use peerlink_protocol::{PROTOCOL_MAJOR, PROTOCOL_MINOR};
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc as async_mpsc;
use tokio::sync::watch;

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

/// App-private metadata database and receive/staging root selected by the platform host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EngineStorageConfig {
    pub database_path: PathBuf,
    pub receive_staging_root: PathBuf,
}

impl EngineStorageConfig {
    #[must_use]
    pub fn new(
        database_path: impl Into<PathBuf>,
        receive_staging_root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            database_path: database_path.into(),
            receive_staging_root: receive_staging_root.into(),
        }
    }

    fn validate(&self) -> Result<(), EngineError> {
        if self.database_path.as_os_str().is_empty() || self.database_path.file_name().is_none() {
            return Err(EngineError::InvalidConfiguration(
                "storage.database_path must name a database file",
            ));
        }
        if self.receive_staging_root.as_os_str().is_empty() {
            return Err(EngineError::InvalidConfiguration(
                "storage.receive_staging_root must not be empty",
            ));
        }
        if self.database_path == self.receive_staging_root {
            return Err(EngineError::InvalidConfiguration(
                "database and receive staging paths must be distinct",
            ));
        }
        Ok(())
    }
}

/// Bounded maintenance cadence. Retry runs sooner after cleanup or worker failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MaintenanceSchedule {
    pub interval: Duration,
    pub retry_delay: Duration,
}

impl Default for MaintenanceSchedule {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(12 * 60 * 60),
            retry_delay: Duration::from_secs(5 * 60),
        }
    }
}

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
    /// Host-selected app-private paths. Required to start the engine.
    pub storage: Option<EngineStorageConfig>,
    /// Supervised transfer retention schedule.
    pub maintenance_schedule: MaintenanceSchedule,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            command_queue_capacity: 64,
            startup_timeout: Duration::from_secs(5),
            command_timeout: Duration::from_secs(3),
            shutdown_timeout: Duration::from_secs(3),
            storage: None,
            maintenance_schedule: MaintenanceSchedule::default(),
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
        let storage = self
            .storage
            .as_ref()
            .ok_or(EngineError::InvalidConfiguration(
                "storage paths are required",
            ))?;
        storage.validate()?;
        if self.maintenance_schedule.interval.is_zero()
            || self.maintenance_schedule.interval > Duration::from_secs(24 * 60 * 60)
        {
            return Err(EngineError::InvalidConfiguration(
                "maintenance interval must be non-zero and no longer than 24 hours",
            ));
        }
        if self.maintenance_schedule.retry_delay.is_zero()
            || self.maintenance_schedule.retry_delay > self.maintenance_schedule.interval
        {
            return Err(EngineError::InvalidConfiguration(
                "maintenance retry delay must be non-zero and no longer than its interval",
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
    /// Durable transfer task/checkpoint store initialized for this engine.
    pub transfer_store: bool,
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
    /// Last supervised transfer cleanup failed and is scheduled for retry.
    pub transfer_maintenance_degraded: bool,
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
    /// Transfer retention/recovery cleanup failed; the supervisor will retry.
    TransferMaintenanceFailed,
    /// A previously failed transfer maintenance pass later succeeded.
    TransferMaintenanceRecovered,
    /// Shutdown exceeded its bounded wait for a running maintenance pass.
    TransferMaintenanceShutdownTimedOut,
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
    /// Transfer storage could not be opened, migrated, or recovered.
    StorageInitializationFailed,
    /// Shutdown did not finish a running transfer-maintenance operation in time.
    TransferMaintenanceShutdownTimedOut,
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
            Self::StorageInitializationFailed => {
                formatter.write_str("transfer storage could not be initialized")
            }
            Self::TransferMaintenanceShutdownTimedOut => formatter
                .write_str("transfer maintenance did not stop before the shutdown deadline"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Starts a new engine instance with its own Tokio runtime on a dedicated worker thread.
pub struct PeerLinkEngine;

impl PeerLinkEngine {
    /// Validates storage, waits for transfer-store recovery, then returns the engine handle.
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
    transfer_manager: Arc<transfer_management::TransferManager>,
    transfer_maintenance_degraded: bool,
    shutdown_timeout: Duration,
}

impl EngineActor {
    fn new(
        engine_instance_id: u128,
        transfer_manager: Arc<transfer_management::TransferManager>,
        shutdown_timeout: Duration,
    ) -> Self {
        let transfer_maintenance_degraded = transfer_manager.startup_cleanup_failed();
        Self {
            engine_instance_id,
            sequence: 0,
            lifecycle: EngineLifecycle::Degraded,
            subscribers: Vec::new(),
            next_subscriber_id: 1,
            transfer_manager,
            transfer_maintenance_degraded,
            shutdown_timeout,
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
                transfer_store: true,
            },
            trusted_device_count: 0,
            active_session_count: 0,
            outstanding_operation_count: 0,
            transfer_maintenance_degraded: self.transfer_maintenance_degraded,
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
    let Some(storage) = config.storage.as_ref() else {
        let _ = ready.send(Err(EngineError::InvalidConfiguration(
            "storage paths are required",
        )));
        return;
    };
    let transfer_manager = match transfer_management::TransferManager::open(
        &storage.database_path,
        &storage.receive_staging_root,
    ) {
        Ok(manager) => Arc::new(manager),
        Err(_) => {
            let _ = ready.send(Err(EngineError::StorageInitializationFailed));
            return;
        }
    };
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

    let actor = EngineActor::new(
        engine_instance_id,
        transfer_manager,
        config.shutdown_timeout,
    );
    let mut initial_actor = actor;
    initial_actor.emit(EngineEventKind::Started);
    let startup_snapshot = initial_actor.snapshot();
    if ready.send(Ok(startup_snapshot)).is_err() {
        bridge.abort();
        return;
    }

    runtime.block_on(initial_actor.run_started(command_rx, config.maintenance_schedule, None));
    let _ = runtime.block_on(bridge);
    runtime.shutdown_timeout(config.shutdown_timeout);
}

impl EngineActor {
    async fn run_started(
        mut self,
        mut commands: async_mpsc::Receiver<Command>,
        schedule: MaintenanceSchedule,
        executor: Option<MaintenanceExecutor>,
    ) {
        let (stop_tx, stop_rx) = watch::channel(false);
        let (status_tx, mut status_rx) = async_mpsc::channel(1);
        let manager = Arc::clone(&self.transfer_manager);
        let executor = executor.unwrap_or_else(|| {
            Arc::new(
                |manager| match manager.maintenance_if_due(epoch_seconds()) {
                    Ok(Some(report)) => report.failures == 0,
                    Ok(None) => true,
                    Err(_) => false,
                },
            )
        });
        let first_delay = if self.transfer_maintenance_degraded {
            schedule.retry_delay
        } else {
            schedule.interval
        };
        let mut maintenance = tokio::spawn(supervise_transfer_maintenance(
            manager,
            stop_rx,
            status_tx,
            schedule,
            first_delay,
            executor,
        ));
        if self.transfer_maintenance_degraded {
            self.emit(EngineEventKind::TransferMaintenanceFailed);
        }

        loop {
            tokio::select! {
                command = commands.recv() => {
                    let Some(command) = command else { break };
                    match command {
                        Command::Snapshot(reply) => { let _ = reply.send(Ok(self.snapshot())); }
                        Command::Subscribe { capacity, reply, unsubscribe_tx } => {
                            if self.subscribers.len() >= MAX_EVENT_SUBSCRIBERS {
                                let _ = reply.send(Err(EngineError::SubscriberLimitReached));
                                continue;
                            }
                            let (sender, receiver) = mpsc::sync_channel(capacity);
                            let lagged = Arc::new(AtomicBool::new(false));
                            let snapshot = self.snapshot();
                            let subscription_id = self.next_subscriber_id;
                            self.next_subscriber_id = self.next_subscriber_id.saturating_add(1);
                            self.subscribers.push(Subscriber { id: subscription_id, sender, lagged: Arc::clone(&lagged) });
                            let _ = reply.send(Ok(EventSubscription { id: subscription_id, receiver, lagged, initial_snapshot: snapshot, command_tx: unsubscribe_tx }));
                        }
                        Command::Unsubscribe(subscription_id) => {
                            if let Some(index) = self.subscribers.iter().position(|subscriber| subscriber.id == subscription_id) {
                                self.subscribers.remove(index);
                            }
                        }
                        Command::Shutdown(reply) => {
                            self.lifecycle = EngineLifecycle::ShuttingDown;
                            self.emit(EngineEventKind::ShutdownStarted);
                            let _ = stop_tx.send(true);
                            let result = match tokio::time::timeout(self.shutdown_timeout, &mut maintenance).await {
                                Ok(Ok(())) => Ok(()),
                                Ok(Err(_)) => Err(EngineError::WorkerFailed),
                                Err(_) => {
                                    maintenance.abort();
                                    self.transfer_maintenance_degraded = true;
                                    self.emit(EngineEventKind::TransferMaintenanceShutdownTimedOut);
                                    Err(EngineError::TransferMaintenanceShutdownTimedOut)
                                }
                            };
                            self.lifecycle = EngineLifecycle::Stopped;
                            self.emit(EngineEventKind::ShutdownComplete);
                            let _ = reply.send(result.map(|()| self.snapshot()));
                            break;
                        }
                    }
                }
                status = status_rx.recv() => {
                    if let Some(failed) = status
                        && failed != self.transfer_maintenance_degraded
                    {
                        self.transfer_maintenance_degraded = failed;
                        self.emit(if failed { EngineEventKind::TransferMaintenanceFailed } else { EngineEventKind::TransferMaintenanceRecovered });
                    }
                }
            }
        }
        // The explicit Shutdown branch already applied the configured deadline and, on
        // timeout, aborted the supervisor. Do not wait a second deadline here: an
        // underlying spawn_blocking closure cannot be forcibly cancelled and is reported
        // as a timed-out maintenance operation instead.
        if self.lifecycle != EngineLifecycle::Stopped && !maintenance.is_finished() {
            let _ = stop_tx.send(true);
            let _ = tokio::time::timeout(self.shutdown_timeout, &mut maintenance).await;
        }
    }
}

type MaintenanceExecutor =
    Arc<dyn Fn(Arc<transfer_management::TransferManager>) -> bool + Send + Sync>;

async fn supervise_transfer_maintenance(
    manager: Arc<transfer_management::TransferManager>,
    mut stop: watch::Receiver<bool>,
    status: async_mpsc::Sender<bool>,
    schedule: MaintenanceSchedule,
    mut delay: Duration,
    executor: MaintenanceExecutor,
) {
    loop {
        tokio::select! {
            changed = stop.changed() => {
                if changed.is_err() || *stop.borrow() { return; }
            }
            () = tokio::time::sleep(delay) => {}
        }
        if *stop.borrow() {
            return;
        }
        let started_at = tokio::time::Instant::now();
        let manager = Arc::clone(&manager);
        let executor = Arc::clone(&executor);
        let outcome = tokio::task::spawn_blocking(move || executor(manager))
            .await
            .unwrap_or(false);
        let _ = status.try_send(!outcome);
        delay = if outcome {
            schedule.interval.saturating_sub(started_at.elapsed())
        } else {
            schedule.retry_delay
        };
    }
}

fn epoch_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_secs().min(i64::MAX as u64) as i64)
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
    use crate::file_transfer::{TransferAuthorizer, TransferId, TransferOffer, TransferOperation};
    use crate::transfer_management::TransferManager;
    use sha2::{Digest, Sha256};

    fn test_config() -> (tempfile::TempDir, EngineConfig) {
        let temp = tempfile::tempdir().expect("temporary app-data root");
        let config = EngineConfig {
            storage: Some(EngineStorageConfig::new(
                temp.path().join("metadata/transfers.sqlite"),
                temp.path().join("private-receive"),
            )),
            ..EngineConfig::default()
        };
        std::fs::create_dir_all(temp.path().join("metadata")).expect("metadata directory");
        (temp, config)
    }

    fn no_maintenance_delay(mut config: EngineConfig) -> EngineConfig {
        config.maintenance_schedule = MaintenanceSchedule {
            interval: Duration::from_secs(24 * 60 * 60),
            retry_delay: Duration::from_millis(10),
        };
        config
    }

    struct Allow;
    impl TransferAuthorizer for Allow {
        fn authorize(
            &self,
            _: &TransferOffer,
            _: TransferOperation,
        ) -> Result<(), crate::file_transfer::TransferError> {
            Ok(())
        }
    }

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
    fn startup_requires_host_storage_configuration() {
        assert_eq!(
            PeerLinkEngine::start(EngineConfig::default()).err(),
            Some(EngineError::InvalidConfiguration(
                "storage paths are required"
            ))
        );
    }

    #[test]
    fn starts_degraded_without_claiming_secure_capabilities() {
        let (_temp, config) = test_config();
        let mut engine = PeerLinkEngine::start(config).expect("starts after storage recovery");
        let snapshot = engine.snapshot().expect("snapshot");
        assert_eq!(snapshot.lifecycle, EngineLifecycle::Degraded);
        assert!(!snapshot.capabilities.discovery);
        assert!(!snapshot.capabilities.identity_provider);
        assert!(!snapshot.capabilities.authenticated_transport);
        assert!(snapshot.capabilities.transfer_store);
        assert!(!snapshot.capabilities.persistent_store);
        assert!(!snapshot.transfer_maintenance_degraded);
        assert_eq!(snapshot.trusted_device_count, 0);
        assert_eq!(snapshot.active_session_count, 0);
        engine.shutdown().expect("stops cleanly");
    }

    #[test]
    fn subscription_snapshot_and_lag_are_explicit() {
        let (_temp, config) = test_config();
        let mut engine = PeerLinkEngine::start(config).expect("starts");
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

    #[test]
    fn storage_open_failure_and_migration_failure_block_engine_readiness() {
        let (temp, mut config) = test_config();
        let blocked = temp.path().join("not-a-database-directory");
        std::fs::create_dir(&blocked).expect("directory fixture");
        config.storage = Some(EngineStorageConfig::new(
            &blocked,
            temp.path().join("stage-one"),
        ));
        assert_eq!(
            PeerLinkEngine::start(config).err(),
            Some(EngineError::StorageInitializationFailed)
        );

        let (temp, config) = test_config();
        let storage = config.storage.as_ref().expect("storage");
        rusqlite::Connection::open(&storage.database_path).expect("create db")
            .execute_batch("CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY, checksum BLOB NOT NULL, applied_at INTEGER NOT NULL); INSERT INTO schema_migrations VALUES(1,zeroblob(32),0);")
            .expect("corrupt migration fixture");
        assert_eq!(
            PeerLinkEngine::start(config).err(),
            Some(EngineError::StorageInitializationFailed)
        );
        assert!(temp.path().join("metadata/transfers.sqlite").exists());
    }

    #[test]
    fn failed_recovery_blocks_readiness_without_discarding_metadata() {
        let (temp, config) = test_config();
        let storage = config.storage.as_ref().expect("storage");
        let manager = TransferManager::open(&storage.database_path, &storage.receive_staging_root)
            .expect("seed manager");
        let bytes = b"data";
        let offer = TransferOffer {
            id: TransferId::from_bytes([41; 16]),
            display_name: "restart.bin".into(),
            size: 4,
            chunk_size: 4,
            sha256: Sha256::digest(bytes).into(),
        };
        let mut session = manager
            .begin_receive(&offer, None, None, &Allow)
            .expect("begin");
        manager
            .accept_chunk(&mut session, 0, bytes, Sha256::digest(bytes).into())
            .expect("durable stage");
        drop(session);
        drop(manager);
        rusqlite::Connection::open(&storage.database_path).expect("database")
            .execute_batch("CREATE TRIGGER reject_recovery BEFORE UPDATE ON transfer_tasks BEGIN SELECT RAISE(ABORT,'injected recovery error'); END;")
            .expect("inject recovery failure");
        assert_eq!(
            PeerLinkEngine::start(config).err(),
            Some(EngineError::StorageInitializationFailed)
        );
        assert!(
            temp.path()
                .join("private-receive/.peerlink-staging/29292929292929292929292929292929.part")
                .exists()
        );
    }

    #[test]
    fn engine_owns_transfer_store_recovers_before_ready_and_releases_for_restart() {
        let (temp, config) = test_config();
        let storage = config.storage.as_ref().expect("storage");
        let manager = TransferManager::open(&storage.database_path, &storage.receive_staging_root)
            .expect("seed manager");
        let bytes = b"abcd";
        let offer = TransferOffer {
            id: TransferId::from_bytes([42; 16]),
            display_name: "restart.bin".into(),
            size: 4,
            chunk_size: 2,
            sha256: Sha256::digest(bytes).into(),
        };
        let mut session = manager
            .begin_receive(&offer, None, None, &Allow)
            .expect("begin");
        manager
            .accept_chunk(
                &mut session,
                0,
                &bytes[..2],
                Sha256::digest(&bytes[..2]).into(),
            )
            .expect("checkpoint");
        drop(session);
        drop(manager);

        let mut engine =
            PeerLinkEngine::start(config.clone()).expect("startup recovery completes first");
        let snapshot = engine.snapshot().expect("ready snapshot");
        assert!(snapshot.capabilities.transfer_store);
        assert!(!snapshot.transfer_maintenance_degraded);
        engine.shutdown().expect("shutdown releases manager");
        let recovered =
            TransferManager::open(&storage.database_path, &storage.receive_staging_root)
                .expect("database can reopen after engine shutdown");
        let record = recovered
            .get(offer.id)
            .expect("query")
            .expect("task retained");
        assert_eq!(record.state, crate::file_transfer::TransferState::Paused);
        assert_eq!(
            recovered
                .list(
                    crate::transfer_management::HistoryFilter::Interrupted,
                    10,
                    0
                )
                .expect("history")
                .len(),
            1
        );
        drop(recovered);
        let mut restarted = PeerLinkEngine::start(config).expect("clean restart");
        restarted.shutdown().expect("second shutdown");
        assert!(temp.path().join("metadata/transfers.sqlite").exists());
    }

    #[test]
    fn engine_startup_and_history_retention_never_remove_completed_destination() {
        let (temp, config) = test_config();
        let storage = config.storage.as_ref().expect("storage");
        let manager = TransferManager::open(&storage.database_path, &storage.receive_staging_root)
            .expect("manager");
        let offer = TransferOffer {
            id: TransferId::from_bytes([44; 16]),
            display_name: "user-file.bin".into(),
            size: 0,
            chunk_size: 4,
            sha256: Sha256::digest([]).into(),
        };
        let mut session = manager
            .begin_receive(&offer, None, None, &Allow)
            .expect("begin");
        manager
            .commit_receive(&mut session, &Allow)
            .expect("commit");
        let destination = storage.receive_staging_root.join("user-file.bin");
        assert!(destination.exists());
        drop(manager);
        let mut engine = PeerLinkEngine::start(config).expect("engine startup");
        engine.shutdown().expect("shutdown");
        assert!(destination.exists());
        assert!(
            std::fs::read(destination)
                .expect("completed file")
                .is_empty()
        );
        assert!(temp.path().join("metadata/transfers.sqlite").exists());
    }

    #[test]
    fn engine_startup_cleanup_failure_is_visible_and_retried() {
        let (temp, config) = test_config();
        let storage = config.storage.as_ref().expect("storage");
        let manager = TransferManager::open(&storage.database_path, &storage.receive_staging_root)
            .expect("seed manager");
        let bytes = b"data";
        let offer = TransferOffer {
            id: TransferId::from_bytes([43; 16]),
            display_name: "expired.bin".into(),
            size: 4,
            chunk_size: 4,
            sha256: Sha256::digest(bytes).into(),
        };
        let mut session = manager
            .begin_receive(&offer, None, None, &Allow)
            .expect("begin");
        manager
            .accept_chunk(&mut session, 0, bytes, Sha256::digest(bytes).into())
            .expect("chunk");
        manager.pause_receive(&mut session, &Allow).expect("pause");
        drop(session);
        drop(manager);
        let part = temp
            .path()
            .join("private-receive/.peerlink-staging/2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b.part");
        std::fs::remove_file(&part).expect("replace stage");
        std::fs::create_dir(&part).expect("simulate locked stage entry");
        rusqlite::Connection::open(&storage.database_path).expect("db")
            .execute("UPDATE transfer_tasks SET state='failed',created_at=0,finished_at=0 WHERE transfer_id=?1",[offer.id.hex()])
            .expect("age task for policy cleanup");
        let mut config = no_maintenance_delay(config);
        config.maintenance_schedule.retry_delay = Duration::from_millis(20);
        let mut engine =
            PeerLinkEngine::start(config).expect("cleanup failure does not block usable storage");
        assert!(
            engine
                .snapshot()
                .expect("snapshot")
                .transfer_maintenance_degraded
        );
        let events = engine.subscribe(16).expect("subscribe");
        std::fs::remove_dir(&part).expect("release cleanup fault");
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while engine
            .snapshot()
            .expect("snapshot")
            .transfer_maintenance_degraded
            && std::time::Instant::now() < deadline
        {
            let _ = events.recv_timeout(Duration::from_millis(25));
        }
        assert!(
            !engine
                .snapshot()
                .expect("maintenance recovered")
                .transfer_maintenance_degraded
        );
        engine.shutdown().expect("shutdown");
    }

    #[tokio::test(start_paused = true)]
    async fn maintenance_supervisor_retries_failures_without_overlapping_runs() {
        let temp = tempfile::tempdir().expect("temp");
        let manager = Arc::new(
            TransferManager::open(temp.path().join("db.sqlite"), temp.path().join("stage"))
                .expect("manager"),
        );
        let (stop_tx, stop_rx) = watch::channel(false);
        let (status_tx, mut status_rx) = async_mpsc::channel(1);
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let max_active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let run_calls = Arc::clone(&calls);
        let run_active = Arc::clone(&active);
        let run_max = Arc::clone(&max_active);
        let executor: MaintenanceExecutor = Arc::new(move |_| {
            let current = run_active.fetch_add(1, Ordering::SeqCst) + 1;
            run_max.fetch_max(current, Ordering::SeqCst);
            let count = run_calls.fetch_add(1, Ordering::SeqCst) + 1;
            run_active.fetch_sub(1, Ordering::SeqCst);
            count > 1
        });
        let schedule = MaintenanceSchedule {
            interval: Duration::from_secs(24 * 60 * 60),
            retry_delay: Duration::from_secs(5 * 60),
        };
        let task = tokio::spawn(supervise_transfer_maintenance(
            Arc::clone(&manager),
            stop_rx,
            status_tx,
            schedule,
            schedule.retry_delay,
            executor,
        ));
        tokio::task::yield_now().await;
        tokio::time::advance(schedule.retry_delay).await;
        assert!(status_rx.recv().await.expect("first result is failure"));
        tokio::time::advance(schedule.retry_delay).await;
        assert!(!status_rx.recv().await.expect("retry succeeds"));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(max_active.load(Ordering::SeqCst), 1);
        stop_tx.send(true).expect("cancel");
        task.await.expect("supervisor exits");
    }

    #[tokio::test(start_paused = true)]
    async fn maintenance_cancellation_waits_for_running_blocking_work() {
        let temp = tempfile::tempdir().expect("temp");
        let manager = Arc::new(
            TransferManager::open(temp.path().join("db.sqlite"), temp.path().join("stage"))
                .expect("manager"),
        );
        let (stop_tx, stop_rx) = watch::channel(false);
        let (status_tx, _status_rx) = async_mpsc::channel(1);
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release_rx = std::sync::Mutex::new(release_rx);
        let executor: MaintenanceExecutor = Arc::new(move |_| {
            let _ = started_tx.send(());
            let _ = release_rx.lock().expect("gate").recv();
            true
        });
        let schedule = MaintenanceSchedule {
            interval: Duration::from_secs(24 * 60 * 60),
            retry_delay: Duration::from_secs(1),
        };
        let task = tokio::spawn(supervise_transfer_maintenance(
            manager,
            stop_rx,
            status_tx,
            schedule,
            Duration::ZERO,
            executor,
        ));
        tokio::task::spawn_blocking(move || started_rx.recv().expect("maintenance started"))
            .await
            .expect("start signal");
        stop_tx.send(true).expect("cancel request");
        tokio::task::yield_now().await;
        assert!(!task.is_finished());
        release_tx.send(()).expect("release blocking operation");
        tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("bounded join")
            .expect("supervisor exits");
    }

    #[tokio::test]
    async fn actor_reports_bounded_shutdown_timeout_for_in_progress_maintenance() {
        let temp = tempfile::tempdir().expect("temp");
        let manager = Arc::new(
            TransferManager::open(temp.path().join("db.sqlite"), temp.path().join("stage"))
                .expect("manager"),
        );
        let actor = EngineActor::new(1, manager, Duration::from_millis(50));
        let (command_tx, command_rx) = async_mpsc::channel(2);
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release_rx = std::sync::Mutex::new(release_rx);
        let executor: MaintenanceExecutor = Arc::new(move |_| {
            let _ = started_tx.send(());
            let _ = release_rx.lock().expect("gate").recv();
            true
        });
        let schedule = MaintenanceSchedule {
            interval: Duration::from_millis(1),
            retry_delay: Duration::from_millis(1),
        };
        let actor_task = tokio::spawn(actor.run_started(command_rx, schedule, Some(executor)));
        tokio::task::spawn_blocking(move || started_rx.recv().expect("started"))
            .await
            .expect("started task");
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        command_tx
            .send(Command::Shutdown(reply_tx))
            .await
            .expect("shutdown command");
        tokio::task::yield_now().await;
        let result =
            tokio::task::spawn_blocking(move || reply_rx.recv_timeout(Duration::from_secs(2)))
                .await
                .expect("reply waiter")
                .expect("shutdown reply");
        assert_eq!(
            result,
            Err(EngineError::TransferMaintenanceShutdownTimedOut)
        );
        release_tx.send(()).expect("allow blocking work to leave");
        tokio::time::timeout(Duration::from_secs(2), actor_task)
            .await
            .expect("actor returns")
            .expect("actor task");
    }
}

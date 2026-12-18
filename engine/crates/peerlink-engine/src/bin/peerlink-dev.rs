use peerlink_core::{
    CandidateId, ConnectionAttempt, ConnectionAttemptId, ConnectionId, DiscoveredCandidate,
    PairingAttempt,
};
use peerlink_engine::local_network::{
    ConnectivityClient, NetworkConfig, TcpProbeServer, TransportEvent,
};
#[cfg(not(target_os = "android"))]
use peerlink_engine::mdns_discovery::{Advertisement, AdvertisementEvent, Browser, CandidateEvent};
use peerlink_engine::{EngineConfig, EngineEvent, EngineStorageConfig, PeerLinkEngine};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("peerlink-dev: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("inspect") => inspect(),
        Some("watch") => {
            let wait_ms = args
                .next()
                .map_or(Ok(1_000), |value| value.parse::<u64>())?;
            if wait_ms > 60_000 {
                return Err("watch duration must be at most 60000 ms".into());
            }
            watch(Duration::from_millis(wait_ms))
        }
        Some("validate-config") => {
            let capacity = args
                .next()
                .map_or(Ok(64_usize), |value| value.parse::<usize>())?;
            let mut config = engine_config()?;
            config.command_queue_capacity = capacity;
            config.validate()?;
            println!("configuration valid: {config:#?}");
            Ok(())
        }
        Some("domain-demo") => domain_demo(),
        Some("host") => host_command(args.collect()),
        Some("discover") => discover_command(args.collect()),
        Some("connect") => connect_command(args.collect()),
        Some("help") | None => {
            print_help();
            Ok(())
        }
        Some(command) => {
            Err(format!("unknown command `{command}`; run `peerlink-dev help`").into())
        }
    }
}

fn inspect() -> Result<(), Box<dyn std::error::Error>> {
    let config = engine_config()?;
    let mut engine = PeerLinkEngine::start(config.clone())?;
    let events = engine.subscribe(8)?;
    println!("configuration: {config:#?}");
    println!("initial engine snapshot: {:#?}", events.initial_snapshot());
    println!("current engine snapshot: {:#?}", engine.snapshot()?);
    println!("security boundary: discovery and authenticated transport are unavailable");
    let stopped = engine.shutdown()?;
    println!("shutdown snapshot: {stopped:#?}");
    print_pending_events(&events);
    Ok(())
}

fn watch(wait: Duration) -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = PeerLinkEngine::start(engine_config()?)?;
    let events = engine.subscribe(16)?;
    println!("watching engine for {wait:?}; no network workers are active in this phase");
    println!("snapshot: {:#?}", events.initial_snapshot());
    match events.recv_timeout(wait) {
        Ok(event) => print_event(event),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            println!("no lifecycle events during wait")
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => println!("event stream closed"),
    }
    engine.shutdown()?;
    print_pending_events(&events);
    Ok(())
}

/// Development-harness host adapter; product hosts must provide their own app-private paths.
fn engine_config() -> Result<EngineConfig, Box<dyn std::error::Error>> {
    let app_data = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
    }
    .ok_or("platform app-private data directory is unavailable")?
    .join("PeerLink");
    std::fs::create_dir_all(app_data.join("metadata"))?;
    let storage = EngineStorageConfig::new(
        app_data.join("metadata/transfers.sqlite"),
        app_data.join("transfer-staging"),
    );
    Ok(EngineConfig {
        storage: Some(storage),
        ..EngineConfig::default()
    })
}

fn domain_demo() -> Result<(), Box<dyn std::error::Error>> {
    let now = SystemTime::now();
    let candidate = DiscoveredCandidate::new(
        CandidateId::new(1),
        SocketAddr::from(([192, 0, 2, 10], 44_444)),
        now,
        now + Duration::from_secs(30),
    )?;
    let mut attempt = ConnectionAttempt::new(ConnectionAttemptId::new(1), candidate, now)?;
    println!(
        "DEV-ONLY: simulated domain events; no socket, authentication, trust or secure session."
    );
    println!("connection attempt: {:?}", attempt.state());
    attempt.begin(now)?;
    println!("connection attempt: {:?}", attempt.state());
    attempt.mark_transport_connected(ConnectionId::new(1))?;
    println!(
        "connection attempt: {:?} (still unauthenticated)",
        attempt.state()
    );
    attempt.begin_authentication()?;
    println!("connection attempt: {:?}", attempt.state());
    attempt.reject_authentication()?;
    println!("connection attempt: {:?}", attempt.state());

    let mut pairing = PairingAttempt::new();
    pairing.begin()?;
    println!(
        "pairing state: {:?}; waiting for a real reviewed verifier",
        pairing.state()
    );
    pairing.cancel()?;
    println!("pairing state: {:?}", pairing.state());
    Ok(())
}

fn print_pending_events(events: &peerlink_engine::EventSubscription) {
    while let Ok(event) = events.try_recv() {
        print_event(event);
    }
    if events.take_lagged() {
        println!("event subscriber lagged; query a fresh engine snapshot");
    }
}

fn print_event(event: EngineEvent) {
    println!("event #{:03}: {:?}", event.sequence, event.kind);
}

fn print_help() {
    println!(
        "PeerLink development harness (not a product UI)\n\
         Usage:\n\
         \x20 peerlink-dev inspect\n\
         \x20 peerlink-dev watch [milliseconds, max 60000]\n\
         \x20 peerlink-dev validate-config [command queue capacity]\n\
         \x20 peerlink-dev domain-demo\n\
         \x20 peerlink-dev host [instance-name] [port] [seconds, 1..3600]\n\
         \x20 peerlink-dev discover [seconds, 1..60]\n\
         \x20 peerlink-dev connect <literal-socket-address>"
    );
}

#[cfg(not(target_os = "android"))]
fn host_command(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let name = args
        .first()
        .map_or_else(|| format!("PeerLink-{}", std::process::id()), Clone::clone);
    let port = parse_bounded_arg(args.get(1), 45_550_u16, 1, u16::MAX)?;
    let seconds = parse_bounded_arg(args.get(2), 120_u64, 1, 3_600)?;
    if args.len() > 3 {
        return Err("host accepts at most an instance name, port and duration".into());
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let server = runtime.block_on(TcpProbeServer::bind(
        SocketAddr::from(([0, 0, 0, 0], port)),
        NetworkConfig::default(),
    ))?;
    let advertisement = Advertisement::start(&name, server.local_addr().port())?;
    let status = advertisement.status_summary()?;
    println!(
        "listening on {}; DNS-SD registration requested for {seconds}s",
        server.local_addr()
    );
    println!(
        "DNS-SD daemon sockets: IPv4 bound={}, IPv6 bound={}, interfaces={}",
        status.ipv4_socket_bound, status.ipv6_socket_bound, status.enabled_interface_count
    );
    println!("unauthenticated only; no identity, trust or application data");
    let deadline = std::time::Instant::now() + Duration::from_secs(seconds);
    let mut announcement_reported = false;
    while std::time::Instant::now() < deadline {
        while let Some(event) = advertisement.try_recv_event() {
            match event {
                AdvertisementEvent::Announced if !announcement_reported => {
                    println!("DNS-SD announcement reported by daemon");
                    announcement_reported = true;
                }
                AdvertisementEvent::Announced => {}
                AdvertisementEvent::DaemonError(error) => {
                    eprintln!("DNS-SD daemon error: {error}");
                }
            }
        }
        loop {
            match server.try_recv_event() {
                Ok(TransportEvent::Accepted { remote_addr }) => {
                    println!("TCP connected from {remote_addr}; endpoint remains unauthenticated");
                }
                Ok(TransportEvent::ProbeCompleted { remote_addr }) => {
                    println!("connectivity probe acknowledged for {remote_addr}");
                }
                Ok(TransportEvent::Closed { remote_addr }) => {
                    println!("TCP connection closed: {remote_addr}")
                }
                Ok(TransportEvent::LimitReached { remote_addr }) => {
                    println!("inbound limit reached; rejected {remote_addr}");
                }
                Ok(TransportEvent::Failed { remote_addr, error }) => {
                    println!("connection from {remote_addr} ended: {error}");
                }
                Ok(TransportEvent::AcceptFailed { error }) => {
                    eprintln!("listener accept attempt failed: {error}");
                }
                Err(
                    std::sync::mpsc::TryRecvError::Empty
                    | std::sync::mpsc::TryRecvError::Disconnected,
                ) => break,
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    runtime.block_on(server.shutdown())?;
    advertisement.stop()?;
    println!("listener stopped and service advertisement withdrawn");
    Ok(())
}

#[cfg(target_os = "android")]
fn host_command(_args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    Err("the Android app must use its NsdManager adapter; CLI DNS-SD is desktop-only".into())
}

#[cfg(not(target_os = "android"))]
fn discover_command(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let seconds = parse_bounded_arg(args.first(), 10_u64, 1, 60)?;
    if args.len() > 1 {
        return Err("discover accepts at most one duration".into());
    }
    let mut browser = Browser::start()?;
    println!("discovering untrusted PeerLink candidates for {seconds}s");
    let until = std::time::Instant::now() + Duration::from_secs(seconds);
    while std::time::Instant::now() < until {
        match browser.recv_timeout(Duration::from_millis(250))? {
            Some(CandidateEvent::Discovered(candidate)) => println!(
                "discovered: {} at {} (untrusted candidate)",
                candidate.display_name, candidate.endpoint
            ),
            Some(CandidateEvent::Updated(candidate)) => println!(
                "updated: {} at {} (untrusted candidate)",
                candidate.display_name, candidate.endpoint
            ),
            Some(CandidateEvent::Unavailable { display_name }) => {
                println!("unavailable: {display_name}");
            }
            Some(CandidateEvent::Expired { display_name }) => println!("expired: {display_name}"),
            None => {}
        }
    }
    let counters = browser.counters();
    println!(
        "DNS-SD browse stages: searches_started={}, services_found={}, services_resolved={}, candidate_events={}, duplicate_resolutions={}, rejected_invalid_records={}, rejected_unsupported_version={}, rejected_without_ipv4={}, rejected_at_capacity={}, service_removals={}, candidate_expirations={}",
        counters.searches_started,
        counters.services_found,
        counters.services_resolved,
        counters.candidate_events,
        counters.duplicate_resolutions,
        counters.rejected_invalid_records,
        counters.rejected_unsupported_version,
        counters.rejected_without_ipv4,
        counters.rejected_at_capacity,
        counters.service_removals,
        counters.candidate_expirations,
    );
    browser.stop()?;
    println!("discovery stopped");
    Ok(())
}

#[cfg(target_os = "android")]
fn discover_command(_args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    Err("the Android app must use its NsdManager adapter; CLI DNS-SD is desktop-only".into())
}

fn connect_command(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    if args.len() != 1 {
        return Err("connect requires one literal address such as 192.168.1.12:45550".into());
    }
    let endpoint: SocketAddr = args[0].parse()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let client = ConnectivityClient::new(NetworkConfig::default())?;
    println!("connecting to {endpoint}; the endpoint remains untrusted");
    let receipt = runtime.block_on(client.probe(endpoint))?;
    println!(
        "connectivity probe/ack succeeded in {:?}",
        receipt.round_trip
    );
    println!("connection closed; no authentication, trust or session was created");
    Ok(())
}

fn parse_bounded_arg<T>(
    argument: Option<&String>,
    default: T,
    minimum: T,
    maximum: T,
) -> Result<T, Box<dyn std::error::Error>>
where
    T: Copy + Ord + std::str::FromStr + 'static,
    <T as std::str::FromStr>::Err: std::error::Error + 'static,
{
    let value = argument.map_or(Ok(default), |value| value.parse::<T>())?;
    if value < minimum || value > maximum {
        return Err("argument is outside its allowed range".into());
    }
    Ok(value)
}

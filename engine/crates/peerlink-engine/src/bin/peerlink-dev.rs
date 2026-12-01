use peerlink_core::{
    CandidateId, ConnectionAttempt, ConnectionAttemptId, ConnectionId, DiscoveredCandidate,
    PairingAttempt,
};
use peerlink_engine::{EngineConfig, EngineEvent, PeerLinkEngine};
use std::net::SocketAddr;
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
            let config = EngineConfig {
                command_queue_capacity: capacity,
                ..EngineConfig::default()
            };
            config.validate()?;
            println!("configuration valid: {config:#?}");
            Ok(())
        }
        Some("domain-demo") => domain_demo(),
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
    let mut engine = PeerLinkEngine::start(EngineConfig::default())?;
    let events = engine.subscribe(8)?;
    println!("configuration: {:#?}", EngineConfig::default());
    println!("initial engine snapshot: {:#?}", events.initial_snapshot());
    println!("current engine snapshot: {:#?}", engine.snapshot()?);
    println!("security boundary: discovery and authenticated transport are unavailable");
    let stopped = engine.shutdown()?;
    println!("shutdown snapshot: {stopped:#?}");
    print_pending_events(&events);
    Ok(())
}

fn watch(wait: Duration) -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = PeerLinkEngine::start(EngineConfig::default())?;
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
         \x20 peerlink-dev domain-demo"
    );
}

//! Bounded desktop DNS-SD adapter used by the development harness.
//!
//! The records are attacker-controlled locators. This adapter does not expose DeviceId or trust.

use mdns_sd::{
    DaemonEvent, DaemonStatus, Receiver, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo,
};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

/// PeerLink's local TCP probe service type.
pub const SERVICE_TYPE: &str = "_peerlink._tcp.local.";
/// Maximum active resolved service records returned to a consumer.
pub const MAX_CANDIDATES: usize = 64;
/// Candidate observation lifetime after its most recent resolved event.
pub const CANDIDATE_TTL: Duration = Duration::from_secs(120);
const MAX_SERVICE_FULLNAME_BYTES: usize = 255;
const MAX_INSTANCE_NAME_BYTES: usize = 63;
const MAX_INSTANCE_DISPLAY_CHARS: usize = 64;
const MAX_ENDPOINTS_PER_SERVICE: usize = 8;

/// Resolved discovery record containing only an untrusted display label and TCP locator.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredEndpoint {
    /// Bounded, control-character-free display label supplied by the DNS-SD record.
    pub display_name: String,
    /// Literal IP endpoint from the resolved SRV/A records.
    pub endpoint: SocketAddr,
}

/// Discovery lifecycle event. None of these states indicate identity or trust.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CandidateEvent {
    /// A previously unseen service resolved successfully.
    Discovered(DiscoveredEndpoint),
    /// A known service changed address or port.
    Updated(DiscoveredEndpoint),
    /// The service explicitly disappeared from the DNS-SD cache.
    Unavailable { display_name: String },
    /// A candidate exceeded its local monotonic expiry.
    Expired { display_name: String },
}

/// Non-identifying snapshot of DNS-SD socket/interface setup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DaemonStatusSummary {
    pub ipv4_socket_bound: bool,
    pub ipv6_socket_bound: bool,
    pub enabled_interface_count: usize,
}

/// Locally observable publisher diagnostics; these are not proof of LAN delivery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdvertisementEvent {
    /// The library reported sending an announcement for this service on at least one interface.
    Announced,
    /// The daemon reported an internal/platform error. Redact before sharing logs.
    DaemonError(String),
}

/// Monotonic counters identifying the last reached browse stage.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BrowserCounters {
    pub searches_started: u64,
    pub searches_stopped: u64,
    pub services_found: u64,
    pub services_resolved: u64,
    pub service_removals: u64,
    pub candidate_events: u64,
    pub duplicate_resolutions: u64,
    pub rejected_invalid_records: u64,
    pub rejected_unsupported_version: u64,
    pub rejected_without_ipv4: u64,
    pub rejected_at_capacity: u64,
    pub candidate_expirations: u64,
}

/// Safe error categories for local DNS-SD startup and shutdown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiscoveryError {
    /// The daemon failed at a specific initialization/operation stage.
    AdapterFailure { stage: &'static str, detail: String },
    /// A status request did not produce a daemon snapshot before its deadline.
    StatusUnavailable,
    /// A service advertisement has invalid or excessive user data.
    InvalidAdvertisement,
    /// The discovery event receiver disconnected.
    EventStreamClosed,
}

impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::AdapterFailure { stage, detail } => {
                return write!(f, "DNS-SD {stage} failed: {detail}");
            }
            Self::StatusUnavailable => "DNS-SD daemon status unavailable",
            Self::InvalidAdvertisement => "invalid service advertisement",
            Self::EventStreamClosed => "local discovery event stream closed",
        })
    }
}

impl std::error::Error for DiscoveryError {}

/// Owns a live local DNS-SD advertisement and removes it on stop or drop.
pub struct Advertisement {
    daemon: Option<ServiceDaemon>,
    fullname: String,
    monitor: Receiver<DaemonEvent>,
}

impl Advertisement {
    /// Advertises only protocol version metadata and the listener's TCP port.
    pub fn start(instance_name: &str, port: u16) -> Result<Self, DiscoveryError> {
        if instance_name.is_empty()
            || instance_name.len() > MAX_INSTANCE_NAME_BYTES
            || instance_name.chars().any(char::is_control)
            || port == 0
        {
            return Err(DiscoveryError::InvalidAdvertisement);
        }
        let daemon =
            ServiceDaemon::new().map_err(|error| adapter_failure("daemon-start", error))?;
        let monitor = daemon
            .monitor()
            .map_err(|error| adapter_failure("monitor-start", error))?;
        let mut host_random = [0_u8; 4];
        getrandom::fill(&mut host_random)
            .map_err(|_| adapter_failure("hostname-random", "system random source unavailable"))?;
        let host_name = format!("peerlink-{:08x}.local.", u32::from_be_bytes(host_random));
        let properties = [("version", "1")];
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            instance_name,
            &host_name,
            (),
            port,
            &properties[..],
        )
        .map_err(|_| DiscoveryError::InvalidAdvertisement)?
        .enable_addr_auto();
        let fullname = info.get_fullname().to_owned();
        daemon
            .register(info)
            .map_err(|error| adapter_failure("registration-request", error))?;
        Ok(Self {
            daemon: Some(daemon),
            fullname,
            monitor,
        })
    }

    /// Reports the daemon's socket binding and interface-join snapshot.
    pub fn status_summary(&self) -> Result<DaemonStatusSummary, DiscoveryError> {
        let daemon = self
            .daemon
            .as_ref()
            .ok_or_else(|| adapter_failure("status", "publisher has stopped"))?;
        let status = daemon
            .status()
            .map_err(|error| adapter_failure("status-request", error))?
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::StatusUnavailable)?;
        match status {
            DaemonStatus::Running(state) => Ok(DaemonStatusSummary {
                ipv4_socket_bound: state.ipv4_socket().is_bound(),
                ipv6_socket_bound: state.ipv6_socket().is_bound(),
                enabled_interface_count: state.enabled_intfs().len(),
            }),
            DaemonStatus::Shutdown => Err(DiscoveryError::StatusUnavailable),
            _ => Err(DiscoveryError::StatusUnavailable),
        }
    }

    /// Drains one publisher diagnostic event, if one is waiting.
    pub fn try_recv_event(&self) -> Option<AdvertisementEvent> {
        loop {
            match self.monitor.try_recv() {
                Ok(DaemonEvent::Announce(fullname, _))
                    if fullname.eq_ignore_ascii_case(&self.fullname) =>
                {
                    return Some(AdvertisementEvent::Announced);
                }
                Ok(DaemonEvent::Error(error)) => {
                    return Some(AdvertisementEvent::DaemonError(sanitize_diagnostic(
                        &error.to_string(),
                    )));
                }
                Ok(_) => {}
                Err(mdns_sd::TryRecvError::Empty | mdns_sd::TryRecvError::Disconnected) => {
                    return None;
                }
            }
        }
    }

    /// Stops advertising and shuts down the daemon.
    pub fn stop(mut self) -> Result<(), DiscoveryError> {
        let Some(daemon) = self.daemon.take() else {
            return Ok(());
        };
        let unregister = daemon.unregister(&self.fullname);
        let unregister =
            unregister.map_err(|error| adapter_failure("unregister-request", error))?;
        unregister
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::StatusUnavailable)?;
        let shutdown = daemon.shutdown();
        let receiver = shutdown.map_err(|error| adapter_failure("shutdown-request", error))?;
        receiver
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::StatusUnavailable)?;
        Ok(())
    }
}

impl Drop for Advertisement {
    fn drop(&mut self) {
        if let Some(daemon) = self.daemon.take() {
            let _ = daemon.unregister(&self.fullname);
            let _ = daemon.shutdown();
        }
    }
}

/// Bounded DNS-SD browser with duplicate merging and monotonic candidate expiry.
pub struct Browser {
    daemon: Option<ServiceDaemon>,
    receiver: Receiver<ServiceEvent>,
    candidates: CandidateCache,
    counters: BrowserCounters,
}

impl Browser {
    /// Starts browsing for PeerLink TCP probe advertisements.
    pub fn start() -> Result<Self, DiscoveryError> {
        let daemon =
            ServiceDaemon::new().map_err(|error| adapter_failure("daemon-start", error))?;
        let receiver = daemon
            .browse(SERVICE_TYPE)
            .map_err(|error| adapter_failure("browse-start", error))?;
        Ok(Self {
            daemon: Some(daemon),
            receiver,
            candidates: CandidateCache::default(),
            counters: BrowserCounters::default(),
        })
    }

    /// Returns service-stage counters. These do not establish network delivery or trust.
    #[must_use]
    pub const fn counters(&self) -> BrowserCounters {
        self.counters
    }

    /// Waits for one event, returning candidate expiry events first when due.
    pub fn recv_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<CandidateEvent>, DiscoveryError> {
        if let Some(expired) = self.candidates.take_expired(Instant::now()) {
            self.counters.candidate_expirations += 1;
            return Ok(Some(expired));
        }
        let event = match self.receiver.recv_timeout(timeout) {
            Ok(event) => event,
            Err(mdns_sd::RecvTimeoutError::Timeout) => {
                let expired = self.candidates.take_expired(Instant::now());
                if expired.is_some() {
                    self.counters.candidate_expirations += 1;
                }
                return Ok(expired);
            }
            Err(mdns_sd::RecvTimeoutError::Disconnected) => {
                return Err(DiscoveryError::EventStreamClosed);
            }
        };
        match event {
            ServiceEvent::SearchStarted(_) => {
                self.counters.searches_started += 1;
                Ok(None)
            }
            ServiceEvent::SearchStopped(_) => {
                self.counters.searches_stopped += 1;
                Ok(None)
            }
            ServiceEvent::ServiceFound(_, _) => {
                self.counters.services_found += 1;
                Ok(None)
            }
            ServiceEvent::ServiceResolved(service) => {
                self.counters.services_resolved += 1;
                let candidate = match self.candidates.accept_resolved(*service, Instant::now()) {
                    Ok(candidate) => {
                        if candidate.is_some() {
                            self.counters.candidate_events += 1;
                        } else {
                            self.counters.duplicate_resolutions += 1;
                        }
                        candidate
                    }
                    Err(CandidateRejectReason::InvalidRecord) => {
                        self.counters.rejected_invalid_records += 1;
                        None
                    }
                    Err(CandidateRejectReason::UnsupportedVersion) => {
                        self.counters.rejected_unsupported_version += 1;
                        None
                    }
                    Err(CandidateRejectReason::NoUsableIpv4) => {
                        self.counters.rejected_without_ipv4 += 1;
                        None
                    }
                    Err(CandidateRejectReason::AtCapacity) => {
                        self.counters.rejected_at_capacity += 1;
                        None
                    }
                };
                if let Some(candidate) = candidate {
                    return Ok(Some(candidate));
                }
                Ok(None)
            }
            ServiceEvent::ServiceRemoved(_, fullname) => {
                self.counters.service_removals += 1;
                let Some(candidate) = self.candidates.remove(&fullname) else {
                    return Ok(None);
                };
                Ok(Some(CandidateEvent::Unavailable {
                    display_name: candidate.display_name,
                }))
            }
            _ => Ok(None),
        }
    }

    /// Stops the browse and daemon.
    pub fn stop(mut self) -> Result<(), DiscoveryError> {
        let Some(daemon) = self.daemon.take() else {
            return Ok(());
        };
        let browse = daemon.stop_browse(SERVICE_TYPE);
        let shutdown = daemon.shutdown();
        browse.map_err(|error| adapter_failure("browse-stop", error))?;
        let receiver = shutdown.map_err(|error| adapter_failure("shutdown-request", error))?;
        receiver
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::StatusUnavailable)?;
        Ok(())
    }
}

#[derive(Default)]
struct CandidateCache {
    known: HashMap<String, (DiscoveredEndpoint, Instant)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CandidateRejectReason {
    InvalidRecord,
    UnsupportedVersion,
    NoUsableIpv4,
    AtCapacity,
}

impl CandidateCache {
    fn accept_resolved(
        &mut self,
        service: ResolvedService,
        now: Instant,
    ) -> Result<Option<CandidateEvent>, CandidateRejectReason> {
        if !service.is_valid()
            || service.fullname.len() > MAX_SERVICE_FULLNAME_BYTES
            || service.port == 0
        {
            return Err(CandidateRejectReason::InvalidRecord);
        }
        if service.get_property_val_str("version") != Some("1") {
            return Err(CandidateRejectReason::UnsupportedVersion);
        }
        let display_name =
            sanitize_display_name(mdns_sd::instance_name_unescaped(&service.fullname).as_str());
        if display_name.is_empty() {
            return Err(CandidateRejectReason::InvalidRecord);
        }
        let mut addresses = service.get_addresses_v4().into_iter().collect::<Vec<_>>();
        addresses.retain(|address| !address.is_unspecified() && !address.is_multicast());
        addresses.sort_by_key(|address| {
            (
                address.is_loopback(),
                address.is_link_local(),
                address.octets(),
            )
        });
        let Some(address) = addresses.into_iter().take(MAX_ENDPOINTS_PER_SERVICE).next() else {
            return Err(CandidateRejectReason::NoUsableIpv4);
        };
        let candidate = DiscoveredEndpoint {
            display_name,
            endpoint: SocketAddr::new(address.into(), service.port),
        };
        if let Some((old, observed)) = self.known.get_mut(&service.fullname) {
            *observed = now;
            if *old == candidate {
                return Ok(None);
            }
            *old = candidate.clone();
            return Ok(Some(CandidateEvent::Updated(candidate)));
        }
        if self.known.len() >= MAX_CANDIDATES {
            return Err(CandidateRejectReason::AtCapacity);
        }
        self.known
            .insert(service.fullname, (candidate.clone(), now));
        Ok(Some(CandidateEvent::Discovered(candidate)))
    }

    fn remove(&mut self, fullname: &str) -> Option<DiscoveredEndpoint> {
        self.known.remove(fullname).map(|(candidate, _)| candidate)
    }

    fn take_expired(&mut self, now: Instant) -> Option<CandidateEvent> {
        let expired_key = self
            .known
            .iter()
            .find(|(_, (_, observed))| now.duration_since(*observed) >= CANDIDATE_TTL)
            .map(|(key, _)| key.clone())?;
        self.remove(&expired_key)
            .map(|candidate| CandidateEvent::Expired {
                display_name: candidate.display_name,
            })
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        if let Some(daemon) = self.daemon.take() {
            let _ = daemon.stop_browse(SERVICE_TYPE);
            let _ = daemon.shutdown();
        }
    }
}

fn sanitize_display_name(input: &str) -> String {
    input
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_INSTANCE_DISPLAY_CHARS)
        .collect()
}

fn sanitize_diagnostic(input: &str) -> String {
    input
        .chars()
        .filter(|character| !character.is_control())
        .take(240)
        .collect()
}

fn adapter_failure(stage: &'static str, detail: impl std::fmt::Display) -> DiscoveryError {
    DiscoveryError::AdapterFailure {
        stage,
        detail: sanitize_diagnostic(&detail.to_string()),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use mdns_sd::ServiceInfo;

    fn resolved(name: &str, address: &str, port: u16, version: &str) -> ResolvedService {
        let properties: &[(&str, &str)] = &[("version", version)];
        ServiceInfo::new(
            SERVICE_TYPE,
            name,
            "peerlink-test.local.",
            address,
            port,
            properties,
        )
        .expect("valid DNS-SD record")
        .as_resolved_service()
    }

    #[test]
    fn candidate_cache_discovers_deduplicates_updates_removes_and_expires() {
        let now = Instant::now();
        let mut cache = CandidateCache::default();
        let first = resolved("peer-a", "192.0.2.10", 45550, "1");
        assert!(matches!(
            cache.accept_resolved(first.clone(), now),
            Ok(Some(CandidateEvent::Discovered(_)))
        ));

        assert_eq!(
            cache.accept_resolved(first, now + Duration::from_secs(1)),
            Ok(None)
        );
        let updated = resolved("peer-a", "192.0.2.11", 45551, "1");
        assert!(matches!(
            cache.accept_resolved(updated, now + Duration::from_secs(2)),
            Ok(Some(CandidateEvent::Updated(candidate)))
                if candidate.endpoint == "192.0.2.11:45551".parse().expect("endpoint")
        ));

        assert_eq!(
            cache
                .remove("peer-a._peerlink._tcp.local.")
                .map(|c| c.display_name),
            Some("peer-a".to_owned())
        );
        assert_eq!(cache.remove("peer-a._peerlink._tcp.local."), None);

        let expiring = resolved("peer-b", "192.0.2.12", 45552, "1");
        assert!(matches!(
            cache.accept_resolved(expiring, now),
            Ok(Some(CandidateEvent::Discovered(_)))
        ));
        assert!(matches!(
            cache.take_expired(now + CANDIDATE_TTL),
            Some(CandidateEvent::Expired { display_name }) if display_name == "peer-b"
        ));
    }

    #[test]
    fn candidate_cache_rejects_wrong_version_and_ipv6_only_services() {
        let mut cache = CandidateCache::default();
        let now = Instant::now();
        assert_eq!(
            cache.accept_resolved(resolved("wrong-version", "192.0.2.10", 45550, "2"), now),
            Err(CandidateRejectReason::UnsupportedVersion)
        );
        assert_eq!(
            cache.accept_resolved(resolved("ipv6-only", "2001:db8::1", 45550, "1"), now),
            Err(CandidateRejectReason::NoUsableIpv4)
        );
    }

    #[test]
    fn candidate_cache_selects_a_stable_preferred_address_from_multiple_interfaces() {
        let now = Instant::now();
        let mut cache = CandidateCache::default();
        let mut selected = None;
        for _ in 0..12 {
            let service = resolved(
                "multi-homed",
                "127.0.0.1,192.0.2.20,10.0.0.8,169.254.1.2",
                45550,
                "1",
            );
            let result = cache.accept_resolved(service, now);
            match (selected, result) {
                (None, Ok(Some(CandidateEvent::Discovered(candidate)))) => {
                    assert_eq!(
                        candidate.endpoint,
                        "10.0.0.8:45550".parse().expect("endpoint")
                    );
                    selected = Some(candidate.endpoint);
                }
                (Some(_), Ok(None)) => {}
                unexpected => panic!("unstable DNS-SD address selection: {unexpected:?}"),
            }
        }
    }

    #[test]
    fn candidate_cache_enforces_the_resolved_candidate_limit() {
        let now = Instant::now();
        let mut cache = CandidateCache::default();
        for index in 0..MAX_CANDIDATES {
            let service = resolved(
                &format!("peer-{index}"),
                "192.0.2.10",
                45_550 + index as u16,
                "1",
            );
            assert!(matches!(
                cache.accept_resolved(service, now),
                Ok(Some(CandidateEvent::Discovered(_)))
            ));
        }
        assert_eq!(
            cache.accept_resolved(resolved("peer-over-limit", "192.0.2.11", 46_000, "1"), now),
            Err(CandidateRejectReason::AtCapacity)
        );
    }

    #[test]
    fn discovery_error_and_diagnostic_text_are_bounded_and_control_free() {
        let error = adapter_failure("browse-start", "bad\ntext");
        assert_eq!(
            error,
            DiscoveryError::AdapterFailure {
                stage: "browse-start",
                detail: "badtext".to_owned(),
            }
        );
        assert!(!error.to_string().contains('\n'));
        assert!(sanitize_diagnostic(&"x".repeat(300)).len() <= 240);
        assert_eq!(SERVICE_TYPE, "_peerlink._tcp.local.");
    }
}

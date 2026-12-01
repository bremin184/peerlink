//! Bounded desktop DNS-SD adapter used by the development harness.
//!
//! The records are attacker-controlled locators. This adapter does not expose DeviceId or trust.

use mdns_sd::{Receiver, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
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

/// Safe error categories for local DNS-SD startup and shutdown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscoveryError {
    /// mDNS daemon could not start, browse, register or stop.
    AdapterUnavailable,
    /// A service advertisement has invalid or excessive user data.
    InvalidAdvertisement,
    /// The discovery event receiver disconnected.
    EventStreamClosed,
}

impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::AdapterUnavailable => "local DNS-SD adapter unavailable",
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
        let daemon = ServiceDaemon::new().map_err(|_| DiscoveryError::AdapterUnavailable)?;
        let mut host_random = [0_u8; 4];
        getrandom::fill(&mut host_random).map_err(|_| DiscoveryError::AdapterUnavailable)?;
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
            .map_err(|_| DiscoveryError::AdapterUnavailable)?;
        Ok(Self {
            daemon: Some(daemon),
            fullname,
        })
    }

    /// Stops advertising and shuts down the daemon.
    pub fn stop(mut self) -> Result<(), DiscoveryError> {
        let Some(daemon) = self.daemon.take() else {
            return Ok(());
        };
        let unregister = daemon.unregister(&self.fullname);
        let unregister = unregister.map_err(|_| DiscoveryError::AdapterUnavailable)?;
        unregister
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::AdapterUnavailable)?;
        let shutdown = daemon.shutdown();
        let receiver = shutdown.map_err(|_| DiscoveryError::AdapterUnavailable)?;
        receiver
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::AdapterUnavailable)?;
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
    known: HashMap<String, (DiscoveredEndpoint, Instant)>,
}

impl Browser {
    /// Starts browsing for PeerLink TCP probe advertisements.
    pub fn start() -> Result<Self, DiscoveryError> {
        let daemon = ServiceDaemon::new().map_err(|_| DiscoveryError::AdapterUnavailable)?;
        let receiver = daemon
            .browse(SERVICE_TYPE)
            .map_err(|_| DiscoveryError::AdapterUnavailable)?;
        Ok(Self {
            daemon: Some(daemon),
            receiver,
            known: HashMap::new(),
        })
    }

    /// Waits for one event, returning candidate expiry events first when due.
    pub fn recv_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<CandidateEvent>, DiscoveryError> {
        if let Some(expired) = self.take_expired() {
            return Ok(Some(expired));
        }
        let event = match self.receiver.recv_timeout(timeout) {
            Ok(event) => event,
            Err(mdns_sd::RecvTimeoutError::Timeout) => return Ok(self.take_expired()),
            Err(mdns_sd::RecvTimeoutError::Disconnected) => {
                return Err(DiscoveryError::EventStreamClosed);
            }
        };
        match event {
            ServiceEvent::ServiceResolved(service) => self.accept_resolved(*service),
            ServiceEvent::ServiceRemoved(_, fullname) => {
                let Some((candidate, _)) = self.known.remove(&fullname) else {
                    return Ok(None);
                };
                Ok(Some(CandidateEvent::Unavailable {
                    display_name: candidate.display_name,
                }))
            }
            ServiceEvent::ServiceFound(_, _)
            | ServiceEvent::SearchStarted(_)
            | ServiceEvent::SearchStopped(_)
            | _ => Ok(None),
        }
    }

    /// Stops the browse and daemon.
    pub fn stop(mut self) -> Result<(), DiscoveryError> {
        let Some(daemon) = self.daemon.take() else {
            return Ok(());
        };
        let browse = daemon.stop_browse(SERVICE_TYPE);
        let shutdown = daemon.shutdown();
        browse.map_err(|_| DiscoveryError::AdapterUnavailable)?;
        let receiver = shutdown.map_err(|_| DiscoveryError::AdapterUnavailable)?;
        receiver
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| DiscoveryError::AdapterUnavailable)?;
        Ok(())
    }

    fn accept_resolved(
        &mut self,
        service: ResolvedService,
    ) -> Result<Option<CandidateEvent>, DiscoveryError> {
        if !service.is_valid()
            || service.fullname.len() > MAX_SERVICE_FULLNAME_BYTES
            || service.port == 0
            || service.get_property_val_str("version") != Some("1")
        {
            return Ok(None);
        }
        let display_name =
            sanitize_display_name(mdns_sd::instance_name_unescaped(&service.fullname).as_str());
        if display_name.is_empty() {
            return Ok(None);
        }
        let Some(address) = service
            .get_addresses_v4()
            .into_iter()
            .take(MAX_ENDPOINTS_PER_SERVICE)
            .map(|address| IpAddr::V4(address))
            .find(|address| !address.is_unspecified() && !address.is_multicast())
        else {
            return Ok(None);
        };
        let candidate = DiscoveredEndpoint {
            display_name,
            endpoint: SocketAddr::new(address, service.port),
        };
        if let Some((old, observed)) = self.known.get_mut(&service.fullname) {
            *observed = Instant::now();
            if *old == candidate {
                return Ok(None);
            }
            *old = candidate.clone();
            return Ok(Some(CandidateEvent::Updated(candidate)));
        }
        if self.known.len() >= MAX_CANDIDATES {
            return Ok(None);
        }
        self.known
            .insert(service.fullname, (candidate.clone(), Instant::now()));
        Ok(Some(CandidateEvent::Discovered(candidate)))
    }

    fn take_expired(&mut self) -> Option<CandidateEvent> {
        let now = Instant::now();
        let expired_key = self
            .known
            .iter()
            .find(|(_, (_, observed))| now.duration_since(*observed) >= CANDIDATE_TTL)
            .map(|(key, _)| key.clone())?;
        self.known
            .remove(&expired_key)
            .map(|(candidate, _)| CandidateEvent::Expired {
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

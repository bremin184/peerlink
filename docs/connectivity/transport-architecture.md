# Transport architecture

## Contract

Transport supplies a bidirectional ordered byte stream with bounded buffers, cancellation, deadlines and close/error reporting. It reports transport ID, local/remote endpoint metadata and network-impact class, but makes no identity/trust decision. Discovery and data transport are independent; mDNS may locate a TCP endpoint without carrying session data.

PL-IMP-004 adds a development-only TCP probe server/client in `peerlink-engine::local_network`. It reuses the existing length-delimited Protobuf framing, admits only one bounded probe and matching acknowledgement, applies concurrency/deadline limits and closes the socket. It is not the `SecureByteStream` product port and does not claim TLS or peer authentication. See [unauthenticated transport](unauthenticated-transport.md) and [limits](network-resource-limits.md).

Conceptual port: `connect(candidate, deadline, cancel) -> SecureByteStream`; listener exposes bounded incoming candidates. Session protocol performs framing, peer identity authentication and authorization above transport. TLS configuration belongs to the TCP adapter/session composition and must enforce TLS 1.3 minimum, reviewed cipher/profile defaults, no plaintext fallback, and binding to the persisted peer identity.

## Initial TCP

Use existing IPv4/IPv6 TCP routes and user-visible listener behavior; bind only eligible interfaces according to platform policy, not all interfaces blindly. TCP is suitable for initial LAN throughput and broad OS support, but multicast/firewall/client-isolation and NAT limit reachability. Socket buffers and concurrent accepts are capped. The engine handles partial reads/writes, deadlines, half-close and reset. TLS handshake precedes protocol application data.

## Future transports

QUIC may combine secure transport and multiplexed streams but requires TLS 1.3 and separate protocol binding/interoperability review. BLE may be discovery/bootstrap or low-throughput data, not assumed to carry large transfers. Wi-Fi Direct and USB require platform adapters and may alter network/user context; any disruptive setup requires explicit informed approval. Do not declare interchangeable capabilities until tested; each transport publishes reliability, throughput class, duplex/streaming, max payload and network impact.

## Security and failure

No transport certificate is accepted solely because it is locally issued; authentication binds to trusted DeviceId. A transport failure terminates or recovers the session, never silently downgrades. Input framing limits apply above all transports. Adapter tests cover cancellation, short reads, broken pipes and resource caps.

## Related

[Protocol](communication-protocol.md), [orchestration](connection-orchestration.md), [session](session-management.md).

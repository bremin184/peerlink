# Device discovery

## Mechanisms and boundaries

Initial local discovery proposes DNS-SD/mDNS over available multicast-capable interfaces. Service records advertise only product/service version, ephemeral endpoint(s), transport port and opaque short-lived instance data; never private keys, trust, file names or capabilities that reveal user data. Discovery is unauthenticated and cannot create trust or authorize a connection. QR/manual bootstrap remains available when multicast is filtered.

The discovery adapter reports candidate endpoint, source, interface, observed time and expiry. Application merges duplicates by endpoint/instance during observation; only authenticated identity may merge candidates into a device record. Endpoint changes never change DeviceId. Records expire after a bounded TTL; refresh and TTL values are provisional and platform/network validated.

## Network changes and limitations

Bind/browse per eligible interface, respect VPN/firewall policies, and rescan on interface change/resume. Do not assume same subnet, multicast delivery, stable address or internet access. A candidate failing reachability remains untrusted/unavailable; do not label the device offline solely because multicast is unavailable. Discovery diagnostics distinguish permission, interface, multicast and no-peer cases.

## QR/manual bootstrap

The reconciled QR design is a size-bounded deterministic-CBOR map containing a profile version, public certificate, SPKI-derived DeviceId, random 16-byte pairing ID, issued/expiry timestamps, and optional bounded direct endpoint hints. It carries no ephemeral key or rendezvous credential: TLS 1.3 performs ephemeral key exchange; QR endpoint hints are attacker-controlled routing only. The presenter keeps a monotonic five-minute attempt deadline and invalidates the ID after success, cancellation, expiry or identity change. QR possession is not approval, identity trust or authorization.

If multicast is filtered, the scanner may use an optional direct endpoint hint or user-entered local endpoint. No cloud rendezvous service is implied. A replacement QR containing a different self-consistent certificate cannot be detected by the self-signed certificate alone; require both sides to verify the live identity display and compare the same SAS. A transparent relay can extend distance or deny service; protocol code cannot prove physical proximity. See the [identity and pairing profile](identity-and-pairing.md) and [security design review](../security/connectivity-security-design-review.md).

## Security and tests

Treat service records and endpoints as attacker-controlled. Limit candidate count, rate-limit handshakes, avoid auto-connect/trust and authenticate identity over the secure session. Test duplicate advertisements, spoofing, TTL expiry, address/interface changes, multicast disabled, QR replay and invalid payloads.

## Related

[Pairing](identity-and-pairing.md), [orchestration](connection-orchestration.md), [system context](../architecture/system-context.md).

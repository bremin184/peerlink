# PL-IMP-004 — Network resource limits

These are initial engineering limits for a connectivity-only harness, not product performance requirements. They are centralized in `peerlink_engine::local_network::NetworkConfig` unless marked as discovery-specific. Changing them requires updating tests and this table.

| Resource | Default/hard ceiling | Rationale |
|---|---:|---|
| Concurrent inbound probes | 8 / 64 | Keeps handler and socket counts bounded; excess accepted sockets are immediately closed. |
| Concurrent outbound probes | 8 / 64 per client | Prevents the harness from creating an unbounded connection-attempt fan-out. |
| Probe frame payload | 4 KiB / 4 KiB | Connectivity messages are tiny; rejects oversized lengths before allocation. Existing generic protocol ceiling remains 1 MiB for future separate use. |
| Connect deadline | 3 s default / 30 s maximum | Bounds stalled connection attempts; configurable for local test environments. |
| Per-frame read/write deadline | 5 s default / 30 s maximum | Stops slow peers from holding a handler indefinitely. |
| Per-connection frame memory | At most one 4 KiB inbound frame plus one small response | The protocol permits one probe only; no application data or queue is retained. |
| Listener event queue | 64 notifications | Nonblocking diagnostic channel; overload drops diagnostics rather than blocking I/O. |
| DNS-SD active candidates | 64 | Bounds PeerLink-owned candidate records; excess records are ignored until capacity frees. |
| DNS-SD addresses per candidate | 8 (hard) | Bounds endpoint metadata; current desktop CLI selects IPv4 only. |
| Candidate observation lifetime | 120 s | Monotonic expiry when no refreshed resolution is seen. |
| Service instance label | 64 UTF-8 bytes, no controls | Limits display/metadata handling; output is sanitized. |
| CLI host duration | 120 s default, 1–3600 s | Makes the listener explicitly temporary and ensures harness cleanup. |
| CLI discovery duration | 10 s default, 1–60 s | Bounds a browse session and lets the daemon stop cleanly. |

The mDNS library owns packet buffers and its internal daemon channel. The table does not claim a hard bound over its internal parser or event queue. Dependency security review, fuzz evidence and overload measurements are required before making it a production dependency. DNS-SD loss/expiry means an observation ended, not that a peer identity changed or is definitively offline.

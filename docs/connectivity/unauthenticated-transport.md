# PL-IMP-004 — Unauthenticated transport

**Status:** Bounded Rust TCP probe and listener implemented in the shared engine crate.
**Trust:** A successful socket and probe prove only that bytes travelled to a responsive endpoint. They do not authenticate a person, device or process.

## Scope

`peerlink_engine::local_network` provides a Tokio `TcpProbeServer` and `ConnectivityClient`. The CLI uses this shared implementation for its `host` and `connect` commands; it contains no second socket/protocol implementation. The listener binds only when explicitly started by the harness, and the default host command advertises a listener on the local IP interfaces selected by DNS-SD. No automatic network or firewall changes occur.

Each outbound connection sends one versioned `ConnectivityProbe` frame containing a random 16-byte probe ID, then accepts one `ConnectivityAck` only when both its body and correlation ID echo that exact value. The server accepts only the probe body with matching message/probe IDs, sends the acknowledgement, and closes. Unsupported or malformed messages are closed without an application response. The canonical Protobuf schema and interop fixture define the message. It contains no sensitive application data and allows no general requests, file transfer, clipboard, notification, command execution, TLS or pairing.

The listener exposes bounded lifecycle events: accepted, probe completed, failed, limit reached and closed. Its diagnostic queue has capacity 64; events can be dropped on overload and never control security decisions. A connection remains unauthenticated until it is closed; no trust record, authenticated session or grant is created. Engine security capabilities remain unavailable.

## Failure and cancellation

Connection establishment and each frame read/write have separate bounded deadlines. Server shutdown stops accepts, aborts active handlers and drains their tasks before returning. An outbound attempt holds a semaphore permit and releases it on all completion paths. Stream, task and buffer cleanup use Rust ownership; no detached unbounded worker is created by the TCP service.

## Related

[Protocol](peerlink-v1.proto), [resource limits](network-resource-limits.md), [transport architecture](transport-architecture.md), and the [PL-SEC-001 findings register](https://github.com/bremin184/peerlink/blob/security/pl-sec-001-independent-review/docs/security/PL-SEC-001-findings-register.md).

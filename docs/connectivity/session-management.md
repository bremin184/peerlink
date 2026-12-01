# Session management

## Establishment

1. Open candidate transport under timeout/resource limit.
2. Exchange protocol version and fresh nonces; reject malformed/oversized hello.
3. Negotiate TLS 1.3 with peer identity binding; prove trusted identity and transcript freshness using the approved profile.
4. Look up current local trust and revocation state; unknown identity is directed to pairing UI only if the user initiated pairing.
5. Negotiate capability versions and apply per-feature grants/policy. Capability advertisement is not authorization.
6. Publish session active and start supervised heartbeat/liveness behavior if validated as needed.

## State, ownership and permissions

Session owns transport, authenticated peer ID, protocol version, negotiated capability map, cancellation tree and in-flight request map. Session is scoped to one connection; trust persists outside it. Requests check user/device/feature authorization at execution time and again when long-running sensitive permissions may be revoked. Concurrency limits and per-feature queues isolate failures.

## Liveness, recovery and termination

Use TCP/TLS errors and bounded idle policy first; explicit heartbeat is adopted only if measurements show it is needed and must account for Android battery/background limits. Liveness timeout marks unreachable, cancels non-resumable work and asks transfer service to checkpoint. Reconnection establishes a new session; old session is never resumed cryptographically. Session replacement reconciles operation IDs and transfer state. Revocation or user disconnect closes session immediately. Graceful close sends a bounded close reason then closes transport; timeout forces teardown.

## Concurrent sessions

Initial design permits at most one active session per trusted device per local engine; simultaneous candidates converge deterministically. Supporting parallel sessions requires explicit resource and consistency policy. User operations are either routed to winning session or rejected/retried idempotently.

## Related

[Domain states](../engine/domain-model-and-state-machines.md), [protocol](communication-protocol.md), [orchestration](connection-orchestration.md).

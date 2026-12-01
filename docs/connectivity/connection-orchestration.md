# Connection orchestration

## Responsibility and candidate evaluation

One engine service consumes candidate endpoints and coordinates a connection attempt; features never select transports directly. Discovery is candidate generation only. For each candidate, evaluate in order: (1) allowed existing interface/no disruptive configuration, (2) transport and protocol compatibility, (3) user policy and network-impact class, (4) recent reachability and endpoint freshness, (5) security support, (6) operation needs (streaming/latency), (7) reliability evidence, then cost/battery and throughput. Security and non-disruption are hard constraints, not scores that performance can outweigh. Remaining ties use deterministic preference then bounded parallel probes only if resource-safe.

## Roles and race handling

Initiator/listener role is per attempt. Both peers may attempt simultaneously; exchange stable attempt IDs and order by a deterministic tuple of device IDs/nonce to select one winner. Loser closes without treating it as peer failure. No permanent client/server designation. Listener admission is bounded and pre-authentication rate-limited.

## Establishment, timeout and fallback

Attempt sequence: validate candidate expiry → acquire concurrency permit → connect before deadline → negotiate secure protocol → authenticate trusted identity → capability/version check → publish active session. Each stage has a deadline and cancellation. If candidate fails, try next eligible endpoint under finite budget with jitter; retain trust. If discovery changes, cancel stale candidates and rescan. A failed security check never falls back to weaker authentication. If no existing route works, report unavailable and offer documented user-controlled alternatives; no route/interface/hotspot changes without explicit informed approval.

## Recovery and diagnostics

Network/interface/sleep events invalidate affected endpoints and trigger bounded reconnect. Session replacement is atomic from feature perspective; old session operations are cancelled or reconciled. Status reports candidate source, stage, safe failure code and last attempt, not raw secrets. Test simultaneous dials, stale/spoof endpoints, interface changes, cancellation, firewall denial and repeated failures.

## Related

[Discovery](device-discovery.md), [transport](transport-architecture.md), [sessions](session-management.md), FR-020.

# Testing and quality strategy

## Test levels

| Level | Scope and required evidence |
|---|---|
| Unit | Domain invariants/state transitions, parsers and policies; deterministic, no network/UI |
| Crate integration | Repository migrations, transport adapter, service+fake port behavior; boundary failures |
| Contract | Engine command/event bridge, port semantics, feature descriptor and cancellation/backpressure |
| Protocol | Golden cross-language fixtures, version negotiation, malformed/oversized input, unknown fields, replay/downgrade |
| Interoperability | Independently built Windows and Android clients; old/new compatibility matrix |
| Security | Pairing MITM/replay/revocation, authz bypass, fuzzing, key storage, path attacks, dependency review, redaction |
| Performance/resource | Large-file streaming bounded memory, concurrency/queue limits, startup/latency baselines, battery measurement |
| Fault injection | Packet loss/reset, DNS-SD loss, disk full, process kill, suspend/resume, permission revoke, corrupt DB |
| Platform/E2E | Real Windows↔Android pairing, reconnect, bidirectional file transfer, firewall and OS permission flows |

## Test boundaries

`pl-domain`: pure deterministic tests. `pl-protocol`: golden/fuzz/limit tests. Adapters: contract suite plus OS integration. `pl-engine`: headless end-to-end with fake network/store/key providers. Apps: bridge/UI accessibility and permission tests. Cross-device release gate: Windows↔Android local no-WAN workflow. No test fixture contains reusable production secrets or user data.

## CI gates

Formatting, lint, unit and crate tests; schema breaking-change check; dependency/license/security review; platform compilation; contract/golden fixtures; relevant fuzz smoke tests; release E2E on hardware/device matrix. Security and migration failures block release. Performance thresholds become gates only after measured/approved baselines. Flaky tests are tracked and repaired, not silently disabled.

## Definition of Done

A task can be reported complete only when every applicable item is evidenced:

- Acceptance criteria map to FR/NFR IDs or an approved ADR and pass; deferred criteria are explicitly called out.
- Scope is limited to the assignment; docs, contracts and traceability are updated for behavior or interface changes.
- Relevant formatting, static analysis, tests, platform build and compatibility checks pass; command and result are recorded. If a check cannot run, state why and leave completion conditional where that check is required.
- Error, cancellation, lifecycle, security/privacy and resource limits are handled for affected paths.
- No secrets, user data or unreviewed generated/binary artifacts are included; the diff has been inspected.
- Known limitations, migration impact, recovery, risks and follow-up work are reported.
- Branch/commit state and any owner approval still required are stated. “Complete” never implies pushed, merged or released.

Documentation-only tasks verify internal links, terminology/ID consistency, source authority and agreement with affected specs; they do not claim runtime behavior. Protocol/security/data migrations require corresponding specialist tests/review before acceptance. Release readiness additionally requires the supported platform/device matrix and owner approval.

## Related

[NFR targets](../foundation/non-functional-requirements.md), [build/CI](build-and-ci-strategy.md), [validation report](architecture-validation-report.md).

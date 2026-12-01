# Non-functional requirements

Targets below are testable proposals, not product guarantees. Product definition PL-PD-001 does not provide numeric performance budgets. Baselines must be measured on named reference devices before numerical values become release gates.

| ID | Quality | Requirement and validation |
|---|---|---|
| NFR-01 | Security | Authenticate every session to a persisted trusted identity; encrypt peer traffic; reject downgrade/replay; independent threat review before beta. See security docs. |
| NFR-02 | Privacy | No account or cloud dependency for local core flows; feature-specific data collection disabled absent authorization; logs redact secrets, file content and pairing material. Verify with data-flow review and log tests. |
| NFR-03 | Transfer memory | Stream files; memory usage must be bounded independently of file size. Establish a reference-device budget before beta; stress test with files exceeding available RAM. |
| NFR-04 | Transfer integrity | Verify each completed object against cryptographic digest and size before atomic publication. Corruption must never be reported complete. |
| NFR-05 | Reliability | Persist enough transfer state to reconcile after process death. Fault-injection tests cover process kill, network loss, peer restart and disk-full. Resume semantics may require restarting a file if safe resume cannot be proven. |
| NFR-06 | Recovery | Reconnect uses bounded exponential backoff with jitter and cancellation. Once the process is awake and the route is available, provisional reconnection target is p95 ≤5 s; measure separately after Android suspension because background execution is OS-controlled. |
| NFR-07 | Availability truth | Distinguish last observed, reachable, connected and unknown; stale discovery entries expire. Validate with simulated network/interface changes. |
| NFR-08 | Resource use | Bound sockets, tasks, queues and in-flight messages. CPU/battery budgets require measurements on representative Android devices; background work must follow OS limits. |
| NFR-09 | Scalability | Support multiple trusted peers and concurrent sessions subject to configurable resource caps; initial device/session limits require product validation. Load tests establish safe limits. |
| NFR-10 | Portability | Domain and protocol do not depend on UI or OS-specific types; platform APIs isolated behind adapters. CI compiles/test-checks each supported target. |
| NFR-11 | Maintainability | Every crate has a single stated owner; public interfaces and wire schemas reviewed/versioned; ADR for material architectural changes. Enforce via dependency checks and review. |
| NFR-12 | Usability/accessibility | State and permission explanations are understandable; keyboard/screen-reader support follows each platform's native accessibility APIs. Validate with accessibility review. |
| NFR-13 | Diagnostics | Operations carry correlation IDs; diagnostics answer why discovery/connection/transfer failed without recording secrets or content. Validate redaction. |
| NFR-14 | Compatibility | Protocol version/capability negotiation yields explicit compatible, limited or incompatible result; compatibility matrix tested across supported releases. |
| NFR-15 | Startup/latency | Provisional targets on supported reference devices, foreground, same non-isolated LAN: discovered peer shown p95 ≤5 s after its service advertisement; secure session p95 ≤2 s after TCP reachability; first pairing median ≤30 s and p95 ≤60 s including user scan/visual comparison; reconnect p95 ≤5 s after route return while process is awake. Human attention affects pairing time. These are proposed acceptance targets, not measured results or guarantees. |
| NFR-16 | Transfer performance | For large files on the same LAN, sustained throughput target ≥70% of direct TCP baseline limited by the slower device, network or storage, measured over at least 1 GiB with integrity enabled. Establish reproducible reference devices and report p50/p95; not yet measured or release-gated. |

## Target-setting method

Before targets become release gates, benchmark Windows 10 22H2, Windows 11 and representative Android 10+ devices over Wi-Fi, with WAN disconnected, multicast-enabled LAN, screen foreground/background and route changes. Record hardware, OS/build, AP, RSSI, payload size, sample count, p50/p95, direct TCP ceiling and failure rate. Use at least 30 runs per latency scenario and three sustained throughput runs; revise targets from measured data and owner-visible product impact. Do not report these proposed targets as benchmark results.

## Related

[Functional requirements](functional-requirements.md), [testing strategy](../engineering/testing-and-quality-strategy.md), [threat model](../security/threat-model.md).

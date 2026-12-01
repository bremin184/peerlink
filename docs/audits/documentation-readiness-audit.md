# PL-DOC-002 documentation readiness audit

**Date:** 2026-12-01. **Scope:** Owner decisions, engineering documentation consistency, local repository state and implementation readiness. **Evidence boundary:** Documents specify architecture; no implementation, tests, builds or independent security assessment were performed. This supersedes PL-AUD-001's duplicated implementation-gate sections. It does not erase that earlier audit's historical observations.

## Executive result

The product decisions are integrated and the prior core specification gaps now have a documented design recommendation. The repository is **ready for owner review of a local documentation baseline**, but **not ready for publication to GitHub**: the branch has no commit, all files are untracked, and the latest read-only remote query completed successfully with exit code 0 but returned no advertised refs. A sandboxed retry failed DNS resolution; the successful query was run with network permission. The current technical package is sufficiently coherent to review and refine. Implementation readiness remains phase-specific; secure pairing and product integration remain blocked by security review, platform proofs and a committed reviewed repository baseline.

No application source, Cargo workspace/manifests, dependencies, installs, tests, commits or pushes were created/performed in this remediation. `.gitignore` is prepared locally for review.

## Readiness by requested phase

| Phase | Readiness | Evidence / next gate |
|---|---|---|
| Initial repository baseline publication | **NEEDS CLARIFICATION** | `.gitignore`, README and documentation are locally reviewable. Branch `docs/readiness-remediation` is unborn; no commit/HEAD exists; all project files are untracked. `origin` is `https://github.com/bremin184/peerlink.git`, but read-only `git ls-remote --symref origin HEAD refs/heads/main` returned no refs twice. Owner must verify intended remote and decide/authorize initial commit and publication. No push or commit has occurred. |
| Rust workspace creation | **READY WITH ASSUMPTIONS** | Minimal three-crate boundary is specified in ADR-004 and workspace design. Toolchain versions and target ABIs remain to be pinned during setup. Repository baseline and owner review should precede manifests. PL-DOC-002 still prohibits creating them in this phase. |
| Connection-domain implementation | **READY WITH ASSUMPTIONS** | Domain lifecycle and engine API contracts exist; exact implementation types and measured resource caps remain provisional. Can be isolated from secure transport only if it does not fake trust/security or claim integration. Current assignment does not authorize code. |
| Transport implementation | **BLOCKED** | TLS 1.3/TCP/framing and canonical schema are documented, but no schema compilation, cross-language fixtures, interoperability tests or security-reviewed handshake implementation exists. Security review and executable conformance evidence are gates before trusted transport is claimed. |
| Secure pairing implementation | **BLOCKED** | ADR-016/017 and identity profile define a concrete proposal using TLS exporter channel binding, signatures, QR identity pinning and two-sided SAS. It is a PeerLink application composition, not a standardized complete protocol. Independent specialist review of canonical transcript, role symmetry, QR relay and fallback MITM properties is required before code. Security is not proven by this specification. |
| Windows–Android integration | **BLOCKED** | API 29 and Windows 10 22H2/Windows 11 floors, native DNS-SD, Kotlin/UniFFI and lifecycle boundaries are specified. No ABI/platform proof or security-ready session exists. Windows UI framework and packaging remain deferred. |
| Initial usable product implementation | **BLOCKED** | Requires secure pairing, Windows↔Android platform interop, file transfer and core feature implementation/validation. The owner’s first-release scope is traced but no code exists. |

## Workstream audit and gaps

| Area | Status | Evidence and remaining work |
|---|---|---|
| Product decisions and traceability | **READY** | Owner-confirmed floors, Windows↔Android priority, core capabilities, retention, pairing UX, cloud/privacy, modules and licensing are reflected in product/requirements/governance. Validate requirement IDs against final implementation as it is built. |
| Pairing and device identity | **READY WITH ASSUMPTIONS** | Profile, QR fields/lifetime, DeviceId derivation, signatures, TLS pinning, SAS, mutual confirmation, reconnect, rotation/revoke and tests specified. Independent review is the critical security gate. |
| Authorization | **READY WITH ASSUMPTIONS** | Engine API defines peer/feature/operation-scoped grants; feature authorization doc is the contract. Product-specific confirmation UX for less-common features and grant expiry limits require implementation review. Trust never equals filesystem access. |
| Protocol | **READY WITH ASSUMPTIONS** | Canonical documentation-only v1 schema is `docs/connectivity/peerlink-v1.proto`; companion spec defines framing, versioning, request/error/transfer semantics, bounds and interoperability vectors. It has not been compiled or independently interoperated. Pin generators and add executable golden tests when implementation is authorized. |
| Engine API | **READY WITH ASSUMPTIONS** | Configuration/start/stop, commands/replies/events, snapshots, lag, idempotency/cancellation and platform boundary specified. FFI ABI and event callback threading require UniFFI proof. |
| Durable transfers | **READY WITH ASSUMPTIONS** | Streaming, integrity, checkpoint, staging, conflict, cancellation and restart behavior specified. Filesystem durability and URI semantics require platform tests; transfer-history defaults are integrated. |
| Persistence/data lifecycle | **READY WITH ASSUMPTIONS** | Logical SQLite records/indexes/migration/corruption/retention/deletion and key separation specified. Physical SQL, durability pragmas, quota and per-platform uninstall/backup behavior require implementation validation. |
| Windows/Android platforms | **READY WITH ASSUMPTIONS** | Minimum OS/API, DNS-SD APIs, key/file/lifecycle/permission constraints described. Windows 10 support has an OS servicing caveat. Android target-SDK local-network behavior must be verified at target release time. |
| Workspace/toolchain | **READY WITH ASSUMPTIONS** | 14-crate proposal reduced to core/protocol/engine; no workspace exists. Exact Rust/Kotlin/Gradle/SDK versions and target ABIs are implementation-time choices to pin from then-current official support. |
| Repository/governance/agents | **NEEDS CLARIFICATION** | Private monorepo, branch/commit/PR rules, Claude limits and agent handoff process are documented. Actual remote refs, visibility, protections, Actions settings, backup policy and initial baseline commit are unverified. `.gitignore` is prepared; commit structure recommendation: one initial docs baseline commit with product + architecture/governance docs + ignore file, after owner review. |
| CI/release/quality | **READY WITH ASSUMPTIONS** | Build/test/security/release gates and non-deployment-first GitHub Actions policy are documented. No workflows or successful checks exist. Pin workflows/toolchain versions during implementation; Windows/Android signing and release approvals remain owner-controlled. |
| Performance/reliability | **READY WITH ASSUMPTIONS** | Provisional p95 targets and benchmark matrix are recorded, explicitly not measured. Obtain reference-device measurements before turning targets into release gates. |
| Security assurance | **BLOCKED** | No independent review, implementation, fuzzing, platform key proof or cross-language vectors have been produced. No security assurance claim is permitted. |

## Decisions and trade-offs recorded

- Profile recommendation: TLS 1.3 with rustls/AWS-LC, P-256 ECDSA identity, domain-separated SPKI-derived DeviceId, DPAPI/Android Keystore wrapping, short-lived QR, exporter-bound signed transcript, four-character visual SAS and two-party confirmation. This simplifies the documented model and provides automatic pinned reconnection, but its application composition and fallback require specialist review.
- Platform discovery: native Win32 DNS-SD and Android `NsdManager`; fewer cross-platform dependencies, with per-platform multicast/permission/lifecycle behavior to test.
- Workspace: three crates rather than premature adapter-per-crate fragmentation; split later only when ownership/build/security boundaries justify it.
- Performance: measurable provisional targets and benchmark method, without claiming observations.
- Receive policy: trusted device may auto-send only when a per-peer receiver policy/destination is configured; destination conflicts never overwrite silently.

## Repository evidence and local baseline proposal

- Branch: `docs/readiness-remediation`; no commit exists. `git log` reports no commits; `git status --short --branch` reports `.gitignore`, `CLAUDE.md`, `README.md` and `docs/` untracked.
- Remote: `origin` fetch/push URL matches the user-provided GitHub repository. The latest successful `git ls-remote --symref origin HEAD refs/heads/main` returned exit code 0 and no refs; a later sandboxed attempt failed DNS resolution. GitHub connector could not verify contents/default branch/visibility/protection. No conclusion is made about actual repository visibility or settings.
- `.gitignore` covers Rust/Gradle build outputs, local environment files, signing keys, IDE files, logs and temporary/OS files. Before commit, review patterns to ensure no intended source fixtures are ignored.
- Proposed single initial commit after review: `docs: establish PeerLink product and architecture baseline`. Keep all baseline documents coherent in one commit because cross-references and requirements are interdependent. No commit or publication is authorized/performed here.

## Validation performed / not performed

Performed: read current documents and supplied PL-DOC-002; rechecked branch/status/remote URL/history; attempted remote ref listing; checked `.gitignore` matching for build, environment and signing examples; reviewed requirement and architecture cross-references while editing.

Not performed: Markdown-link automation, code tests, builds, schema compilation, CI, device interoperability, benchmarks, security review, GitHub settings inspection, commit, push, merge or release. No passing result is implied for any of these.

## Remaining gates and next task

1. Owner reviews the local documentation baseline and verifies the intended GitHub repo/branch. Authorize a local initial baseline commit only after that review; publication remains a separate explicit action.
2. Have an independent security specialist review the pairing/session profile; revise transcript details/ADR based on findings before any trusted transport implementation.
3. Once the docs baseline is accepted, authorize workspace/toolchain setup; move the canonical schema unchanged into the workspace, pin Rust/Kotlin generators and create cross-language fixtures before transport coding.
4. Prove UniFFI, Android API 29 lifecycle/key/DNS-SD behavior and Windows 10 22H2/Windows 11 adapters on the actual Windows↔Android path.
5. Benchmark provisional targets, then set product release gates from data.

See [PL-AUD-001 architecture validation](../engineering/architecture-validation-report.md), [roadmap](../engineering/implementation-roadmap.md), [ADRs](../decisions/README.md), and [repository governance](../governance/repository-and-git-governance.md).

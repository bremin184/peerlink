# PeerLink project guidance

PeerLink is a local-first, offline-capable peer-to-peer productivity platform for Windows and Android. `docs/PEERLINK_PRODUCT_DEFINITION.md` is the product source of truth. Technical specifications are under `docs/`; start with `docs/README.md` when available or root `README.md`, then read the component's authoritative spec and related ADR before working.

Current phase: PL-IMP-008 engine lifecycle integration for the PL-IMP-007 durable transfer manager. PL-IMP-004 through PL-IMP-007 are committed on the active feature branch; PL-IMP-008 integrates transfer-store startup, recovery, maintenance and shutdown. It does not expose transfer commands or provide production transfer networking. Discovery and TCP probes remain unauthenticated. Do not add TLS handshakes, certificates, trust, pairing, SAS, sessions or successful authentication without a separately authorized task and completed independent security review. PL-SEC-002 remains a proposed review package, not approval; PL-SEC-001 remains open. Read `docs/implementation/PROJECT-HANDOVER.md` for the current branch/commit, validation evidence, open gates and next-agent instructions.

## Authority and architecture

Product requirements outrank technical decisions. Follow ADR statuses and accepted decisions in `docs/decisions/README.md`; do not silently change product behavior or architecture. If implementation reveals a conflict, stop the affected scope, document evidence/options in the specification and ADR, and request review. Do not invent undocumented public or wire interfaces.

The shared Rust engine owns identity/trust, discovery, connection/session policy, protocol, authorization, transfer orchestration and diagnostics. Domain logic stays independent of UI, OS and infrastructure. Platform adapters implement ports. Features consume shared engine services; they must not duplicate networking, crypto, identity, trust or session code. Local core operation cannot depend on cloud. Network configuration must never change without clear explanation and explicit user approval.

## Security and protocol

Treat discovery, LAN peers, file metadata and extension packages as untrusted. Discovery never grants trust. Keep identity, trust, reachability, connection and session distinct. Do not invent cryptography or accept unauthenticated fallback. Private keys never enter ordinary DB tables, logs or protocol payloads. Feature permissions and sensitive operations require explicit authorization. Third-party native extensions are not sandboxed merely by packaging; do not implement them without an approved isolation design. Protocol changes require schema/version compatibility review, fixtures, tests and doc updates.

Pairing uses the profile in `docs/connectivity/identity-and-pairing.md` and ADR-016/017. It is a specified engineering proposal, not a proven protocol: do not implement trusted transport until independent security review and required platform/interoperability tests are complete. No development switch may bypass identity verification. The current engine must report identity, discovery and authenticated transport unavailable. `transfer_store` may be available after app-private transfer storage initializes; `persistent_store` remains false for general identity/trust persistence, and the public engine handle exposes no transfer commands. The domain harness may simulate unauthenticated transport only and must fail authentication.

## Development rules for future implementation

Inspect repository state and relevant specs before modifying files. Work incrementally by roadmap milestone. Use stable Rust, safe Rust by default, bounded async queues/buffers, explicit cancellation and typed errors. Avoid unnecessary dependencies; review maintenance, license, security and platform support. Update affected specifications and ADRs before implementing a changed contract. Add tests required by the test strategy; after each task report exact verification evidence, outcomes and known limitations. Never claim a feature works without relevant test evidence.

Initial product integration priority is Windows↔Android; Windows↔Windows is supplemental. Supported floors are Windows 10 22H2, Windows 11 and Android 10/API 29. Clipboard starts disabled and is configured per device. Automatic receive requires an explicit per-peer policy and destination; trust does not imply filesystem access. Follow the 30-day transfer/connection and 7-day diagnostic retention defaults.

## Git, approval and agent handoff

Follow `docs/governance/repository-and-git-governance.md`, `claude-code-operating-policy.md` and `agent-handoff-and-command-chain.md`. Inspect `git status` before edits; preserve user changes. You may create or modify CI workflow/configuration files, run local CI checks and diagnose/fix ordinary CI failures under the current CI authorization. Use a task branch and focused Conventional Commit only when authorized. **Never push any branch, merge, alter repository settings/access/visibility, delete a remote branch, force-push, publish/sign a release or change licensing without explicit one-task owner authorization.** Never expose credentials, commit secrets, bypass checks or use destructive commands to discard work. Before handing work to another agent, record scope, authority, branch/commit, dirty status, changed files, exact validation evidence, open decisions and remaining approvals; receiver must verify actual workspace state before editing. Handoff does not transfer owner authority or imply push/merge permission.

If the configured remote cannot be verified unambiguously, do not publish; record the evidence in the task report.

## Environment and completion

Use the pinned toolchains and setup procedure in `docs/governance/development-environment.md` once approved; do not guess support floors or place secrets in tracked configuration. Follow the Definition of Done and quality gates in `docs/engineering/testing-and-quality-strategy.md` and `docs/engineering/coding-and-development-standards.md`. GitHub CI/release boundaries and version compatibility are owned by `docs/governance/ci-cd-and-release-governance.md` and `versioning-and-compatibility.md`. Local diagnostics and data retention follow `data-lifecycle-and-privacy.md`. Use `documentation-and-decision-governance.md` to find the authoritative source for each contract. Report commands and results accurately; distinguish not-run, failed and passed checks.

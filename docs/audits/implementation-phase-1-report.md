# PL-IMP-001 — Phase 1 implementation report

**Status:** Implemented for the scoped Rust foundation; review gates remain for later security and platform work.
**Date:** 2026-12-01
**Scope:** Rust workspace foundation and connection-domain model only.

## Readiness and decisions applied

This implementation followed the product definition, approved architecture baseline, ADR-004 Rust workspace recommendation, canonical protocol schema, connection/domain specifications, and the user's PL-IMP-001 implementation request. It did not broaden the product scope.

| Classification | Result |
|---|---|
| Confirmed requirement | Establish a Rust foundation and model connection states without claiming authentication or trust that has not occurred. |
| Recommended decision | Three crates: `peerlink-core`, `peerlink-protocol`, `peerlink-engine`; Tokio runtime owned by engine; Protocol Buffers generated privately from the canonical schema. |
| Implementation choice | Rust 1.100.1 pinned, MSRV 1.85; Tokio 1.53.3, Prost/prost-build 0.14.6, vendored protoc 3.3.0 locked in `Cargo.lock`. These pins are engineering choices, not new product requirements. |
| Assumption | This phase is a headless library/CLI foundation and does not yet need platform adapters or app packaging. |
| Deferred | Android/Windows application integration, FFI, real discovery, storage, session implementation, and cross-language schema tests. |
| Approval/security gate | Do not implement trusted pairing or production secure transport until the specification conflicts below are resolved and the security profile has the required independent review. |

The workspace structure and runtime/serialization ADR statuses were updated to distinguish implemented work from remaining proof. The domain and interface documents now label broader planned models and commands as not yet implemented.

## Delivered

- Root Cargo workspace with three crates, lockfile, pinned toolchain, formatting configuration, and workspace lint policy.
- `peerlink-core`: typed identifiers, expiring unauthenticated candidates, independent snapshot dimensions, connection attempt transitions, and pairing progress that cannot complete trust.
- `peerlink-protocol`: canonical schema generation in Cargo build output, protocol version/frame limits, bounded four-byte big-endian framing, validation, and typed errors.
- `peerlink-engine`: bounded host command facade, one Tokio runtime on a dedicated thread, degraded capability snapshot, bounded subscriber registration/lag indication, and shutdown lifecycle.
- `peerlink-dev` behind `dev-harness`, with inspect/watch/config validation and clearly simulated domain demonstration.
- Rust Engine Lab walkthrough and documentation corrections for actual implementation status.

## Explicitly not implemented

No production transport, discovery adapter, key generation/storage, authenticated handshake, successful pairing/trust path, persistence, feature grant enforcement, file transfer, Windows UI, Android application, FFI bridge, GitHub Actions workflow, signing or release pipeline exists from this phase. The harness is not a substitute for these systems.

## Verification evidence

The final source was formatted and checked. The workspace test run passed 13 tests across the three crates (5 core, 5 protocol, 3 engine). Strict Clippy passed with `cargo clippy --workspace --all-targets --all-features -- -D warnings`. The CLI `inspect`, `domain-demo`, and valid config validation commands ran; invalid zero-capacity config returned the expected validation failure. In this Windows environment, the vendored `protoc` executable failed under the restricted build sandbox, so Cargo build/test commands were run through the approved elevated build route. No Android or Windows app build was attempted; those targets are not configured.

No dependency audit, license inventory tool, fuzzing, cross-language golden test, platform build, or network interoperability test was run. No CI workflow was created. These are remaining work, not implied passes.

## Specification issues to resolve before later phases

1. `docs/connectivity/device-discovery.md` describes QR payloads with ephemeral key/rendezvous data, while `docs/connectivity/identity-and-pairing.md` describes deterministic CBOR carrying a self-signed certificate, device ID, pairing ID and expiry. These future bootstrap payloads are inconsistent. No QR or pairing payload was implemented or changed.
2. `docs/security/security-architecture.md` describes private-key non-exportability, while `docs/security/data-and-storage-architecture.md` describes DPAPI/Keystore wrapping of PKCS#8, which can place unwrapped key material in process memory. The threat model and security ADRs need a consistent statement of the protection boundary. No key storage was implemented.

These are unresolved specification/security issues, not implementation decisions. Documentation/security owners should resolve them before work on QR pairing or device keys.

## Handoff and next phase gates

The next engineer or agent should read `CLAUDE.md`, this report, the Rust Engine Lab, ADR-004/009/010, the domain model, and relevant security/pairing documents before changing the workspace. Start with a narrow task and report branch, changed files, checks run, checks not run, open decisions, and any required owner action. Do not claim trust/session readiness based on this foundation.

Recommended next technical work after the specification issues are resolved: add a reviewed identity/security design proof, then define testable transport/authentication boundaries and cross-language protocol fixtures before implementing production connectivity. This is a recommendation, not authorization to skip the review gates.

## Related documents

[Rust workspace design](../engine/rust-workspace-and-crate-design.md), [domain model](../engine/domain-model-and-state-machines.md), [engine interface](../engine/engine-interface-specification.md), [Development environment](../governance/development-environment.md), [Build and CI](../engineering/build-and-ci-strategy.md), [ADR index](../decisions/README.md).

## CI authorization amendment

The owner later expanded PL-IMP-001 to authorize local CI configuration and verification while retaining the no-push/no-commit boundary. `.github/workflows/rust-ci.yml` was added with push, pull-request and manual triggers; read-only `contents` permission; pinned checkout/cache action commits; Ubuntu and Windows validation; Rust formatting, strict Clippy, test/build, rustdoc with warnings denied; local documentation-link checks; and an Ubuntu RustSec audit. No credentials or publishing steps are present. Workflow details and limits are maintained in [CI/CD governance](../governance/ci-cd-and-release-governance.md).

Local evidence for the amendment: the workflow YAML parsed successfully and contained the expected triggers/jobs; `tools/check_doc_links.py` passed; `cargo doc --workspace --all-features --no-deps` passed with `RUSTDOCFLAGS=-D warnings`; and `cargo audit --deny warnings` passed against 1,593 loaded RustSec advisories, scanning 53 locked crate dependencies. The first audit-tool version tested could not parse CVSS 4.0 advisories; it was replaced with pinned `cargo-audit` 0.23.0, which completed the audit successfully. The prior formatting, strict Clippy and 13 workspace tests remain passing. No remote GitHub Actions run is claimed because the workflow has not been published to the remote repository. No commit or push was made.

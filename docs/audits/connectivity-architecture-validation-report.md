# PL-IMP-002 — Connectivity architecture validation report

**Status:** Local implementation and documentation work prepared; publication blocked by ambiguous remote state. The custom security profile still requires independent review.
**Date:** 2026-12-01
**Branch:** `feat/rust-foundation-domain`
**Scope:** Protocol interoperability foundation, protocol-independent connection ports, security/design documentation and proportionate CI validation.

## Starting repository state and publication boundary

At start, the active branch was `feat/rust-foundation-domain`; there were no commits and the Phase 1 files were untracked. The configured `origin` URL is `https://github.com/bremin184/peerlink.git`. Git transport returned no branch references with exit code 0, while the GitHub repository API returned HTTP 404 and the connected GitHub lookup reported “Repository not found.” These results do not establish whether the repository is private, unavailable to this account, or absent. Following the task's explicit rule, no push or other publication was attempted. No remote Actions run is claimed.

After local validation, the combined Phase 1 foundation and PL-IMP-002 work was committed on the working branch as `a1b57c2af5d459ceda58cb628e160b7c376e889c` (`feat: validate connectivity protocol foundations`). This is a local commit only; it is not a separate Phase 1 baseline and has not been published.

## Classification of outcomes

| Type | Outcome |
|---|---|
| Confirmed requirement | QR pairing and private-key storage must not be implemented here; discovery, transport, authentication, identity, trust, authorization and session admission remain separate. |
| Recommended architecture | QR uses a short-lived pairing handle plus public identity in a deterministic CBOR payload; TLS 1.3 provides fresh transport key exchange. Provider signing keeps key bytes outside the PeerLink process where supported. |
| Implemented | Protocol version check, Rust golden fixture tests, unknown-field behavior tests, size/frame boundary tests, protocol-independent ports and unmistakably test-only doubles that reject identity proof. |
| Assumption | The canonical `peerlink-v1.proto` remains the schema authority; Kotlin will consume the same fixture format in a later platform task. |
| Deferred | Android/Kotlin bindings, TLS and platform providers, discovery adapters, trust persistence, production authentication/pairing and actual cross-language device interoperability. |
| Owner/security approval needed | Independent review of the custom transcript/exporter/SAS composition and product acceptance of the QR/SAS/key-provider trade-offs before production trusted connectivity. |

## Specification conflicts and security findings

### Pairing bootstrap

The discovery and pairing specifications had incompatible QR content. The reconciled proposal is a closed, bounded deterministic-CBOR map containing profile version, stable DeviceId, public self-signed certificate, random 16-byte pairing ID, issue/expiry timestamps, and optional untrusted direct endpoint hints. The pairing ID is an attempt handle, not a secret. No ephemeral private material, bearer credential, TLS secret or cloud rendezvous token is encoded. TLS 1.3 supplies ephemeral exchange. The presenter enforces a monotonic five-minute lifetime and invalidates the attempt on success, cancel, expiry or identity change. The receiving side checks shape, size, profile, expiry and SPKI-derived DeviceId, then pins the expected key during TLS.

A valid self-signed certificate does not authenticate the QR's origin. Replacing the entire QR with another internally consistent identity remains possible, as does a transparent relay. Both users must inspect the intended identity and compare the live SAS; this does not prove physical proximity. Endpoint hints and discovery are routing only. No cloud rendezvous was introduced. Specification updates: [identity and pairing](../connectivity/identity-and-pairing.md), [discovery](../connectivity/device-discovery.md), ADR-017 and this report's companion [security design review](../security/connectivity-security-design-review.md).

### Private-key boundary

The prior DPAPI/Keystore-wrapped PKCS#8 proposal could unwrap private key bytes into app memory, which does not meet a non-exportability claim. The revised recommendation is an OS signing operation behind a provider adapter: CNG on Windows and Android Keystore on Android, preferring hardware-backed providers when available and reporting provider assurance separately. An encrypted key blob that is imported into process memory is explicitly a weaker rejected default. Key loss may require re-pairing; key backup is not assumed. ADR-015/016/022, security architecture, storage architecture and threat model were reconciled. Provider details remain proposals until platform-specific behavior is tested.

### Composition review

The security package analyzes TLS certificate proof, ordered identities, nonces, pairing ID, negotiation parameters, the RFC 9266 exporter channel binding, signatures over a canonical transcript, a two-sided 20-bit SAS check, local trust persistence and per-operation authorization. RFC 8446's standard exporter does not itself bind the client certificate; PeerLink therefore includes both ordered DeviceIds in its signed application transcript. That is custom protocol composition and a required independent cryptographic review item, not a claim of correctness. The review identifies assumptions, attack surfaces, rejected alternatives, test requirements and eight open questions; it is explicitly marked **independent review pending**.

## Protocol and Rust boundary changes

- `peerlink-protocol` now validates protocol version 1.0 and rejects unsupported versions.
- Two pinned Prost v0.14.6 golden framed fixtures cover `ClientHello` and `ProtocolError`; Rust tests encode and decode the fixture bytes.
- Tests exercise malformed protobuf input, unknown optional-field acceptance and Prost's observed behavior of dropping unknown fields when re-encoding, plus exact maximum frame and one-byte-over boundaries.
- The fixture file is UTF-8 TSV: fixture name, decoded message type and complete four-byte-length-prefixed frame as lowercase hexadecimal. Future Kotlin tests should compare parsed message semantics and consume these exact bytes; protobuf implementations are not required to emit byte-identical field ordering.
- The schema adds pairing ID fields to `ClientHello`/`ServerHello` at tag 8 and reserves `IdentityProof` tag 3. The security rationale is that the pairing handle is transcript-bound while freshness already comes from both hello nonces. These are explicit contract changes documented in ADR-010, protocol documentation and the schema; compatibility review remains necessary before peers are released.
- `peerlink-core::ports` defines independent discovery, transport, proof-verification, trust-lookup and authorization interfaces. Its only doubles are `TestOnly...`; the test verifier always rejects and the test confirms an open test channel leaves identity, trust and session unset. No production connectivity implementation was added.
- `tools/check_protocol_codegen.py` performs two clean builds and compares generated Rust binding hashes. Latest pre-report local run: `3cd061ecf132bb5eed799b22122ee3a6a0a5ee7104b4da7161e949442f4a2c1c` (rerun for final evidence).

## Documents and automation

Updated documents include ADR-010 and ADR-014–017/022; protocol, discovery, pairing, security architecture, storage architecture and threat model; Rust Engine Lab; build/CI strategy; decision and documentation indexes; root `CLAUDE.md`; and this report. Phase 1's report is retained as a historical record of that phase's unresolved issues at the time.

The existing read-only GitHub Actions workflow remains limited to Rust validation and dependency audit. Linux CI now checks documentation links and runs the generated-protocol reproducibility script. Golden fixture consistency and protocol boundary tests run as part of `cargo test`. No release/deployment automation was added. Local checks and remote CI are reported separately below.

## Verification evidence

Do not infer remote results from local runs. The remote repository ambiguity prevents publishing the working branch and therefore prevents a GitHub Actions run for this revision.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed |
| `cargo test --workspace --all-features` | Passed: 19 tests (6 core, 10 protocol including 3 fixture tests, 3 engine) |
| `cargo doc --workspace --all-features --no-deps` with `RUSTDOCFLAGS=-D warnings` | Passed |
| `python tools/check_doc_links.py` | Passed: all local Markdown and protocol-schema links resolve |
| `python tools/check_protocol_codegen.py` | Passed: two clean generations matched SHA-256 `ab9bc84045f5ae9c1817ea1992913deb1c9cd713f790a6a1fb404854b132293f` |
| `cargo audit --deny warnings` | Passed: scanned 53 locked crate dependencies against 1,593 loaded RustSec advisories |
| Workflow YAML parse | Passed with local PyYAML parser |
| GitHub Actions for this revision | Not run: branch could not be published |

## Remaining decisions and recommended next phase

1. Obtain independent review of the complete pairing/authentication profile, especially transcript symmetry, TLS exporter binding, SAS strength/usability and crash-safe two-sided trust commit.
2. Decide and document acceptable Windows CNG provider and Android API 29–30 assurance behavior, including signature encoding/high-S policy.
3. Build platform proof-of-concept tests for OS signing operations and Rustls integration before accepting the key-storage ADRs as implemented.
4. Add Kotlin schema generation and semantic fixture tests when Android integration is explicitly authorized.
5. Verify remote repository access/identity with the owner. Then publish only to the authorized working branch; do not merge to `main` or release under this task.

No production transport, TLS, discovery, successful pairing, trust persistence, key storage, application integration or release flow is delivered by PL-IMP-002.

## Related

[Phase 1 report](implementation-phase-1-report.md), [security design review](../security/connectivity-security-design-review.md), [protocol interoperability contract](../connectivity/communication-protocol.md), [Rust Engine Lab](../learning/rust-engine-lab.md), [CI strategy](../engineering/build-and-ci-strategy.md), [ADR index](../decisions/README.md).

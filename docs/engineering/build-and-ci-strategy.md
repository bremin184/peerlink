# Build and CI strategy

## Toolchain and reproducibility

The Rust foundation pins Rust 1.100.1 in `rust-toolchain.toml`, declares MSRV 1.85, and commits `Cargo.lock`. Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`. Protocol types are generated from the canonical `docs/connectivity/peerlink-v1.proto` during build using pinned lockfile versions of Prost and vendored protoc; do not check generated output into source control. Kotlin/Gradle/Android NDK and Windows SDK builds are not configured yet.

## Pipeline

1. Validate formatting and manifest/lock consistency. Add schema lint when a maintained linter is selected.
2. Run clippy with warnings treated as failures for owned code (documented exceptions only).
3. Run unit and crate integration tests. Rust golden fixtures and protocol boundary cases run in `peerlink-protocol`; semantic cross-language fixture tests await Android bindings and an interoperability harness.
4. Check dependency graph, license/security advisories and forbidden dependencies.
5. Build Windows host and supported Android ABIs; run platform-specific checks.
6. Run fuzz smoke/security regression and migration tests.
7. On release candidates, run Windows↔Android device matrix, network interruption and performance/resource tests.
8. Produce signed artifacts, checksums, SBOM/provenance and release notes.

The local CI definition is `.github/workflows/rust-ci.yml`. It runs on pushes, pull requests and manual dispatch, with read-only repository permissions; it checks Ubuntu and Windows, audits the dependency lockfile on Ubuntu, checks documentation links and verifies generated protocol code is reproducible from the canonical schema. It does not publish artifacts or deploy. No remote Actions run has yet occurred. Secrets must remain unavailable to untrusted pull-request code. Release signing is isolated. Artifacts are retained with source revision and toolchain identity when release automation is later approved. Exact target triples await platform choices. Workflow permissions, action SHA pinning, release approvals and owner-only publication are specified in [CI/CD and release governance](../governance/ci-cd-and-release-governance.md). Repository ownership, branch protection and agent Git authority are specified in [repository governance](../governance/repository-and-git-governance.md).

## Related

[Testing](testing-and-quality-strategy.md), [coding standards](coding-and-development-standards.md), ADR-27.

# Development environment

**Status:** Baseline updated for the Phase 1 Rust workspace. Product platform floors remain as previously approved; Android/Windows application builds are not yet configured.

## Environment support

Initial development hosts: Windows workstation for Windows application and Android builds; an Android 10+ device/emulator and Windows 10 22H2/Windows 11 test device for cross-device verification. Windows-to-Android must be the primary integration matrix. CI should provide clean Windows and Android build environments. Linux/macOS may be used for documentation or portable Rust tests but are not initial product targets. Android CPU ABIs, minimum hardware and exact emulator/device matrix remain undecided.

## Toolchain policy

The repository pins Rust 1.100.1 in `rust-toolchain.toml`, declares Rust 1.85 as its MSRV, and commits `Cargo.lock`. `rustfmt.toml` records formatting configuration. Protocol compilation uses Prost 0.14.6 and vendored protoc 3.3.0. Upgrade pinned tools and dependencies through reviewed changes and compatibility checks, not floating “latest” in CI. Record supported target triples and minimum OS per release. Kotlin/Gradle/Android Gradle Plugin, JDK, Android SDK/NDK, and Windows SDK are not pinned because those application build systems are not part of this phase.

## Setup sequence

1. Obtain owner-approved private repository access; verify clone origin and default branch.
2. Read root `CLAUDE.md`, `docs/README.md`, product definition, current accepted ADRs and task-specific specs.
3. Install only pinned toolchain versions from official distribution channels; verify checksums/signatures where published.
4. Configure platform SDKs/NDK and emulator/device access; grant only required permissions.
5. For the Rust foundation run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
6. For device tests, pair only explicitly selected test devices; clear test data using documented safe procedure.

## Environment variables and secrets

Prefer toolchain-managed configuration files and command-line settings. Environment variables must have documented purpose, type, default, sensitivity and platform behavior. Use `PEERLINK_*` namespace for product settings; never put secrets in tracked `.env` files. Local overrides belong in ignored files with committed example containing dummy values only. Signing credentials and GitHub tokens live in approved OS/GitHub secret stores and never appear in command logs, screenshots, diagnostics or handoff notes. No environment variable may disable authentication/security checks in production builds.

## Reproducibility

Builds start from clean checkout and pinned tools, consume lockfile and pinned schema compiler, and avoid undeclared machine state. Record toolchain, target and commit hash in build evidence. CI and local builds should produce equivalent tests/artifacts; differences (signing, timestamps, SDK licensing) are documented. Dependency upgrades and generated code drift are reviewed.

## Deferred setup choices

Android ABIs/minimum hardware; Kotlin/Gradle/JDK/SDK/NDK versions and update cadence; environment doctor implementation; emulator vs physical-device policy; test-only identity fixture strategy. Select these from current official support when app integration is authorized, then pin and review them; do not float latest in CI. A local Java 11 JDK and Android SDK were detected, but this is not evidence of a supported or reproducible Android build environment.

## Related

[Build/CI](../engineering/build-and-ci-strategy.md), [platform integration](../platform/android-platform-integration.md), [roadmap](../engineering/implementation-roadmap.md).

# CI/CD and release governance

**Status:** Initial CI workflow implemented locally under the PL-IMP-001 authorization amendment. Release automation remains proposed and out of scope.

## CI workflow scope

The initial `.github/workflows/rust-ci.yml` runs on every push, pull request and manual dispatch. Its `validate` job checks Ubuntu and Windows using the pinned Rust 1.100.1 toolchain: formatting, strict Clippy, compilation/tests, Rust documentation with warnings denied, and local Markdown/protocol-schema links (Ubuntu). A separate Ubuntu job installs `cargo-audit` 0.23.0 and audits `Cargo.lock`. Rust dependencies are cached by runner OS and lockfile hash; the audit binary/registry are cached by pinned tool and Rust versions. This is proportional to the current foundation; Android checks are omitted because no Android build exists. Expand the matrix only when supported target builds are implemented.

Do not add deployment infrastructure, self-hosted runners or cloud services without demonstrated need. Do not add scheduled dependency updates or release jobs until their ownership and trigger policy are explicitly defined.

The current workflow grants only `contents: read`; checkout credentials are not persisted. It pins checkout and cache actions to full commit SHAs and uses no secrets, release tokens or deployment credentials. It cannot push, publish, change settings, or create releases. Review the pinned action commits deliberately during maintenance updates. Required checks and branch protection are configured by the repository owner only after reliable remote runs are observed; local files do not prove remote workflow success.

## CI gates and evidence

Follow [build and CI strategy](../engineering/build-and-ci-strategy.md) and [test strategy](../engineering/testing-and-quality-strategy.md). Current CI covers formatting/lint, Rust docs, local docs links, tests, dependency security audit and Windows/Ubuntu host builds. License inventory, cross-language schema compatibility, Android builds, migrations, fuzz/security regression and device E2E are not covered yet. Fail closed on security-sensitive checks; exceptions require owner-recorded reason, scope and expiry. Do not skip checks to merge.

## Release approvals and lifecycle

Only repository owner authorizes publication. Release candidate process: select reviewed commit/tag; verify clean tree, required CI and supported device matrix; generate artifacts and SBOM/provenance; scan and sign using credentials outside repo; verify signatures/checksums from a clean environment; prepare notes and known limitations; owner approves; publish through platform channels. Never publish on every merge to `main` during foundation phase.

### Windows

Package format and channel remain open. Sign binaries/packages with owner-controlled certificate/key service, timestamp where supported, verify signature before distribution, and retain prior known-good signed version. Update policy must support staged rollout and documented rollback; downgrade/migration behavior must be defined before auto-update. Firewall and permissions are explained to users.

### Android

Distribution channel (private testing/store/direct) remains an owner decision. Use platform-supported signed app bundles/APKs; signing keys stay outside repository and are backed up under owner-controlled secure procedure. Validate upgrade path and database migration on previous supported version. Rollback may be constrained by Android signing/version rules; define safe forward recovery rather than promising universal downgrade.

## Automation boundaries

CI may validate, build unsigned artifacts and attach internal test artifacts only where access is restricted and approved. No public upload, store submission, signing-key use, release creation or deployment without explicit owner authorization. Release signing is isolated from untrusted source execution.

## Related

[Repository governance](repository-and-git-governance.md), [build strategy](../engineering/build-and-ci-strategy.md), [version compatibility](versioning-and-compatibility.md), PL-GOV-001 §§9–10.

# PL-IMP-003 — Platform Cryptography Proof of Concept Report

**Status:** Local proof-of-concept complete; production integration not authorized by this task.
**Date:** 2026-12-01
**Branch baseline:** `d4ded15e4b84545b022da0eef9bd9355c4e53be4` (`feat/rust-foundation-domain`)

## Scope and outcome

This work evaluates whether Windows CNG and Android Keystore can provide persisted P-256 ECDSA signing without handing private key bytes to PeerLink code, and whether the Windows provider can satisfy Rustls' signing interface. It does not implement TLS identity resolution, certificates, pairing, trust, SAS, authenticated sessions, key migration or production key lifecycle.

| Item | Finding | Evidence / limit |
|---|---|---|
| Shared provider boundary | Implemented as an additive, platform-neutral Rust trait crate | `engine/crates/peerlink-crypto-provider`; no platform adapter is linked into the production engine |
| Windows CNG | Microsoft Software KSP key create/open/delete, P-256 sign/verify, public SPKI and export-policy probe work on Windows | Local Rust test and two separate CLI process runs passed; this proves the software provider only, not TPM assurance |
| Rustls signer | `rustls-cng` adapts the persisted CNG key to Rustls `SigningKey` and produced a signature verified by `ring` | No TLS client/server handshake, certificate resolver or peer identity validation was tested |
| Android Keystore | Android proof app and instrumentation test source compile; the app exercises key generation, signing, tamper rejection, assurance classification and alias reload | `:app:assembleDebug` passed on the local SDK; no emulator was configured, so no instrumentation/device result is claimed |
| API floor | App targets API 29 minimum; API 31+ exposes software/TEE/StrongBox security level; API 29–30 can only be classified as secure hardware unspecified vs software | API 29/30 runtime behavior remains unverified locally |
| Shared signing abstraction | Feasible at a narrow synchronous `sign(message)` / public SPKI / assurance contract | Provider failures and latency need production policy; Android Rust FFI path, executor isolation and cancellation are unproven |

## Evidence details

### Windows

The POC explicitly selects Microsoft Software Key Storage Provider. It persists an ECDSA P-256 key, sets export policy to zero, reads the policy back, requests a private-export size probe with a null output buffer, and never asks CNG to copy private key bytes into a caller buffer. The output reports provider-policy non-exportability only when the provider rejects that probe; it does not claim hardware protection. Public-key material is encoded as DER SPKI.

The Rustls CNG bridge signed through Rustls' `SigningKey` interface. The test verified the signature, rejected a modified message, reopened the persisted key and verified another signature. A manual `demo` run in one process created the key; a second process opened it and repeated checks; explicit `delete` cleanup succeeded. The signed test message is a feasibility probe, not a TLS handshake or PeerLink authentication transcript.

Commands used (Windows, with the installed Rust 1.100 compiler workaround noted below):

```powershell
$env:RUSTC_BOOTSTRAP = '1'
cargo -Zembed-metadata=yes test --manifest-path poc/windows-cng/Cargo.toml --locked --offline
cargo -Zembed-metadata=yes run --manifest-path poc/windows-cng/Cargo.toml --locked --offline -- demo peerlink-plimp003-demo
cargo -Zembed-metadata=yes run --manifest-path poc/windows-cng/Cargo.toml --locked --offline -- delete peerlink-plimp003-demo
```

The local compiler required `RUSTC_BOOTSTRAP=1` with `-Zembed-metadata=yes` because fresh dependency artifacts otherwise failed with a toolchain metadata-stub error. This workaround is not committed to project configuration or CI. Re-run under normal CI toolchains and remove the workaround if no longer needed.

### Android

The standalone Android app requests an Android Keystore P-256 key with SHA-256 signing and no user-authentication prompt. It only uses the platform `PrivateKey` handle; app code never requests private-key encoding. StrongBox requests have no silent fallback. The instrumentation test covers first creation, signature verification, altered-message rejection, alias reload and cleanup.

`gradlew :app:assembleDebug :app:compileDebugAndroidTestKotlin` succeeded with Gradle 8.14.3, AGP 8.13.0, Kotlin 2.0.21, JDK 21 and compile SDK 35. Android Gradle emitted a deprecation warning for `KeyInfo.isInsideSecureHardware`, used only for the API 29–30 compatibility classification. A temporary API 36.1 AVD could not start because the host reported insufficient disk space. The connected physical device was unauthorized and was not used. Connected instrumentation tests, process-stop/restart persistence, API 29/30 behavior and StrongBox availability therefore remain unverified.

## Shared abstraction assessment

The portable interface records algorithm, public SPKI, provider assurance, exportability assessment and typed failure category. It avoids exposing platform key bytes. Keep this as a feasibility boundary only. Before production use, resolve:

- Synchronous signing latency and where blocking provider calls run, particularly with Android Keystore.
- Rustls signer lifetime, key/certificate resolver integration and a full TLS 1.3 handshake test.
- Whether certificate keys, identity keys or both use the same provider API.
- Capability probing, provider errors, key rotation, invalidation and recovery semantics per platform.
- Assurance claims and threat model for software KSP, TPM, Android TEE and StrongBox.
- API 29/30 and supported Windows floor device coverage.
- Independent security review of the composed identity, pairing and channel-binding profile remains pending.

## Decision status and follow-up

This evidence supports continuing platform adapter design; it does **not** accept a production crypto profile or close a security review gate. ADR-015, ADR-016 and ADR-022 remain proposals with platform and security gates. No production trust, pairing, key storage, TLS transport or successful authentication was added.

Recommended next step: run the Android instrumentation suite on API 29 and a current API image/device, then implement provider adapters only after the independent security review and Rustls handshake/identity resolver design are approved. Any change to accepted product behavior requires an ADR and owner approval.

## Validation record

| Check | Result |
|---|---|
| Rust workspace formatting | Passed |
| Windows CNG POC formatting, Clippy (`-D warnings`) and tests | Passed; 1 provider integration test |
| Rust workspace tests (`--workspace --all-features`) | Passed; 19 existing tests and the new provider contract test |
| Android app build and instrumentation-source compilation | Passed; device execution unavailable as detailed above |
| `cargo audit --deny warnings` | Passed; 54 locked crate dependencies scanned |
| Documentation link check | Passed |
| Platform-neutral provider standalone Clippy/docs | Passed |
| Full workspace Clippy, workspace documentation generation and protocol reproducibility script | Blocked locally: Windows returned OS error 623 (`Illegal System DLL Relocation`) launching the vendored `protoc-bin-vendored` executable. This is a host/tooling failure; Linux CI remains the reproducibility environment. |
| GitHub Actions | Not run locally; remote branch publication and runner execution are separate evidence |

## References

- [Microsoft CNG key storage providers](https://learn.microsoft.com/en-us/windows/win32/seccertenroll/cng-key-storage-providers)
- [Microsoft CNG key storage property identifiers](https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-property-identifiers)
- [Rustls `SigningKey`](https://docs.rs/rustls/latest/rustls/sign/trait.SigningKey.html) and [`Signer`](https://docs.rs/rustls/latest/rustls/sign/trait.Signer.html)
- [rustls-cng project](https://github.com/rustls/rustls-cng)
- [Android Keystore](https://developer.android.com/privacy-and-security/keystore)
- [Android `KeyInfo`](https://developer.android.com/reference/android/security/keystore/KeyInfo)
- [Android StrongBox request API](https://developer.android.com/reference/android/security/keystore/KeyGenParameterSpec.Builder)
- [Gradle distribution and wrapper JAR checksums](https://gradle.org/release-checksums/) (the wrapper pins the published 8.14.3 binary distribution SHA-256)

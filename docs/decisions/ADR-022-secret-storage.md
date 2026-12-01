# ADR-022: Secret and key storage

**Status:** Revised key-provider proposal; PL-IMP-003 feasibility evidence recorded; production platform proof and independent security review required. **Date:** 2026-12-01.

## Context and options

Private keys need protection across platforms. Plain DB encryption requires a separately protected master key and risks circular key management. OS keystores offer app-scoped protection and possibly non-exportability but differ in supported algorithms/recovery.

## Decision

Use OS-backed non-exporting signing operations behind `IdentityKeyStore`: persisted P-256 ECDSA key through Windows CNG and Android Keystore. Configure export/archiving disabled; store only provider name, assurance class and opaque key reference. Prefer verified TPM/TEE/StrongBox backing when available but record software-backed separately. DPAPI or AES-GCM-wrapped PKCS#8 that is decrypted into app memory is an encrypted blob, not non-exportable signing, and is rejected as an unannounced fallback. If a required provider is unavailable, fail identity initialization and report the limitation rather than generate a weaker key.

## Consequences and validation

Provider isolation reduces key-byte exposure but does not prevent a compromised application from requesting signatures. Software-backed keys share the OS boundary; hardware-backed status is not assumed. Backup/device reset/provider differences can require re-pairing. Test export refusal, signing behavior, provider level, deletion, locked-device policy, rotation and restore semantics on the supported device matrix. Related: identity spec, platform docs, ADR-015/016, [security review](../security/connectivity-security-design-review.md).

PL-IMP-003 verified a Windows Software KSP export-policy setting and size-only private-export probe without copying private bytes, and compiled a Keystore sample that classifies API 31+ assurance separately from API 29–30 secure-hardware-unspecified. Device-level Android evidence remains open; see the [POC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md).

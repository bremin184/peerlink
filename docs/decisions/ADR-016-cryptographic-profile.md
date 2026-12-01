# ADR-016: Cryptographic identity and transport profile

**Status:** Revised engineering proposal accepted for design validation; PL-IMP-003 feasibility evidence recorded; independent security review required before implementation. **Date:** 2026-12-01.

## Context

PeerLink needs a stable local identity across Windows and Android, secure routine sessions, TLS certificate pinning and an OS-protected key. TLS alone does not define which self-signed peer is trusted. The profile must use established protocols and maintained libraries, without custom cryptographic primitives.

## Decision

Use TLS 1.3 with maintained Rustls on the Rust path and a reviewed provider. Use P-256 ECDSA/SHA-256 signing identities represented by self-signed X.509 leaf certificates. Derive DeviceId from a domain-separated SHA-256 hash of DER SubjectPublicKeyInfo. Pin the PeerLink identity explicitly; do not use public web PKI hostname trust as the device trust model. Follow the pairing and channel-binding profile in [identity and pairing](../connectivity/identity-and-pairing.md) and the full [security design review](../security/connectivity-security-design-review.md). CNG/Android Keystore provide sign-only operations with export disabled; record software/hardware provider assurance separately. Do not unwrap PKCS#8 into PeerLink process memory as a silent fallback.

The chosen components are standard algorithms/protocols, but their application composition is a PeerLink profile and remains subject to independent review. OS-level “non-exportable to the app” and “hardware-backed” are different claims. A compromised app can still request operations; software KSP/Keystore keys do not resist a compromised OS.

## Consequences and validation

Rustls provides custom `SigningKey`/`Signer` extension points for external private-key providers; its signing interface is synchronous, so CNG/Android Keystore latency and executor isolation need proof. Validate certificate parsing, SPKI-to-DeviceId derivation, mutual pinning, exporter/transcript composition, signature-format interoperability, provider export refusal, hardware assurance and security behavior on supported floors. Never disable certificate/identity validation for development. Security review and cross-platform protocol tests remain mandatory gates. Related ADR-014/015/017/022.

PL-IMP-003 showed Windows Software KSP compatibility with the Rustls CNG signer, but did not test a TLS handshake or identity resolver. Android app compilation succeeded without an emulator/device run. Evidence and remaining gaps: [platform cryptography POC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md).

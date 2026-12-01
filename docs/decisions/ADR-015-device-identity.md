# ADR-015: Device identity representation

**Status:** Accepted identity representation; PL-IMP-003 feasibility evidence recorded; production integration and ADR-016 independent security review remain required. **Date:** 2026-12-01.

## Context and decision

Identity must persist across network/address changes while endpoints remain ephemeral. Use a P-256 ECDSA/SHA-256 key pair and self-signed X.509 leaf certificate as described in [identity and pairing](../connectivity/identity-and-pairing.md). Derive `DeviceId` as SHA-256 over the domain separator `PeerLink DeviceId v1` and DER-encoded SubjectPublicKeyInfo. Verify the certificate's SPKI maps to that ID; name and endpoint are not identity.

Use OS-backed signing operations with private-key export disabled: Windows CNG persisted P-256 ECDSA key under the current user; Android Keystore P-256 ECDSA. Prefer and record verified TPM/TEE/StrongBox backing where available. Software-backed provider assurance is distinct and must never be labelled hardware-backed. DPAPI/Keystore-wrapped PKCS#8 that the application decrypts into process memory is explicitly an encrypted blob, not non-exportability, and is not a silent fallback. Key loss results in explicit recovery/re-pairing; changed keys are never silently adopted.

## Consequences and validation

Identity remains stable through network changes but key replacement needs continuity proof or fresh pairing. Validate canonical DER encoding, key/certificate agreement, SPKI hash vectors, signature interoperability, storage behavior and rotation/revocation. Related: identity spec, ADR-014/016/022.

PL-IMP-003 demonstrated persisted Windows Software KSP signing through Rustls' signer interface and compiled an Android Keystore proof app. No complete TLS handshake, identity resolution, pairing, hardware-backed key claim, or Android device run was established; see the [POC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md).

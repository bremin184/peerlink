# PL-SEC-002 — Cryptographic Interoperability Contract

**Status:** Proposed Rust/CNG/Android contract for independent review. Existing platform PoCs establish limited feasibility only, not production interoperability or security acceptance.

## Data and algorithm contract

| Item | Proposed exact form | Reject conditions |
|---|---|---|
| Identity key | P-256 ECDSA signing key; private operation through OS provider | Wrong curve/algorithm, export fallback, unavailable key |
| Public identity | DER SPKI; DeviceId is SHA-256 of exact domain prefix plus SPKI | Noncanonical/invalid SPKI, mismatch, wrong length |
| DeviceId | 32 raw bytes | Anything other than exactly 32 bytes |
| Transcript hash | SHA-256 over exact domain separator, NUL and deterministic CBOR transcript bytes | Any differing byte, noncanonical encoding, wrong profile |
| Application proof input | Exact domain-separated role byte plus 32-byte transcript digest; ECDSA P-256/SHA-256 | Wrong role/purpose/context or digest length |
| Application signature wire | Proposed fixed 64-byte P1363 `r||s`, unsigned big-endian 32-byte scalars, low-S only | Wrong length, zero/out-of-range scalar, high-S |
| TLS signatures | TLS 1.3 implementation’s specified TLS encoding; do not reuse application P1363 assumptions | Unsupported TLS version/scheme or failed certificate verification |
| Channel binding | RFC 9266 exporter label, empty context, 32 bytes from active connection | Wrong connection, label, context, size, or unavailable exporter |

The exact formulas and transcript fields are in the [normative profile](PL-SEC-002-normative-security-profile.md). The application P1363 form is still proposed and must be accepted by the independent reviewer before any codec or adapter locks it in.

## Platform responsibilities

- **Rust engine:** Own profile validation, DeviceId derivation, canonical transcript construction/verification and trust-policy decisions using established cryptographic libraries. Avoid custom cryptographic primitives. Keep provider-specific byte conversion at adapter boundaries.
- **Windows CNG:** Use P-256 signing provider interface. Convert provider output to/from the agreed application signature encoding with strict length/scalar checks. Report software versus hardware assurance only from verified provider metadata. Existing PoC demonstrated Software KSP P-256 signing and Rustls signer integration, not a production mutual-auth handshake.
- **Android Keystore:** Use a non-exportable P-256 signing operation and report security level where the API can establish it. API 29–30 assurance subtype may be unknown; never infer hardware protection. Existing PoC/instrumentation compilation does not establish runtime/device behavior.
- **TLS adapter:** TLS 1.3 only, mutual certificate proof, no 0-RTT and initially no resumption. The TLS stack’s signature encoding is separate from the application proof encoding.

## Error behavior

Adapters return typed outcomes: `InvalidKey`, `UnsupportedProfile`, `InvalidSignatureEncoding`, `SignatureRejected`, `KeyUnavailableOrInvalidated`, `AssuranceUnknown`, `ProviderFailure`, `Cancelled`, or `TimedOut`. Do not return private key bytes or sensitive provider diagnostics. Verification failure is a normal deny/close outcome; provider failure cannot trigger weaker crypto or exported-key fallback. External diagnostics use bounded safe codes.

## Required interoperability vectors

Before implementation, publish fixed fixtures for: SPKI DER and DeviceId; canonical transcript bytes and digest; initiator and responder proof inputs; valid low-S signatures; rejected high-S and out-of-range signatures; role/purpose changes; each transcript-field mutation; malformed/noncanonical CBOR; exporter binding; certificate/SPKI mismatch. Run identical vectors through Rust, Windows CNG adapter and Android Keystore runtime. Private keys for test vectors must be clearly test-only; no production secret is included.

## Open review questions

1. Accept/revise fixed-width P1363 and low-S requirements, including CNG and Android normalization.
2. Exact certificate profile, ASN.1 parser limits and validity/clock rules.
3. Capability registry grammar and exact resource ceilings.
4. SAS derivation and provider/test-vector compatibility.
5. Failure taxonomy mapping and Rust/Kotlin ABI boundary.
6. Android API 29–30 assurance reporting and supported-device evidence.

## Related

[Normative profile](PL-SEC-002-normative-security-profile.md), [verification plan](PL-SEC-002-security-verification-plan.md), [PL-IMP-003 crypto PoC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md).

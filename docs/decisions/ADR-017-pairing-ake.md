# ADR-017: QR-assisted mutual pairing and channel confirmation

**Status:** Revised, internally consistent engineering proposal; independent security review is an implementation gate. **Date:** 2026-12-01.

## Context and options

The product requires discovery, QR-assisted pairing, matching visual verification on both endpoints, and automatic authenticated reconnection. QR possession alone can be relayed or copied; discovery is unauthenticated. A protocol must bind user comparison to the live authenticated channel, identities and fresh transcript. A reviewed PAKE/AKE library was considered, but no maintained cross-platform implementation had been selected for this exact UX/API. A PeerLink-authored composition of standard TLS exporter binding and signatures avoids inventing primitives, but still needs independent review as a complete profile.

## Decision

Adopt the PL-IMP-002 proposal in the [identity/pairing spec](../connectivity/identity-and-pairing.md): deterministic-CBOR QR with public certificate, DeviceId, random active-attempt ID, timestamps and optional untrusted IP/port hints. No ephemeral key or bearer secret appears in QR. TLS 1.3 supplies ephemeral key exchange. Both peers exchange fresh hello nonces, derive RFC 9266 channel binding, sign the canonical role-ordered transcript containing both identities and negotiated profile, display the same 20-bit check using RFC 6189 B32 rendering, and require two-sided confirmation. QR is not itself a source-authenticated credential; whole-QR replacement relies on the users verifying the displayed intended identity and live code. A relay can extend distance; physical proximity is not proven. Persist local trust only after both cryptographic proofs and both confirmations. Close the pairing channel and use a new TLS channel for routine sessions.

This selection is an engineering decision for the documentation baseline, not a claim of proven security. Do not substitute an ad-hoc “test mode,” skip identity checks, or use QR as sole authorization.

## Consequences and validation

The design is only a recommended composition of established components; it is not validated by those components individually. Independent review must examine transcript completeness, TLS exporter/client-certificate binding, role symmetry, whole-QR substitution, races, replay, transparent relay, SAS probability/UX, crash-consistent local trust and fallback assumptions before code. Cross-language transcript and SAS vectors and the negative-test matrix are mandatory. Related ADR-014/015/016/022 and the [review package](../security/connectivity-security-design-review.md).

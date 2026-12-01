# ADR-014: TLS implementation and configuration

**Status:** Accepted engineering recommendation; PL-IMP-002 specifies the transcript review gates. Independent security review and implementation proof remain required. **Date:** 2026-12-01.

## Context and options

Confidentiality/integrity and peer authentication are required. Public CA PKI does not model locally paired identities by itself. Rustls is memory-safe Rust TLS and supports TLS 1.3; platform TLS stacks offer native integration but complicate shared policy.

## Decision

Use TLS 1.3 with maintained rustls on the Rust transport path and no plaintext fallback. Pin and verify the PeerLink identity as defined by ADR-015; do not use public CA hostname trust as the paired-device trust model. TLS does not replace feature authorization or replay-safe application semantics. Pairing uses the RFC 9266 `tls-exporter` channel binding only inside the reviewed single-use pairing protocol; close the pairing TLS connection after that protocol. Explicit PeerLink transcript signatures bind both DeviceIds, negotiated profile and exporter because the TLS 1.3 exporter does not itself include the client's certificate. This custom composition requires independent review.

## Consequences and validation

Shared policy and Rust implementation; dependency review and Android crypto/platform testing required. Validate downgrade, pin mismatch, key rotation and interop. Related: security architecture, ADR-015–017.

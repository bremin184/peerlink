# Security architecture

## Principles and boundaries

Assume LAN, discovery records, endpoints, peer-provided fields, files and optional packages are hostile. Use least privilege, explicit consent, secure defaults, bounded resources and fail-closed authentication. Distinguish identity, trust, reachability, connection and session. See [threat model](threat-model.md).

| Responsibility | Owner |
|---|---|
| Key creation, provider-enforced export policy, assurance reporting and deletion | OS-backed signing adapter + identity service |
| Peer authentication, transcript/version binding, replay freshness | TLS identity layer and reviewed session/protocol profile |
| Transport confidentiality/integrity | TLS adapter, TLS 1.3 minimum; no plaintext fallback |
| Trust/revocation and device authorization | Identity/trust application service |
| Feature grants and sensitive operation approval | Engine authorization service + platform UI consent |
| Input validation/limits | Protocol parser and each feature boundary |
| Package authenticity/compatibility | Future feature package manager; not implemented initially |
| Secret/data redaction | Diagnostics boundary and code review |

## Required controls

TLS alone is insufficient: peer identity must map to locally trusted key, handshake transcript must bind fresh nonces and negotiated versions, and authorization must be checked per operation. Prevent replay with fresh challenge/nonces and idempotency policy. Enforce frame, field, queue, handshake, session and transfer quotas. Validate paths using platform grants/handles rather than trusting path strings. Keep private keys outside SQLite, logs, backup and the PeerLink process. Use OS signing operations with export disabled; report hardware backing separately from API-level non-exportability. An encrypted key blob that is unwrapped into app memory is not non-exportable and is not an approved silent fallback. Protect DB with app-private OS storage and transactional migrations; encrypt metadata at rest only if threat analysis/user needs justify a portable key design.

## Extensions and updates

Native extension separation is not a sandbox. Initial architecture defers third-party executable packages. Before enabling them, choose a real isolation boundary (OS sandbox/separate process with narrow capability IPC), signer/publisher trust, permissions, revocation/update and crash containment. Signed packages are necessary but not sufficient. Dependency lockfiles, provenance, vulnerability response and signed platform releases are required before release.

## Security-sensitive logging

Never log private key, seed, pairing credential, authentication proof, file bytes, clipboard text, notification content or unrestricted sensitive paths. Device IDs and endpoint addresses are personal data; diagnostics must minimize, redact or require explicit export consent.

## Related

[Threat model](threat-model.md), [identity](../connectivity/identity-and-pairing.md), [storage](data-and-storage-architecture.md), ADRs 14–17, 22–23.

The current pairing/transcript/key-storage proposal and review gates are in the [connectivity security design review](connectivity-security-design-review.md). It awaits independent specialist review and is not implemented.

# Threat model

## Assets and adversaries

Assets: long-term private identity keys; trust/grant records; authenticated session integrity; files and clipboard/notification content; transfer state; user-selected filesystem access; app integrity and update chain. Adversaries include a malicious LAN participant, spoofed discovery publisher, malicious or compromised peer, local untrusted user/process, stolen device, compromised extension/dependency and network observer. A fully compromised OS/device can access data while authorized and is a residual risk.

## Boundaries and attack surfaces

Untrusted discovery ↔ engine; network socket ↔ protocol parser; authenticated session ↔ feature authorization; engine ↔ OS key/filesystem APIs; app ↔ FFI/IPC bridge; future package source ↔ feature host; DB ↔ app process; build dependencies ↔ release artifacts.

## Threat analysis

| Scenario | Likelihood / impact (initial) | Mitigations | Residual risk / validation |
|---|---|---|---|
| Spoofed mDNS points at attacker | High / medium | Discovery is untrusted; show candidate; key-authenticate; no auto-trust | User may approve misleading UI; spoof/UX test |
| Unauthorized pairing / MITM / relay / substituted QR | Medium / high | QR pins public identity but carries no bearer secret; TLS 1.3 key proof; signed canonical transcript includes both identities and exporter; two-sided SAS/confirmation; bounded expiry/retries | Whole-QR replacement can present a different self-consistent identity; user must verify intended peer. Transparent relay can extend distance. The custom composition awaits independent review and substitution/relay tests |
| Replay of handshake/request/chunk | Medium / high | Fresh nonces, transcript binding, request IDs/idempotency, transfer offsets/digests | Profile-specific review; replay fixtures |
| Traffic interception/modification | Medium / high | TLS 1.3 + trusted identity binding + integrity verification | Compromised endpoint remains; downgrade/interception tests |
| Malicious peer sends oversized/deep input | High / high | Frame/field/queue caps, parser limits, rate limiting, fuzzing, isolate sessions | Resource thresholds require measurement; fuzz/DoS tests |
| Malicious file name/path or content | Medium / high | Treat as untrusted; safe-name normalization, destination grant, staging, digest, no auto-open | Platform-specific path semantics; traversal/symlink tests |
| Malicious peer exhausts listeners/tasks | Medium / high | Bounded accept, handshake deadlines, per-source/global quotas | LAN address spoofing limits attribution; load/fault tests |
| Compromised trusted device | Medium / high | Feature least privilege, user consent, revoke, visible session status | Authorized peer can misuse granted data until detected; clear controls |
| Stolen device/key | Medium / high | Provider-backed signing key, device lock, local revoke, session expiry; hardware assurance recorded separately | Software KSP/Keystore shares the OS boundary; compromised app may invoke key; unlocked/compromised OS residual; provider tests |
| Private key leaks through DB/log/backup/process memory | Low / critical | CNG/Android Keystore sign-only APIs; no private-byte export to PeerLink; no private-key backup, DB or logs | Provider assurance and restore semantics vary; test hardware status, export refusal and recovery on real devices |
| Clipboard/notification oversharing | Medium / high | Off/configurable controls, per-device grants, explicit platform permission, no logging | User can enable broad share; privacy UX review |
| Insecure extension bypasses policy | Medium / critical | Third-party executable extensions deferred; narrow engine API, future OS sandbox and signing | Release blocker before third-party extensions; isolation review |
| Compromised dependency/build pipeline | Medium / high | Locked reviewed deps, provenance, CI isolation, signed release, response process | Supply-chain compromise residual; SBOM/scanning and recovery drill |
| Network changes disrupt user connectivity | Low / high | Existing routes only; explicit informed approval for disruptive transports | Platform bug possible; configuration-diff tests |

## Security validation tests

Required: pairing MITM/relay/replay/expiry, unknown/revoked identity, downgrade, malformed protobuf and framing fuzz, resource exhaustion, file path attacks, chunk corruption, key-store access control, log/diagnostic redaction, permissions and revocation during active session, dependency/update integrity, network non-disruption. A specialist reviews cryptographic protocol and platform key protection before production release.

## Related

[Security architecture](security-architecture.md), [pairing](../connectivity/identity-and-pairing.md), [quality strategy](../engineering/testing-and-quality-strategy.md).

# PL-SEC-001 — Protocol State Model

**Status:** Review recommendation for specification work only. Not implemented or independently approved.
State model separates transport, proof, user consent, durable trust and authorization. It does not imply any transition succeeds automatically.

## Proposed lifecycle

```mermaid
stateDiagram-v2
    [*] --> Discovered
    Discovered --> CandidateValidated: fresh bounded endpoint
    CandidateValidated --> PairingInitiated: explicit local user request
    PairingInitiated --> BootstrapValidated: QR/profile/identity/expiry valid
    BootstrapValidated --> TlsHandshaking: connect under deadline
    TlsHandshaking --> PeerAuthenticated: TLS identity proof + pin/trust rule
    PeerAuthenticated --> TranscriptVerified: both signatures + full transcript checks
    TranscriptVerified --> SasDisplayed: derive identical SAS
    SasDisplayed --> AwaitLocalConfirmation: display peer identity and SAS
    AwaitLocalConfirmation --> AwaitRemoteConfirmation: local user confirms
    AwaitLocalConfirmation --> Cancelled: decline/cancel/timeout
    AwaitRemoteConfirmation --> CommitPrepared: authenticated remote confirmation + same transcript
    AwaitRemoteConfirmation --> Cancelled: decline/cancel/timeout
    CommitPrepared --> TrustPending: local durable prepare succeeds
    CommitPrepared --> Failed: storage/provider/network error
    TrustPending --> TrustActive: bilateral durable state reconciled
    TrustPending --> InDoubt: timeout/crash/ack lost
    InDoubt --> TrustPending: authenticated reconciliation on reconnect
    InDoubt --> Cancelled: explicit recovery discards pending attempt
    TrustActive --> PairingChannelClosed: close pairing TLS channel
    PairingChannelClosed --> RoutineTlsHandshaking: new TLS connection
    RoutineTlsHandshaking --> SessionAuthenticated: exact key + current trust + fresh profile
    SessionAuthenticated --> OperationDenied: no current scoped grant
    SessionAuthenticated --> OperationAuthorized: current grant + policy permits
    OperationAuthorized --> SessionAuthenticated: operation terminal/revoked
    SessionAuthenticated --> Revoked: local user/policy revokes trust
    TrustActive --> Revoked: local user/policy revokes trust
    Revoked --> [*]
    Failed --> [*]
    Cancelled --> [*]
```

The `TrustPending`/`InDoubt`/`TrustActive` phases are a required design question arising from PLSEC-003, not current PeerLink behavior. No local state should be treated as a usable trust record until the selected commit/reconciliation rule says so. This model does not claim impossible instantaneous distributed atomicity during a partition; it requires that uncertainty never authorize sensitive operations.

## State invariants

| State | Entry condition | Must remain true |
|---|---|---|
| `Discovered` | Discovery response received | Candidate is an untrusted endpoint only; no DeviceId, trust or grant follows from discovery. |
| `CandidateValidated` | Fresh endpoint, allowed route and bounded input | User action is still required to begin pairing; endpoint is not identity. |
| `PairingInitiated` | Local UI explicitly starts attempt | Pairing ID is active, attempt deadline is monotonic and finite, retry/rate budget is checked. |
| `BootstrapValidated` | Closed CBOR schema/profile/cert/SPKI/DeviceId/time checks pass | QR remains untrusted public bootstrap; hints are only routing data; no feature access. |
| `TlsHandshaking` | Bounded connection started | TLS 1.3 only, strict verifier policy, no plaintext fallback; session resumption policy applied before peer identity is accepted. |
| `PeerAuthenticated` | Required TLS key-possession and identity/pin checks pass | This proves a key, not local trust, user consent or operation permission. |
| `TranscriptVerified` | Both peers validate byte-identical transcript and expected signatures | Wrong role, nonce, pair ID, negotiated profile/limits or exporter fails closed. |
| `SasDisplayed` | Both derive same transcript SAS | Show peer identity and SAS clearly; SAS is only a comparison value, never an authorization token. |
| `AwaitLocalConfirmation` | Local display shown | Decline, mismatch or timeout closes the attempt without trust. |
| `AwaitRemoteConfirmation` | Local user confirmed | Remote confirmation is an authenticated peer assertion, not cryptographic proof of a human click; local consent is always enforced locally. |
| `CommitPrepared` | Both confirmations are bound to same pair ID/transcript | No active trust/feature admission yet; persistence failure aborts safely. |
| `TrustPending` | Local prepare durably stored | Pending record is not accepted for routine operations. Duplicate commit messages are idempotent. |
| `InDoubt` | Crash, lost acknowledgement or partition interrupts commit | No sensitive operations; retain enough bounded state to reconcile or explicitly discard/re-pair. |
| `TrustActive` | Documented bilateral reconciliation succeeds and local transaction commits | Trust binds immutable DeviceId/key/profile; it grants no feature permission. |
| `RoutineTlsHandshaking` | New routine connection | Current local trust/revocation checked, including after ticket resumption if allowed; no 0-RTT sensitive actions. |
| `SessionAuthenticated` | Peer and protocol context verified | A fresh per-connection session; authorization still checked per operation. |
| `OperationAuthorized` | Current peer/feature/operation grant and policy allow | Grant is scoped, time/version aware; revocation cancels queued or continuous-consent operations as specified. |
| `Revoked` | Local user/policy revokes | Close sessions and prevent local admission immediately; remote offline propagation is delayed and disclosed. |

## Failure and recovery transitions

- **Invalid QR, certificate, DeviceId, profile or clock window:** reject before network connection; no state or trust is persisted.
- **Unreachable/malicious endpoint, handshake timeout or TLS downgrade:** fail the attempt, close the socket and try only other user/policy-approved candidates under bounded budgets. Never downgrade to plaintext or weaker auth.
- **Wrong identity, invalid signature, transcript mismatch or different SAS:** close pairing TLS immediately; erase ephemeral transcript/exporter/attempt state; rate-limit repeated failures. Do not change a prior trust record.
- **User decline, cancellation or local app stop before commit:** invalidate pairing ID and discard pending state. Reuse requires a fresh user-started attempt and fresh nonces.
- **Remote cancel/negative decision:** same fail-closed behavior. Do not interpret silence as approval.
- **Crash or network loss while commit is pending:** reopen as `InDoubt`, not `TrustActive`; reconcile with the exact same identity, pairing ID and transcript or discard and require a new ceremony. No feature requests are accepted while uncertain.
- **Crash after a local active write but before remote durable completion:** the implementation must follow the selected commit rule so this cannot be misrepresented as a completed bilateral trust state. This case requires an explicit fault-injection test.
- **Routine connection key mismatch or revoked identity:** reject and close; no SAS-free key replacement. Start a new, explicit recovery/re-pairing flow only after product policy permits it.
- **Grant revoked during an operation:** block future requests, remove queued authority and cancel active work where the operation contract requires continuing consent; report actual completion/partial effects safely.

## Missing transitions in current implementation

`PairingAttempt` currently supports only `Pending`, `AwaitingPeerProof`, cancellation, expiry and failure. It does not implement identity proof, either confirmation, trust prepare/commit, recovery or authenticated session. `SessionStatus` has a type for authenticated state, but engine reports no active session. The diagram above is therefore a proposed target for design review, not a statement about shipped code.

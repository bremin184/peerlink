# PL-SEC-002 — Protocol State Machine

**Status:** Proposed for independent review; not implemented. Sensitive operations are forbidden in every state except an authenticated routine session with active, reconciled trust and a current operation-specific grant.

## State distinctions

Discovery is not reachability. Reachability is not identity. Identity is not trust. Trust is not authorization. A connection is not an authorized session. PL-IMP-004 currently ends at unauthenticated reachability and does not enter the states below.

## Connection and pairing transitions

| From → To | Preconditions and evidence | Responsible component / persistence | Failure and retry | Sensitive operations? |
|---|---|---|---|---|
| None → CandidateObserved | Bounded DNS-SD record or user-entered/QR endpoint; treat all fields as hostile | Discovery adapter; bounded in-memory candidate, expiring monotonically | Drop malformed/expired candidate; rediscovery allowed | No |
| CandidateObserved → ReachableUntrusted | Explicit user action; bounded TCP/TLS attempt and expected protocol framing | Connection coordinator; no trust persistence | Timeout/unsupported/malformed closes socket; user may retry within limits | No |
| ReachableUntrusted → TlsPeerProven | TLS 1.3, mutual certificates, profile-valid key, DeviceId/SPKI match, proof of possession, QR pin or exact trust pin as applicable | TLS adapter + identity verifier; audit-safe result only | Missing/invalid cert, mismatch, revoked/stale state, unsupported version, exporter failure => close; no downgrade | No |
| TlsPeerProven → PairingTranscriptVerified | Fresh nonces; exact selected profile/version/roles; current-connection exporter; canonical transcript and signatures verify | Protocol verifier; pairing context is volatile and bound to connection | Any mutation/replay/noncanonical/signature failure => close and consume aggregate attempt budget | No |
| PairingTranscriptVerified → UserComparisonPending | Both UIs display same intended identity and derived SAS; user explicitly initiated | UI + pairing coordinator; monotonic five-minute attempt deadline | Mismatch/cancel/expiry/restart closes channel and clears volatile context | No |
| UserComparisonPending → BilateralConsentPending | Local user confirms; peer’s confirmation is authenticated and bound to exact pairing ID/transcript | Pairing coordinator; persist local consent event, not active trust | One-sided consent, changed transcript or lost link => abort or recover as pending; never trust | No |
| BilateralConsentPending → ConsentPending | Both confirmations are valid and refer to the same identity pair/transcript | Trust service; durable transaction | Storage failure => InDoubt or fail closed | No |
| ConsentPending → Prepared → CommitPending | Persist prepare record, then exchange authenticated idempotent prepare/commit evidence | Trust service + protocol; durable write before acknowledgment | Crash/lost acknowledgment => InDoubt; no inferred commit | No |
| CommitPending → Active | Both sides have durable commit evidence and local record is reconciled, integrity/freshness valid | Trust service; atomic local activation after verified receipt | Asymmetric evidence => InDoubt; reconcile later or explicit discard/re-pair | No until Active and peer status reconciled |
| Any pairing state → InDoubt | Crash, partial write, conflicting receipt, restore/rollback ambiguity, lost final ack | Recovery service; persist reason/evidence | Reconcile authenticated idempotent receipts or explicit discard and fresh pairing; no automatic timeout-to-Active | No |

The listed trust exchange is a state contract, not an existing wire contract. `peerlink-v1.proto` currently lacks the complete prepare/commit/reconciliation messages. A reviewed schema amendment is a prerequisite.

## Routine session and operation transitions

| From → To | Preconditions and evidence | Persistence / failure | Sensitive operations? |
|---|---|---|---|
| CandidateObserved → RoutineTlsVerified | Explicit local connection policy; TLS 1.3 mutual proof; exact trusted DeviceId/key; current trust integrity/freshness and revocation status | No 0-RTT/resumption; failure closes; stale/unavailable trust denies | No |
| RoutineTlsVerified → TrustedSession | Fresh transcript/channel binding; trust record Active and bilateral status reconciled; required policy checks pass | Session is ephemeral; persist only needed safe diagnostics | No, until per-operation check |
| TrustedSession → OperationAuthorized | Current unexpired, non-revoked, narrowly scoped grant covers this exact peer/feature/operation/resource/version | Re-read policy at final side-effect boundary; unavailable state denies | Only that operation |
| OperationAuthorized → SideEffect / Completed | Revalidate immediately before side effect; enforce idempotency/deadline and resource limits | Revocation cancels queued work and stops in-flight work at safe boundary | Only while authorization remains valid |
| Any session → Revoked/Closed | Local revoke, trust change, identity mismatch, integrity/freshness uncertainty, protocol violation, or shutdown | Immediately deny new work, close local session and invalidate state | No |

## Restart, restore and offline behavior

- Restart in a pairing state never restores UI consent or SAS confirmation as fresh. Resume only as an explicit `InDoubt` reconciliation using authenticated durable receipts; otherwise discard and re-pair.
- Restore with unknown freshness, integrity failure, missing key, key invalidation, or changed identity denies trust and grants. Do not silently replace keys or reactivate backup state.
- A local revoke is immediate on that installation. An offline peer may not learn until its next secure exchange; do not describe this as globally immediate.
- Duplicate use of the same copied key may be indistinguishable. Surface only evidence-backed conflict; multiple network addresses alone do not establish cloning.

## Invariants

1. No pairing or trust transition is triggered solely by discovery, QR parsing, endpoint entry, TLS completion, or capability negotiation.
2. Any error before durable and reconciled Active leaves the peer non-authorizing.
3. Pending, in-doubt, revoked, corrupt, stale or unverifiable records deny sensitive work.
4. Authorization is checked at the side effect, even for an already established session.
5. Every transition is bounded, cancellable and has explicit cleanup; no failure silently falls back to weaker security.

## Related

[Normative profile](PL-SEC-002-normative-security-profile.md), [verification plan](PL-SEC-002-security-verification-plan.md), [identity and pairing](../connectivity/identity-and-pairing.md), [schema](../connectivity/peerlink-v1.proto).

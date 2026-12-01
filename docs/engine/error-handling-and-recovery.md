# Error handling and recovery

## Taxonomy

| Class | Examples | Retry? / action |
|---|---|---|
| Domain/state | invalid transition, missing grant | No automatic retry; reject command and preserve state |
| User decision | pairing declined, destination cancelled | No; terminal/cancelled outcome |
| Transient network | timeout, reset, interface loss | Bounded retry/reconnect if operation permits |
| Permanent network | unreachable network, refused port after policy budget | Stop attempt; retain trust and explain status |
| Authentication/security | unknown key, signature mismatch, replay, downgrade | Never retry as trusted; close and record safe security event |
| Protocol/input | invalid frame/schema, oversized payload | Reject peer input; rate-limit and close according to severity |
| Storage | busy, disk full, migration/corruption | Retry only transient busy; preserve/quarantine recoverable partials |
| Platform permission | key/filesystem/clipboard denied | Degrade relevant capability; request user-mediated permission |
| Resource | queue full, session limit | Backpressure/reject explicitly; do not allocate without bound |
| Defect | invariant violation, unexpected panic | Report correlation ID, contain task/process boundary; no blind retry |

## Propagation and presentation

Infrastructure errors map once at service boundary into stable engine error codes plus diagnostic source. UI maps codes to understandable localized messages and available user actions. Peer-controlled strings are treated as data and escaped. Logs include operation/correlation IDs and safe categories, never private key material, pairing secret, content or unrestricted filesystem path.

## Retry and cleanup

Retries are limited by both attempt count and elapsed budget, exponentially backed off with jitter, and cancelled on user cancel, revocation or shutdown. Authentication/protocol-integrity errors are not retryable within the same session. Connection recovery creates a new authenticated session. Transfer retry first reconciles durable transfer ID/content digest/offset; if correctness cannot be established, restart into a new safe partial file or require user action. Cleanup uses RAII/async drop-safe ownership where possible plus explicit close/checkpoint; partial output is deleted or quarantined according to policy, never silently published.

Every error path must release sockets, task permits, file handles and temporary key material. Durable state transitions happen transactionally before a success/progress event claims they are committed.

## Related

[Concurrency](concurrency-and-lifecycle.md), [observability](../engineering/observability-and-diagnostics.md), [security](../security/security-architecture.md).

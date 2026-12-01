# File transfer

## Lifecycle and authorization

Transfer is a durable task: queued → metadata/approval → transferring → verifying → completed, paused, cancelled or failed. Sender supplies a generated transfer ID, safe display name, declared size, content digest algorithm/value, media type if needed and chunk plan; receiver treats all metadata as untrusted. Receiving requires feature permission and destination authorization. Never expose arbitrary remote paths. User may configure a destination, but conflict behavior is explicit and no overwrite occurs without choice/policy.

## Streaming, integrity and storage

Stream from source to network and network to partial destination with bounded buffers. Default chunk size/max from protocol negotiation (proposed ≤256 KiB). Track per-chunk offsets and optional chunk digests; final whole-file digest and byte count are mandatory before atomic rename/publication. Sanitize file names, reject traversal/reserved names, enforce free-space/quota limits and safe symlink behavior. Metadata records no private content. Partial files remain in app-private staging until verification; cleanup or quarantine policy is visible and bounded.

## Resume, cancel, retry and duplicates

On interruption, persist acknowledged durable offset and digest checkpoints. Resume only after a new authenticated session reconciles transfer ID, source content identity, expected digest/size, destination partial state and offset. Receiver truncates unverified tail. If either peer cannot prove matching state, restart safely from zero or request user decision. Completed transfer metadata follows the 30-day history retention policy; short-lived replay/idempotency tombstones may outlive visible history only for a documented bounded protocol window and contain no file bytes. Cancellation stops reads/writes, closes streams and safely deletes partial data or retains only a clearly marked recoverable partial until the configured cleanup window.

## Measurable acceptance

- Transfers work both Windows→Android and Android→Windows without internet.
- Test file size exceeds available RAM while process memory remains within a pre-approved fixed budget independent of total file size.
- Inject disconnect at multiple offsets; successful resume yields byte-identical digest; unsafe state restarts/fails visibly.
- Corrupt/reorder/replay chunks; no corrupted output is published.
- Cancel at any phase releases handles and produces correct terminal status.
- Existing destination is unchanged absent explicit replace approval.
- Disk full, permission loss, peer disappearance and process restart preserve a truthful status and no partial-as-complete result.

## Related

[Protocol](communication-protocol.md), [storage](../security/data-and-storage-architecture.md), [FR-010–013](../foundation/functional-requirements.md).

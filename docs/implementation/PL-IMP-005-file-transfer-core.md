# PL-IMP-005 — File Transfer Core Foundation

**Status:** Core foundation implemented in `peerlink-engine::file_transfer`; no production transport, identity, trust, or authorization adapter exists. This is not production-ready file sharing.

## Architecture and public interfaces

The capability lives in the existing engine crate; no new crate was introduced.

- `TransferId`, `TransferOffer`, `TransferProgress`, and `TransferState` model the transfer domain and lifecycle.
- `ChunkTransport` is the bounded message transport port. `send_file` and `receive_file` orchestrate streaming without depending on TCP.
- `TransferAuthorizer` is required by send, receive staging, and destination publication. Implementations must bind checks to a current authenticated peer, user consent and destination grant; this milestone supplies only a test allow-policy.
- `ReceiveStore` owns an application-selected receive root, private `.peerlink-staging` directory, two-slot durable checkpoint manifests, recovery validation, cancellation cleanup, and final publication. Publication records an in-progress checkpoint so a retry can reconcile a previously created destination link.
- `InMemoryTransport` is a deterministic test adapter with bounded channels and delay/drop/duplicate/corrupt/failure injection. It is not registered as a production adapter.

This engine module is not exposed through the host engine facade. Future composition must require an authenticated session, an explicit receive/send operation authorization, and a user-approved destination before invoking it. Authorization is checked before send/receive work, before each chunk operation, and again immediately before publication. No production authorizer or temporary authentication was added. The current application entry point must not route discovered candidates or the unauthenticated PL-IMP-004 probe into this module.

## Lifecycle

Allowed transitions in `TransferProgress`: `Queued → Preparing → Transferring → Completed`, with `Transferring ↔ Paused` available for controlled recovery and active states able to end as `Failed` or `Cancelled`. Terminal states cannot reactivate. Receive sessions resume only after validating the newest checksummed manifest and re-hashing the staged prefix; the resumed session is active only after that validation succeeds.

At PL-IMP-005, receive state was durable only through staging manifests. PL-IMP-007 adds the SQLite `TransferManager` for task history, checkpoints, startup recovery, and retention; PL-IMP-008 wires that manager into `Engine::start` and supervises maintenance. Completed/cancelled manifests are removed. Manifest checksum detects accidental damage, not a malicious local editor or rollback.

## Chunks and integrity

- Each offer is validated before file creation. Chunk size is `1..=256 KiB`, matching the existing protocol ceiling. File size is capped at 100 GiB.
- Sender reads incrementally and receiver writes each chunk sequentially; neither loads the complete file in memory. Receive progress is bounded by one chunk plus a fixed 32 KiB recovery/hash buffer. In-memory channel capacity is configured in the adapter and hard-capped at 64 packets.
- Offsets must exactly match the next expected offset; chunk lengths must match the configured boundary, and each chunk has SHA-256. Missing, duplicate, overlapping, reordered, oversized, empty or corrupted chunks are rejected.
- A streaming whole-file SHA-256 must match before publication. The receiver sends a completion acknowledgment only after commit. A lost final acknowledgment can leave sender status uncertain; an identical transfer ID cannot overwrite a completed destination.
- Hash correctness establishes byte integrity against the declared digest, not who sent the data, whether the peer is trusted, or whether metadata is truthful.

## Filesystem and recovery

Remote display names are treated as simple sanitized names, never paths. Path separators, traversal components, controls, Windows reserved device names, non-portable punctuation, non-ASCII characters and overlong names are rejected. Staging remains under the chosen root in `.peerlink-staging`; symlink roots are rejected. The final file is created with a same-volume hard link, which fails if the destination already exists, then the staged name is removed. This gives create-if-absent behavior on supporting filesystems; if hard links are unsupported, commit fails safely. The caller can explicitly retry a destination conflict using a different safe name. It never overwrites.

Every accepted chunk is flushed to the staging file before the checkpoint advances. Manifests are checksummed, written to a temporary file and synced, and alternate between two slots so a valid previous checkpoint remains if updating the other slot fails. Resume chooses the newest valid manifest, verifies staged bytes through its committed offset, and truncates uncheckpointed tail bytes. Before publication a `Publishing` manifest is saved. A later receive attempt validates authorization and, if the destination exists, its regular-file type, size, and digest before reconciling completion and cleaning the stage; an absent target returns to transfer recovery. PL-IMP-006 adds local Windows NTFS integration coverage for same-volume linking and simulated interruption after link creation. This does **not** claim power-loss durability across every Windows/Android filesystem or directory metadata behavior; physical crash and other-platform tests are still needed. Disk-full and storage errors return safe typed categories. Cancel removes staging and manifests; interrupted data is retained for explicit resume, with abandoned-staging retention cleanup still to be integrated.

## Failures and current boundaries

Typed failures cover invalid metadata, unsafe name, limits, malformed/out-of-order chunks, integrity mismatch, destination collision, corrupt manifest/stage, cancellation, storage failure, transport close/failure, and random ID failure. Unsafe data is never published as complete. An authorization or authentication service is not implemented here; composition must enforce both before any send, write or final publication.

## Validation strategy

Tests in this core module use temporary directories and deterministic byte fixtures, running the actual sender, test transport, generated protocol chunk limit, and receiver/store. They cover successful chunked transfer, observable final bytes, traversal and name rejection, destination non-overwrite, interrupted pause/resume and prefix rehash, manifest/staged corruption, duplicate/missing/reordered/corrupt chunks, final digest mismatch, transport failure, authorization denial, cancellation cleanup, empty files, concurrent transfers, state transition rejection, and size/chunk limits. PL-IMP-006 is a separate follow-up that adds public-API integration tests; those results are not part of this PL-IMP-005 core commit. Further needed tests include real storage-full injection, process/power-loss tests on supported filesystems, other-platform hard-link behavior, and Android runtime.

PL-IMP-006 is a follow-up verification milestone and is not included in this core commit.

## Related

[Product transfer requirements](../connectivity/file-transfer.md), [wire schema](../connectivity/peerlink-v1.proto), [storage policy](../security/data-and-storage-architecture.md), [transport abstraction ADR-012](../decisions/ADR-012-transport-abstraction.md), [connectivity security design review](../security/connectivity-security-design-review.md).

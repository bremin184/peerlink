# PL-IMP-006 — File Transfer Integration and Verification

**Date:** 2026-12-08

**Status:** Core integration verified on local Windows; production integration and security acceptance remain open.

## Scope and boundary

PL-IMP-006 integrates tests around the actual `peerlink-engine::file_transfer` implementation and the actual generated `peerlink-protocol` chunk ceiling. No production transport, host-facade route, pairing, authentication, trust, or file-transfer UI was added. The test-only channel adapter exercises the engine APIs; it is not an implementation of the wire transport.

`TransferAuthorizer` remains a required composition boundary. A future production caller must supply an authenticated peer identity and live session binding, user-approved send/receive consent, an explicit destination grant, and a policy for limits and automatic acceptance. It must recheck authorization for resume, each receive operation/chunk, and publication immediately before the filesystem side effect. Session loss must prevent continuation until fresh authorization. Local cancellation stays available. Discovered candidates and the PL-IMP-004 unauthenticated TCP probe must never authorize or route into file transfer. No production authorizer exists; PL-SEC-002 independent review remains a gate and PL-SEC-001 remains open.

## Implementation and integration evidence

The integration suite uses the public engine sender/receiver/store and generated protocol limit. It covers exact-byte transfer across a chunk boundary, empty files, interrupted receive and checkpoint-slot fallback, re-hashing and truncation of staged data, resume denial after authorization revocation, reordered/duplicate/missing chunks, hash mismatch, unsafe names, cancellation, destination collision without overwrite, unavailable storage, concurrent transfers, and interrupted publication recovery.

Publication now writes a `Publishing` manifest checkpoint before linking the staged file to its destination. On a later receive attempt, the engine checks authorization and validates that an existing regular destination has the expected size and whole-file digest before treating publication as completed and cleaning staging. If the destination is absent, it resumes from the durable staged checkpoint. A non-file or mismatched destination fails closed. The integration test simulates interruption after the hard link by constructing a valid Publishing checkpoint and same-volume link; this is deterministic fault injection, not a physical power-loss or process-kill test.

## Local Windows filesystem validation

- Environment: Windows host, repository workspace on `C:\`; `[System.IO.DriveInfo]::new('C:\').DriveFormat` returned `NTFS` on 2026-12-08.
- Actual workspace tests exercised same-volume hard-link publication, destination collision behavior, staged cleanup, recovery cleanup, and preservation of an existing destination. All passed.
- This is evidence for this local NTFS volume and runtime only. It is not Windows client matrix, Android runtime, removable/network filesystem, antivirus contention, disk-full, or power-loss durability evidence.
- `Get-Volume` and `fsutil fsinfo volumeinfo C:` were denied by host policy; the .NET DriveInfo query supplied the filesystem identification instead.

## Validation results

Commands run on 2026-12-08:

```powershell
$env:CARGO_PROFILE_TEST_DEBUG='0'; $env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; cargo test --offline --workspace --no-fail-fast -j 1
cargo fmt --all
cargo fmt --all -- --check
python tools/check_doc_links.py
git diff --check
```

- Workspace tests: passed; 60 tests total (6 core, 1 crypto provider, 33 engine unit, 10 engine integration, 7 protocol unit, 3 protocol fixtures); doc tests passed with zero tests. The pinned vendored protoc was used through the workspace build.
- Formatting and link checks passed. `git diff --check` passed; Git emitted line-ending notices for existing modified files.
- `cargo clippy --offline --workspace --all-targets --all-features -- -D warnings`: passed.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --workspace --all-features --no-deps`: passed.

## Storage, schema, and retention recommendation

No SQLite dependency or persistence integration was added. The existing owner policy in `docs/security/data-and-storage-architecture.md` is the source of retention defaults: transfer history 30 days, diagnostics 7 days, cleanup at startup and at least daily, clearing history removes app-owned rows and transfer staging but never completed destination files.

For future SQLite integration, use the existing logical `transfer_tasks` and `transfer_checkpoints` tables rather than duplicate schemas. Persist task ID, direction, optional peer device reference (nullable until authenticated identity exists), safe display name, byte size, digest algorithm/value, state, destination-grant reference, timestamps, and safe error code. Checkpoints persist bounded staging reference, durable offset, checkpoint digest/generation and update time; enforce offset ≤ size transactionally. Use numbered, checksummed, transactional schema migrations. Do not store file bytes, private key material, unrestricted source paths, session secrets, or full endpoint addresses. Delete expired transfer metadata and abandoned staging together; clearing history must not delete user destination files. Any deduplication tombstone window remains deferred until a bounded protocol retry window is defined.

## Acceptance and remaining work

**Recommendation: ACCEPT WITH EXPLICIT LIMITATIONS for the integration/core milestone only.** Workspace integration and local NTFS behavior are demonstrated. This does not mean production file sharing is accepted or PL-IMP-005/PL-IMP-006 is ready for release. Independent security review, production transport/authenticated composition, Android runtime, additional filesystem crash testing, and UI/storage integration remain outstanding. PL-SEC-001 remains open.

Related: [PL-IMP-005 core](PL-IMP-005-file-transfer-core.md), [storage policy](../security/data-and-storage-architecture.md), [connectivity security design review](../security/connectivity-security-design-review.md).

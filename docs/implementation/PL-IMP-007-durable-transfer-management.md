# PL-IMP-007 — Durable Transfer Management and Retention

**Date:** 2026-12-08

**Status:** Durable transfer-manager service implemented and validated in the Rust workspace. Its engine ownership and lifecycle integration are handled by a separate PL-IMP-008 milestone.

## Repository findings and architecture addition

The repository already accepts SQLite for app-private metadata (ADR-021) and defines the logical `transfer_tasks`, `transfer_checkpoints`, and `schema_migrations` records. Inspection found no SQLite crate, database service, or migration runner in the Rust workspace. The smallest necessary addition was a private synchronous SQLite repository inside the existing `peerlink-engine` crate. It adds only transfer lifecycle tables plus a transfer-maintenance timestamp; it does not duplicate identity, trust, grants, or connection-history persistence.

The implementation pins `rusqlite` 0.41.1 with bundled SQLite 3.54.1 through `libsqlite3-sys` 0.39.1. This resolves RUSTSEC-2026-0459, which affects the previous bundled SQLite version. Because `rusqlite` 0.41.1 requires Rust 1.89, the `peerlink-engine` package now declares Rust 1.89; the other workspace crates retain the Rust 1.85 floor. The pinned Rust 1.100.1 toolchain satisfies the engine requirement. The migration ledger stores a SHA-256 checksum of the migration SQL and applies the initial schema transactionally. The first database migration is fresh v1 creation; a pre-migration backup is not made because no prior PeerLink transfer database schema existed. Any later forward migration must follow the existing backup policy.

At PL-IMP-007, `TransferManager::open(database_path, receive_root)` was host-owned. PL-IMP-008 supersedes that lifecycle status: the host supplies both app-private paths through `EngineStorageConfig`; `PeerLinkEngine::start` opens the manager before readiness; and an engine-owned supervisor calls `maintenance_if_due` at a configured cadence no longer than 24 hours.

## Persistent model and service API

SQLite persists transfer ID, direction, optional peer DeviceId, safe display filename, byte size, SHA-256, lifecycle state, optional destination-grant reference, created/updated/finished timestamps, and safe error category. Checkpoints persist durable offset, a fixed relative staging reference, prefix digest, manifest state, and update time. SQL triggers enforce checkpoint offset ≤ task size, including updates. Task and checkpoint changes use transactions.

The manager exposes receive creation, durable chunk acceptance, checkpoint updates, pause/resume, publication, cancellation, record lookup, and filtered history queries. It also records outgoing task metadata without storing a source path or starting network activity. History supports recent, active, interrupted, completed, failed, and cancelled views; pagination is capped at 500 rows and ordered by update time descending then transfer ID ascending.

No file bytes, absolute source/destination paths, private keys, session secrets, or endpoints are stored. `staging_ref` is a canonical generated relative name derived from the transfer ID; it is validated against the expected value before cleanup. A production transfer must still supply a real `TransferAuthorizer`; no fake session or authorizer was introduced. Discovered candidates and the unauthenticated PL-IMP-004 probe remain outside this service.

## Restart reconciliation

| Database state at startup | Recovery action |
|---|---|
| Queued / Preparing / Transferring | Validate manifest checksum and staged prefix. If valid and consistent with immutable task metadata, mark Paused and repair the DB checkpoint from filesystem evidence. If missing/corrupt/mismatched, mark Failed with a safe code and do not offer resume. |
| Paused | Revalidate the manifest and prefix. Keep it interrupted if valid; mark Failed if evidence is missing or invalid. A fresh `TransferAuthorizer` check is required when the caller later resumes. |
| Publishing | First verify the destination is a regular file with expected size and SHA-256. A match reconciles to Completed. A conflicting existing destination fails safely. If the target is absent, valid staged evidence returns to Paused; absent or corrupt evidence fails safely. |
| Completed / Failed / Cancelled | Preserve terminal metadata until retention or clear-history. Completed destination files are never removed. |

The DB checkpoint may lag a manifest if SQLite failed after the staging write. A valid manifest and staged prefix are used to repair the DB checkpoint; the DB is not treated as proof of file contents. If immutable task metadata disagrees with the manifest, the task is failed and staging is preserved for later cleanup. Publishing reconciliation also handles a crash after the destination was created and manifests were removed but before the DB completion transaction.

## History, retention, and cleanup

- Transfer-history retention is 30 days, measured from completion for terminal tasks and creation for unfinished/interrupted tasks. Diagnostic retention remains 7 days in the separate diagnostics policy; this service does not own diagnostic logs.
- Startup cleanup runs from `open`. `maintenance_if_due(now_epoch_seconds)` enforces a 24-hour cadence when the host invokes it. A cleanup failure does not advance the cleanup timestamp, so the host can retry.
- Expired inactive records and their validated app-private staging/checkpoints are deleted. Active Queued, Preparing, Transferring, and Publishing tasks are protected. Paused tasks are interrupted, not active, and expire after the established history window. A completed task left with staging because the OS temporarily locked cleanup retains its safe cleanup error and checkpoint; daily cleanup retries it without blocking startup or touching the destination.
- Abandoned staging with no task record is removed only when its filesystem modification time is older than 30 days. Only direct-child names derived from valid transfer IDs are considered. Removal is non-recursive and idempotent; locked/inaccessible entries are counted as failures and retried later.
- Clearing history removes terminal/interrupted task metadata and its validated partial stage. It never deletes a completed destination. Active tasks remain. Cleanup returns counts and safe failure totals; per-task cleanup failures are tagged with a safe error code when a task record exists.
- No deduplication tombstone window was added.

## Security and scope limits

This is a host-callable lifecycle service, not a production transfer feature. It provides no pairing, authentication, trust, transport, authorization policy, UI, source-file tracking, or automatic acceptance. The app host is responsible for constructing the authenticated-session-bound authorizer and destination grant before transfer actions. The service is synchronous and serializes DB work with a mutex; hosts should keep blocking database/filesystem operations off latency-sensitive async executor threads. Concurrent database writes are serialized; tests cover parallel task insertion, not simultaneous sessions for one transfer ID. Hosts should avoid opening two live receive sessions for the same transfer ID.

SQLite metadata and filesystem publication cannot share one atomic transaction. The Publishing state and restart reconciliation address the crash gap by checking filesystem evidence. They do not claim power-loss durability on every platform/filesystem. Android runtime, cross-platform SQLite/filesystem verification, backup restoration, and production host startup/shutdown wiring remain future validation.

PL-SEC-001 and the independent security review remain open. This milestone did not route discovery or unauthenticated connectivity into file transfer.

## Historical baseline validation

Commands run on 2026-12-08 from the repository root:

```powershell
$env:CARGO_PROFILE_TEST_DEBUG='0'; $env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; cargo test --offline --workspace --no-fail-fast -j 1
$env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; cargo clippy --offline --workspace --all-targets --all-features -- -D warnings
$env:RUSTDOCFLAGS='-D warnings'; cargo doc --offline --workspace --all-features --no-deps
cargo fmt --all -- --check
python tools/check_doc_links.py
git diff --check
```

These results are from the initial PL-IMP-007 implementation with `rusqlite` 0.37.0 and `libsqlite3-sys` 0.35.0; they do not validate the security-remediated dependency tree. All workspace tests passed (78 total: core 6, crypto provider 1, engine unit 51, engine integration 10, protocol unit 7, protocol fixtures 3; doctest targets passed with zero tests). Strict all-target/all-feature Clippy and warning-free Rust docs passed. Formatting, local Markdown/protocol-schema links, and `git diff --check` passed. Git emitted line-ending notices for already modified files.

The 18 new management tests use temporary on-disk SQLite databases and filesystem roots. They cover migrations/checksum and transaction failure, task/checkpoint updates, restart recovery including SQLite failure with manifest repair, Publishing reconciliation and cleanup retry, corrupt/inconsistent metadata, filters/pagination, 30-day retention, clear-history destination preservation, orphan cleanup, active protection, concurrent inserts, authorization denial, and filesystem cleanup failures. The baseline workspace tests ran on local Windows with the existing pinned vendored protoc outside the restricted sandbox. Android runtime and real power-loss tests were not run in that baseline validation; the security-remediation validation is tracked separately.

Related: [PL-IMP-005 core](PL-IMP-005-file-transfer-core.md), [storage architecture](../security/data-and-storage-architecture.md), [ADR-021](../decisions/ADR-021-persistence.md), [engine lifecycle](../engine/concurrency-and-lifecycle.md).

## Follow-on work

PL-IMP-008 adds engine startup, readiness, maintenance and shutdown ownership. Host-level history/recovery UX remains future work. Keep production transfer gated on an authenticated-session-bound authorizer and completed independent security review.

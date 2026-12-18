# PL-IMP-008 — Engine Lifecycle Integration for Durable Transfer Management

**Date:** 2026-12-08
**Status:** Implemented and locally validated on Windows. No commit was created.

## Scope and preserved boundaries

PL-IMP-008 composes the PL-IMP-007 `TransferManager` into `PeerLinkEngine::start` and shutdown. It does not expose transfer operations through `EngineHandle`, add production transfer networking, or route discovered/unauthenticated candidates into transfer code. It adds no pairing, TLS, identity verification, trust, authenticated sessions, or authorization shortcut. Production transfer remains unavailable pending a real authenticated-session-bound `TransferAuthorizer` and independent security review; PL-SEC-001 remains open.

This work was applied on branch `feat/pl-imp-004-local-discovery-transport`, initially at `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`. The repository already contained work for PL-IMP-004, PL-SEC-002, PL-IMP-005, PL-IMP-006 and PL-IMP-007. This task preserved those edits and did not commit, push, merge, rebase, switch branches, reset, clean or discard files. The primary overlapping files are `engine/crates/peerlink-engine/src/lib.rs`, `engine/crates/peerlink-engine/Cargo.toml`, `engine/crates/peerlink-engine/src/bin/peerlink-dev.rs`, `engine/crates/peerlink-engine/src/transfer_management.rs`, and the lifecycle/storage documentation. The uncommitted docs and platform discovery edits belonging to earlier tasks remain outside this task's logical scope.

## Configuration ownership

The host/platform adapter selects two app-private paths in `EngineStorageConfig`: the SQLite database file and receive-staging root. The engine does not derive platform paths or fall back to a user-visible Downloads location. The `peerlink-dev` harness uses the platform data directory (`LOCALAPPDATA` on Windows; `XDG_DATA_HOME` or `$HOME/.local/share` on Linux; `$HOME/Library/Application Support` on macOS), under `PeerLink`, with separate metadata and staging locations. Product hosts must supply their own platform-correct private paths.

`EngineConfig::validate` rejects absent or malformed paths and invalid maintenance schedules before creating the worker. A path that passes syntactic validation can still fail at filesystem/SQLite open; that failure returns the safe `StorageInitializationFailed` error. It does not expose raw paths or SQLite diagnostics, does not create an in-memory substitute, and does not return a ready handle.

## Startup and readiness

The engine worker opens exactly one `TransferManager` before constructing the Tokio runtime and before sending its readiness result. `TransferManager::open` opens the database, enables foreign keys and WAL, applies/verifies the checksummed migration, reconciles interrupted transfer state, and runs startup retention/staging cleanup. Database, migration, staging-root, and recovery failures fail startup. Non-fatal cleanup failures are retained as startup-degraded state and retried; they do not erase task metadata or completed destinations.

After successful manager initialization, the engine owns it in an `Arc` for the actor and maintenance supervisor. The initial snapshot reports `capabilities.transfer_store = true`; `capabilities.persistent_store` remains false because general identity/trust persistence is not implemented. Discovery, identity provider, authenticated transport, trust, and secure sessions remain unavailable. `transfer_maintenance_degraded` separately reports failed cleanup, and lifecycle events report failure/recovery/timeout without exposing sensitive underlying error strings.

## Maintenance supervision

`MaintenanceSchedule` defaults to a 12-hour cadence and 5-minute retry delay. Validation caps the interval at 24 hours and requires a positive retry delay no longer than the interval. `TransferManager::open` performs startup cleanup; the engine supervisor then waits for the configured interval before its first periodic `maintenance_if_due` call. If startup cleanup failed, the first retry uses the shorter retry delay. Each execution runs in `tokio::task::spawn_blocking`; one supervisor awaits each call before scheduling the next, so calls do not overlap and SQLite/filesystem work does not run on the Tokio executor thread.

Successful cleanup schedules the normal interval. A cleanup report with failures, manager error, or task join failure marks maintenance degraded and schedules a retry. `maintenance_if_due` does not advance its timestamp when cleanup fails, so retries remain effective. A successful later call clears the degraded snapshot flag and emits a recovery event. No extra runtime or dedicated permanent maintenance thread is added.

## Shutdown and resource ownership

The actor processes shutdown after earlier queued commands, marks itself shutting down, emits `ShutdownStarted`, signals the supervisor and waits up to `shutdown_timeout` for the supervisor. When maintenance finishes, the supervisor exits and releases its manager reference; the actor then stops and the worker shuts down its runtime. Durable transfer checkpoints are left to the manager's existing state model; shutdown does not mark work Completed, and cleanup never removes completed destination files.

If synchronous blocking maintenance does not finish by the deadline, the engine aborts the async supervisor and returns `TransferMaintenanceShutdownTimedOut`, with a timeout event and degraded final snapshot. Rust cannot cancel an already-running `spawn_blocking` closure; it may finish after the engine actor stops and retains its manager `Arc` until then. Runtime shutdown has its own configured bound. Restart invokes the existing recovery routine. The timeout therefore reports incomplete shutdown honestly and does not promise immediate release of a blocked operating-system call.

## Tests added

Engine API and manager tests cover required storage validation; storage open/migration/recovery failures before readiness; startup recovery before ready; manager ownership and reopen; completed-destination preservation; startup cleanup failure and retry; deterministic supervisor retry/non-overlap; cancellation while blocking work is in progress; and bounded actor shutdown timeout. Existing transfer-management tests cover interrupted-transfer recovery, cleanup retry, and database reopening. There is no new engine transfer command, so no new authorization route exists.

## Validation record

An initial focused engine test run exposed a test setup error: the shutdown-timeout case waited for maintenance scheduled 24 hours in the future. Its test schedule now uses a 1 ms first interval. The actor also avoids a redundant second wait after its explicit shutdown deadline. One relink attempt hit Windows `LNK1104`; retrying with a fresh Cargo profile output succeeded. No generated artifacts were deleted.

Final validation was run on 2026-12-08 from the repository root:

```powershell
$env:CARGO_PROFILE_TEST_DEBUG='0'; $env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; cargo test --offline --workspace --no-fail-fast -j 1
$env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; cargo clippy --offline --workspace --all-targets --all-features -- -D warnings
$env:CARGO_PROFILE_DEV_DEBUG='0'; $env:CARGO_INCREMENTAL='0'; $env:RUSTDOCFLAGS='-D warnings'; cargo doc --offline --workspace --all-features --no-deps
cargo fmt --all -- --check
python tools/check_doc_links.py
git diff --check
```

Results: all 87 workspace tests passed (core 6, crypto provider 1, engine unit 60, engine integration 10, protocol unit 7, protocol fixtures 3); doc-test targets completed with zero tests. Strict all-target/all-feature Clippy passed with warnings denied. Rust documentation generated with warnings denied. Formatting and local Markdown/protocol-schema link checks passed. `git diff --check` passed; Git printed existing LF-to-CRLF working-copy notices. These checks used the repository's pinned vendored compiler and offline dependencies on local Windows.

Android runtime, Windows–Android LAN interoperability, remote CI, and power-loss durability are not claimed by this task. These remain separate validation/security work.

## Change inventory and proposed commit boundaries

Working-tree inventory at task start showed:

- PL-IMP-004: local discovery/network harness, Android Kotlin proof of concept and validation documentation.
- PL-SEC-002: normative security/interoperability documentation and related review package.
- PL-IMP-005/006/007: transfer core, manager, SQLite dependencies, tests and reports.
- PL-IMP-008: engine lifecycle, configuration and harness integration, lifecycle/storage docs and this report.
- Earlier diagnostics/audit findings: separate untracked reports and reconciliation records.

Suggested logical commits for owner review (not created): PL-IMP-004 discovery/validation; PL-SEC-002 security documents; PL-IMP-005/006 transfer core and integration; PL-IMP-007 durable manager; PL-IMP-008 engine ownership/lifecycle. `lib.rs` and several docs contain cross-phase changes and should be split by reviewed hunks if these boundaries are used. Do not stage or commit this mixed worktree wholesale.

## Current recommendation

**Recommendation: ACCEPT for the engine-lifecycle integration scope, with explicit platform/security limitations.** Local workspace validation is green and the engine now owns the manager through startup, readiness, maintenance and shutdown. Android runtime, Windows–Android LAN interoperability, remote CI, and power-loss durability were not run. Production transfer and security acceptance remain out of scope; PL-SEC-001 remains open.

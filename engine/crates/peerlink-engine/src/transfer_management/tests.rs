#![allow(clippy::expect_used)]

use super::*;
use crate::file_transfer::TransferOperation;
use tempfile::TempDir;

struct Allow;
impl TransferAuthorizer for Allow {
    fn authorize(&self, _: &TransferOffer, _: TransferOperation) -> Result<(), TransferError> {
        Ok(())
    }
}

fn setup() -> (TempDir, TransferManager) {
    let temp = tempfile::tempdir().expect("temporary root");
    let manager = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("manager opens");
    (temp, manager)
}

fn offer(id: u8, data: &[u8], name: &str) -> TransferOffer {
    TransferOffer {
        id: TransferId::from_bytes([id; 16]),
        display_name: name.into(),
        size: data.len() as u64,
        chunk_size: 4,
        sha256: Sha256::digest(data).into(),
    }
}

#[test]
fn migration_and_task_checkpoint_roundtrip() {
    let (_temp, manager) = setup();
    let data = b"abcdefgh";
    let transfer = offer(1, data, "safe.bin");
    let mut session = manager
        .begin_receive(&transfer, Some("device-1"), Some("grant-1"), &Allow)
        .expect("begin");
    assert_eq!(
        manager
            .get(transfer.id)
            .expect("query")
            .expect("record")
            .state,
        TransferState::Transferring
    );
    manager
        .accept_chunk(
            &mut session,
            0,
            &data[..4],
            Sha256::digest(&data[..4]).into(),
        )
        .expect("checkpoint first");
    assert_eq!(
        manager
            .read_checkpoint(transfer.id)
            .expect("checkpoint")
            .expect("row")
            .1,
        4
    );
    manager.cancel_receive(&mut session).expect("cancel");
    assert_eq!(
        manager
            .get(transfer.id)
            .expect("query")
            .expect("record")
            .state,
        TransferState::Cancelled
    );
}

#[test]
fn database_reopens_and_interrupted_transfer_becomes_paused() {
    let (temp, manager) = setup();
    let transfer = offer(2, b"abcdefgh", "restart.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    manager
        .accept_chunk(&mut session, 0, b"abcd", Sha256::digest(b"abcd").into())
        .expect("chunk");
    drop(session);
    drop(manager);
    let reopened = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("recover startup");
    let record = reopened.get(transfer.id).expect("query").expect("record");
    assert_eq!(record.state, TransferState::Paused);
    assert_eq!(
        reopened
            .read_checkpoint(transfer.id)
            .expect("cp")
            .expect("cp row")
            .1,
        4
    );
}

#[test]
fn publishing_recovery_uses_matching_destination_even_if_manifest_was_removed() {
    let (temp, manager) = setup();
    let data = b"done";
    let transfer = offer(3, data, "published.bin");
    let session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    let stage = temp
        .path()
        .join("receive/.peerlink-staging/03030303030303030303030303030303.part");
    std::fs::remove_file(&stage).expect("simulate stage cleanup");
    std::fs::write(temp.path().join("receive/published.bin"), data)
        .expect("simulate published destination");
    manager
        .set_state(transfer.id, TransferState::Publishing, None)
        .expect("publishing db state");
    drop(session);
    drop(manager);
    let reopened = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("recover");
    assert_eq!(
        reopened.get(transfer.id).expect("get").expect("task").state,
        TransferState::Completed
    );
    assert_eq!(
        std::fs::read(temp.path().join("receive/published.bin")).expect("destination"),
        data
    );
}

#[test]
fn history_filters_and_pagination_have_stable_order() {
    let (_temp, manager) = setup();
    for id in 10..13 {
        manager
            .create_send_task(&offer(id, b"x", "send.bin"), None)
            .expect("create");
    }
    let all = manager.list(HistoryFilter::Recent, 2, 0).expect("page");
    assert_eq!(all.len(), 2);
    assert!(all[0].updated_at >= all[1].updated_at);
    let next = manager.list(HistoryFilter::Recent, 2, 2).expect("next");
    assert_eq!(next.len(), 1);
    assert_eq!(
        manager
            .list(HistoryFilter::Active, 10, 0)
            .expect("active")
            .len(),
        3
    );
    assert!(
        manager
            .list(HistoryFilter::Recent, MAX_PAGE_SIZE + 1, 0)
            .is_err()
    );
}

#[test]
fn history_filters_cover_interrupted_failed_and_cancelled_states() {
    let (_temp, manager) = setup();
    let interrupted = offer(30, b"data", "paused.bin");
    let mut paused = manager
        .begin_receive(&interrupted, None, None, &Allow)
        .expect("begin paused");
    manager.pause_receive(&mut paused, &Allow).expect("pause");
    let cancelled = offer(31, b"data", "cancelled.bin");
    let mut stopped = manager
        .begin_receive(&cancelled, None, None, &Allow)
        .expect("begin cancelled");
    manager.cancel_receive(&mut stopped).expect("cancel");
    struct Deny;
    impl TransferAuthorizer for Deny {
        fn authorize(&self, _: &TransferOffer, _: TransferOperation) -> Result<(), TransferError> {
            Err(TransferError::NotAuthorized)
        }
    }
    let failed = offer(32, b"", "failed.bin");
    assert!(manager.begin_receive(&failed, None, None, &Deny).is_err());
    assert_eq!(
        manager
            .list(HistoryFilter::Interrupted, 10, 0)
            .expect("interrupted")
            .len(),
        1
    );
    assert_eq!(
        manager
            .list(HistoryFilter::Cancelled, 10, 0)
            .expect("cancelled")
            .len(),
        1
    );
    assert_eq!(
        manager
            .list(HistoryFilter::Failed, 10, 0)
            .expect("failed")
            .len(),
        1
    );
}

#[test]
fn retention_and_clear_history_remove_metadata_but_keep_completed_files() {
    let (temp, manager) = setup();
    let transfer = offer(4, b"", "empty.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    manager
        .commit_receive(&mut session, &Allow)
        .expect("commit empty");
    assert_eq!(
        manager
            .list(HistoryFilter::Completed, 10, 0)
            .expect("completed query")
            .len(),
        1
    );
    std::fs::write(temp.path().join("receive/empty.bin"), b"user-owned").expect("fixture");
    let cutoff = now_seconds() + 1;
    {
        let connection = manager.connection.lock().expect("db");
        connection
            .execute(
                "UPDATE transfer_tasks SET created_at=?2,finished_at=?2 WHERE transfer_id=?1",
                params![transfer.id.hex(), cutoff - RETENTION_SECONDS - 1],
            )
            .expect("age task");
    }
    let report = manager.cleanup_expired(cutoff).expect("retention");
    assert_eq!(report.expired_records_removed, 1);
    assert_eq!(
        std::fs::read(temp.path().join("receive/empty.bin")).expect("destination survives"),
        b"user-owned"
    );
    assert!(manager.get(transfer.id).expect("query").is_none());
}

#[test]
fn active_tasks_are_not_expired_and_checkpoint_transaction_rolls_back() {
    let (temp, manager) = setup();
    let transfer = offer(5, b"abcdefgh", "active.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    {
        let connection = manager.connection.lock().expect("db");
        connection
            .execute(
                "UPDATE transfer_tasks SET created_at=?2 WHERE transfer_id=?1",
                params![transfer.id.hex(), now_seconds() - RETENTION_SECONDS - 1],
            )
            .expect("age");
        connection.execute_batch("CREATE TRIGGER test_abort BEFORE UPDATE ON transfer_checkpoints BEGIN SELECT RAISE(ABORT,'test'); END;").expect("trigger");
    }
    assert!(
        manager
            .accept_chunk(&mut session, 0, b"abcd", Sha256::digest(b"abcd").into())
            .is_err()
    );
    let report = manager.cleanup_expired(now_seconds()).expect("cleanup");
    assert_eq!(report.expired_records_removed, 0);
    assert_eq!(
        manager
            .get(transfer.id)
            .expect("record")
            .expect("active")
            .state,
        TransferState::Transferring
    );
    assert_eq!(
        manager
            .read_checkpoint(transfer.id)
            .expect("cp")
            .expect("cp")
            .1,
        0
    );
    {
        let connection = manager.connection.lock().expect("db");
        connection
            .execute(
                "UPDATE transfer_tasks SET created_at=?2 WHERE transfer_id=?1",
                params![transfer.id.hex(), now_seconds()],
            )
            .expect("restore age for restart check");
    }
    drop(session);
    drop(manager);
    let connection = Connection::open(temp.path().join("peerlink.sqlite")).expect("db");
    connection
        .execute_batch("DROP TRIGGER test_abort;")
        .expect("remove injected fault");
    drop(connection);
    let recovered = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("recover checkpoint from manifest");
    assert_eq!(
        recovered
            .get(transfer.id)
            .expect("task")
            .expect("row")
            .state,
        TransferState::Paused
    );
    assert_eq!(
        recovered
            .read_checkpoint(transfer.id)
            .expect("checkpoint")
            .expect("row")
            .1,
        4
    );
}

#[test]
fn corrupt_migration_checksum_stops_open_without_resetting_database() {
    let temp = tempfile::tempdir().expect("temp");
    let db = temp.path().join("store.sqlite");
    let _first =
        TransferManager::open(&db, temp.path().join("receive")).expect("initial migration");
    let connection = Connection::open(&db).expect("db");
    connection
        .execute(
            "UPDATE schema_migrations SET checksum=zeroblob(32) WHERE version=1",
            [],
        )
        .expect("corrupt checksum");
    drop(connection);
    assert!(TransferManager::open(&db, temp.path().join("receive")).is_err());
}

#[test]
fn abandoned_staging_is_removed_only_after_retention_and_repeat_cleanup_is_safe() {
    let (temp, manager) = setup();
    let stage = temp
        .path()
        .join("receive/.peerlink-staging/06060606060606060606060606060606.part");
    std::fs::write(&stage, b"orphan").expect("orphan stage");
    let cutoff = now_seconds() + RETENTION_SECONDS + 10;
    let first = manager
        .cleanup_expired(cutoff)
        .expect("cleanup aged orphan");
    assert_eq!(first.abandoned_staging_removed, 1);
    assert!(!stage.exists());
    let second = manager.cleanup_expired(cutoff).expect("repeat cleanup");
    assert_eq!(second.abandoned_staging_removed, 0);
}

#[test]
fn denied_authorization_is_recorded_as_safe_failure() {
    struct Deny;
    impl TransferAuthorizer for Deny {
        fn authorize(&self, _: &TransferOffer, _: TransferOperation) -> Result<(), TransferError> {
            Err(TransferError::NotAuthorized)
        }
    }
    let (_temp, manager) = setup();
    let transfer = offer(7, b"", "denied.bin");
    assert!(manager.begin_receive(&transfer, None, None, &Deny).is_err());
    let task = manager
        .get(transfer.id)
        .expect("query")
        .expect("failed task");
    assert_eq!(task.state, TransferState::Failed);
    assert_eq!(task.safe_error_code.as_deref(), Some("not_authorized"));
}

#[test]
fn clear_history_keeps_completed_destination_bytes() {
    let (temp, manager) = setup();
    let data = b"kept file";
    let transfer = offer(8, data, "kept.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    for (index, chunk) in data.chunks(4).enumerate() {
        manager
            .accept_chunk(
                &mut session,
                (index * 4) as u64,
                chunk,
                Sha256::digest(chunk).into(),
            )
            .expect("write stage");
    }
    manager
        .commit_receive(&mut session, &Allow)
        .expect("publish");
    let report = manager.clear_history().expect("clear history");
    assert_eq!(report.expired_records_removed, 1);
    assert_eq!(
        std::fs::read(temp.path().join("receive/kept.bin")).expect("user destination"),
        data
    );
    assert!(manager.get(transfer.id).expect("lookup").is_none());
}

#[test]
fn recovery_rejects_corrupt_staging_instead_of_offering_resume() {
    let (temp, manager) = setup();
    let transfer = offer(9, b"abcdefgh", "corrupt.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    manager
        .accept_chunk(&mut session, 0, b"abcd", Sha256::digest(b"abcd").into())
        .expect("chunk");
    drop(session);
    std::fs::write(
        temp.path()
            .join("receive/.peerlink-staging/09090909090909090909090909090909.part"),
        b"evil",
    )
    .expect("tamper local stage");
    drop(manager);
    let reopened = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("recover safely");
    let task = reopened.get(transfer.id).expect("query").expect("task");
    assert_eq!(task.state, TransferState::Failed);
    assert_eq!(
        task.safe_error_code.as_deref(),
        Some("recovery_data_invalid")
    );
}

#[test]
fn recovery_rejects_manifest_that_disagrees_with_task_metadata() {
    let (temp, manager) = setup();
    let transfer = offer(33, b"abcdefgh", "mismatch.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    manager
        .accept_chunk(&mut session, 0, b"abcd", Sha256::digest(b"abcd").into())
        .expect("chunk");
    drop(session);
    {
        let connection = manager.connection.lock().expect("db");
        connection
            .execute(
                "UPDATE transfer_tasks SET digest=zeroblob(32) WHERE transfer_id=?1",
                [transfer.id.hex()],
            )
            .expect("corrupt metadata");
    }
    drop(manager);
    let reopened = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("recover");
    let task = reopened
        .get(transfer.id)
        .expect("task query")
        .expect("task");
    assert_eq!(task.state, TransferState::Failed);
    assert_eq!(task.safe_error_code.as_deref(), Some("manifest_mismatch"));
    assert!(
        temp.path()
            .join("receive/.peerlink-staging/21212121212121212121212121212121.part")
            .exists()
    );
}

#[test]
fn failed_stage_cleanup_keeps_history_record_for_retry() {
    let (temp, manager) = setup();
    let transfer = offer(11, b"abc", "cleanup.bin");
    let mut session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    manager.pause_receive(&mut session, &Allow).expect("pause");
    drop(session);
    let stage = temp
        .path()
        .join("receive/.peerlink-staging/0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b.part");
    std::fs::remove_file(&stage).expect("remove file");
    std::fs::create_dir(&stage).expect("replace with unremovable directory");
    let report = manager.clear_history().expect("report cleanup failure");
    assert_eq!(report.failures, 1);
    assert!(manager.get(transfer.id).expect("lookup").is_some());
}

#[test]
fn publishing_recovery_records_cleanup_failure_and_retries_without_failing_startup() {
    let (temp, manager) = setup();
    let transfer = offer(12, b"", "empty-published.bin");
    let session = manager
        .begin_receive(&transfer, None, None, &Allow)
        .expect("begin");
    let stage = temp
        .path()
        .join("receive/.peerlink-staging/0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c.part");
    std::fs::hard_link(&stage, temp.path().join("receive/empty-published.bin"))
        .expect("publish link");
    std::fs::remove_file(&stage).expect("remove stage link");
    std::fs::create_dir(&stage).expect("simulate locked stage entry");
    manager
        .set_state(transfer.id, TransferState::Publishing, None)
        .expect("publishing");
    drop(session);
    drop(manager);

    let reopened = TransferManager::open(
        temp.path().join("peerlink.sqlite"),
        temp.path().join("receive"),
    )
    .expect("startup remains available");
    let task = reopened.get(transfer.id).expect("task").expect("row");
    assert_eq!(task.state, TransferState::Completed);
    assert_eq!(
        task.safe_error_code.as_deref(),
        Some("staging_cleanup_failed")
    );
    assert!(reopened.read_checkpoint(transfer.id).expect("cp").is_some());

    std::fs::remove_dir(&stage).expect("release simulated lock");
    let report = reopened
        .cleanup_expired(now_seconds())
        .expect("retry cleanup");
    assert_eq!(report.failures, 0);
    assert!(reopened.read_checkpoint(transfer.id).expect("cp").is_none());
    assert!(temp.path().join("receive/empty-published.bin").exists());
}

#[test]
fn concurrent_task_creation_is_serialized_and_visible() {
    let (_temp, manager) = setup();
    std::thread::scope(|scope| {
        for id in 20..28 {
            let manager = &manager;
            scope.spawn(move || {
                manager
                    .create_send_task(&offer(id, b"x", "parallel.bin"), None)
                    .expect("concurrent insert")
            });
        }
    });
    assert_eq!(
        manager
            .list(HistoryFilter::Recent, 20, 0)
            .expect("history")
            .len(),
        8
    );
}

#[test]
fn maintenance_runs_at_start_and_then_at_most_daily() {
    let (_temp, manager) = setup();
    let now = now_seconds();
    assert!(
        manager
            .maintenance_if_due(now + DAY_SECONDS - 1)
            .expect("not due")
            .is_none()
    );
    assert!(
        manager
            .maintenance_if_due(now + DAY_SECONDS)
            .expect("due")
            .is_some()
    );
}

#[test]
fn database_migration_is_transactional_on_schema_creation_failure() {
    let temp = tempfile::tempdir().expect("temp");
    let db = temp.path().join("failed-migration.sqlite");
    let connection = Connection::open(&db).expect("database");
    connection.execute_batch("CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY, checksum BLOB NOT NULL, applied_at INTEGER NOT NULL); CREATE TRIGGER fail_migration BEFORE INSERT ON schema_migrations BEGIN SELECT RAISE(ABORT,'injected'); END;").expect("inject migration failure");
    drop(connection);
    assert!(TransferManager::open(&db, temp.path().join("receive")).is_err());
    let verify = Connection::open(&db).expect("database reopens");
    let tables: i64 = verify
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='transfer_tasks'",
            [],
            |row| row.get(0),
        )
        .expect("inspect schema");
    let migrations: i64 = verify
        .query_row(
            "SELECT count(*) FROM schema_migrations WHERE version=1",
            [],
            |row| row.get(0),
        )
        .expect("inspect migration ledger");
    assert_eq!(tables, 0);
    assert_eq!(migrations, 0);
}

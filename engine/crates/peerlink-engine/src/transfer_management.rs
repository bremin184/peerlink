//! Durable, local-only transfer task lifecycle and history.
//!
//! This service has no network adapter and creates no authentication or authorizer. Hosts must
//! pass the reviewed `TransferAuthorizer` when beginning, resuming, pausing, or publishing work.

use crate::file_transfer::{
    ReceiveCheckpoint, ReceiveSession, ReceiveStore, TransferAuthorizer, TransferError, TransferId,
    TransferOffer, TransferProgress, TransferState,
};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::fmt;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MIGRATION_1: &str = r#"
CREATE TABLE transfer_tasks (
    transfer_id TEXT PRIMARY KEY CHECK(length(transfer_id)=32),
    direction TEXT NOT NULL CHECK(direction IN ('receive','send')),
    peer_device_id TEXT,
    safe_display_name TEXT NOT NULL,
    byte_size INTEGER NOT NULL CHECK(byte_size >= 0),
    digest_algorithm TEXT NOT NULL CHECK(digest_algorithm='sha256'),
    digest BLOB NOT NULL CHECK(length(digest)=32),
    state TEXT NOT NULL CHECK(state IN ('queued','preparing','transferring','paused','publishing','completed','failed','cancelled')),
    destination_grant_ref TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    finished_at INTEGER,
    safe_error_code TEXT
);
CREATE INDEX transfer_tasks_state_updated ON transfer_tasks(state, updated_at DESC, transfer_id ASC);
CREATE INDEX transfer_tasks_finished ON transfer_tasks(finished_at);
CREATE TABLE transfer_checkpoints (
    transfer_id TEXT PRIMARY KEY REFERENCES transfer_tasks(transfer_id) ON DELETE CASCADE,
    durable_offset INTEGER NOT NULL CHECK(durable_offset >= 0),
    staging_ref TEXT NOT NULL,
    checkpoint_digest BLOB NOT NULL CHECK(length(checkpoint_digest)=32),
    manifest_state TEXT NOT NULL CHECK(manifest_state IN ('transferring','paused','publishing')),
    updated_at INTEGER NOT NULL
);
CREATE TRIGGER checkpoint_offset_guard_insert BEFORE INSERT ON transfer_checkpoints
WHEN NEW.durable_offset > (SELECT byte_size FROM transfer_tasks WHERE transfer_id=NEW.transfer_id)
BEGIN SELECT RAISE(ABORT, 'checkpoint exceeds transfer size'); END;
CREATE TRIGGER checkpoint_offset_guard_update BEFORE UPDATE OF durable_offset, transfer_id ON transfer_checkpoints
WHEN NEW.durable_offset > (SELECT byte_size FROM transfer_tasks WHERE transfer_id=NEW.transfer_id)
BEGIN SELECT RAISE(ABORT, 'checkpoint exceeds transfer size'); END;
CREATE TRIGGER task_size_guard BEFORE UPDATE OF byte_size ON transfer_tasks
WHEN EXISTS(SELECT 1 FROM transfer_checkpoints WHERE transfer_id=OLD.transfer_id AND durable_offset>NEW.byte_size)
BEGIN SELECT RAISE(ABORT, 'task size below durable checkpoint'); END;
CREATE TABLE transfer_maintenance(key TEXT PRIMARY KEY, value INTEGER NOT NULL);
"#;

const RETENTION_SECONDS: i64 = 30 * 24 * 60 * 60;
const DAY_SECONDS: i64 = 24 * 60 * 60;
const MAX_PAGE_SIZE: usize = 500;

/// Durable transfer lifecycle service. `open` performs migrations, restart recovery and cleanup.
pub struct TransferManager {
    connection: Mutex<Connection>,
    store: ReceiveStore,
    startup_cleanup_failures: usize,
}

#[derive(Debug)]
pub enum ManagementError {
    Database(rusqlite::Error),
    Transfer(TransferError),
    InvalidRecord,
    Poisoned,
}

impl fmt::Display for ManagementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Database(_) => "transfer database operation failed",
            Self::Transfer(error) => return write!(formatter, "{error}"),
            Self::InvalidRecord => "transfer record is invalid or inconsistent",
            Self::Poisoned => "transfer manager is unavailable",
        })
    }
}

impl std::error::Error for ManagementError {}
impl From<rusqlite::Error> for ManagementError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}
impl From<TransferError> for ManagementError {
    fn from(error: TransferError) -> Self {
        Self::Transfer(error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferDirection {
    Receive,
    Send,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryFilter {
    Recent,
    Active,
    Interrupted,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferRecord {
    pub id: TransferId,
    pub direction: TransferDirection,
    pub peer_device_id: Option<String>,
    pub display_name: String,
    pub size: u64,
    pub sha256: [u8; 32],
    pub state: TransferState,
    pub destination_grant_ref: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub finished_at: Option<i64>,
    pub safe_error_code: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CleanupReport {
    pub expired_records_removed: usize,
    pub abandoned_staging_removed: usize,
    pub failures: usize,
}

impl TransferManager {
    /// Opens a host-owned database and receive root. No identity or network access is created.
    pub fn open(
        database_path: impl AsRef<Path>,
        receive_root: impl Into<std::path::PathBuf>,
    ) -> Result<Self, ManagementError> {
        let connection = Connection::open(database_path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        migrate(&connection)?;
        let mut manager = Self {
            connection: Mutex::new(connection),
            store: ReceiveStore::new(receive_root)?,
            startup_cleanup_failures: 0,
        };
        manager.recover_startup()?;
        manager.startup_cleanup_failures = manager.cleanup_expired(now_seconds())?.failures;
        Ok(manager)
    }

    /// Reports whether startup cleanup left entries that should be retried by the supervisor.
    #[must_use]
    pub fn startup_cleanup_failed(&self) -> bool {
        self.startup_cleanup_failures != 0
    }

    /// Creates metadata before staging so startup can distinguish incomplete filesystem work.
    pub fn begin_receive(
        &self,
        offer: &TransferOffer,
        peer_device_id: Option<&str>,
        destination_grant_ref: Option<&str>,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<ReceiveSession, ManagementError> {
        offer.validate()?;
        if peer_device_id.is_some_and(|value| value.len() > 128)
            || destination_grant_ref.is_some_and(|value| value.len() > 256)
        {
            return Err(ManagementError::InvalidRecord);
        }
        let now = now_seconds();
        {
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            connection.execute("INSERT INTO transfer_tasks(transfer_id,direction,peer_device_id,safe_display_name,byte_size,digest_algorithm,digest,state,destination_grant_ref,created_at,updated_at) VALUES(?1,'receive',?2,?3,?4,'sha256',?5,'preparing',?6,?7,?7)", params![offer.id.hex(), peer_device_id, offer.display_name, offer.size as i64, offer.sha256.as_slice(), destination_grant_ref, now])?;
        }
        match self.store.begin(offer, authorizer) {
            Ok(mut session) => {
                if let Err(error) = self.persist_checkpoint(&session) {
                    let _ = self.store.cancel(&mut session);
                    return Err(error);
                }
                Ok(session)
            }
            Err(error) => {
                self.set_state(offer.id, TransferState::Failed, Some(error_code(&error)))?;
                Err(error.into())
            }
        }
    }

    /// Records a send task without saving a source path or starting network work.
    pub fn create_send_task(
        &self,
        offer: &TransferOffer,
        peer_device_id: Option<&str>,
    ) -> Result<(), ManagementError> {
        offer.validate()?;
        if peer_device_id.is_some_and(|value| value.len() > 128) {
            return Err(ManagementError::InvalidRecord);
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let now = now_seconds();
        connection.execute("INSERT INTO transfer_tasks(transfer_id,direction,peer_device_id,safe_display_name,byte_size,digest_algorithm,digest,state,created_at,updated_at) VALUES(?1,'send',?2,?3,?4,'sha256',?5,'queued',?6,?6)", params![offer.id.hex(), peer_device_id, offer.display_name, offer.size as i64, offer.sha256.as_slice(), now])?;
        Ok(())
    }

    /// Atomically records manifest offset/digest and task state after the stage is durable.
    pub fn persist_checkpoint(&self, session: &ReceiveSession) -> Result<(), ManagementError> {
        let checkpoint = session.checkpoint();
        if checkpoint.offset > checkpoint.size || checkpoint.size > i64::MAX as u64 {
            return Err(ManagementError::InvalidRecord);
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let transaction = connection.transaction()?;
        let id = checkpoint.id.hex();
        let stored: Option<(String, i64, Vec<u8>)> = transaction.query_row(
            "SELECT safe_display_name,byte_size,digest FROM transfer_tasks WHERE transfer_id=?1",
            [&id],
            |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
        ).optional()?;
        let Some((name, size, digest)) = stored else {
            return Err(ManagementError::InvalidRecord);
        };
        if name != checkpoint.display_name
            || size as u64 != checkpoint.size
            || digest.as_slice() != checkpoint.expected_sha256
        {
            return Err(ManagementError::InvalidRecord);
        }
        let state = state_name(checkpoint.state);
        let changed = transaction.execute("UPDATE transfer_tasks SET state=?2,updated_at=?3,safe_error_code=NULL WHERE transfer_id=?1 AND state NOT IN ('completed','failed','cancelled')", params![id, state, now_seconds()])?;
        if changed != 1 {
            return Err(ManagementError::InvalidRecord);
        }
        transaction.execute("INSERT INTO transfer_checkpoints(transfer_id,durable_offset,staging_ref,checkpoint_digest,manifest_state,updated_at) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(transfer_id) DO UPDATE SET durable_offset=excluded.durable_offset,staging_ref=excluded.staging_ref,checkpoint_digest=excluded.checkpoint_digest,manifest_state=excluded.manifest_state,updated_at=excluded.updated_at", params![id, checkpoint.offset as i64, self.store.staging_path(checkpoint.id), checkpoint.prefix_sha256.as_slice(), manifest_state(checkpoint.state)?, now_seconds()])?;
        transaction.commit()?;
        Ok(())
    }

    /// Writes a validated chunk to private staging, then atomically persists its checkpoint.
    pub fn accept_chunk(
        &self,
        session: &mut ReceiveSession,
        offset: u64,
        data: &[u8],
        digest: [u8; 32],
    ) -> Result<(), ManagementError> {
        self.store
            .accept_managed_chunk(session, offset, data, digest)?;
        self.persist_checkpoint(session)
    }

    /// Publishes through the existing store, then commits Completed and checkpoint deletion.
    pub fn commit_receive(
        &self,
        session: &mut ReceiveSession,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<TransferProgress, ManagementError> {
        let checkpoint = session.checkpoint();
        self.set_state(checkpoint.id, TransferState::Publishing, None)?;
        match self
            .store
            .commit(session, &checkpoint.display_name, authorizer)
        {
            Ok(progress) => {
                let mut connection = self
                    .connection
                    .lock()
                    .map_err(|_| ManagementError::Poisoned)?;
                let transaction = connection.transaction()?;
                transaction.execute("UPDATE transfer_tasks SET state='completed',updated_at=?2,finished_at=?2,safe_error_code=NULL WHERE transfer_id=?1", params![checkpoint.id.hex(), now_seconds()])?;
                transaction.execute(
                    "DELETE FROM transfer_checkpoints WHERE transfer_id=?1",
                    [checkpoint.id.hex()],
                )?;
                transaction.commit()?;
                Ok(progress)
            }
            Err(error) => {
                if error == TransferError::DestinationExists {
                    self.set_state(
                        checkpoint.id,
                        TransferState::Transferring,
                        Some("destination_conflict"),
                    )?;
                }
                Err(error.into())
            }
        }
    }

    pub fn pause_receive(
        &self,
        session: &mut ReceiveSession,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<(), ManagementError> {
        self.store.pause(session, authorizer)?;
        self.persist_checkpoint(session)
    }

    pub fn cancel_receive(&self, session: &mut ReceiveSession) -> Result<(), ManagementError> {
        let id = session.checkpoint().id;
        self.store.cancel(session)?;
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let transaction = connection.transaction()?;
        transaction.execute("UPDATE transfer_tasks SET state='cancelled',updated_at=?2,finished_at=?2 WHERE transfer_id=?1", params![id.hex(), now_seconds()])?;
        transaction.execute(
            "DELETE FROM transfer_checkpoints WHERE transfer_id=?1",
            [id.hex()],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn resume_receive(
        &self,
        id: TransferId,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<ReceiveSession, ManagementError> {
        let session = self.store.resume_transfer(id, authorizer)?;
        self.persist_checkpoint(&session)?;
        Ok(session)
    }

    pub fn get(&self, id: TransferId) -> Result<Option<TransferRecord>, ManagementError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        connection
            .query_row(
                &format!("{SELECT_RECORD} WHERE transfer_id=?1"),
                [id.hex()],
                map_record,
            )
            .optional()
            .map_err(Into::into)
    }

    /// Stable pagination: most recently updated first, then transfer ID ascending.
    pub fn list(
        &self,
        filter: HistoryFilter,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<TransferRecord>, ManagementError> {
        if limit == 0 || limit > MAX_PAGE_SIZE || offset > i64::MAX as usize {
            return Err(ManagementError::InvalidRecord);
        }
        let clause = match filter {
            HistoryFilter::Recent => "1=1",
            HistoryFilter::Active => "state IN ('queued','preparing','transferring','publishing')",
            HistoryFilter::Interrupted => "state='paused'",
            HistoryFilter::Completed => "state='completed'",
            HistoryFilter::Failed => "state='failed'",
            HistoryFilter::Cancelled => "state='cancelled'",
        };
        let sql = format!(
            "{SELECT_RECORD} WHERE {clause} ORDER BY updated_at DESC,transfer_id ASC LIMIT ?1 OFFSET ?2"
        );
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let mut statement = connection.prepare(&sql)?;
        let records = statement
            .query_map(params![limit as i64, offset as i64], map_record)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(records)
    }

    /// Reconciles active and Publishing tasks using both DB and manifest/destination evidence.
    pub fn recover_startup(&self) -> Result<(), ManagementError> {
        let records = {
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            let mut statement = connection.prepare("SELECT transfer_id,direction,peer_device_id,safe_display_name,byte_size,digest,state,destination_grant_ref,created_at,updated_at,finished_at,safe_error_code FROM transfer_tasks WHERE state IN ('queued','preparing','transferring','paused','publishing') ORDER BY transfer_id ASC")?;
            statement
                .query_map([], map_record)?
                .collect::<Result<Vec<_>, _>>()?
        };
        for record in records {
            if record.state == TransferState::Publishing {
                if self.store.verify_destination(
                    &record.display_name,
                    record.size,
                    record.sha256,
                )? {
                    self.finish_reconciled(record.id)?;
                    continue;
                }
                if self.store.destination_exists(&record.display_name)? {
                    self.set_state(
                        record.id,
                        TransferState::Failed,
                        Some("destination_conflict"),
                    )?;
                    continue;
                }
            }
            match record.state {
                TransferState::Queued
                | TransferState::Preparing
                | TransferState::Transferring
                | TransferState::Paused
                | TransferState::Publishing => {
                    let checkpoint = self.store.inspect_checkpoint(record.id);
                    match checkpoint {
                        Ok(Some(local)) if local.offset <= local.size => {
                            if local.id != record.id
                                || local.size != record.size
                                || local.expected_sha256 != record.sha256
                                || local.display_name != record.display_name
                            {
                                self.set_state(
                                    record.id,
                                    TransferState::Failed,
                                    Some("manifest_mismatch"),
                                )?;
                                continue;
                            }
                            let db_checkpoint = self.read_checkpoint(record.id)?;
                            let ref_ok = db_checkpoint
                                .as_ref()
                                .is_none_or(|value| value.0 == self.store.staging_path(record.id));
                            if !ref_ok {
                                self.set_state(
                                    record.id,
                                    TransferState::Failed,
                                    Some("checkpoint_inconsistent"),
                                )?;
                                continue;
                            }
                            if record.state == TransferState::Publishing {
                                if self.store.verify_destination(
                                    &record.display_name,
                                    record.size,
                                    record.sha256,
                                )? {
                                    self.finish_reconciled(record.id)?;
                                } else {
                                    let target_exists =
                                        self.store.destination_exists(&record.display_name)?;
                                    if target_exists {
                                        self.set_state(
                                            record.id,
                                            TransferState::Failed,
                                            Some("destination_conflict"),
                                        )?;
                                    } else {
                                        self.set_state(record.id, TransferState::Paused, None)?;
                                    }
                                }
                            } else {
                                self.set_state(record.id, TransferState::Paused, None)?;
                                self.persist_recovered_checkpoint(&local)?;
                            }
                        }
                        Ok(Some(_)) => self.set_state(
                            record.id,
                            TransferState::Failed,
                            Some("checkpoint_invalid"),
                        )?,
                        Ok(None)
                            if record.state == TransferState::Publishing
                                && self.store.verify_destination(
                                    &record.display_name,
                                    record.size,
                                    record.sha256,
                                )? =>
                        {
                            self.finish_reconciled(record.id)?
                        }
                        Ok(None) => self.set_state(
                            record.id,
                            TransferState::Failed,
                            Some("recovery_data_missing"),
                        )?,
                        Err(_) => self.set_state(
                            record.id,
                            TransferState::Failed,
                            Some("recovery_data_invalid"),
                        )?,
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Runs the 30-day transfer-history/staging retention policy with a caller-supplied epoch.
    pub fn cleanup_expired(&self, now: i64) -> Result<CleanupReport, ManagementError> {
        let cutoff = now.saturating_sub(RETENTION_SECONDS);
        let completed_checkpoints = {
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            let mut statement = connection.prepare("SELECT t.transfer_id,c.staging_ref FROM transfer_tasks t JOIN transfer_checkpoints c USING(transfer_id) WHERE t.state='completed' ORDER BY t.transfer_id")?;
            statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<Result<Vec<_>, _>>()?
        };
        let mut report = CleanupReport::default();
        for (text, staging_ref) in completed_checkpoints {
            let Some(id) = TransferId::parse_hex(&text) else {
                report.failures += 1;
                continue;
            };
            if staging_ref != self.store.staging_path(id) {
                report.failures += 1;
                continue;
            }
            match self.store.remove_staging(id) {
                Ok(()) => {
                    let connection = self
                        .connection
                        .lock()
                        .map_err(|_| ManagementError::Poisoned)?;
                    connection.execute(
                        "DELETE FROM transfer_checkpoints WHERE transfer_id=?1",
                        [text],
                    )?;
                }
                Err(_) => {
                    report.failures += 1;
                    self.set_error(id, "staging_cleanup_failed")?;
                }
            }
        }
        let expired = {
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            let mut statement = connection.prepare("SELECT transfer_id FROM transfer_tasks WHERE COALESCE(finished_at,created_at)<?1 AND state NOT IN ('queued','preparing','transferring','publishing') ORDER BY transfer_id")?;
            statement
                .query_map([cutoff], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?
        };
        for text in expired {
            let Some(id) = TransferId::parse_hex(&text) else {
                report.failures += 1;
                continue;
            };
            if let Some((staging_ref, _, _)) = self.read_checkpoint(id)? {
                if staging_ref != self.store.staging_path(id) {
                    report.failures += 1;
                    continue;
                }
                if self.store.remove_staging(id).is_err() {
                    report.failures += 1;
                    self.set_error(id, "staging_cleanup_failed")?;
                    continue;
                }
            }
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            let changed = connection.execute("DELETE FROM transfer_tasks WHERE transfer_id=?1 AND COALESCE(finished_at,created_at)<?2 AND state NOT IN ('queued','preparing','transferring','publishing')", params![text, cutoff])?;
            report.expired_records_removed += changed;
        }
        let cutoff_time = UNIX_EPOCH + std::time::Duration::from_secs(cutoff.max(0) as u64);
        for id in self.store.staging_ids()? {
            let exists: bool = {
                let connection = self
                    .connection
                    .lock()
                    .map_err(|_| ManagementError::Poisoned)?;
                connection.query_row(
                    "SELECT EXISTS(SELECT 1 FROM transfer_tasks WHERE transfer_id=?1)",
                    [id.hex()],
                    |row| row.get(0),
                )?
            };
            if !exists
                && self
                    .store
                    .staging_modified(id)?
                    .is_some_and(|modified| modified < cutoff_time)
            {
                match self.store.remove_staging(id) {
                    Ok(()) => report.abandoned_staging_removed += 1,
                    Err(_) => report.failures += 1,
                }
            }
        }
        if report.failures == 0 {
            self.record_cleanup(now)?;
        }
        Ok(report)
    }

    pub fn maintenance_if_due(&self, now: i64) -> Result<Option<CleanupReport>, ManagementError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let last: Option<i64> = connection
            .query_row(
                "SELECT value FROM transfer_maintenance WHERE key='last_cleanup'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        drop(connection);
        if last.is_some_and(|value| now.saturating_sub(value) < DAY_SECONDS) {
            return Ok(None);
        }
        self.cleanup_expired(now).map(Some)
    }

    /// User history deletion never touches completed destinations and protects active tasks.
    pub fn clear_history(&self) -> Result<CleanupReport, ManagementError> {
        let ids = {
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            let mut statement = connection.prepare("SELECT transfer_id FROM transfer_tasks WHERE state NOT IN ('queued','preparing','transferring','publishing') ORDER BY transfer_id")?;
            statement
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?
        };
        let mut report = CleanupReport::default();
        for text in ids {
            let id = TransferId::parse_hex(&text).ok_or(ManagementError::InvalidRecord)?;
            if let Some((staging_ref, _, _)) = self.read_checkpoint(id)? {
                if staging_ref != self.store.staging_path(id) {
                    report.failures += 1;
                    continue;
                }
                if self.store.remove_staging(id).is_err() {
                    report.failures += 1;
                    continue;
                }
            }
            let connection = self
                .connection
                .lock()
                .map_err(|_| ManagementError::Poisoned)?;
            report.expired_records_removed += connection.execute("DELETE FROM transfer_tasks WHERE transfer_id=?1 AND state NOT IN ('queued','preparing','transferring','publishing')", [text])?;
        }
        Ok(report)
    }

    fn set_state(
        &self,
        id: TransferId,
        state: TransferState,
        error: Option<&str>,
    ) -> Result<(), ManagementError> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let transaction = connection.transaction()?;
        transaction.execute("UPDATE transfer_tasks SET state=?2,updated_at=?3,finished_at=CASE WHEN ?2 IN ('completed','failed','cancelled') THEN ?3 ELSE NULL END,safe_error_code=?4 WHERE transfer_id=?1", params![id.hex(), state_name(state), now_seconds(), error])?;
        if matches!(
            state,
            TransferState::Transferring | TransferState::Paused | TransferState::Publishing
        ) && let Ok(manifest_state) = manifest_state(state)
        {
            transaction.execute("UPDATE transfer_checkpoints SET manifest_state=?2,updated_at=?3 WHERE transfer_id=?1", params![id.hex(),manifest_state,now_seconds()])?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn set_error(&self, id: TransferId, error: &str) -> Result<(), ManagementError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        connection.execute(
            "UPDATE transfer_tasks SET safe_error_code=?2,updated_at=?3 WHERE transfer_id=?1",
            params![id.hex(), error, now_seconds()],
        )?;
        Ok(())
    }

    fn read_checkpoint(
        &self,
        id: TransferId,
    ) -> Result<Option<(String, u64, [u8; 32])>, ManagementError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        connection.query_row("SELECT staging_ref,durable_offset,checkpoint_digest FROM transfer_checkpoints WHERE transfer_id=?1", [id.hex()], |row| {
            let digest: Vec<u8> = row.get(2)?;
            let digest: [u8; 32] = digest.try_into().map_err(|_| rusqlite::Error::InvalidQuery)?;
            Ok((row.get(0)?, row.get::<_,i64>(1)? as u64, digest))
        }).optional().map_err(Into::into)
    }

    fn persist_recovered_checkpoint(
        &self,
        checkpoint: &ReceiveCheckpoint,
    ) -> Result<(), ManagementError> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO transfer_checkpoints(transfer_id,durable_offset,staging_ref,checkpoint_digest,manifest_state,updated_at) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(transfer_id) DO UPDATE SET durable_offset=excluded.durable_offset,staging_ref=excluded.staging_ref,checkpoint_digest=excluded.checkpoint_digest,manifest_state=excluded.manifest_state,updated_at=excluded.updated_at", params![checkpoint.id.hex(), checkpoint.offset as i64, self.store.staging_path(checkpoint.id), checkpoint.prefix_sha256.as_slice(), manifest_state(checkpoint.state)?, now_seconds()])?;
        transaction.commit()?;
        Ok(())
    }

    fn finish_reconciled(&self, id: TransferId) -> Result<(), ManagementError> {
        let cleanup_ok = self.store.remove_staging(id).is_ok();
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        let transaction = connection.transaction()?;
        transaction.execute("UPDATE transfer_tasks SET state='completed',updated_at=?2,finished_at=?2,safe_error_code=?3 WHERE transfer_id=?1", params![id.hex(), now_seconds(), if cleanup_ok { None } else { Some("staging_cleanup_failed") }])?;
        if cleanup_ok {
            transaction.execute(
                "DELETE FROM transfer_checkpoints WHERE transfer_id=?1",
                [id.hex()],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn record_cleanup(&self, now: i64) -> Result<(), ManagementError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ManagementError::Poisoned)?;
        connection.execute("INSERT INTO transfer_maintenance(key,value) VALUES('last_cleanup',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [now])?;
        Ok(())
    }
}

const SELECT_RECORD: &str = "SELECT transfer_id,direction,peer_device_id,safe_display_name,byte_size,digest,state,destination_grant_ref,created_at,updated_at,finished_at,safe_error_code FROM transfer_tasks";

fn map_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<TransferRecord> {
    let id: String = row.get(0)?;
    let id = TransferId::parse_hex(&id).ok_or(rusqlite::Error::InvalidQuery)?;
    let digest: Vec<u8> = row.get(5)?;
    let digest: [u8; 32] = digest
        .try_into()
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
    Ok(TransferRecord {
        id,
        direction: match row.get::<_, String>(1)?.as_str() {
            "receive" => TransferDirection::Receive,
            "send" => TransferDirection::Send,
            _ => return Err(rusqlite::Error::InvalidQuery),
        },
        peer_device_id: row.get(2)?,
        display_name: row.get(3)?,
        size: row.get::<_, i64>(4)? as u64,
        sha256: digest,
        state: parse_state(&row.get::<_, String>(6)?).ok_or(rusqlite::Error::InvalidQuery)?,
        destination_grant_ref: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        finished_at: row.get(10)?,
        safe_error_code: row.get(11)?,
    })
}

fn migrate(connection: &Connection) -> Result<(), ManagementError> {
    connection.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, checksum BLOB NOT NULL, applied_at INTEGER NOT NULL);")?;
    let newest: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version),0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    if newest > 1 {
        return Err(ManagementError::InvalidRecord);
    }
    let checksum: [u8; 32] = Sha256::digest(MIGRATION_1.as_bytes()).into();
    let found: Option<Vec<u8>> = connection
        .query_row(
            "SELECT checksum FROM schema_migrations WHERE version=1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match found {
        Some(found) if found.as_slice() == checksum => Ok(()),
        Some(_) => Err(ManagementError::InvalidRecord),
        None => {
            let transaction = connection.unchecked_transaction()?;
            transaction.execute_batch(MIGRATION_1)?;
            transaction.execute(
                "INSERT INTO schema_migrations(version,checksum,applied_at) VALUES(1,?1,?2)",
                params![checksum.as_slice(), now_seconds()],
            )?;
            transaction.commit()?;
            Ok(())
        }
    }
}

fn state_name(state: TransferState) -> &'static str {
    match state {
        TransferState::Queued => "queued",
        TransferState::Preparing => "preparing",
        TransferState::Transferring => "transferring",
        TransferState::Paused => "paused",
        TransferState::Publishing => "publishing",
        TransferState::Completed => "completed",
        TransferState::Failed => "failed",
        TransferState::Cancelled => "cancelled",
    }
}
fn parse_state(value: &str) -> Option<TransferState> {
    Some(match value {
        "queued" => TransferState::Queued,
        "preparing" => TransferState::Preparing,
        "transferring" => TransferState::Transferring,
        "paused" => TransferState::Paused,
        "publishing" => TransferState::Publishing,
        "completed" => TransferState::Completed,
        "failed" => TransferState::Failed,
        "cancelled" => TransferState::Cancelled,
        _ => return None,
    })
}
fn manifest_state(state: TransferState) -> Result<&'static str, ManagementError> {
    match state {
        TransferState::Transferring => Ok("transferring"),
        TransferState::Paused => Ok("paused"),
        TransferState::Publishing => Ok("publishing"),
        _ => Err(ManagementError::InvalidRecord),
    }
}
fn error_code(error: &TransferError) -> &'static str {
    match error {
        TransferError::NotAuthorized => "not_authorized",
        TransferError::StorageFull => "storage_full",
        TransferError::StorageUnavailable => "storage_unavailable",
        TransferError::IntegrityMismatch => "integrity_mismatch",
        TransferError::DestinationExists => "destination_conflict",
        _ => "transfer_failed",
    }
}
fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_secs().min(i64::MAX as u64) as i64)
}

#[cfg(test)]
mod tests;

//! Bounded, transport-independent file-transfer foundation.
//!
//! No production transport is provided here. Callers must apply authenticated-session and
//! per-operation authorization checks before invoking these APIs. The included in-memory adapter
//! exists only for deterministic tests.

use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
#[cfg(test)]
use std::sync::mpsc::{self, Receiver, SyncSender};
#[cfg(test)]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum single chunk, aligned with the bounded protocol crate contract.
pub const MAX_CHUNK_BYTES: usize = peerlink_protocol::MAX_TRANSFER_CHUNK_BYTES;
/// Hard cap for one transfer; larger requests fail before staging allocation.
pub const MAX_TRANSFER_BYTES: u64 = 100 * 1024 * 1024 * 1024;
/// Maximum filename bytes accepted from remote metadata.
pub const MAX_DISPLAY_NAME_BYTES: usize = 255;
/// Fixed-size in-memory copy buffer; memory use does not scale with file size.
const IO_BUFFER_BYTES: usize = 32 * 1024;
const MANIFEST_MAGIC: &[u8; 8] = b"PLXFER01";

/// Opaque stable ID for one transfer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TransferId([u8; 16]);

impl TransferId {
    /// Makes a random identifier using the operating system random source.
    pub fn random() -> Result<Self, TransferError> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|_| TransferError::RandomUnavailable)?;
        Ok(Self(bytes))
    }

    /// Creates an ID from a fixed wire representation.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Returns the fixed wire representation.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    pub(crate) fn hex(self) -> String {
        let mut out = String::with_capacity(32);
        for byte in self.0 {
            use fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    pub(crate) fn parse_hex(value: &str) -> Option<Self> {
        if value.len() != 32 {
            return None;
        }
        let mut bytes = [0_u8; 16];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16).ok()?;
        }
        Some(Self(bytes))
    }
}

/// Observable transfer lifecycle. Terminal states never transition back to active states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferState {
    Queued,
    Preparing,
    Transferring,
    Paused,
    Publishing,
    Completed,
    Failed,
    Cancelled,
}

impl TransferState {
    /// Returns whether no further active transition is allowed.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Safe display metadata and immutable transfer expectations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferOffer {
    pub id: TransferId,
    pub display_name: String,
    pub size: u64,
    pub chunk_size: u32,
    pub sha256: [u8; 32],
}

impl TransferOffer {
    /// Validates peer-controlled metadata before creating files or allocating chunk buffers.
    pub fn validate(&self) -> Result<(), TransferError> {
        validate_display_name(&self.display_name)?;
        if self.size > MAX_TRANSFER_BYTES {
            return Err(TransferError::FileTooLarge);
        }
        let chunk =
            usize::try_from(self.chunk_size).map_err(|_| TransferError::InvalidChunkSize)?;
        if chunk == 0 || chunk > MAX_CHUNK_BYTES {
            return Err(TransferError::InvalidChunkSize);
        }
        Ok(())
    }
}

/// Runtime progress, independent of transport and UI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferProgress {
    pub id: TransferId,
    pub state: TransferState,
    pub transferred: u64,
    pub total: u64,
}

impl TransferProgress {
    fn new(id: TransferId, total: u64) -> Self {
        Self {
            id,
            state: TransferState::Queued,
            transferred: 0,
            total,
        }
    }

    fn transition(&mut self, to: TransferState) -> Result<(), TransferError> {
        let valid = matches!(
            (self.state, to),
            (TransferState::Queued, TransferState::Preparing)
                | (TransferState::Preparing, TransferState::Transferring)
                | (TransferState::Transferring, TransferState::Paused)
                | (TransferState::Paused, TransferState::Transferring)
                | (TransferState::Transferring, TransferState::Completed)
                | (
                    TransferState::Queued
                        | TransferState::Preparing
                        | TransferState::Transferring
                        | TransferState::Paused,
                    TransferState::Failed | TransferState::Cancelled
                )
        );
        if !valid {
            return Err(TransferError::InvalidTransition);
        }
        self.state = to;
        Ok(())
    }
}

/// Errors are stable safe categories; peer-provided text is never included.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransferError {
    InvalidMetadata,
    InvalidDisplayName,
    FileTooLarge,
    InvalidChunkSize,
    InvalidChunk,
    MissingOrOutOfOrderChunk,
    IntegrityMismatch,
    DestinationExists,
    InvalidTransition,
    ManifestCorrupt,
    ManifestMismatch,
    StagingCorrupt,
    Cancelled,
    StorageFull,
    StorageUnavailable,
    TransportClosed,
    TransportFailure,
    RandomUnavailable,
    NotAuthorized,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidMetadata => "transfer metadata is invalid",
            Self::InvalidDisplayName => "display name is not an allowed simple filename",
            Self::FileTooLarge => "transfer exceeds the configured file-size limit",
            Self::InvalidChunkSize => "chunk size is outside the allowed range",
            Self::InvalidChunk => "chunk is malformed or has an invalid digest",
            Self::MissingOrOutOfOrderChunk => {
                "chunk is missing, duplicated, overlapping, or out of order"
            }
            Self::IntegrityMismatch => "file integrity verification failed",
            Self::DestinationExists => "destination already exists",
            Self::InvalidTransition => "transfer state transition is not allowed",
            Self::ManifestCorrupt => "transfer manifest is corrupt",
            Self::ManifestMismatch => "transfer manifest does not match the requested transfer",
            Self::StagingCorrupt => "staged data does not match its verified checkpoint",
            Self::Cancelled => "transfer was cancelled",
            Self::StorageFull => "storage is full",
            Self::StorageUnavailable => "storage is unavailable",
            Self::TransportClosed => "transport is closed",
            Self::TransportFailure => "transport failed",
            Self::RandomUnavailable => "secure random source is unavailable",
            Self::NotAuthorized => "transfer operation is not authorized",
        })
    }
}

impl std::error::Error for TransferError {}

fn map_io(error: io::Error) -> TransferError {
    if error.kind() == io::ErrorKind::StorageFull
        || error.raw_os_error() == Some(112) // Windows ERROR_DISK_FULL
        || error.raw_os_error() == Some(28)
    // common POSIX ENOSPC
    {
        TransferError::StorageFull
    } else {
        TransferError::StorageUnavailable
    }
}

/// A bounded application message channel. Production implementations must only be attached to
/// an authenticated and authorized session by the composition layer.
pub trait ChunkTransport {
    fn send(&mut self, packet: TransferPacket) -> Result<(), TransferError>;
    fn receive(&mut self) -> Result<TransferPacket, TransferError>;
    fn try_receive(&mut self) -> Result<Option<TransferPacket>, TransferError>;
}

/// Mandatory application-policy seam. A production implementation must bind these decisions to
/// the current authenticated peer, user consent, destination grant, and operation scope.
pub trait TransferAuthorizer {
    fn authorize(
        &self,
        offer: &TransferOffer,
        operation: TransferOperation,
    ) -> Result<(), TransferError>;
}

/// Distinct authorization points for send, receive staging, and destination publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransferOperation {
    Send,
    Receive,
    Publish,
    Pause,
    Resume,
}

/// Testable transfer messages. They are not wired to the unauthenticated probe protocol.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransferPacket {
    Offer(TransferOffer),
    Chunk {
        id: TransferId,
        offset: u64,
        data: Vec<u8>,
        sha256: [u8; 32],
    },
    Finish {
        id: TransferId,
    },
    Complete {
        id: TransferId,
    },
    Rejected {
        id: TransferId,
    },
    Cancel {
        id: TransferId,
    },
}

/// Reads a source incrementally and sends bounded chunks. The source is rechecked against the
/// offered size and digest so a changing file cannot be reported as successfully sent.
pub fn send_file<T: ChunkTransport>(
    source: &Path,
    offer: TransferOffer,
    authorizer: &dyn TransferAuthorizer,
    transport: &mut T,
) -> Result<TransferProgress, TransferError> {
    offer.validate()?;
    authorizer.authorize(&offer, TransferOperation::Send)?;
    let mut progress = TransferProgress::new(offer.id, offer.size);
    progress.transition(TransferState::Preparing)?;
    let mut file = File::open(source).map_err(map_io)?;
    let metadata = file.metadata().map_err(map_io)?;
    if !metadata.is_file() || metadata.len() != offer.size {
        return Err(TransferError::InvalidMetadata);
    }
    transport.send(TransferPacket::Offer(offer.clone()))?;
    progress.transition(TransferState::Transferring)?;

    let mut whole_hash = Sha256::new();
    let mut offset = 0_u64;
    let mut buffer = vec![0_u8; offer.chunk_size as usize];
    while offset < offer.size {
        if authorizer
            .authorize(&offer, TransferOperation::Send)
            .is_err()
        {
            let _ = transport.send(TransferPacket::Cancel { id: offer.id });
            return Err(TransferError::NotAuthorized);
        }
        check_early_rejection(transport, offer.id)?;
        let expected = usize::try_from((offer.size - offset).min(u64::from(offer.chunk_size)))
            .map_err(|_| TransferError::InvalidMetadata)?;
        let mut filled = 0;
        while filled < expected {
            let read = match file.read(&mut buffer[filled..expected]) {
                Ok(read) => read,
                Err(error) => {
                    let _ = transport.send(TransferPacket::Cancel { id: offer.id });
                    return Err(map_io(error));
                }
            };
            if read == 0 {
                let _ = transport.send(TransferPacket::Cancel { id: offer.id });
                return Err(TransferError::InvalidMetadata);
            }
            filled += read;
        }
        let data = buffer[..expected].to_vec();
        whole_hash.update(&data);
        transport.send(TransferPacket::Chunk {
            id: offer.id,
            offset,
            sha256: Sha256::digest(&data).into(),
            data,
        })?;
        check_early_rejection(transport, offer.id)?;
        offset += expected as u64;
        progress.transferred = offset;
    }
    let mut extra = [0_u8; 1];
    let extra_read = match file.read(&mut extra) {
        Ok(read) => read,
        Err(error) => {
            let _ = transport.send(TransferPacket::Cancel { id: offer.id });
            return Err(map_io(error));
        }
    };
    if extra_read != 0 || <[u8; 32]>::from(whole_hash.finalize()) != offer.sha256 {
        let _ = transport.send(TransferPacket::Cancel { id: offer.id });
        return Err(TransferError::IntegrityMismatch);
    }
    authorizer.authorize(&offer, TransferOperation::Send)?;
    transport.send(TransferPacket::Finish { id: offer.id })?;
    match transport.receive()? {
        TransferPacket::Complete { id } if id == offer.id => {}
        TransferPacket::Rejected { id } if id == offer.id => {
            return Err(TransferError::TransportFailure);
        }
        _ => return Err(TransferError::TransportFailure),
    }
    progress.transition(TransferState::Completed)?;
    Ok(progress)
}

/// Owns private staging data and manifests beneath one application-selected receive root.
pub struct ReceiveStore {
    root: PathBuf,
    staging: PathBuf,
}

impl ReceiveStore {
    /// Creates or opens an app-private receive root. Existing symlink roots are rejected.
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, TransferError> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(map_io)?;
        reject_symlink(&root)?;
        let staging = root.join(".peerlink-staging");
        fs::create_dir_all(&staging).map_err(map_io)?;
        reject_symlink(&staging)?;
        Ok(Self { root, staging })
    }

    pub(crate) fn staging_path(&self, id: TransferId) -> String {
        format!(".peerlink-staging/{}.part", id.hex())
    }

    /// Validates a local manifest and staged prefix for recovery inspection. This does not
    /// authorize a transfer; callers still need fresh authorization before resuming.
    pub(crate) fn inspect_checkpoint(
        &self,
        id: TransferId,
    ) -> Result<Option<ReceiveCheckpoint>, TransferError> {
        let Some(manifest) = self.load_manifest(id)? else {
            return Ok(None);
        };
        if manifest.state == TransferState::Publishing && !self.part_path(id).exists() {
            return Ok(Some(ReceiveCheckpoint {
                id,
                display_name: manifest.display_name,
                size: manifest.size,
                expected_sha256: manifest.expected_digest,
                offset: manifest.offset,
                prefix_sha256: manifest.prefix_digest,
                state: TransferState::Publishing,
            }));
        }
        let state = manifest.state;
        let session = self.resume(manifest)?;
        let mut checkpoint = session.checkpoint();
        checkpoint.state = state;
        checkpoint.expected_sha256 = session.manifest.expected_digest;
        Ok(Some(checkpoint))
    }

    /// Removes only this transfer's direct-child staging files.
    pub(crate) fn remove_staging(&self, id: TransferId) -> Result<(), TransferError> {
        reject_symlink(&self.staging)?;
        for path in [
            self.part_path(id),
            self.manifest_path(id, 0),
            self.manifest_path(id, 1),
        ] {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(map_io(error)),
            }
        }
        Ok(())
    }

    pub(crate) fn staging_ids(&self) -> Result<Vec<TransferId>, TransferError> {
        reject_symlink(&self.staging)?;
        let mut ids = Vec::new();
        for entry in fs::read_dir(&self.staging).map_err(map_io)? {
            let entry = entry.map_err(map_io)?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let id_text = name
                .strip_suffix(".part")
                .or_else(|| name.strip_suffix(".0.manifest"))
                .or_else(|| name.strip_suffix(".1.manifest"))
                .or_else(|| name.strip_suffix(".0.tmp"))
                .or_else(|| name.strip_suffix(".1.tmp"));
            let Some(id_text) = id_text else { continue };
            if let Some(id) = Self::parse_stage_id(id_text) {
                ids.push(id);
            }
        }
        ids.sort_by_key(|id| id.hex());
        ids.dedup();
        Ok(ids)
    }

    pub(crate) fn staging_modified(
        &self,
        id: TransferId,
    ) -> Result<Option<SystemTime>, TransferError> {
        let mut newest: Option<SystemTime> = None;
        for path in [
            self.part_path(id),
            self.manifest_path(id, 0),
            self.manifest_path(id, 1),
        ] {
            match fs::symlink_metadata(path) {
                Ok(metadata) => {
                    let modified = metadata.modified().map_err(map_io)?;
                    newest = Some(newest.map_or(modified, |current| current.max(modified)));
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(map_io(error)),
            }
        }
        Ok(newest)
    }

    fn parse_stage_id(value: &str) -> Option<TransferId> {
        TransferId::parse_hex(value)
    }

    pub(crate) fn verify_destination(
        &self,
        name: &str,
        size: u64,
        digest: [u8; 32],
    ) -> Result<bool, TransferError> {
        validate_display_name(name)?;
        let path = self.root.join(name);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => {
                let (actual_size, actual_digest) = hash_file(&path)?;
                Ok(actual_size == size && actual_digest == digest)
            }
            Ok(_) => Ok(false),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(map_io(error)),
        }
    }

    pub(crate) fn destination_exists(&self, name: &str) -> Result<bool, TransferError> {
        validate_display_name(name)?;
        match fs::symlink_metadata(self.root.join(name)) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(map_io(error)),
        }
    }

    pub(crate) fn accept_managed_chunk(
        &self,
        session: &mut ReceiveSession,
        offset: u64,
        data: &[u8],
        digest: [u8; 32],
    ) -> Result<(), TransferError> {
        self.accept_chunk(session, offset, data, digest)
    }

    /// Creates a new transfer or safely resumes the same transfer ID from verified disk state.
    pub fn begin(
        &self,
        offer: &TransferOffer,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<ReceiveSession, TransferError> {
        offer.validate()?;
        authorizer.authorize(offer, TransferOperation::Receive)?;
        if let Some(manifest) = self.load_manifest(offer.id)? {
            authorizer.authorize(offer, TransferOperation::Resume)?;
            if manifest.size != offer.size
                || manifest.chunk_size != offer.chunk_size
                || manifest.expected_digest != offer.sha256
            {
                return Err(TransferError::ManifestMismatch);
            }
            if manifest.display_name != offer.display_name {
                return Err(TransferError::ManifestMismatch);
            }
            return self.resume(manifest);
        }

        let part_path = self.part_path(offer.id);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&part_path)
            .map_err(map_io)?;
        let hash = Sha256::new();
        let manifest = Manifest {
            id: offer.id,
            generation: 0,
            size: offer.size,
            chunk_size: offer.chunk_size,
            offset: 0,
            state: TransferState::Transferring,
            created_at: now_epoch_seconds(),
            updated_at: now_epoch_seconds(),
            expected_digest: offer.sha256,
            prefix_digest: Sha256::digest([]).into(),
            display_name: offer.display_name.clone(),
        };
        if let Err(error) = self.save_manifest(&manifest) {
            let _ = fs::remove_file(&part_path);
            return Err(error);
        }
        file.seek(SeekFrom::Start(0)).map_err(map_io)?;
        Ok(ReceiveSession {
            manifest,
            file,
            hash,
            state: TransferState::Transferring,
        })
    }

    /// Resumes from the newest valid checkpoint; uncommitted tail bytes are truncated.
    pub fn resume_transfer(
        &self,
        id: TransferId,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<ReceiveSession, TransferError> {
        let manifest = self
            .load_manifest(id)?
            .ok_or(TransferError::ManifestCorrupt)?;
        authorizer.authorize(&manifest.offer(), TransferOperation::Resume)?;
        self.resume(manifest)
    }

    fn resume(&self, mut manifest: Manifest) -> Result<ReceiveSession, TransferError> {
        let path = self.part_path(manifest.id);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(map_io)?;
        let metadata = file.metadata().map_err(map_io)?;
        if metadata.len() < manifest.offset || manifest.offset > manifest.size {
            return Err(TransferError::StagingCorrupt);
        }
        file.set_len(manifest.offset).map_err(map_io)?;
        file.seek(SeekFrom::Start(0)).map_err(map_io)?;
        let mut hash = Sha256::new();
        let mut remaining = manifest.offset;
        let mut buffer = [0_u8; IO_BUFFER_BYTES];
        while remaining > 0 {
            let cap = usize::try_from(remaining.min(IO_BUFFER_BYTES as u64))
                .map_err(|_| TransferError::StagingCorrupt)?;
            let read = file.read(&mut buffer[..cap]).map_err(map_io)?;
            if read == 0 {
                return Err(TransferError::StagingCorrupt);
            }
            hash.update(&buffer[..read]);
            remaining -= read as u64;
        }
        let actual_prefix: [u8; 32] = hash.clone().finalize().into();
        if actual_prefix != manifest.prefix_digest {
            return Err(TransferError::StagingCorrupt);
        }
        manifest.generation = manifest
            .generation
            .checked_add(1)
            .ok_or(TransferError::ManifestCorrupt)?;
        file.seek(SeekFrom::Start(manifest.offset))
            .map_err(map_io)?;
        Ok(ReceiveSession {
            manifest,
            file,
            hash,
            state: TransferState::Transferring,
        })
    }

    /// Re-evaluates whole-file integrity and publishes using create-if-absent hard-link semantics.
    /// If the name conflicts, staging is preserved so the caller can retry with an explicit name.
    pub fn commit(
        &self,
        session: &mut ReceiveSession,
        destination_name: &str,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<TransferProgress, TransferError> {
        validate_display_name(destination_name)?;
        if session.state != TransferState::Transferring {
            return Err(TransferError::InvalidTransition);
        }
        let mut offer = session.manifest.offer();
        offer.display_name = destination_name.to_owned();
        authorizer.authorize(&offer, TransferOperation::Publish)?;
        if session.manifest.offset != session.manifest.size {
            return Err(TransferError::MissingOrOutOfOrderChunk);
        }
        session.file.sync_all().map_err(map_io)?;
        let digest: [u8; 32] = session.hash.clone().finalize().into();
        if digest != session.manifest.expected_digest {
            session.state = TransferState::Failed;
            return Err(TransferError::IntegrityMismatch);
        }
        let target = self.root.join(destination_name);
        session.manifest.state = TransferState::Publishing;
        session.manifest.generation = session
            .manifest
            .generation
            .checked_add(1)
            .ok_or(TransferError::ManifestCorrupt)?;
        self.save_manifest(&session.manifest)?;
        if let Err(error) = fs::hard_link(self.part_path(session.manifest.id), &target) {
            if error.kind() == io::ErrorKind::AlreadyExists {
                session.manifest.state = TransferState::Transferring;
                session.manifest.generation = session
                    .manifest
                    .generation
                    .checked_add(1)
                    .ok_or(TransferError::ManifestCorrupt)?;
                self.save_manifest(&session.manifest)?;
                return Err(TransferError::DestinationExists);
            }
            return Err(map_io(error));
        }
        fs::remove_file(self.part_path(session.manifest.id)).map_err(map_io)?;
        self.remove_manifests(session.manifest.id)?;
        session.state = TransferState::Completed;
        let mut progress = TransferProgress::new(session.manifest.id, session.manifest.size);
        progress.state = TransferState::Completed;
        progress.transferred = session.manifest.size;
        Ok(progress)
    }

    /// Removes the incomplete staged data and checkpoints for an explicit cancellation.
    pub fn cancel(&self, session: &mut ReceiveSession) -> Result<(), TransferError> {
        if session.state.is_terminal() {
            return Err(TransferError::InvalidTransition);
        }
        session.state = TransferState::Cancelled;
        self.remove_manifests(session.manifest.id)?;
        fs::remove_file(self.part_path(session.manifest.id)).map_err(map_io)
    }

    /// Persists a paused checkpoint for a caller-directed interruption.
    pub fn pause(
        &self,
        session: &mut ReceiveSession,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<(), TransferError> {
        if session.state != TransferState::Transferring {
            return Err(TransferError::InvalidTransition);
        }
        authorizer.authorize(&session.manifest.offer(), TransferOperation::Pause)?;
        session.file.sync_all().map_err(map_io)?;
        session.state = TransferState::Paused;
        session.manifest.state = TransferState::Paused;
        session.manifest.generation = session
            .manifest
            .generation
            .checked_add(1)
            .ok_or(TransferError::ManifestCorrupt)?;
        self.save_manifest(&session.manifest)
    }

    /// Revalidates the durable prefix and resumes a paused receive session.
    pub fn resume_session(
        &self,
        session: &mut ReceiveSession,
        authorizer: &dyn TransferAuthorizer,
    ) -> Result<(), TransferError> {
        if session.state != TransferState::Paused {
            return Err(TransferError::InvalidTransition);
        }
        authorizer.authorize(&session.manifest.offer(), TransferOperation::Resume)?;
        session.file.seek(SeekFrom::Start(0)).map_err(map_io)?;
        let mut hash = Sha256::new();
        let mut remaining = session.manifest.offset;
        let mut buffer = [0_u8; IO_BUFFER_BYTES];
        while remaining > 0 {
            let cap = usize::try_from(remaining.min(IO_BUFFER_BYTES as u64))
                .map_err(|_| TransferError::StagingCorrupt)?;
            let read = session.file.read(&mut buffer[..cap]).map_err(map_io)?;
            if read == 0 {
                return Err(TransferError::StagingCorrupt);
            }
            hash.update(&buffer[..read]);
            remaining -= read as u64;
        }
        let digest: [u8; 32] = hash.clone().finalize().into();
        if digest != session.manifest.prefix_digest {
            return Err(TransferError::StagingCorrupt);
        }
        session
            .file
            .seek(SeekFrom::Start(session.manifest.offset))
            .map_err(map_io)?;
        session.hash = hash;
        session.state = TransferState::Transferring;
        session.manifest.state = TransferState::Transferring;
        session.manifest.generation = session
            .manifest
            .generation
            .checked_add(1)
            .ok_or(TransferError::ManifestCorrupt)?;
        self.save_manifest(&session.manifest)
    }

    fn accept_chunk(
        &self,
        session: &mut ReceiveSession,
        offset: u64,
        data: &[u8],
        digest: [u8; 32],
    ) -> Result<(), TransferError> {
        if session.state != TransferState::Transferring
            || data.is_empty()
            || data.len() > session.manifest.chunk_size as usize
        {
            return Err(TransferError::InvalidChunk);
        }
        if offset != session.manifest.offset {
            return Err(TransferError::MissingOrOutOfOrderChunk);
        }
        let remaining = session
            .manifest
            .size
            .checked_sub(offset)
            .ok_or(TransferError::InvalidChunk)?;
        let expected_len = usize::try_from(remaining.min(u64::from(session.manifest.chunk_size)))
            .map_err(|_| TransferError::InvalidChunk)?;
        if data.len() != expected_len || <[u8; 32]>::from(Sha256::digest(data)) != digest {
            return Err(TransferError::InvalidChunk);
        }
        session.file.write_all(data).map_err(map_io)?;
        session.file.sync_data().map_err(map_io)?;
        session.hash.update(data);
        session.manifest.offset += data.len() as u64;
        session.manifest.state = TransferState::Transferring;
        session.manifest.prefix_digest = session.hash.clone().finalize().into();
        session.manifest.generation = session
            .manifest
            .generation
            .checked_add(1)
            .ok_or(TransferError::ManifestCorrupt)?;
        self.save_manifest(&session.manifest)?;
        Ok(())
    }

    fn part_path(&self, id: TransferId) -> PathBuf {
        self.staging.join(format!("{}.part", id.hex()))
    }
    fn manifest_path(&self, id: TransferId, slot: usize) -> PathBuf {
        self.staging.join(format!("{}.{}.manifest", id.hex(), slot))
    }

    fn save_manifest(&self, manifest: &Manifest) -> Result<(), TransferError> {
        let mut manifest = manifest.clone();
        manifest.updated_at = now_epoch_seconds();
        let slot = (manifest.generation % 2) as usize;
        let path = self.manifest_path(manifest.id, slot);
        let temp = self
            .staging
            .join(format!("{}.{}.tmp", manifest.id.hex(), slot));
        let bytes = manifest.encode()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp)
            .map_err(map_io)?;
        file.write_all(&bytes).map_err(map_io)?;
        file.sync_all().map_err(map_io)?;
        // The other slot remains a valid prior checkpoint if replacing this slot is interrupted.
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(map_io(error)),
        }
        fs::rename(&temp, &path).map_err(map_io)?;
        Ok(())
    }

    fn load_manifest(&self, id: TransferId) -> Result<Option<Manifest>, TransferError> {
        let mut valid = Vec::new();
        let mut present = false;
        for slot in 0..2 {
            let path = self.manifest_path(id, slot);
            match fs::read(path) {
                Ok(bytes) => {
                    present = true;
                    if let Ok(value) = Manifest::decode(&bytes)
                        && value.id == id
                    {
                        valid.push(value);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(map_io(error)),
            }
        }
        if valid.is_empty() {
            return if present {
                Err(TransferError::ManifestCorrupt)
            } else {
                Ok(None)
            };
        }
        valid.sort_by_key(|value| value.generation);
        Ok(valid.pop())
    }

    fn remove_manifests(&self, id: TransferId) -> Result<(), TransferError> {
        for slot in 0..2 {
            match fs::remove_file(self.manifest_path(id, slot)) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(map_io(error)),
            }
        }
        Ok(())
    }
}

/// Mutable receive-side stream; caller controls when verified data is committed or cancelled.
pub struct ReceiveSession {
    manifest: Manifest,
    file: File,
    hash: Sha256,
    state: TransferState,
}

impl ReceiveSession {
    /// Current durable, sequentially verified byte count.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        self.manifest.offset
    }
    /// Transfer state.
    #[must_use]
    pub const fn state(&self) -> TransferState {
        self.state
    }
    /// Bounded non-secret checkpoint data for application persistence.
    #[must_use]
    pub fn checkpoint(&self) -> ReceiveCheckpoint {
        ReceiveCheckpoint {
            id: self.manifest.id,
            display_name: self.manifest.display_name.clone(),
            size: self.manifest.size,
            expected_sha256: self.manifest.expected_digest,
            offset: self.manifest.offset,
            prefix_sha256: self.manifest.prefix_digest,
            state: self.state,
        }
    }
    /// Opaque transfer ID.
    #[must_use]
    pub const fn id(&self) -> TransferId {
        self.manifest.id
    }
}

/// Durable local checkpoint projection; does not contain a path or file data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiveCheckpoint {
    pub id: TransferId,
    pub display_name: String,
    pub size: u64,
    pub expected_sha256: [u8; 32],
    pub offset: u64,
    pub prefix_sha256: [u8; 32],
    pub state: TransferState,
}

/// Receives one offer/chunk stream and commits only after the final whole-file digest matches.
pub fn receive_file<T: ChunkTransport>(
    store: &ReceiveStore,
    authorizer: &dyn TransferAuthorizer,
    transport: &mut T,
) -> Result<TransferProgress, TransferError> {
    let offer = match transport.receive()? {
        TransferPacket::Offer(value) => value,
        _ => return Err(TransferError::InvalidMetadata),
    };
    let id = offer.id;
    let result = receive_after_offer(store, authorizer, transport, id, &offer);
    if result.is_err() {
        let _ = transport.send(TransferPacket::Rejected { id });
    }
    result
}

fn receive_after_offer<T: ChunkTransport>(
    store: &ReceiveStore,
    authorizer: &dyn TransferAuthorizer,
    transport: &mut T,
    transfer_id: TransferId,
    offer: &TransferOffer,
) -> Result<TransferProgress, TransferError> {
    if transfer_id != offer.id {
        return Err(TransferError::InvalidMetadata);
    }
    offer.validate()?;
    authorizer.authorize(offer, TransferOperation::Receive)?;
    if let Some(mut manifest) = store.load_manifest(offer.id)?
        && manifest.state == TransferState::Publishing
    {
        if manifest.size != offer.size
            || manifest.expected_digest != offer.sha256
            || manifest.display_name != offer.display_name
        {
            return Err(TransferError::ManifestMismatch);
        }
        authorizer.authorize(offer, TransferOperation::Publish)?;
        let target = store.root.join(&manifest.display_name);
        match fs::symlink_metadata(&target) {
            Ok(metadata) if metadata.is_file() => {
                let (size, digest) = hash_file(&target)?;
                if size != manifest.size || digest != manifest.expected_digest {
                    return Err(TransferError::DestinationExists);
                }
                let _ = fs::remove_file(store.part_path(offer.id));
                store.remove_manifests(offer.id)?;
                transport.send(TransferPacket::Complete { id: offer.id })?;
                let mut progress = TransferProgress::new(offer.id, offer.size);
                progress.state = TransferState::Completed;
                progress.transferred = offer.size;
                return Ok(progress);
            }
            Ok(_) => return Err(TransferError::DestinationExists),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                manifest.state = TransferState::Transferring;
                manifest.generation = manifest
                    .generation
                    .checked_add(1)
                    .ok_or(TransferError::ManifestCorrupt)?;
                store.save_manifest(&manifest)?;
            }
            Err(error) => return Err(map_io(error)),
        }
    }
    let mut session = store.begin(offer, authorizer)?;
    session.state = TransferState::Transferring;
    loop {
        match transport.receive()? {
            TransferPacket::Chunk {
                id,
                offset,
                data,
                sha256,
            } if id == offer.id => {
                authorizer.authorize(offer, TransferOperation::Receive)?;
                store.accept_chunk(&mut session, offset, &data, sha256)?;
            }
            TransferPacket::Finish { id } if id == offer.id => {
                let progress = store.commit(&mut session, &offer.display_name, authorizer)?;
                transport.send(TransferPacket::Complete { id })?;
                return Ok(progress);
            }
            TransferPacket::Cancel { id } if id == offer.id => {
                store.cancel(&mut session)?;
                return Err(TransferError::Cancelled);
            }
            _ => return Err(TransferError::InvalidMetadata),
        }
    }
}

fn hash_file(path: &Path) -> Result<(u64, [u8; 32]), TransferError> {
    let mut file = File::open(path).map_err(map_io)?;
    let mut hash = Sha256::new();
    let mut size = 0_u64;
    let mut buffer = [0_u8; IO_BUFFER_BYTES];
    loop {
        let count = file.read(&mut buffer).map_err(map_io)?;
        if count == 0 {
            break;
        }
        size = size
            .checked_add(count as u64)
            .ok_or(TransferError::StorageUnavailable)?;
        hash.update(&buffer[..count]);
    }
    Ok((size, hash.finalize().into()))
}

/// Deterministic test-only channel fault configuration.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InMemoryFault {
    None,
    DelayChunks,
    DuplicateFirstChunk,
    DropFirstChunk,
    CorruptFirstChunk,
    FailAfterFirstChunk,
}

/// Bounded in-memory endpoint used only by tests; there is no socket or production registration.
#[cfg(test)]
pub struct InMemoryTransport {
    sender: SyncSender<TransferPacket>,
    receiver: Receiver<TransferPacket>,
    fault: InMemoryFault,
    chunk_seen: bool,
}

#[cfg(test)]
impl InMemoryTransport {
    /// Builds a bounded pair of cross-wired endpoints.
    pub fn pair(capacity: usize, fault: InMemoryFault) -> Result<(Self, Self), TransferError> {
        if capacity == 0 || capacity > 64 {
            return Err(TransferError::InvalidMetadata);
        }
        let (a_tx, a_rx) = mpsc::sync_channel(capacity);
        let (b_tx, b_rx) = mpsc::sync_channel(capacity);
        Ok((
            Self {
                sender: a_tx,
                receiver: b_rx,
                fault,
                chunk_seen: false,
            },
            Self {
                sender: b_tx,
                receiver: a_rx,
                fault: InMemoryFault::None,
                chunk_seen: false,
            },
        ))
    }

    fn send_bounded(&mut self, mut packet: TransferPacket) -> Result<(), TransferError> {
        loop {
            match self.sender.try_send(packet) {
                Ok(()) => return Ok(()),
                Err(mpsc::TrySendError::Disconnected(_)) => {
                    return Err(TransferError::TransportClosed);
                }
                Err(mpsc::TrySendError::Full(returned)) => {
                    packet = returned;
                    if let Some(TransferPacket::Rejected { .. }) = self.try_receive()? {
                        return Err(TransferError::TransportFailure);
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
        }
    }
}

#[cfg(test)]
impl ChunkTransport for InMemoryTransport {
    fn send(&mut self, mut packet: TransferPacket) -> Result<(), TransferError> {
        if let TransferPacket::Chunk { .. } = packet {
            if !self.chunk_seen {
                self.chunk_seen = true;
                match self.fault {
                    InMemoryFault::DropFirstChunk => return Ok(()),
                    InMemoryFault::FailAfterFirstChunk => {
                        return Err(TransferError::TransportFailure);
                    }
                    InMemoryFault::CorruptFirstChunk => {
                        if let TransferPacket::Chunk { ref mut data, .. } = packet
                            && let Some(byte) = data.first_mut()
                        {
                            *byte ^= 0x80;
                        }
                    }
                    InMemoryFault::DelayChunks => std::thread::sleep(Duration::from_millis(5)),
                    InMemoryFault::DuplicateFirstChunk => {}
                    InMemoryFault::None => {}
                }
                self.send_bounded(packet.clone())?;
                if self.fault == InMemoryFault::DuplicateFirstChunk {
                    self.send_bounded(packet)?;
                }
                return Ok(());
            }
            if self.fault == InMemoryFault::DelayChunks {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        self.send_bounded(packet)
    }

    fn receive(&mut self) -> Result<TransferPacket, TransferError> {
        self.receiver
            .recv()
            .map_err(|_| TransferError::TransportClosed)
    }

    fn try_receive(&mut self) -> Result<Option<TransferPacket>, TransferError> {
        match self.receiver.try_recv() {
            Ok(packet) => Ok(Some(packet)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(TransferError::TransportClosed),
        }
    }
}

fn check_early_rejection<T: ChunkTransport>(
    transport: &mut T,
    id: TransferId,
) -> Result<(), TransferError> {
    match transport.try_receive()? {
        Some(TransferPacket::Rejected { id: rejected }) if rejected == id => {
            Err(TransferError::TransportFailure)
        }
        Some(_) => Err(TransferError::TransportFailure),
        None => Ok(()),
    }
}

fn validate_display_name(name: &str) -> Result<(), TransferError> {
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    if name.is_empty()
        || name.len() > MAX_DISPLAY_NAME_BYTES
        || name == "."
        || name == ".."
        || name.contains(['/', '\\', ':', '\0'])
        || name.ends_with(['.', ' '])
        || reserved
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b" ._-()[]".contains(&byte))
        || Path::new(name)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        || name.chars().any(char::is_control)
    {
        return Err(TransferError::InvalidDisplayName);
    }
    Ok(())
}

fn reject_symlink(path: &Path) -> Result<(), TransferError> {
    let metadata = fs::symlink_metadata(path).map_err(map_io)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(TransferError::StorageUnavailable);
    }
    Ok(())
}

#[derive(Clone)]
struct Manifest {
    id: TransferId,
    generation: u64,
    size: u64,
    chunk_size: u32,
    offset: u64,
    state: TransferState,
    created_at: u64,
    updated_at: u64,
    expected_digest: [u8; 32],
    prefix_digest: [u8; 32],
    display_name: String,
}

impl Manifest {
    fn offer(&self) -> TransferOffer {
        TransferOffer {
            id: self.id,
            display_name: self.display_name.clone(),
            size: self.size,
            chunk_size: self.chunk_size,
            sha256: self.expected_digest,
        }
    }

    fn encode(&self) -> Result<Vec<u8>, TransferError> {
        validate_display_name(&self.display_name)?;
        let name = self.display_name.as_bytes();
        let name_len = u16::try_from(name.len()).map_err(|_| TransferError::ManifestCorrupt)?;
        let mut out =
            Vec::with_capacity(8 + 16 + 8 + 8 + 4 + 8 + 32 + 32 + 2 + name.len() + 17 + 32);
        out.extend_from_slice(MANIFEST_MAGIC);
        out.extend_from_slice(&self.id.0);
        out.extend_from_slice(&self.generation.to_be_bytes());
        out.extend_from_slice(&self.size.to_be_bytes());
        out.extend_from_slice(&self.chunk_size.to_be_bytes());
        out.extend_from_slice(&self.offset.to_be_bytes());
        out.extend_from_slice(&self.expected_digest);
        out.extend_from_slice(&self.prefix_digest);
        out.extend_from_slice(&name_len.to_be_bytes());
        out.extend_from_slice(name);
        out.push(match self.state {
            TransferState::Transferring => 1,
            TransferState::Paused => 2,
            TransferState::Publishing => 3,
            _ => return Err(TransferError::ManifestCorrupt),
        });
        out.extend_from_slice(&self.created_at.to_be_bytes());
        out.extend_from_slice(&self.updated_at.to_be_bytes());
        let checksum: [u8; 32] = Sha256::digest(&out).into();
        out.extend_from_slice(&checksum);
        Ok(out)
    }

    fn decode(bytes: &[u8]) -> Result<Self, TransferError> {
        const FIXED: usize = 8 + 16 + 8 + 8 + 4 + 8 + 32 + 32 + 2 + 17 + 32;
        if bytes.len() < FIXED || &bytes[..8] != MANIFEST_MAGIC {
            return Err(TransferError::ManifestCorrupt);
        }
        let name_len = u16::from_be_bytes(
            bytes[116..118]
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        ) as usize;
        if bytes.len() != FIXED + name_len {
            return Err(TransferError::ManifestCorrupt);
        }
        let checksum_at = bytes.len() - 32;
        if <[u8; 32]>::from(Sha256::digest(&bytes[..checksum_at])) != bytes[checksum_at..] {
            return Err(TransferError::ManifestCorrupt);
        }
        let mut cursor = 8;
        let mut take = |len: usize| {
            let start = cursor;
            cursor += len;
            &bytes[start..cursor]
        };
        let id = TransferId(
            take(16)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let generation = u64::from_be_bytes(
            take(8)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let size = u64::from_be_bytes(
            take(8)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let chunk_size = u32::from_be_bytes(
            take(4)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let offset = u64::from_be_bytes(
            take(8)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let expected_digest = take(32)
            .try_into()
            .map_err(|_| TransferError::ManifestCorrupt)?;
        let prefix_digest = take(32)
            .try_into()
            .map_err(|_| TransferError::ManifestCorrupt)?;
        let len = u16::from_be_bytes(
            take(2)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        ) as usize;
        let display_name = std::str::from_utf8(take(len))
            .map_err(|_| TransferError::ManifestCorrupt)?
            .to_owned();
        let state = match take(1)[0] {
            1 => TransferState::Transferring,
            2 => TransferState::Paused,
            3 => TransferState::Publishing,
            _ => return Err(TransferError::ManifestCorrupt),
        };
        let created_at = u64::from_be_bytes(
            take(8)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        let updated_at = u64::from_be_bytes(
            take(8)
                .try_into()
                .map_err(|_| TransferError::ManifestCorrupt)?,
        );
        validate_display_name(&display_name).map_err(|_| TransferError::ManifestCorrupt)?;
        if offset > size
            || chunk_size == 0
            || chunk_size as usize > MAX_CHUNK_BYTES
            || size > MAX_TRANSFER_BYTES
        {
            return Err(TransferError::ManifestCorrupt);
        }
        Ok(Self {
            id,
            generation,
            size,
            chunk_size,
            offset,
            state,
            created_at,
            updated_at,
            expected_digest,
            prefix_digest,
            display_name,
        })
    }
}

fn now_epoch_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use std::thread;

    struct AllowTestTransfer;

    impl TransferAuthorizer for AllowTestTransfer {
        fn authorize(
            &self,
            _offer: &TransferOffer,
            _operation: TransferOperation,
        ) -> Result<(), TransferError> {
            Ok(())
        }
    }

    struct DenyTransfer;
    impl TransferAuthorizer for DenyTransfer {
        fn authorize(
            &self,
            _offer: &TransferOffer,
            _operation: TransferOperation,
        ) -> Result<(), TransferError> {
            Err(TransferError::NotAuthorized)
        }
    }

    fn bytes() -> Vec<u8> {
        (0..150_000).map(|value| (value % 251) as u8).collect()
    }
    fn offer(id: u8, data: &[u8], name: &str) -> TransferOffer {
        TransferOffer {
            id: TransferId::from_bytes([id; 16]),
            display_name: name.to_owned(),
            size: data.len() as u64,
            chunk_size: 16 * 1024,
            sha256: Sha256::digest(data).into(),
        }
    }

    fn run_transfer(
        fault: InMemoryFault,
    ) -> (
        Result<TransferProgress, TransferError>,
        Result<TransferProgress, TransferError>,
        tempfile::TempDir,
        Vec<u8>,
    ) {
        let data = bytes();
        let offer = offer(7, &data, "sample.bin");
        let (mut sender, mut receiver) = InMemoryTransport::pair(2, fault).expect("bounded pair");
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let source = source_dir.path().join("source.bin");
        fs::write(&source, &data).expect("write source");
        let destination = tempfile::tempdir().expect("destination tempdir");
        let receive_store = ReceiveStore::new(destination.path()).expect("receive store");
        let sender_thread =
            thread::spawn(move || send_file(&source, offer, &AllowTestTransfer, &mut sender));
        let received = receive_file(&receive_store, &AllowTestTransfer, &mut receiver);
        let sent = sender_thread.join().expect("sender thread");
        (sent, received, destination, data)
    }

    #[test]
    fn in_memory_transfer_streams_chunks_and_publishes_verified_file() {
        let (sent, received, destination, data) = run_transfer(InMemoryFault::None);
        assert_eq!(sent.expect("send succeeds").state, TransferState::Completed);
        let result = received.expect("receive commits");
        assert_eq!(result.transferred, data.len() as u64);
        assert_eq!(
            fs::read(destination.path().join("sample.bin")).expect("read committed"),
            data
        );
    }

    #[test]
    fn rejects_traversal_and_non_simple_names() {
        for name in ["../evil", "..", "a/b", "a\\b", "C:evil", ""] {
            assert_eq!(
                validate_display_name(name),
                Err(TransferError::InvalidDisplayName)
            );
        }
    }

    #[test]
    fn destination_conflict_never_overwrites_and_stage_can_be_renamed_explicitly() {
        let data = bytes();
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("sample.bin"), b"keep me").expect("existing file");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let offer = offer(8, &data, "sample.bin");
        let mut session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        let chunk_size = offer.chunk_size as usize;
        for (index, chunk) in data.chunks(chunk_size).enumerate() {
            store
                .accept_chunk(
                    &mut session,
                    (index * chunk_size) as u64,
                    chunk,
                    Sha256::digest(chunk).into(),
                )
                .expect("chunk");
        }
        assert_eq!(
            store.commit(&mut session, "sample.bin", &AllowTestTransfer),
            Err(TransferError::DestinationExists)
        );
        assert_eq!(
            fs::read(dir.path().join("sample.bin")).expect("unchanged"),
            b"keep me"
        );
        assert_eq!(
            store
                .commit(&mut session, "renamed.bin", &AllowTestTransfer)
                .expect("explicit alternate")
                .state,
            TransferState::Completed
        );
        assert_eq!(
            fs::read(dir.path().join("renamed.bin")).expect("renamed"),
            data
        );
    }

    #[test]
    fn interruption_resumes_only_after_rechecking_manifest_and_staged_prefix() {
        let data = bytes();
        let offer = offer(9, &data, "resume.bin");
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let mut session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        let first = &data[..offer.chunk_size as usize];
        store
            .accept_chunk(&mut session, 0, first, Sha256::digest(first).into())
            .expect("first chunk");
        store
            .pause(&mut session, &AllowTestTransfer)
            .expect("pause");
        assert_eq!(session.state(), TransferState::Paused);
        store
            .resume_session(&mut session, &AllowTestTransfer)
            .expect("resume validated session");
        assert_eq!(session.state(), TransferState::Transferring);
        drop(session);
        let mut resumed = store
            .resume_transfer(offer.id, &AllowTestTransfer)
            .expect("resume");
        assert_eq!(resumed.offset(), first.len() as u64);
        for (index, chunk) in data.chunks(offer.chunk_size as usize).enumerate().skip(1) {
            store
                .accept_chunk(
                    &mut resumed,
                    (index * offer.chunk_size as usize) as u64,
                    chunk,
                    Sha256::digest(chunk).into(),
                )
                .expect("remaining chunk");
        }
        store
            .commit(&mut resumed, "resume.bin", &AllowTestTransfer)
            .expect("commit");
        assert_eq!(fs::read(dir.path().join("resume.bin")).expect("read"), data);
    }

    #[test]
    fn altered_staging_prefix_and_corrupt_manifest_fail_closed() {
        let data = bytes();
        let offer = offer(10, &data, "bad.bin");
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let mut session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        let first = &data[..offer.chunk_size as usize];
        store
            .accept_chunk(&mut session, 0, first, Sha256::digest(first).into())
            .expect("write");
        drop(session);
        let mut part = OpenOptions::new()
            .write(true)
            .open(store.part_path(offer.id))
            .expect("open stage");
        part.seek(SeekFrom::Start(0)).expect("seek");
        part.write_all(b"altered!").expect("tamper");
        part.sync_all().expect("sync");
        assert_eq!(
            store.resume_transfer(offer.id, &AllowTestTransfer).err(),
            Some(TransferError::StagingCorrupt)
        );
    }

    #[test]
    fn corrupt_manifest_is_rejected() {
        let data = bytes();
        let offer = offer(15, &data, "manifest.bin");
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        drop(session);
        let path = store.manifest_path(offer.id, 0);
        let mut manifest = fs::read(&path).expect("read manifest");
        manifest[20] ^= 0x01;
        fs::write(path, manifest).expect("corrupt manifest");
        assert_eq!(
            store.resume_transfer(offer.id, &AllowTestTransfer).err(),
            Some(TransferError::ManifestCorrupt)
        );
    }

    #[test]
    fn final_digest_mismatch_does_not_publish() {
        let data = b"different declared digest";
        let mut bad_offer = offer(16, data, "bad-digest.bin");
        bad_offer.sha256[0] ^= 0x01;
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let mut session = store.begin(&bad_offer, &AllowTestTransfer).expect("begin");
        store
            .accept_chunk(&mut session, 0, data, Sha256::digest(data).into())
            .expect("valid chunk digest");
        assert_eq!(
            store.commit(&mut session, "bad-digest.bin", &AllowTestTransfer),
            Err(TransferError::IntegrityMismatch)
        );
        assert!(!dir.path().join("bad-digest.bin").exists());
    }

    #[test]
    fn empty_file_commits_with_empty_sha256() {
        let data: [u8; 0] = [];
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let empty_offer = offer(17, &data, "empty.bin");
        let mut session = store
            .begin(&empty_offer, &AllowTestTransfer)
            .expect("begin");
        store
            .commit(&mut session, "empty.bin", &AllowTestTransfer)
            .expect("commit empty");
        assert_eq!(
            fs::read(dir.path().join("empty.bin")).expect("read empty"),
            data
        );
    }

    #[test]
    fn independent_transfers_can_run_concurrently() {
        let first = thread::spawn(|| run_transfer(InMemoryFault::DelayChunks));
        let second = thread::spawn(|| run_transfer(InMemoryFault::None));
        for transfer in [
            first.join().expect("first joins"),
            second.join().expect("second joins"),
        ] {
            assert_eq!(
                transfer.0.expect("sender succeeds").state,
                TransferState::Completed
            );
            assert_eq!(
                transfer.1.expect("receiver succeeds").state,
                TransferState::Completed
            );
            assert_eq!(
                fs::read(transfer.2.path().join("sample.bin")).expect("read result"),
                transfer.3
            );
        }
    }

    #[test]
    fn duplicate_missing_and_corrupt_chunks_never_publish_a_file() {
        for (fault, expected) in [
            (
                InMemoryFault::DuplicateFirstChunk,
                TransferError::MissingOrOutOfOrderChunk,
            ),
            (
                InMemoryFault::DropFirstChunk,
                TransferError::MissingOrOutOfOrderChunk,
            ),
            (
                InMemoryFault::CorruptFirstChunk,
                TransferError::InvalidChunk,
            ),
        ] {
            let (_sent, received, destination, _) = run_transfer(fault);
            assert_eq!(received, Err(expected));
            assert!(!destination.path().join("sample.bin").exists());
        }
    }

    #[test]
    fn bounded_transport_failure_leaves_no_published_output() {
        let (_sent, received, destination, _) = run_transfer(InMemoryFault::FailAfterFirstChunk);
        assert_eq!(received, Err(TransferError::TransportClosed));
        assert!(!destination.path().join("sample.bin").exists());
    }

    #[test]
    fn lifecycle_rejects_terminal_reactivation() {
        let mut progress = TransferProgress::new(TransferId::from_bytes([1; 16]), 10);
        progress
            .transition(TransferState::Preparing)
            .expect("prepare");
        progress
            .transition(TransferState::Transferring)
            .expect("transfer");
        progress
            .transition(TransferState::Completed)
            .expect("complete");
        assert_eq!(
            progress.transition(TransferState::Transferring),
            Err(TransferError::InvalidTransition)
        );
    }

    #[test]
    fn offer_limits_reject_before_storage_work() {
        let mut value = offer(11, &[], "ok.bin");
        value.chunk_size = (MAX_CHUNK_BYTES as u32) + 1;
        assert_eq!(value.validate(), Err(TransferError::InvalidChunkSize));
        value.chunk_size = 1;
        value.size = MAX_TRANSFER_BYTES + 1;
        assert_eq!(value.validate(), Err(TransferError::FileTooLarge));
    }

    #[test]
    fn receive_requires_explicit_authorization_before_staging() {
        let data = bytes();
        let offer = offer(12, &data, "denied.bin");
        let (mut sender, mut receiver) =
            InMemoryTransport::pair(1, InMemoryFault::None).expect("pair");
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let source = source_dir.path().join("source");
        fs::write(&source, &data).expect("source");
        let destination = tempfile::tempdir().expect("destination");
        let store = ReceiveStore::new(destination.path()).expect("store");
        let sender_thread =
            thread::spawn(move || send_file(&source, offer, &AllowTestTransfer, &mut sender));
        assert_eq!(
            receive_file(&store, &DenyTransfer, &mut receiver),
            Err(TransferError::NotAuthorized)
        );
        assert!(!destination.path().join("denied.bin").exists());
        assert_eq!(
            sender_thread.join().expect("sender joins"),
            Err(TransferError::TransportFailure)
        );
    }

    #[test]
    fn cancellation_removes_stage_and_manifests() {
        let data = bytes();
        let offer = offer(13, &data, "cancel.bin");
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let mut session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        let first = &data[..offer.chunk_size as usize];
        store
            .accept_chunk(&mut session, 0, first, Sha256::digest(first).into())
            .expect("chunk");
        store.cancel(&mut session).expect("cancel");
        assert_eq!(session.state(), TransferState::Cancelled);
        assert!(!store.part_path(offer.id).exists());
        assert!(!store.manifest_path(offer.id, 0).exists());
        assert!(!store.manifest_path(offer.id, 1).exists());
        assert!(!dir.path().join("cancel.bin").exists());
    }

    #[test]
    fn overlapping_or_reordered_offsets_are_rejected_without_publication() {
        let data = bytes();
        let offer = offer(14, &data, "offset.bin");
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ReceiveStore::new(dir.path()).expect("store");
        let mut session = store.begin(&offer, &AllowTestTransfer).expect("begin");
        let first = &data[..offer.chunk_size as usize];
        assert_eq!(
            store.accept_chunk(&mut session, 1, first, Sha256::digest(first).into()),
            Err(TransferError::MissingOrOutOfOrderChunk)
        );
        assert_eq!(session.offset(), 0);
        assert!(!dir.path().join("offset.bin").exists());
    }
}

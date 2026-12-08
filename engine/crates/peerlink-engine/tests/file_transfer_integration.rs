#![allow(clippy::expect_used)]

use peerlink_engine::file_transfer::{
    self, ChunkTransport, ReceiveStore, TransferAuthorizer, TransferError, TransferId,
    TransferOffer, TransferOperation, TransferPacket, TransferProgress, TransferState,
};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;

struct TestTransport {
    outgoing: Option<Sender<TransferPacket>>,
    incoming: Receiver<TransferPacket>,
}

impl TestTransport {
    fn pair() -> (Self, Self) {
        let (left_tx, left_rx) = mpsc::channel();
        let (right_tx, right_rx) = mpsc::channel();
        (
            Self {
                outgoing: Some(left_tx),
                incoming: right_rx,
            },
            Self {
                outgoing: Some(right_tx),
                incoming: left_rx,
            },
        )
    }

    fn close_outgoing(&mut self) {
        self.outgoing.take();
    }
}

impl ChunkTransport for TestTransport {
    fn send(&mut self, packet: TransferPacket) -> Result<(), TransferError> {
        self.outgoing
            .as_ref()
            .ok_or(TransferError::TransportClosed)?
            .send(packet)
            .map_err(|_| TransferError::TransportClosed)
    }

    fn receive(&mut self) -> Result<TransferPacket, TransferError> {
        self.incoming
            .recv()
            .map_err(|_| TransferError::TransportClosed)
    }

    fn try_receive(&mut self) -> Result<Option<TransferPacket>, TransferError> {
        match self.incoming.try_recv() {
            Ok(packet) => Ok(Some(packet)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(TransferError::TransportClosed),
        }
    }
}

struct Allow;
impl TransferAuthorizer for Allow {
    fn authorize(
        &self,
        _offer: &TransferOffer,
        _operation: TransferOperation,
    ) -> Result<(), TransferError> {
        Ok(())
    }
}

struct DenyReceive;
impl TransferAuthorizer for DenyReceive {
    fn authorize(
        &self,
        _offer: &TransferOffer,
        operation: TransferOperation,
    ) -> Result<(), TransferError> {
        if operation == TransferOperation::Receive || operation == TransferOperation::Resume {
            Err(TransferError::NotAuthorized)
        } else {
            Ok(())
        }
    }
}

fn offer(id: u8, data: &[u8], name: &str, chunk_size: usize) -> TransferOffer {
    TransferOffer {
        id: TransferId::from_bytes([id; 16]),
        display_name: name.to_owned(),
        size: data.len() as u64,
        chunk_size: chunk_size as u32,
        sha256: Sha256::digest(data).into(),
    }
}

fn deliver(
    offer: TransferOffer,
    packets: Vec<TransferPacket>,
    root: &Path,
) -> Result<TransferProgress, TransferError> {
    let store = ReceiveStore::new(root).expect("receive store initializes");
    let (mut producer, mut consumer) = TestTransport::pair();
    let receiver =
        thread::spawn(move || file_transfer::receive_file(&store, &Allow, &mut consumer));
    producer
        .send(TransferPacket::Offer(offer))
        .expect("offer sent");
    for packet in packets {
        producer.send(packet).expect("packet sent");
    }
    receiver.join().expect("receiver thread joins")
}

fn interrupt_receive(
    offer: TransferOffer,
    packets: Vec<TransferPacket>,
    root: &Path,
) -> Result<TransferProgress, TransferError> {
    let store = ReceiveStore::new(root).expect("receive store initializes");
    let (mut producer, mut consumer) = TestTransport::pair();
    let receiver =
        thread::spawn(move || file_transfer::receive_file(&store, &Allow, &mut consumer));
    producer
        .send(TransferPacket::Offer(offer))
        .expect("offer sent");
    for packet in packets {
        producer.send(packet).expect("packet sent");
    }
    producer.close_outgoing();
    receiver.join().expect("receiver joins")
}

fn complete_transfer(
    data: Vec<u8>,
    transfer_offer: TransferOffer,
    destination: tempfile::TempDir,
) -> (
    Result<TransferProgress, TransferError>,
    Result<TransferProgress, TransferError>,
    Vec<u8>,
    tempfile::TempDir,
) {
    let source_dir = tempfile::tempdir().expect("source dir");
    let source = source_dir.path().join("input.bin");
    fs::write(&source, &data).expect("source written");
    let store = ReceiveStore::new(destination.path()).expect("store");
    let (mut sender, mut receiver) = TestTransport::pair();
    let sent = thread::spawn(move || {
        file_transfer::send_file(&source, transfer_offer, &Allow, &mut sender)
    });
    let received = file_transfer::receive_file(&store, &Allow, &mut receiver);
    let sent = sent.join().expect("sender joins");
    let output = fs::read(destination.path().join("output.bin")).unwrap_or_default();
    (sent, received, output, destination)
}

#[test]
fn sender_receiver_use_protocol_chunk_ceiling_and_publish_exact_bytes() {
    let data: Vec<u8> = (0..file_transfer::MAX_CHUNK_BYTES + 19)
        .map(|n| (n % 239) as u8)
        .collect();
    assert_eq!(
        file_transfer::MAX_CHUNK_BYTES,
        peerlink_protocol::MAX_TRANSFER_CHUNK_BYTES
    );
    let transfer_offer = offer(1, &data, "large.bin", file_transfer::MAX_CHUNK_BYTES);
    let source_dir = tempfile::tempdir().expect("source dir");
    let destination = tempfile::tempdir().expect("destination dir");
    let source = source_dir.path().join("source.bin");
    fs::write(&source, &data).expect("source written");
    let store = ReceiveStore::new(destination.path()).expect("store");
    let (mut sender, mut receiver) = TestTransport::pair();
    let send = thread::spawn(move || {
        file_transfer::send_file(&source, transfer_offer, &Allow, &mut sender)
    });
    let received =
        file_transfer::receive_file(&store, &Allow, &mut receiver).expect("receive commits");
    let sent = send
        .join()
        .expect("sender joins")
        .expect("sender acknowledged commit");
    assert_eq!(sent.state, TransferState::Completed);
    assert_eq!(received.state, TransferState::Completed);
    assert_eq!(received.transferred, data.len() as u64);
    assert_eq!(
        fs::read(destination.path().join("large.bin")).expect("published bytes"),
        data
    );
}

#[test]
fn empty_file_is_committed_and_reports_completed_state() {
    let data = [];
    let transfer_offer = offer(2, &data, "empty.bin", 64);
    let root = tempfile::tempdir().expect("destination");
    let progress = deliver(
        transfer_offer.clone(),
        vec![TransferPacket::Finish {
            id: transfer_offer.id,
        }],
        root.path(),
    );
    assert_eq!(
        progress.expect("empty commit").state,
        TransferState::Completed
    );
    assert_eq!(
        fs::read(root.path().join("empty.bin")).expect("empty output"),
        data
    );
}

#[test]
fn interrupted_manifest_recovers_previous_valid_slot_and_truncates_tail() {
    let data = b"abcdefgh";
    let transfer_offer = offer(3, data, "resume.bin", 4);
    let root = tempfile::tempdir().expect("destination");
    assert_eq!(
        interrupt_receive(
            transfer_offer.clone(),
            vec![
                chunk_for(transfer_offer.id, 0, &data[..4]),
                chunk_for(transfer_offer.id, 4, &data[4..]),
            ],
            root.path(),
        ),
        Err(TransferError::TransportClosed)
    );

    // Corrupt newest generation (slot 0); slot 1 still describes the first durable chunk.
    let id_hex = "03030303030303030303030303030303";
    let newest = root
        .path()
        .join(".peerlink-staging")
        .join(format!("{id_hex}.0.manifest"));
    let mut bytes = fs::read(&newest).expect("newest manifest");
    bytes[24] ^= 0x20;
    fs::write(newest, bytes).expect("corrupt newest manifest");
    let resumed = deliver(
        transfer_offer.clone(),
        vec![
            chunk_for(transfer_offer.id, 4, &data[4..]),
            TransferPacket::Finish {
                id: transfer_offer.id,
            },
        ],
        root.path(),
    );
    assert_eq!(
        resumed.expect("resumed transfer commits").state,
        TransferState::Completed
    );
    assert_eq!(
        fs::read(root.path().join("resume.bin")).expect("final bytes"),
        data
    );
}

#[test]
fn interrupted_publication_recovers_existing_matching_destination() {
    let data = b"published once";
    let transfer_offer = offer(14, data, "recovered.bin", 8);
    let root = tempfile::tempdir().expect("destination");
    assert_eq!(
        interrupt_receive(
            transfer_offer.clone(),
            vec![
                chunk_for(transfer_offer.id, 0, &data[..8]),
                chunk_for(transfer_offer.id, 8, &data[8..])
            ],
            root.path(),
        ),
        Err(TransferError::TransportClosed)
    );
    let staging = root.path().join(".peerlink-staging");
    let manifest_path = staging.join("0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e.0.manifest");
    let mut manifest = fs::read(&manifest_path).expect("manifest exists");
    let state_at = 118 + transfer_offer.display_name.len();
    manifest[state_at] = 3;
    let checksum_at = manifest.len() - 32;
    let checksum: [u8; 32] = Sha256::digest(&manifest[..checksum_at]).into();
    manifest[checksum_at..].copy_from_slice(&checksum);
    fs::write(&manifest_path, manifest).expect("publishing checkpoint");
    fs::hard_link(
        staging.join("0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e.part"),
        root.path().join("recovered.bin"),
    )
    .expect("simulate completed link before process interruption");

    let progress = deliver(
        transfer_offer.clone(),
        vec![TransferPacket::Finish {
            id: transfer_offer.id,
        }],
        root.path(),
    )
    .expect("recovery acknowledges completed publication");
    assert_eq!(progress.state, TransferState::Completed);
    assert_eq!(
        fs::read(root.path().join("recovered.bin")).expect("published file"),
        data
    );
    assert!(
        !staging
            .join("0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e.part")
            .exists()
    );
    assert!(!manifest_path.exists());
}

#[test]
fn resume_rehashes_staged_data_and_denies_when_authorization_was_revoked() {
    let data = b"abcdefgh";
    let transfer_offer = offer(4, data, "revalidate.bin", 4);
    let root = tempfile::tempdir().expect("destination");
    assert_eq!(
        interrupt_receive(
            transfer_offer.clone(),
            vec![chunk_for(transfer_offer.id, 0, &data[..4])],
            root.path(),
        ),
        Err(TransferError::TransportClosed)
    );
    let store = ReceiveStore::new(root.path()).expect("store after interruption");
    assert_eq!(
        store.resume_transfer(transfer_offer.id, &DenyReceive).err(),
        Some(TransferError::NotAuthorized)
    );
    let part = root
        .path()
        .join(".peerlink-staging/04040404040404040404040404040404.part");
    let mut staged = OpenOptions::new()
        .write(true)
        .open(part)
        .expect("open stage");
    staged.seek(SeekFrom::Start(0)).expect("seek");
    staged.write_all(b"evil").expect("tamper");
    staged.sync_all().expect("sync");
    assert_eq!(
        store.resume_transfer(transfer_offer.id, &Allow).err(),
        Some(TransferError::StagingCorrupt)
    );
    assert!(!root.path().join("revalidate.bin").exists());
}

#[test]
fn malformed_chunk_orders_and_final_hash_mismatch_never_publish() {
    let data = b"abcdefgh";
    let root = tempfile::tempdir().expect("destination");
    let transfer_offer = offer(5, data, "bad-order.bin", 4);
    let chunk = |offset: u64, bytes: &[u8]| TransferPacket::Chunk {
        id: transfer_offer.id,
        offset,
        data: bytes.to_vec(),
        sha256: Sha256::digest(bytes).into(),
    };
    let result = deliver(
        transfer_offer.clone(),
        vec![chunk(4, &data[4..]), chunk(0, &data[..4])],
        root.path(),
    );
    assert_eq!(result, Err(TransferError::MissingOrOutOfOrderChunk));
    assert!(!root.path().join("bad-order.bin").exists());

    let root2 = tempfile::tempdir().expect("destination");
    let wrong_offer = offer(6, b"abcdefgh", "bad-hash.bin", 4);
    let packets = vec![
        chunk_for(wrong_offer.id, 0, b"ABCD"),
        chunk_for(wrong_offer.id, 4, b"EFGH"),
        TransferPacket::Finish { id: wrong_offer.id },
    ];
    assert_eq!(
        deliver(wrong_offer, packets, root2.path()),
        Err(TransferError::IntegrityMismatch)
    );
    assert!(!root2.path().join("bad-hash.bin").exists());
}

fn chunk_for(id: TransferId, offset: u64, data: &[u8]) -> TransferPacket {
    TransferPacket::Chunk {
        id,
        offset,
        data: data.to_vec(),
        sha256: Sha256::digest(data).into(),
    }
}

#[test]
fn duplicate_and_missing_chunks_are_rejected() {
    let data = b"abcdefgh";
    let transfer_offer = offer(7, data, "duplicate.bin", 4);
    let root = tempfile::tempdir().expect("destination");
    assert_eq!(
        deliver(
            transfer_offer.clone(),
            vec![
                chunk_for(transfer_offer.id, 0, b"abcd"),
                chunk_for(transfer_offer.id, 0, b"abcd")
            ],
            root.path()
        ),
        Err(TransferError::MissingOrOutOfOrderChunk)
    );
    assert!(!root.path().join("duplicate.bin").exists());

    let transfer_offer = offer(8, data, "missing.bin", 4);
    let root2 = tempfile::tempdir().expect("destination");
    assert_eq!(
        deliver(
            transfer_offer.clone(),
            vec![TransferPacket::Finish {
                id: transfer_offer.id
            }],
            root2.path()
        ),
        Err(TransferError::MissingOrOutOfOrderChunk)
    );
    assert!(!root2.path().join("missing.bin").exists());
}

#[test]
fn cancellation_authorization_and_unsafe_names_are_enforced() {
    let data = b"data";
    let transfer_offer = offer(9, data, "cancel.bin", 4);
    let root = tempfile::tempdir().expect("destination");
    assert_eq!(
        deliver(
            transfer_offer.clone(),
            vec![TransferPacket::Cancel {
                id: transfer_offer.id
            }],
            root.path()
        ),
        Err(TransferError::Cancelled)
    );
    assert!(!root.path().join("cancel.bin").exists());

    let root2 = tempfile::tempdir().expect("destination");
    let store = ReceiveStore::new(root2.path()).expect("store");
    assert_eq!(
        store.begin(&offer(10, data, "../escape", 4), &Allow).err(),
        Some(TransferError::InvalidDisplayName)
    );
    let (mut sender, mut receiver) = TestTransport::pair();
    sender
        .send(TransferPacket::Offer(transfer_offer.clone()))
        .expect("offer");
    assert_eq!(
        file_transfer::receive_file(&store, &DenyReceive, &mut receiver),
        Err(TransferError::NotAuthorized)
    );
    assert!(!root2.path().join("cancel.bin").exists());
}

#[test]
fn destination_collision_and_unavailable_storage_fail_safely() {
    let data = b"data";
    let transfer_offer = offer(11, data, "occupied.bin", 4);
    let root = tempfile::tempdir().expect("destination");
    fs::write(root.path().join("occupied.bin"), b"keep").expect("preexisting");
    assert_eq!(
        deliver(
            transfer_offer.clone(),
            vec![
                chunk_for(transfer_offer.id, 0, data),
                TransferPacket::Finish {
                    id: transfer_offer.id
                },
            ],
            root.path(),
        ),
        Err(TransferError::DestinationExists)
    );
    assert_eq!(
        fs::read(root.path().join("occupied.bin")).expect("existing unchanged"),
        b"keep"
    );

    let file_path = root.path().join("not-a-directory");
    fs::write(&file_path, b"x").expect("file");
    assert_eq!(
        ReceiveStore::new(&file_path).err(),
        Some(TransferError::StorageUnavailable)
    );
}

#[test]
fn concurrent_transfers_commit_to_isolated_destinations() {
    let one = b"first concurrent payload".to_vec();
    let two = b"second concurrent payload".to_vec();
    let root_one = tempfile::tempdir().expect("root one");
    let root_two = tempfile::tempdir().expect("root two");
    let offer_one = offer(12, &one, "output.bin", 8);
    let offer_two = offer(13, &two, "output.bin", 8);
    let expected_one = one.clone();
    let expected_two = two.clone();
    let first = thread::spawn(move || complete_transfer(one, offer_one, root_one));
    let second = thread::spawn(move || complete_transfer(two, offer_two, root_two));
    let (sent_one, received_one, output_one, _root_one) = first.join().expect("first joins");
    let (sent_two, received_two, output_two, _root_two) = second.join().expect("second joins");
    assert_eq!(
        sent_one.expect("first send").state,
        TransferState::Completed
    );
    assert_eq!(
        received_one.expect("first receive").state,
        TransferState::Completed
    );
    assert_eq!(
        sent_two.expect("second send").state,
        TransferState::Completed
    );
    assert_eq!(
        received_two.expect("second receive").state,
        TransferState::Completed
    );
    assert_eq!(output_one, expected_one);
    assert_eq!(output_two, expected_two);
}

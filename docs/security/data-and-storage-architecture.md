# Data and storage architecture

## Data classes and ownership

| Data | Owner/store | Sensitivity and retention |
|---|---|---|
| Private identity key | OS-backed CNG/Android Keystore signing provider; opaque reference in engine | Secret; private bytes not exported to PeerLink, never SQLite/log/backup by default; hardware-backed assurance is recorded separately |
| Public identity, DeviceId, trust label/status, grants | SQLite metadata repository | Personal/security data; delete on trust removal per retention policy |
| Pairing attempt and temporary proof state | Memory; short-lived encrypted/protected temporary state only if unavoidable | Secret; expires/cancel clears |
| Endpoint/discovery observations | In-memory cache; optional minimal last-seen metadata | Potentially personal; stale endpoints expire |
| Transfer metadata/status/digest/checkpoints | SQLite; partial content in app-private staging | File names/content metadata may be sensitive; configurable history retention |
| Installed feature metadata/grants/config | SQLite/app config | Security-sensitive; revoke with feature removal |
| Diagnostics | Rotating bounded local store or user export | Redacted; opt-in export and retention controls |
| User files | User-approved filesystem/SAF destination | User owns; no implicit cleanup of completed files |

## Concrete metadata and indexes (logical v1 proposal)

Use app-private SQLite with these logical tables; implementation may normalize columns but must preserve their constraints. `schema_migrations(version PRIMARY KEY, checksum, applied_at)` is append-only. `local_identity_metadata(singleton_id PRIMARY KEY, device_id UNIQUE, public_key_der, certificate_der, key_provider, provider_assurance, opaque_key_ref, created_at)` contains no private key bytes. `trusted_devices(device_id PRIMARY KEY, public_key_der, certificate_der, display_label, trusted_at, last_seen_at, revoked_at)`; index active/revoked status. `feature_grants(grant_id PRIMARY KEY, device_id FK, feature_id, feature_version, operation_scope, destination_grant_id NULL, created_at, expires_at NULL, revoked_at NULL, policy_version)`; index `(device_id, feature_id, revoked_at)`. `transfer_tasks(transfer_id PRIMARY KEY, peer_device_id, direction, safe_display_name, byte_size, digest_algorithm, digest, state, destination_grant_ref, idempotency_key_hash, created_at, updated_at, finished_at, safe_error_code)`; indexes `(state, updated_at)` and `(finished_at)`. `transfer_checkpoints(transfer_id PRIMARY KEY FK, durable_offset, staging_ref, checkpoint_digest, updated_at)`; enforce offset ≤ size in transaction. `connection_history(connection_id PRIMARY KEY, device_id, started_at, ended_at, outcome_code, protocol_version)` indexed by `started_at`. `feature_settings(feature_id, setting_key, schema_version, value_bounded, updated_at, PRIMARY KEY(feature_id, setting_key))`. Detailed diagnostics remain in separate bounded local files; `diagnostic_index` is optional and stores only timestamps, category and correlation ID.

Use foreign keys and transactions for trust+grant changes, transfer state+checkpoint updates, and schema migrations. Each migration runs in a transaction when SQLite permits; record its version/checksum only on success. On failure, roll back and keep the prior schema available; if crash recovery finds a partially applied non-transactional migration, stop secure startup and require a forward repair migration. Never delete trust data or loosen policy to recover from corruption. Make a bounded, app-private database backup before migration, verify it, and retain only the most recent known-good copy. Do not claim backup is tamper-proof.

## Persistence design

SQLite is proposed for local metadata, not secrets or file bytes. Repositories expose transactions and domain-shaped operations; SQL types do not escape storage crate. Migrations are numbered, checksummed, transactional where possible and tested from every released schema. On corruption, preserve a recoverable backup/quarantine and report loss; never silently reset trust state in a way that increases access. DB access is app-private and least privilege.

**Implementation status (PL-IMP-007 + PL-IMP-008):** The Rust `peerlink-engine::transfer_management` service implements only the transfer-specific subset of this logical schema using bundled SQLite, a checksummed transactional schema migration, task/checkpoint transactions, recovery, history, and transfer retention. `PeerLinkEngine::start` now requires the host-selected app-private database path and receive-staging root, owns the manager, and supervises cleanup. The engine does not implement identity, trust, grants or the other repositories listed here; its general `persistent_store` capability remains unavailable. A completed destination with temporarily locked leftover staging remains Completed with a safe cleanup error/checkpoint; cleanup is retried by the engine supervisor. See [PL-IMP-007](../implementation/PL-IMP-007-durable-transfer-management.md) and [PL-IMP-008](../implementation/PL-IMP-008-engine-transfer-lifecycle-integration.md).

### Logical record ownership (schema proposal)

The storage owner defines concrete SQL types only after validating the domain model. Initial logical records are:

| Record | Key and important invariants |
|---|---|
| `local_identity_metadata` | Singleton key reference + public identity + DeviceId + created time; never private key bytes. Identity mismatch is a startup security error, not an overwrite. |
| `trusted_devices` | DeviceId primary key, canonical public identity, user label, trust/revocation timestamps and status; no endpoint is identity. Revoked peer cannot authenticate. |
| `feature_grants` | GrantId, peer DeviceId, feature/version, operation scope, consent reference, created/expiry/revocation version; unique active scope policy to be decided. |
| `transfer_tasks` | TransferId, direction, peer, safe display name, size, digest algorithm/value, state, destination grant reference, timestamps, terminal result and idempotency scope. No file bytes or unrestricted source path. |
| `transfer_checkpoints` | TransferId FK, durable offset, staging object reference, checkpoint digest/context, update time; offset cannot exceed declared size. |
| `feature_settings` | Feature ID, versioned config blob with strict size/schema limits and no secret credentials. |
| `diagnostic_index` | Optional local record index/retention metadata only; detailed redacted logs may use separate bounded file storage. |
| `schema_migrations` | Applied migration version/checksum/time; migration sequence is append-only. |

Trust/grant update and related session-revocation event must be committed before success is reported. Transfer checkpoint and task state update atomically. Checkpoint advances only after staging write is durable according to the platform adapter contract. Foreign-key cascade must not remove completed user files. Set SQLite journal/synchronous policy to preserve committed metadata across process/power loss, and test platform-specific durability; DB encryption is deferred pending platform threat review because OS profile protection and whole-disk encryption assumptions differ.

The old DPAPI/Android AES-GCM wrapping proposal could decrypt PKCS#8 into PeerLink process memory; that is encrypted-at-rest protection only. PL-IMP-002 recommends sign-only CNG/Android Keystore operations with no app export, while recording whether enforcement is Microsoft software KSP, TPM, Android software Keystore, TEE or StrongBox. API-level non-exportability does not prevent a compromised app from asking the provider to sign, and software-backed keys do not resist a compromised OS. Private-key backup is disabled; restoring metadata without the provider key requires identity recreation and re-pairing.

Transfer writes use private staging and safe atomic finalization where filesystem supports it. Checkpoint offsets only after durable write/flush semantics appropriate to platform. Reconcile partial files against metadata after restart; orphan cleanup is conservative and time-bounded.

## Retention, deletion and recovery

Defaults: transfer and connection history 30 days; diagnostic logs 7 days. Clean on startup and at least daily while running. Users can clear either history and revoke a device independently; deletion must remove app-owned DB rows, staging data tied to the deleted transfer and log files, then report residual filesystem/platform failures and retry. Ordinary history stores names, sizes, digests, status, peer label/ID, destination grant reference and timestamps, never file bytes or unrestricted paths. Diagnostic export is user-initiated, previews scope, redacts local addresses, paths, labels, IDs, QR/pairing data and tokens by default, and never includes file content. Clearing history does not remove completed user files. App removal deletes app-private DB, staging and wrapped identity key according to OS behavior; completed files at user-selected destinations remain. No mandatory cloud or automatic backup. Key loss requires new identity/re-pairing.

## Related

[Security](security-architecture.md), [transfer](../connectivity/file-transfer.md), [storage crate](../engine/rust-workspace-and-crate-design.md).

Platform trade-offs and implementation proof gates are detailed in the [connectivity security design review](connectivity-security-design-review.md).

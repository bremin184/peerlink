# Data lifecycle and privacy governance

**Status:** Baseline derived from owner-confirmed PL-DOC-002 decisions.

## Data categories and lifecycle

| Category | Storage and retention | User control |
|---|---|---|
| Identity private key | OS-protected app data; never SQLite/log/cloud; removed with app data under OS behavior | Reset identity or uninstall; key loss requires pairing again |
| Trusted devices/grants | App-private SQLite until revoked/device removed/app data removed | Revoke immediately; closes sessions and invalidates grants |
| Discovery endpoints | Memory only; short-lived and expires | No endpoint persistence requirement |
| Transfer/connection history | SQLite metadata for 30 days by default; no file bytes | Delete at any time; deletion does not delete completed files |
| Diagnostic logs | Bounded local files for 7 days | Clear anytime; export is user-initiated and redacted by default |
| Partial transfer | Private staging/checkpoint while recoverable; clean or report after cancellation/failure | Cancel and see recovery/cleanup result |
| Completed files | User-selected destination/SAF grant; outside history retention | User controls file removal |
| Clipboard/notification content | Read/share only while enabled per peer and permitted; do not retain content in history | Clipboard off by default; disable/revoke per peer |
| Optional telemetry | None in initial product; no network transmission | Any future telemetry needs separate owner approval and explicit opt-in |

## Deletion, export and backup

History deletion removes the corresponding app-owned database records and diagnostic files; it also removes abandoned app-owned staging tied to those records where safe. If storage is unavailable, surface the failure and retry; do not claim deletion until complete. Completed user files are not removed. Removing app data/uninstall removes private DB, partial staging and wrapped identity key according to OS policy; files already finalized in user-selected locations remain. The app does not back up private keys or sync trust/history to cloud. User export must preview data categories and redact local addresses, paths, peer labels/IDs, tokens and pairing material by default; never export file bytes or secrets.

## Privacy validation

Verify that disabled clipboard does not read/send clipboard content; notifications are shared only with explicit grant and OS permission; revoked grants stop future operations; retention cleanup removes expired metadata; clear-history removes metadata but not user files; diagnostic export is redacted; and local core has no cloud/account dependency. See [storage architecture](../security/data-and-storage-architecture.md), [diagnostics](../engineering/observability-and-diagnostics.md), [feature authorization](../platform/feature-module-architecture.md).

# Versioning and compatibility

**Status:** Proposed policy. Version scheme and compatibility windows require approval before public releases.

## Versioned surfaces

| Surface | Recommended policy |
|---|---|
| Windows/Android app | SemVer-style `MAJOR.MINOR.PATCH` for product/API meaning; platform package/build numbers remain monotonic as required by stores. Pre-release labels for internal candidates. |
| Rust engine | Version with application release while embedded; internal crate versions need not promise public SemVer until externally consumed. Public Rust API stability is not promised initially. |
| App-engine bridge | Explicit interface/ABI version, commands/events feature-detected; app and engine ship together initially. Reject incompatible major version clearly. |
| Wire protocol | Independent major/minor version negotiation; major for incompatible semantics, minor for compatible additions. Never infer compatibility from app version. Preserve unknown optional fields; reject unsupported required capability. |
| Feature package | Future package declares own version, engine compatibility range, protocol/capability requirements and permissions. Packaging/runtime deferred. |
| SQLite schema | Monotonic migration ID; transactional migrations with tested upgrade path and explicit rollback/forward-recovery plan. Never map DB schema number to app SemVer. |
| Diagnostics format | Versioned export schema; no guarantee across internal log event names unless documented. |

## Compatibility rules

Every externally visible change identifies affected surface, compatibility behavior and test fixtures. Wire changes require old/new golden tests and peer matrix. App-engine bridge changes require generated binding/API check. Database changes require migration from every supported prior release and interrupted migration test. Breaking protocol upgrades must not silently remove local operation; show an actionable incompatibility message. Deprecation window and number of supported protocol majors need validation based on release cadence.

## Version assignment and release

Owner approves release tags and version. Build provenance ties artifact to immutable source commit and toolchain. Do not use mutable tags for reproducible releases. Hotfix patch releases retain compatibility unless security forces a documented exception.

## Open decisions

Public SemVer commitments; number of protocol majors concurrently supported; bridge ABI stability policy; feature package version policy; DB rollback vs forward-only migrations; update downgrade rules.

## Related

[Protocol](../connectivity/communication-protocol.md), [storage](../security/data-and-storage-architecture.md), [release governance](ci-cd-and-release-governance.md).

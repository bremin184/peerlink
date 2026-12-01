# Feature module architecture

## Purpose and trust model

Feature modules add capability without owning identity, discovery, networking, sessions, cryptography or authorization policy. Essential modules ship bundled. Initial third-party executable extensions are deferred because packaging as a separate file does not create a sandbox. Any later untrusted module requires an approved OS isolation/process boundary and narrow capability IPC.

## Feature contract

Every feature declares: stable reverse-domain ID and version; compatible engine/protocol range; capability versions; platform availability; dependencies; data categories; required permissions; user-facing rationale; commands/events; session requirement; authorization checks; lifecycle start/stop; resource limits; failure isolation; migration/uninstall cleanup; tests. Engine registry validates declarations and grants; remote capability advertisement never creates a local grant.

```text
FeatureDescriptor { id, version, engine_range, platforms, capabilities,
  dependencies, permissions, data_categories }
FeatureHost { initialize(context), execute(command, grant, session), shutdown(deadline) }
```

## Permission and failure rules

Grant is scoped by feature, peer/device and operation, revocable at any time. Sensitive actions may require per-operation UI confirmation. Host checks grants before dispatch and features cannot mint/expand grants. Feature queues and resource budgets are isolated. Failure stops that feature and reports state; engine/session remain available unless a security invariant is compromised. Removing feature revokes grants and preserves unrelated trust.

## Bundled and deferred modules

The first usable product scope includes file transfer, text/link sharing, clipboard synchronization (disabled by default and enabled per device), device status and notification synchronization. Each platform capability must degrade clearly when OS permissions/API support are unavailable. Optional later modules: remote file access, media controls, screen share/control and automation. Package authenticity, signer identity, sandboxing, dependency/update/revocation for third-party executable modules remain a future security design; no third-party executable modules are initially supported.

## Related

[Security architecture](../security/security-architecture.md), [component architecture](../architecture/component-architecture.md), FR-019.

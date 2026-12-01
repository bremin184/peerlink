# Rust workspace and crate design

**Status:** Implemented as the three-crate foundation in PL-IMP-001. This is the current workspace inventory; secure transport and product adapters are not implemented.

```text
peerlink/
  Cargo.toml                    # workspace, shared versions and lints
  Cargo.lock                    # exact resolved dependency graph
  rust-toolchain.toml           # pinned stable compiler/formatter/linter
  rustfmt.toml
  apps/windows/                 # Windows host and native UI (framework TBD)
  apps/android/                 # Kotlin UI, lifecycle and permission handling
  engine/crates/                # Rust workspace members
    crates/
      peerlink-core/            # Domain, use cases, ports, authorization
      peerlink-protocol/        # Protocol Buffers, framing, negotiation
      peerlink-engine/          # Composition, Tokio, TCP/TLS, storage, adapters
  docs/
  tools/                        # Pinned schema generation and validation
```

## Initial crate ownership

| Crate | Owns | Excludes |
|---|---|---|
| `peerlink-core` | Domain IDs/state, use cases, feature authorization, transfer policy and platform/transport/storage ports | UI, OS APIs, concrete network/DB, generated wire types |
| `peerlink-protocol` | Canonical protobuf schema bindings, bounded framing, version/capability negotiation and protocol validation | Domain persistence, sockets, UI, platform types |
| `peerlink-engine` | Composition root, Tokio lifecycle, TCP/TLS, discovery adapters, SQLite repositories and target-gated OS bridges | Product policy duplication; unreviewed trust decisions |

Tests and fixtures begin as module/unit/integration test targets, not a separate support crate. Keep feature modules inside core/engine initially. Do not create a crate for every adapter. Split Windows or Android adapters, storage, transport or bundled features into crates only when a real dependency/build/security boundary needs independent ownership or target isolation. `apps/android` owns Kotlin UI and OS lifecycle; Rust FFI remains a narrow facade.

## Dependency direction

`peerlink-core` defines inward-facing ports and policy; protocol maps bounded wire messages to validated application inputs; engine implements ports and composes services. Apps call the facade. Core never depends on Tokio, SQL, generated protobuf details or UI. Feature logic cannot access a concrete transport or bypass grants. Platform-specific calls remain behind engine adapters.

## Workspace setup gates

The workspace is created at the repository root. The protocol crate's `build.rs` reads the canonical [documentation schema](../connectivity/peerlink-v1.proto) directly and generates Rust types under Cargo `OUT_DIR`; it does not maintain a duplicate `.proto`. Kotlin generation is not implemented and remains a Windows–Android integration task. `protoc` is pinned through `protoc-bin-vendored`; generated files are not hand-edited or committed.

Implemented paths: `engine/crates/peerlink-core`, `engine/crates/peerlink-protocol` and `engine/crates/peerlink-engine`. Workspace manifests, Rust toolchain, formatting, lint policy and dependency lock are at the repository root. Platform adapter crates remain intentionally absent until a real adapter/build boundary exists. Pairing review, Android bridge proof and repository baseline publication are separate gates. See [protocol](../connectivity/communication-protocol.md), [engine API](engine-interface-specification.md), ADR-004/006/009/010/027 and the [Phase 1 report](../audits/implementation-phase-1-report.md).

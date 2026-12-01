# ADR-010: Protocol serialization

**Status:** Accepted for schema serialization and implemented in the Phase 1 protocol crate. PL-IMP-002 adds fixtures and schema-generation reproducibility checks; cross-language proof remains open. **Date:** 2026-12-01.

## Context and options

Wire messages must be language-independent and evolve across separately released peers. Protocol Buffers offer compact schemas, generated bindings and field evolution; CBOR is flexible and compact but needs stricter schema discipline; JSON is inspectable but larger and requires careful typing/limits.

## Decision

Use Protocol Buffers for control messages and typed chunk metadata, with source schemas authoritative and generated types private. No implicit `Any` dispatch. The canonical schema remains `docs/connectivity/peerlink-v1.proto`; the Rust build compiles it through Prost 0.14.6 and `protoc-bin-vendored` 3.3.0, with generated types kept in Cargo's build output. These versions are pinned by the lockfile. PL-IMP-002 adds ClientHello/ServerHello pairing ID fields (tag 8) so the active pairing attempt is transcript-bound, and reserves the unused duplicate IdentityProof nonce at tag 3 because the hello nonces already provide freshness. The schema change is documented in the security review and pairing specification. No Kotlin bindings or production socket implementation exist yet.

## Consequences and validation

Schema governance and compiler version become release dependencies. Rust golden serialization/deserialization vectors, unknown-field behavior, unsupported versions, malformed messages, size boundaries and two clean generation hashes are tested locally/CI. These do not prove Kotlin interoperability. Prost accepts and discards unknown optional fields during decode/re-encode; unknown enum numeric values are retained in the Rust generated type and must be rejected by security-sensitive semantic validators when unsupported. Golden bytes are pinned Rust output, not a claim that protobuf serialization is canonical or that Kotlin must emit identical field ordering. Protobuf is not itself authentication, encryption, canonical transcript encoding or framing. Related: protocol spec, ADR-011, ADR-027.

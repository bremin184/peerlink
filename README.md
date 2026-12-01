# PeerLink architecture documentation

PeerLink is in Implementation Phase 1. This repository contains the approved product/architecture baseline plus a three-crate Rust workspace for the connection domain, protocol foundation and headless engine lifecycle. No secure transport, pairing implementation, Android app or Windows product UI has been created.

## Reading order

1. [Product definition](docs/PEERLINK_PRODUCT_DEFINITION.md) — product source of truth.
2. [Technical interpretation](docs/foundation/product-technical-interpretation.md), [requirements](docs/foundation/functional-requirements.md), [open assumptions](docs/foundation/constraints-and-assumptions.md).
3. [System architecture](docs/architecture/system-architecture.md) and [component boundaries](docs/architecture/component-architecture.md).
4. [Rust engine](docs/engine/rust-engine-architecture.md), [implemented workspace](docs/engine/rust-workspace-and-crate-design.md), [interface](docs/engine/engine-interface-specification.md), [Rust Engine Lab](docs/learning/rust-engine-lab.md).
5. [Protocol specification](docs/connectivity/communication-protocol.md), [canonical v1 schema](docs/connectivity/peerlink-v1.proto), [identity/pairing](docs/connectivity/identity-and-pairing.md), [threat model](docs/security/threat-model.md).
6. [Roadmap](docs/engineering/implementation-roadmap.md) and [validation report](docs/engineering/architecture-validation-report.md).

The PL-DOC-002 audit records the documentation readiness baseline. Current implementation results and phase limits are in [PL-IMP-001 Phase 1 report](docs/audits/implementation-phase-1-report.md).

ADRs are indexed in [docs/decisions](docs/decisions/README.md). The pairing profile remains unreviewed; the engine explicitly reports discovery, identity, authenticated transport and persistence unavailable. This foundation does not establish trusted peers. The repository remains private and licensing undecided. Do not publish or release without owner authorization.

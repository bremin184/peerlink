# Documentation and decision governance

**Status:** proposed. This document assigns authoritative ownership and maintenance rules; architectural policy details remain in `docs/architecture/architecture-governance.md`.

## Source hierarchy

1. Owner-approved product definition governs intended behavior.
2. Owner-approved ADR governs its technical decision scope.
3. The authoritative technical specification governs implementation contracts.
4. Proposed ADR/spec text is a recommendation, not an approved fact; assumption tables identify provisional choices.

When documents conflict, stop affected implementation, identify the passages and propose a minimal reconciliation. Do not silently edit one source. Owner approval is required when product behavior or an approved ADR changes.

## Ownership map

| Information | Authoritative owner |
|---|---|
| Product intent and scope | `docs/PEERLINK_PRODUCT_DEFINITION.md` (product authority) |
| Requirement identifiers and acceptance | `docs/foundation/functional-requirements.md`; map in `requirements-traceability.md` |
| Measurable quality targets | `docs/foundation/non-functional-requirements.md` |
| Technical choice and status | One ADR under `docs/decisions/`; index is navigation only |
| Logical components/dependencies | `docs/architecture/`; crate details in `docs/engine/rust-workspace-and-crate-design.md` |
| Rust engine API/state/lifecycle | `docs/engine/`, by document scope |
| Wire protocol semantics/schema | `docs/connectivity/communication-protocol.md` and future canonical schema files |
| Pairing/security controls | `docs/connectivity/identity-and-pairing.md`, `docs/security/` |
| Platform contracts | `docs/platform/` |
| GitHub/agent authority/handoff | `docs/governance/` |
| Quality gates/build verification | `docs/engineering/testing-and-quality-strategy.md` and governance CI policy |

Other documents link to the owner instead of restating a second contract. A summary is allowed if it does not add conflicting details.

## Identifiers and updates

Requirement IDs use stable prefixes `FR-NNN` and `NFR-NN`; never reuse IDs. Retired requirements remain marked superseded with a replacement link. ADRs use sequential `ADR-NNN`, one decision scope per record, with status Proposed/Accepted/Rejected/Superseded/Deferred. Accepted decisions retain history; changes use a superseding ADR or explicitly recorded amendment. Every contract-affecting change updates the owner document, traceability, affected ADR/index and validation mapping.

## Review and maintenance

Review documentation links, diagrams, terminology, identifiers and version references with each relevant PR. At milestone/release review, compare docs against implementation and report drift. Correct or formally approve deviations before claiming conformance. Only the repository owner accepts milestones and approves changes reserved by governance.

## Related

[Architecture governance](../architecture/architecture-governance.md), [repository policy](repository-and-git-governance.md), [requirements traceability](../foundation/requirements-traceability.md).

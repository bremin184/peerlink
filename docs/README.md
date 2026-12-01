# Documentation map

`PEERLINK_PRODUCT_DEFINITION.md` is the product authority, including PL-DOC-002 owner-confirmed updates. Technical recommendations/status and required proof are in `decisions/README.md`. The documentation-readiness audit is the historical pre-implementation readiness snapshot; current implementation status and gates are in `audits/implementation-phase-1-report.md`.

| Directory | Contents |
|---|---|
| `foundation/` | Interpretation, functional/nonfunctional requirements, constraints, glossary, traceability |
| `architecture/` | Context, logical components, deployment, flows and governance |
| `decisions/` | ADR index and decision records |
| `engine/` | Rust architecture, crate plan, API, domain, lifecycle and error contracts |
| `connectivity/` | Wire protocol, discovery, identity/pairing, orchestration, transport, sessions and transfer |
| `security/` | Security architecture, threat model, data/storage design and PL-SEC-001 review package |
| `platform/` | Windows, Android, application bridge and feature contracts |
| `engineering/` | Quality, diagnostics, CI, coding standards, roadmap and validation |
| `governance/` | Repository/Git rules, Claude permissions, agent handoff, environment, CI/release governance, compatibility, data lifecycle and document authority |
| `audits/` | Evidence-based documentation readiness audits and prioritized gap registers |

Implementation status and scope: [PL-IMP-001 Phase 1 report](audits/implementation-phase-1-report.md), [PL-IMP-002 connectivity architecture validation report](audits/connectivity-architecture-validation-report.md), and [PL-IMP-003 platform cryptography proof of concept](audits/PL-IMP-003-platform-cryptography-poc-report.md). The [Rust Engine Lab](learning/rust-engine-lab.md) walks through the implemented foundation in small stages.

Recommended baseline reads: `audits/documentation-readiness-audit.md`, then `engineering/architecture-validation-report.md` for historical architecture validation context.

For repository operations, read `governance/repository-and-git-governance.md`; for moving work between agents, follow `governance/agent-handoff-and-command-chain.md`. Those files define process and approval boundaries without duplicating component architecture.

The [PL-SEC-001 internal security review](security/PL-SEC-001-independent-security-review.md) and its [completion report](security/PL-SEC-001-completion-report.md) record the current security gate. Independent review is still pending; the package is not security approval.

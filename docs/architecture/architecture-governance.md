# Architecture governance

## Rules

1. Product behavior traces to PL-PD-001 or an approved product change. Technical proposals do not silently rewrite it.
2. Domain crates depend only on domain types and standard abstractions; platform, UI, storage implementation and transport adapters stay outside the domain.
3. Features use shared identity, authorization, session, messaging and transfer services. No feature-owned networking or cryptography.
4. Every wire change updates the authoritative protocol schema/spec, compatibility policy, fixtures and traceability row.
5. Security-sensitive changes (identity, key handling, pairing, authorization, parser limits, crypto config) require threat review and security tests before acceptance.
6. New dependencies require maintenance, license, platform, vulnerability, feature-scope and alternatives review, recorded in PR/ADR as appropriate.
7. Public engine interfaces require API review, lifecycle/error/cancellation semantics and compatibility notes.
8. Architecture exceptions must name owner, reason, affected documents, risk, expiry/review date and removal criteria.
9. Material choices have ADRs. Proposed decisions stay Proposed until approval; update all references when status changes.
10. No undocumented interface invention: implementation tasks first read the authoritative component and interface specification, then update docs/ADR before divergent implementation.

## Review and drift control

Pull requests identify affected requirement IDs and docs. CI checks formatting, tests, schema compatibility and dependency boundaries. Periodically compare dependency graph, crate APIs and wire schemas to docs. An implementation mismatch is either corrected or documented and approved; generated docs do not override these specifications.

Repository ownership, branch/commit rules, agent permissions and PR gates are defined in [repository and Git governance](../governance/repository-and-git-governance.md). Transfer between agents follows the [handoff command chain](../governance/agent-handoff-and-command-chain.md). This document owns architectural change policy; governance documents own GitHub operations.

## Related

[ADR index](../decisions/README.md), [coding standards](../engineering/coding-and-development-standards.md), [root CLAUDE.md](../../CLAUDE.md).

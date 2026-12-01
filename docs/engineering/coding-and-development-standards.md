# Coding and development standards

## Rust

Use stable Rust, safe Rust by default, explicit module visibility and small modules organized by ownership. `unsafe` is forbidden unless an ADR/review explains necessity, invariants, encapsulation and tests. Avoid `unwrap`/`expect` on operational input paths; handle errors explicitly. Async functions must not block executor threads; do not hold locks across await. Bound allocations, channels and peer-controlled parsing. Avoid global mutable state and hidden runtime creation.

Names match domain glossary. Public APIs document lifecycle, cancellation, errors, ownership and thread-safety. Wire generated types remain private behind protocol mapping. Dependencies are minimal, maintained, license-compatible and reviewed for platform support/security.

## Documentation, review and definition of done

Before editing, inspect authoritative spec, repository state, existing code and related ADR. Implement one bounded milestone; update docs first when interface/behavior changes. Review checks requirement IDs, architecture dependencies, security/privacy, tests and diagnostics. Done means code formatted/linted, relevant tests pass with evidence, docs/contracts updated, migration/schema compatibility checked, no secrets logged, and limitations recorded. Do not silently change accepted decisions or invent undocumented interfaces. Agent Git permissions, approval gates and exact handoff procedure are normative in `docs/governance/`; follow them for branch, commit, push and transfer-of-work actions.

## Related

[Architecture governance](../architecture/architecture-governance.md), [root CLAUDE.md](../../CLAUDE.md).

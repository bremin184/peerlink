# ADR-023: Feature module architecture

**Status:** Proposed; third-party execution deferred. **Date:** 2026-12-01.

## Context and options

Product requires bundled essentials and future installable features. In-process native plugins are easy but share full process authority; separate process or OS sandbox can limit authority but costs platform work; declarative workflow modules reduce arbitrary code risk.

## Decision

Recommend common feature descriptor/command/event/permission contract for bundled modules. Do not enable third-party executable packages in initial release. Packaging/signing alone is not isolation; future execution model requires an OS-enforced boundary, narrow IPC and independent threat review.

## Consequences and validation

Core extensibility is established without claiming sandboxing. Third-party feature catalog remains blocked until isolation, update/revocation and permission model are approved. Related: feature architecture, threat model.

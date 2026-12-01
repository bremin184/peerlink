# ADR-024: Error handling strategy

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Platform/network/storage failures are expected, but security rejection and programming defects need distinct handling. String-only errors are unstable; panics for routine failures break reliability; broad retries can amplify attacks.

## Decision

Recommend typed domain/infrastructure/security/resource errors, stable safe codes at app boundary, retryability policy at service layer and finite cancellable backoff. Authentication failures never downgrade/retry as trusted; defects are surfaced and contained, not silently treated as network errors.

## Consequences and validation

Clear UI mapping and tests; error taxonomy must evolve compatibly. Validate cleanup, correlation and redaction. Related: engine error specification, ADR-025.

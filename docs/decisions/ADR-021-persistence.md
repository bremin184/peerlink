# ADR-021: Persistent metadata storage

**Status:** Accepted engineering recommendation for documentation. **Date:** 2026-12-01.

## Context and options

Local trust and transfer history must survive restart without remote DB. SQLite is embedded, transactional and broadly supported; custom files reduce dependencies but complicate migration/concurrency; remote storage violates independence.

## Decision

Use SQLite for non-secret metadata via repository interfaces and versioned checksummed migrations. Logical schema, records, indexes, retention and corruption behavior are specified in data-and-storage-architecture.md. Never persist private keys or file content in ordinary tables.

## Consequences and validation

Reliable local transactions; migrations and corruption handling are required. Validate Android/Windows driver support, backup behavior, DB locking and recovery. Related: data/storage architecture, ADR-022.

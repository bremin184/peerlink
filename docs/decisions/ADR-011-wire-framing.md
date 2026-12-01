# ADR-011: Wire framing

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

TCP provides bytes, not application message boundaries. Delimiter framing complicates binary content; varint length is compact but parser complexity; fixed-width length prefix is simple and bounded.

## Decision

Recommend unsigned 32-bit network-byte-order frame length followed by encoded message, with strict pre-allocation ceiling and field/depth limits. Streaming data remains chunked with negotiated maximum. Values in protocol spec are provisional.

## Consequences and validation

Simple parser, four-byte overhead; limits must be platform-tested and applied before allocation. Fuzz truncated/oversized/zero lengths and partial reads/writes. Related: protocol specification, ADR-010.

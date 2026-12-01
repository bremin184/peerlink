# ADR-018: Local device discovery

**Status:** Accepted engineering recommendation for documentation. **Date:** 2026-12-01.

## Context and options

Local discovery must work without a central directory. mDNS/DNS-SD is common on LAN but multicast can be filtered; QR/manual bootstrap gives user-mediated fallback. Broadcast custom UDP would add protocol and abuse risk.

## Decision

Use DNS-SD/mDNS for best-effort candidate discovery and the QR/same-SAS fallback defined in identity-and-pairing.md. Service records reveal minimal locator data and never authenticate or trust. Use Windows Win32 DNS-SD APIs and Android `NsdManager` adapters behind one discovery port; do not use discovery APIs to grant trust.

## Consequences and validation

Convenient LAN discovery but not guaranteed across guest Wi-Fi/VPN/firewalls. Test interface churn, spoofing, duplicate/expiry, permissions and disabled multicast. Related: discovery spec, ADR-013/019.

## PL-IMP-004 implementation note

The development CLI uses `mdns-sd` 0.22.0 as an optional safe-Rust DNS-SD harness adapter on non-Android targets, so developers can exercise real local advertisements without introducing unsafe Win32 FFI in the shared Rust crate. This does **not** replace the accepted Windows Win32 DNS-SD production adapter decision. The Android proof uses native `NsdManager`, but remains in the cryptography PoC and is not integrated with a production app/Rust bridge. Production adapters and live Windows/Android LAN validation remain open.

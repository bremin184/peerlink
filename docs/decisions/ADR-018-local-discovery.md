# ADR-018: Local device discovery

**Status:** Accepted engineering recommendation for documentation. **Date:** 2026-12-01.

## Context and options

Local discovery must work without a central directory. mDNS/DNS-SD is common on LAN but multicast can be filtered; QR/manual bootstrap gives user-mediated fallback. Broadcast custom UDP would add protocol and abuse risk.

## Decision

Use DNS-SD/mDNS for best-effort candidate discovery and the QR/same-SAS fallback defined in identity-and-pairing.md. Service records reveal minimal locator data and never authenticate or trust. Use Windows Win32 DNS-SD APIs and Android `NsdManager` adapters behind one discovery port; do not use discovery APIs to grant trust.

## Consequences and validation

Convenient LAN discovery but not guaranteed across guest Wi-Fi/VPN/firewalls. Test interface churn, spoofing, duplicate/expiry, permissions and disabled multicast. Related: discovery spec, ADR-013/019.

# Observability and diagnostics

## Events and correlation

Use structured tracing with operation ID, request/correlation ID, session ID (opaque), device ID only where needed, component, event code, timestamp and outcome. Never use file content, clipboard contents, keys, QR tokens, signatures or raw auth frames as span fields. Endpoint/IP data is personal; minimize and redact for export.

## Signals

Record counters/gauges for discovery candidates/expiry, connection-stage outcome and duration, session state, transfer bytes/progress/retries, bounded queue saturation and adapter capability failures. Metrics are local and aggregate; no telemetry upload is assumed. Diagnostic levels can be configured, but sensitive fields remain forbidden at every level.

## Export and troubleshooting

Local diagnostics use bounded rotating storage and retention policy. User explicitly initiates export and sees scope before sharing. Include safe error codes, versions, platform capabilities and relevant timing; exclude content and secrets. Support “why unavailable” distinctions: permission denied, no interface, multicast blocked, incompatible peer, auth rejected, firewall/refusal, app suspended.

## Failure behavior and tests

Diagnostics failure must not break transfers or security decisions. Tests scan structured logs and exports for sentinel secrets/content, verify correlation from command to terminal result, verify queue saturation and ensure diagnostics cannot retain unbounded peer-controlled strings.

## Related

[Errors](../engine/error-handling-and-recovery.md), [security](../security/security-architecture.md), [NFR-13](../foundation/non-functional-requirements.md).

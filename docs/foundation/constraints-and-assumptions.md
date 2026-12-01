# Constraints and assumptions

## Explicit product constraints (facts from PL-PD-001 and PL-DOC-002)

- Windows and Android are initial, first-class peers; Rust is the shared-engine direction and Kotlin may handle Android-native integration.
- Local pairing, trust, discovery, secure communication and transfer cannot require an account, internet or central service.
- Either peer may initiate supported operations. Discovery is not authentication or authorization.
- Users control trust, feature permissions and sensitive actions. Network configuration must not be changed silently.
- Platform limitations are real; Android background execution, clipboard and filesystem access vary by OS/API.
- Cryptography must use established reviewed protocols/libraries; do not invent algorithms.
- Essential services are bundled. Installable features are untrusted until package authenticity, compatibility and permissions are verified.
- No identical capability guarantee across platforms. Cloud, relay, marketplace, remote control and additional platforms are not initial requirements.
- Supported floors are Windows 10 version 22H2, Windows 11 and Android 10/API 29. Windows-to-Android is required for first release; Windows-to-Windows is supplemental.
- Clipboard sync is off by default and configured per peer. Trusted peers may auto-send files only under receiver-configured per-peer policy and destination; trust is not filesystem authorization.
- History defaults are 30 days for transfer/connection records and 7 days for diagnostics; users may delete retained history. No file bytes in ordinary history.
- Pairing uses QR-assisted bootstrap, visual short-code matching and confirmation on both devices. Reconnection authenticates automatically; no recurring code prompts.
- Only official bundled modules initially; no mandatory cloud/account. Repository remains private and license undecided.

## Provisional technical assumptions (not approved facts)

| ID | Assumption | Consequence if false / validation |
|---|---|---|
| A-01 | One Rust engine instance runs in each application process; no standalone daemon in initial release | Revisit if OS lifecycle or background transfer needs demand a separately managed service. |
| A-02 | Initial transport is TCP over existing IP connectivity with TLS 1.3 | Validate Android networking, firewall UX, and whether native DNS-SD resolves usable addresses. |
| A-03 | UI-to-engine uses an in-process generated FFI on Android and direct facade on Windows | Validate crash isolation, UI responsiveness, Android lifecycle and packaging; Windows UI remains TBD. |
| A-04 | Optional third-party native executable plugins are deferred; initial feature modules are built-in/trusted product code | Any third-party executable feature requires a separately approved isolation/security architecture. |
| A-05 | Protocol Buffers used for control messages, with explicit length-delimited framing and streaming transfer chunks | Keep one versioned `.proto` source for Rust/Kotlin generation; validate toolchain and evolution. |
| A-06 | Persistent metadata in SQLite; secrets via OS key protection, never plaintext DB | Validate Android Keystore and Windows DPAPI lifecycle/recovery. |

## Risks and constraints outside project control

Firewalls may block inbound connections; networks may isolate clients; multicast may be filtered; Android can suspend apps; OS permission APIs differ; endpoint addresses change. TCP reachability is not guaranteed across NAT or separate networks. Without relay, remote-network connectivity is not promised. Third-party package sandboxing is unresolved and security critical.

## Deferred technical decisions and validation gates

1. Pairing cryptographic profile is specified in ADR-016/017 and requires independent security review before implementation.
2. Windows UI framework and Windows application packaging remain deferred.
3. Exact stable Rust/Kotlin/Gradle/SDK versions, CPU ABIs and toolchain update cadence are selected when implementation is authorized.
4. Protocol schema tags and pinned generator versions are finalized in the canonical schema before implementation.
5. Resource caps, storage quota and release-gated performance targets require reference-device measurements.

Items above are explicit deferred engineering decisions, not unknown product requirements. Pairing security review blocks trusted connection implementation; toolchain/API proofs block the corresponding integration implementation; Windows UI/packaging blocks product release planning but not domain/protocol documentation.

## Related

[Technical interpretation](product-technical-interpretation.md), [ADRs](../decisions/README.md), [validation report](../engineering/architecture-validation-report.md).

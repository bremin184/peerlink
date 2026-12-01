# PeerLink — Product Definition

**Document ID:** PL-PD-001
**Version:** 1.1
**Status:** Proposed — Product Baseline with Owner Decisions Integrated (PL-DOC-002)
**Product:** PeerLink
**Platforms:** Windows and Android (initial release)
**Architecture Direction:** Local-first, offline-first, peer-to-peer, modular

---

## 1. Product Overview

### 1.1 Product Vision

PeerLink is a cross-device productivity and integration platform that connects personal computing devices and enables them to work together as a coherent environment.

The initial product connects Windows computers and Android devices, allowing users to share information, transfer files, synchronize selected activities, access device capabilities and perform authorized actions across their devices.

PeerLink is not intended to be merely a file-transfer application or a basic alternative to Microsoft Phone Link. Its broader purpose is to establish a secure, extensible foundation for cross-device interaction.

The product should make the boundary between a user's devices less restrictive while preserving the independence of each device.

### 1.2 Core Product Concept

A user should be able to:

- Discover nearby devices.
- Establish trusted relationships between devices.
- Connect securely without requiring a central server.
- Transfer files and information in either direction.
- Share clipboard content.
- Exchange links, text and other supported content.
- Access permitted capabilities of another connected device.
- Monitor the availability and connection status of trusted devices.
- Add optional capabilities as the product evolves.
- Continue using essential local functionality without an internet connection.

The system must support bidirectional communication. Neither Windows nor Android should be permanently designated as the server or client.

### 1.3 Product Positioning

PeerLink should be developed as a **cross-device productivity and integration platform**, rather than a single-purpose synchronization utility.

Its architecture must support the gradual introduction of additional capabilities without requiring fundamental redesign of the core engine.

---

## 2. Product Goals

The primary goals are:

1. **Seamless connectivity:** Make connecting and interacting with a user's devices straightforward.
2. **Local independence:** Make essential functionality available without accounts, cloud services or internet connectivity.
3. **Secure communication:** Establish authenticated, encrypted and explicitly trusted device relationships.
4. **Bidirectional interaction:** Allow either device to initiate supported operations.
5. **Productivity integration:** Enable devices to share useful resources and capabilities.
6. **Extensibility:** Support optional installable features as the product grows.
7. **Platform integration:** Use native platform capabilities where necessary while maintaining a coherent product experience.
8. **Reliability:** Handle network changes, interruptions, device sleep and reconnection without unnecessarily disrupting the user.
9. **User control:** Give users control over permissions, device access, data sharing and potentially disruptive network operations.
10. **Long-term adaptability:** Provide a foundation for additional platforms, transports and optional remote connectivity.

---

## 3. Target Platforms and Users

### 3.1 Initial Platforms

- Windows desktop computers.
- Android smartphones and tablets.

Both platforms are first-class participants in the PeerLink ecosystem.

### 3.2 Future Platforms

The architecture should avoid unnecessary assumptions that prevent future support for:

- Linux.
- macOS.
- Additional mobile platforms.

Future support is an architectural consideration, not a commitment to deliver these platforms in the initial release.

### 3.3 Target Users

PeerLink is intended for people who regularly use multiple computing devices and want those devices to cooperate.

Relevant use cases include:

- Students working between a phone and computer.
- Developers and technical professionals.
- Office and productivity users.
- Users transferring information between personal devices.
- Users who want local alternatives to cloud-dependent device integration.

---

## 4. Core Product Principles

### 4.1 Local-First and Offline-First

Essential operations must function over available local connectivity without requiring:

- A PeerLink account.
- A cloud server.
- An internet connection.
- A centrally managed device directory.

Internet connectivity may improve some experiences, but it must not be a prerequisite for local device discovery, pairing, trusted-device communication or local file transfer.

### 4.2 Peer-to-Peer Operation

Both devices must be capable of initiating and accepting connections.

A device's role may vary depending on the operation. For example, a Windows computer may receive a file in one operation and initiate a file transfer in another.

### 4.3 Minimal Network Disruption

PeerLink should prefer existing network connectivity, including available Wi-Fi and Ethernet interfaces.

It must not silently:

- Change the system's default gateway.
- Modify routing tables in ways that disrupt normal connectivity.
- Disconnect existing Wi-Fi connections.
- Enable a hotspot.
- Disable network interfaces.
- Change network configuration to force a connection.

If an alternative connection method requires potentially disruptive configuration, PeerLink must explain the consequences and request explicit user approval.

### 4.4 Secure by Design

Security must be foundational rather than added after feature development.

Users must be able to distinguish:

- A discovered device.
- A paired or trusted device.
- A currently reachable device.
- An actively connected device.

Discovery alone must never grant access to another device.

### 4.5 Modular Product Architecture

The product must have a stable shared engine and a modular feature architecture.

Feature development must not result in separate implementations of:

- Device identity.
- Trust management.
- Discovery.
- Transport management.
- Secure communication.
- Session management.

Features must consume shared engine capabilities through defined interfaces.

### 4.6 User-Controlled Integration

Device capabilities must not automatically become accessible merely because two devices are connected.

Access to sensitive operations must be controlled by permissions, user approval and platform security restrictions.

---

## 5. Product Architecture at the Capability Level

PeerLink consists of four conceptual parts.

### 5.1 Shared Core Engine

The engine provides foundational capabilities required by the applications and feature modules.

It is responsible for:

- Device identity.
- Trust and pairing.
- Device discovery.
- Secure communication.
- Connection orchestration.
- Transport management.
- Session management.
- Messaging and event delivery.
- Capability negotiation.
- Transfer coordination.
- Persistent device metadata.
- Diagnostics and recovery.

The engine is not a feature plugin. It is a foundational product component.

### 5.2 Platform Applications

The initial applications are:

- PeerLink for Windows.
- PeerLink for Android.

They provide user interfaces, platform-specific integrations, permissions and lifecycle management.

The applications should expose a coherent experience while respecting differences between Windows and Android.

### 5.3 Bundled Features

Essential first-party capabilities are included in the normal installation.

They should work without requiring users to discover, download or separately install critical functionality.

### 5.4 Installable Features

Additional capabilities can be installed when users need them.

This model allows PeerLink to grow without forcing every user to install every available capability.

The feature architecture must support future first-party and, subject to security and governance requirements, third-party extensions.

---

## 6. Feature Packaging Strategy

### 6.1 Packaging Principle

PeerLink will use a hybrid packaging model:

- Necessary capabilities are bundled.
- Additional capabilities are installable.
- The core engine and its essential services are always available.
- Optional capabilities can evolve independently where technically appropriate.

This is a confirmed product requirement.

### 6.2 Bundled Capabilities

The following capabilities should be bundled as part of the essential product experience.

| Capability | Purpose |
|---|---|
| Device discovery | Find available PeerLink devices |
| Device identity | Establish and maintain device identities |
| Pairing and trust | Establish trusted device relationships |
| Secure connectivity | Establish authenticated encrypted communication |
| Connection management | Manage connection state and recovery |
| Session management | Maintain active communication sessions |
| File transfer | Send and receive files |
| Text and link sharing | Exchange text and URLs |
| Clipboard synchronization | Share permitted clipboard content |
| Device status | Display availability and connection information |
| Transfer management | Track ongoing and queued transfers |
| Notifications integration | Support authorized notification synchronization |

Some bundled capabilities may be configurable or disabled by default, depending on privacy, permissions and platform restrictions.

Bundled does not mean automatically enabled or unrestricted.

### 6.3 Optional Installable Capabilities

The following capabilities are candidates for optional installation.

| Capability | Purpose |
|---|---|
| Media controls | Control supported media playback on another device |
| Screen sharing and mirroring | View another device's screen where supported |
| Remote interaction | Perform explicitly authorized interactions |
| Advanced automation | Create cross-device workflows |
| Advanced device integration | Add specialized integrations as they become available |
| Additional synchronization modules | Support additional categories of synchronized information |

Some features may be available only on specific platforms or require additional permissions.

The architecture must not assume that every capability is technically available on both Windows and Android.

### 6.4 Installable Feature Distribution

The product should be designed to support multiple acquisition methods over time:

1. **Official feature catalogue:** A future official catalogue through which users can discover and install approved PeerLink features.
2. **Local package installation:** Users can install compatible feature packages obtained independently of the catalogue.
3. **Third-party extensions:** A future ecosystem in which external developers can create extensions using documented PeerLink interfaces.

The official catalogue is a future capability, not a prerequisite for the initial release.

### 6.5 Extension Security and Governance

Installable features must not be treated as automatically trusted.

The architecture must account for:

- Package authenticity and signing.
- Publisher identity.
- Version and compatibility verification.
- Declared permissions and capabilities.
- User approval before granting sensitive permissions.
- Installation, update and removal.
- Dependency management.
- Failure isolation and recovery.
- Revocation of compromised or untrusted packages.
- Compatibility between feature packages and engine versions.

The architecture team must evaluate an appropriate execution and isolation model.

Do not assume that a native extension is safely sandboxed merely because it is distributed as a separate package. The actual security boundary must be documented and justified.

An optional feature must not be allowed to bypass the engine's identity, trust, session or security mechanisms.

### 6.6 Essential Capability Protection

The following must remain foundational and must not depend on an optional feature package:

- Device identity.
- Pairing and trust.
- Secure connectivity.
- Connection orchestration.
- Session management.
- Core diagnostics.
- Feature permission enforcement.

Removing an optional feature must not compromise the core engine or other installed features.

---

## 7. Functional Product Requirements

### 7.1 Device Discovery

Users must be able to discover other PeerLink devices.

Requirements:

- Support automatic discovery on compatible local networks.
- Support QR-assisted pairing as an alternative discovery and bootstrap mechanism.
- Distinguish discovery from authentication.
- Handle changing network addresses.
- Avoid assuming that devices are always on the same network.
- Provide useful feedback when discovery is unavailable.

Discovery must not grant trust or access.

### 7.2 Device Pairing and Trust

Users must be able to establish trusted relationships between devices.

Requirements:

- Support secure pairing between Windows and Android.
- Provide a user-verifiable pairing process.
- Persist trusted-device relationships.
- Allow users to revoke trust.
- Support multiple trusted devices.
- Avoid requiring repeated pairing for ordinary reconnections.
- Authenticate each new connection independently.

Pairing and active connectivity are separate concepts. A trusted device can be offline or unreachable without losing its trusted status.

### 7.3 Connectivity and Sessions

PeerLink must establish secure bidirectional communication between trusted devices.

Requirements:

- Either device can initiate supported operations.
- Connection establishment must be independent of feature-specific logic.
- Sessions must support multiple feature operations.
- Connections must recover from temporary interruptions where possible.
- Network changes must be handled without unnecessary user intervention.
- Connection state must be visible and understandable.
- The system must not confuse a trusted device with an active session.

### 7.4 File Transfer

File transfer is an essential bundled feature.

Requirements:

- Send files from Windows to Android.
- Send files from Android to Windows.
- Support multiple files.
- Support large files without requiring the entire file to reside in memory.
- Show transfer progress.
- Support cancellation.
- Handle interruptions.
- Support resumable transfers where technically possible.
- Maintain transfer history and status.
- Provide configurable destination behaviour.
- Avoid overwriting existing files without appropriate user control.

The architecture must allow transfers to continue or recover appropriately when a device temporarily becomes unavailable.

### 7.5 Text, Links and Content Sharing

Users must be able to share:

- Plain text.
- URLs.
- Other supported content types.

Requirements:

- Initiate sharing from either device.
- Display received content clearly.
- Allow users to copy received text.
- Provide a controlled option to open received links on the receiving device.
- Avoid automatically opening untrusted links without user action.

Future versions may expand support to additional content types.

### 7.6 Clipboard Synchronization

Users should be able to copy content on one device and paste it on another.

Requirements:

- Support configurable clipboard synchronization.
- Allow users to enable or disable it.
- Clearly communicate which devices participate.
- Respect platform clipboard permissions and restrictions.
- Avoid uncontrolled synchronization loops.
- Avoid silently synchronizing sensitive clipboard content where the platform permits filtering or user control.

Clipboard synchronization must be treated as a privacy-sensitive feature.

### 7.7 Remote File Access

PeerLink should support browsing and retrieving permitted files from another trusted device.

Potential operations:

- Browse approved directories.
- View file metadata.
- Retrieve selected files.
- Download files to the local device.

Access must be permission-controlled.

The system must not assume unrestricted filesystem access on Android or Windows.

Remote file access should build on the shared engine and transfer infrastructure rather than creating a separate networking implementation.

### 7.8 Device Status and Availability

Users should be able to understand the state of their devices.

Relevant information may include:

- Online or offline status.
- Current connection state.
- Last successful contact.
- Battery information where available and permitted.
- Available connectivity information.
- Active transfers.
- Supported device capabilities.

The application must clearly distinguish information that is unavailable from information indicating a device is offline.

### 7.9 Transfer Queue and Management

PeerLink should provide a persistent transfer management experience.

Requirements:

- Display active transfers.
- Display completed and failed transfers.
- Allow users to cancel transfers.
- Support retry where appropriate.
- Preserve enough transfer metadata to recover interrupted operations.
- Avoid silently duplicating completed transfers.

The architecture must define how transfer state is persisted and reconciled after application restarts.

### 7.10 Notifications

PeerLink should support authorized notification synchronization.

Requirements:

- Respect operating-system notification permissions.
- Allow users to control which notifications are shared.
- Avoid assuming all notification content can be accessed.
- Make platform-specific restrictions visible.
- Provide an extensible foundation for future notification actions where supported.

### 7.11 Media Controls

Media controls are an optional installable capability.

Potential functionality:

- View currently playing media information.
- Play or pause supported media.
- Skip tracks where supported.
- Control compatible media sessions.

The implementation must use supported operating-system APIs and respect application-level restrictions.

### 7.12 Screen Sharing and Remote Interaction

Screen sharing and remote interaction are optional advanced capabilities.

Potential functionality:

- View a supported device screen.
- Initiate an explicitly authorized remote interaction.
- End an active sharing or control session.
- Display a clear indication when remote access is active.

These capabilities must be designed around platform permissions, user consent and security restrictions.

They must never silently enable unrestricted remote access.

### 7.13 Automation and Workflows

PeerLink should eventually support user-defined cross-device workflows.

Examples:

- Automatically offer to send a file to a selected device.
- Trigger a notification when a transfer completes.
- Perform an authorized action when a trusted device becomes available.
- Coordinate selected operations between devices.

Automation must use explicit permissions and predictable execution rules.

It should not become a mechanism for bypassing platform security or user consent.

---

## 8. User Experience Requirements

### 8.1 General Experience

The applications should feel like two parts of one product.

Users should be able to understand:

- Which devices are trusted.
- Which devices are currently reachable.
- Which device is connected.
- Which capabilities are available.
- Which features are installed.
- Which permissions have been granted.
- What operations are currently running.

### 8.2 Connection Experience

The initial pairing experience should be straightforward.

The system should minimize manual configuration while making security decisions understandable.

QR-assisted pairing should be available when automatic discovery is unavailable or unsuitable.

### 8.3 Feature Discovery

Users should be able to distinguish:

- Essential bundled features.
- Optional installed features.
- Available but uninstalled features.
- Features unavailable on their current platform.
- Features requiring additional permissions.

The interface should not imply that a feature is supported when the underlying platform cannot provide it.

### 8.4 Consistent Behaviour with Platform Adaptation

PeerLink should aim for feature parity where possible.

However, identical functionality must not be forced across platforms when their operating-system capabilities differ.

Instead:

- Shared capabilities should behave consistently.
- Platform-specific capabilities should be clearly identified.
- Unsupported operations should be communicated.
- Platform limitations should not be disguised as generic connection failures.

---

## 9. Connectivity and Network Behaviour

### 9.1 Preferred Connectivity

PeerLink should prefer existing connectivity and select an appropriate available transport.

The initial architecture should prioritize ordinary local network communication.

Potential future connectivity mechanisms include:

- TCP-based local communication.
- QUIC.
- Bluetooth Low Energy for discovery or bootstrap.
- Wi-Fi Direct.
- USB connectivity.

These mechanisms must be evaluated independently. Discovery and data transport are not necessarily the same operation.

### 9.2 Connection Selection

The system should eventually select the most appropriate connection based on factors such as:

- Reachability.
- Security.
- Reliability.
- Throughput.
- Latency.
- Battery consumption.
- Network disruption.
- Operation requirements.

Connection selection must not silently sacrifice normal device connectivity.

### 9.3 Network Changes

PeerLink must tolerate:

- Wi-Fi changes.
- Network address changes.
- Temporary network loss.
- Device sleep and wake.
- Application suspension.
- Temporary unavailability of the peer device.

Reconnection should use existing trust relationships where possible without requiring users to repeat pairing.

---

## 10. Cloud and Remote Connectivity Strategy

### 10.1 Initial Product Requirement

The initial product must not require cloud infrastructure for essential local functionality.

The following must remain locally operable:

- Device identity.
- Pairing.
- Local discovery.
- Trusted-device management.
- Secure local communication.
- Local file transfers.
- Other supported local feature operations.

### 10.2 Future Cloud Extension

Cloud services are a possible future extension.

Potential services include:

- Remote device discovery.
- Relay when direct connectivity is unavailable.
- Optional account and device management.
- Optional configuration backup.
- Optional configuration synchronization.
- Additional device coordination services.

These are future capabilities, not initial product dependencies.

### 10.3 Cloud Independence

The architecture must preserve a clean boundary between local operation and optional remote services.

The future addition of cloud capabilities must not require rebuilding the local connectivity model.

If cloud services are unavailable, essential local operations must continue to function.

Users should not be forced to create an account simply to connect two devices on their local network.

---

## 11. Security, Privacy and User Control

Security and privacy are product requirements, not optional implementation enhancements.

The product must support:

- Cryptographically strong device identity.
- Authenticated communication.
- Encrypted communication.
- Explicit device pairing.
- Persistent trust management.
- Revocation of trusted devices.
- Feature-level permissions.
- User authorization for sensitive actions.
- Secure handling of private keys.
- Protection against unauthorized feature packages.
- Clear indication of active remote operations.

PeerLink must not implement its own cryptographic algorithms when established, reviewed libraries and protocols are available.

The architecture must define the threat model and security boundaries before implementation.

Sensitive operations, including clipboard synchronization, remote file access, screen sharing and remote control, require appropriate user-facing permission controls.

---

## 12. Data and Persistence Requirements

PeerLink must maintain enough local state to support reliable operation across application restarts.

Potential persistent information includes:

- Device identity metadata.
- Trusted-device records.
- Device preferences.
- Installed feature metadata.
- Feature permissions.
- Transfer history.
- Interrupted transfer state.
- Application configuration.
- Diagnostics where appropriate.

The product must distinguish ordinary application metadata from sensitive secrets.

Private keys and other sensitive credentials must use appropriate operating-system-backed protection where available.

The architecture should support local persistence without depending on a remote database.

---

## 13. Reliability and Operational Requirements

PeerLink should:

- Recover gracefully from temporary connectivity loss.
- Handle application restarts.
- Avoid unnecessary loss of transfer state.
- Provide useful error information.
- Avoid crashing the entire application because an optional feature fails.
- Handle unavailable platform capabilities.
- Manage resource consumption responsibly.
- Respect Android lifecycle and background-execution restrictions.
- Avoid assuming the application can remain permanently active in the background.

The Windows and Android applications must each have a defined lifecycle strategy.

The core engine should be independently testable without requiring the graphical user interfaces to be running.

---

## 14. Initial Product Scope

The first implementation should establish the foundation rather than attempting to implement every planned feature immediately.

### 14.1 Foundational Scope

The initial engineering foundation should establish:

1. Shared Rust engine architecture.
2. Device identity.
3. Trusted-device management.
4. Secure communication.
5. Basic discovery.
6. QR-assisted pairing.
7. Bidirectional connectivity.
8. Connection and session management.
9. Diagnostics and error handling.
10. A testable engine interface.

### 14.2 Initial User-Facing Capabilities

Once the foundation is reliable, the first practical product experience should prioritize:

1. Pairing Windows and Android devices.
2. Displaying trusted and reachable devices.
3. Sending files in either direction.
4. Sharing text and links.
5. Clipboard synchronization with user controls.
6. Transfer progress and history.
7. Reliable reconnection.

### 14.3 Later Product Expansion

Subsequent development can introduce:

- Remote file browsing.
- Notification synchronization.
- Device status integration.
- Media controls.
- Screen sharing.
- Remote interaction.
- Automation.
- Installable feature packages.
- Additional transport mechanisms.
- Optional cloud services.

This ordering is a product delivery direction, not a rigid technical dependency list. The architecture should identify any necessary changes to the sequence.

---

## 15. Product Constraints

The following constraints must guide architecture decisions.

### 15.1 Technology Direction

- Rust is the primary language for the shared engine.
- Kotlin is used for Android-native integration where necessary.
- The Windows application should preferably use Rust for its application logic.
- Android uses native Android integration and UI.
- The engine must remain independent of the user interface.
- The wire protocol must be language-independent and versioned.
- Protocol Buffers are the proposed serialization technology, subject to architecture validation.

### 15.2 Architectural Constraints

- Avoid a mandatory central server.
- Avoid permanent client/server assumptions between user devices.
- Avoid duplicated networking stacks in feature modules.
- Keep domain logic independent of platform implementations.
- Keep the engine independently testable.
- Use documented interfaces between the engine, applications and feature modules.
- Design for optional future platforms and transports.

### 15.3 Security Constraints

- Do not invent custom cryptographic protocols.
- Do not trust devices merely because they are discoverable.
- Do not grant feature permissions implicitly.
- Do not treat native installable packages as automatically sandboxed.
- Do not allow optional features to bypass core security mechanisms.

### 15.4 Platform Constraints

- Android background execution is subject to operating-system restrictions.
- Android filesystem and clipboard access are permission- and API-dependent.
- Windows and Android do not expose identical device capabilities.
- Some operations may require foreground user interaction.
- Feature availability must be determined by actual platform capability.

---

## 16. Explicit Non-Goals for the Initial Release

The following are not initial-release requirements:

- A mandatory PeerLink cloud account.
- Mandatory cloud-based device discovery.
- Mandatory cloud relay.
- A fully developed public extension marketplace.
- Full third-party extension ecosystem.
- Immediate support for every desktop and mobile platform.
- Unrestricted remote desktop control.
- Silent modification of operating-system network configuration.
- Universal access to all files and device resources.
- Identical feature availability across every platform.

These may be reconsidered as the product matures, subject to security, technical feasibility and product priorities.

---

## 17. Product Success Criteria

PeerLink should be considered successful when users can reliably connect their Windows and Android devices and perform useful operations without depending on a central service.

Key success indicators include:

### Connectivity
- Users can pair devices through a clear and secure process.
- Trusted devices can reconnect without repeated pairing.
- Either device can initiate supported operations.
- Temporary network interruptions do not unnecessarily destroy trusted relationships.

### Productivity
- Users can transfer files in both directions.
- Users can share text and links.
- Clipboard synchronization works reliably where supported.
- Transfer state is understandable and recoverable.

### Security
- Discovery does not imply trust.
- New connections authenticate devices.
- Sensitive operations require appropriate authorization.
- Users can revoke device trust and feature permissions.

### Extensibility
- Additional features can be introduced without duplicating core services.
- Optional feature failures do not compromise the entire product.
- Feature packages can be validated for authenticity and compatibility.
- Future cloud services can be added without making local operation dependent on them.

### User Experience
- Users understand device availability and connection state.
- Platform limitations are communicated clearly.
- Essential functionality is available without separately installing critical components.
- Network behaviour is predictable and does not silently disrupt normal connectivity.

---

## 18. Architectural Decisions to Validate

This document establishes product requirements and architectural direction. It does not pre-approve every technical implementation decision. PL-DOC-002 records the current engineering recommendations in ADRs and specifications; remaining phase gates are summarized in the current readiness audit.

The architecture phase must evaluate and document:

1. The exact Rust engine boundaries and crate responsibilities.
2. The Windows application UI framework.
3. The Android-to-Rust interoperability mechanism.
4. Engine process and lifecycle management on both platforms.
5. The local communication protocol and versioning strategy.
6. Device identity and trust establishment.
7. Pairing and authentication flows.
8. Discovery mechanisms and fallback behaviour.
9. Transport abstraction and connection selection.
10. Session management and recovery.
11. File transfer framing, streaming and resumability.
12. Storage and operating-system-backed secret protection.
13. Feature module interfaces.
14. Installable feature package format and execution model.
15. Extension signing, permissions and compatibility.
16. Failure isolation between features and the engine.
17. Android background execution strategy.
18. Windows process lifecycle and IPC requirements.
19. Diagnostics, testing and release strategy.
20. Future cloud integration boundaries.

Where the product requirements do not determine a technical choice, Claude Code should make a reasoned recommendation, document alternatives and trade-offs in an Architecture Decision Record, and identify any decision requiring user approval.

---

## 19. Product Definition Governance

This document is the product-level source of truth for what PeerLink is intended to do.

It must be kept distinct from:

- The technical architecture specification.
- Detailed component designs.
- Protocol specifications.
- Security and threat-model documents.
- Architecture Decision Records.
- Implementation plans.

If a technical document proposes behaviour that conflicts with this product definition, the conflict must be identified rather than silently changing the product requirements.

Technical limitations may justify proposing a change, but such changes must be documented and approved.

The product definition should evolve as the product's scope and requirements become clearer.

---

## 20. Final Product Statement

PeerLink is a local-first, offline-first, peer-to-peer cross-device productivity and integration platform.

It connects Windows and Android devices through secure, trusted relationships and provides a shared foundation for transferring information, synchronizing selected activities and accessing authorized device capabilities.

Its essential capabilities are bundled, while additional capabilities can be installed as the product grows. Its core engine remains independent of the user interface and feature modules, providing shared identity, security, discovery, connectivity, sessions and communication services.

PeerLink must remain useful without cloud infrastructure, preserve existing network connectivity, respect platform restrictions and give users control over device access and sensitive operations.

The long-term goal is not simply to connect two devices, but to make multiple personal devices operate together as a coherent, extensible computing environment.

---

## 21. Owner-confirmed product decisions (PL-DOC-002)

This section records owner-confirmed decisions that refine, but do not replace, the requirements above. If prior wording conflicts with this section, this section is the current product direction. Technical standards and implementation choices remain in their authoritative specifications and ADRs.

### 21.1 Initial platforms and primary path

- Windows 10 version 22H2 and Windows 11 are initial supported Windows baselines.
- Android 10 (API 29) and later is the initial mobile baseline.
- Windows-to-Android connectivity is required from the first release. Windows-to-Windows is an additional test path, not a prerequisite that delays it.
- Platform support means PeerLink compatibility; it does not mean the operating-system vendor still supplies security updates. Windows 10's support lifecycle limitation and Android OEM patch variability are documented in platform specifications.

### 21.2 Initial usable product

The first usable product includes discovery and pairing, trusted-device management, secure sessions, bidirectional file transfer, text/link sharing, clipboard synchronization, device status, notification synchronization, and transfer progress/cancel/history/recovery. Clipboard synchronization is disabled by default and enabled/configured per device.

### 21.3 Receiving files

The receiving device can automatically accept files from a previously trusted device only when a receiving policy is configured for that peer. That policy is scoped to destination and resource limits. Trust alone does not grant unrestricted filesystem access. New/untrusted peers require pairing and receiving authorization. Existing destination files are never silently overwritten. The user can pause or disable automatic receiving.

### 21.4 Pairing and routine reconnection

Preferred pairing: automatic discovery, one device displays a short-lived QR bootstrap, the other scans it, both display the same short verification code and device identity, and both users confirm. The code is visually compared rather than typed. Successful pairing persists trust; routine reconnections authenticate automatically and do not repeat QR or code comparison. Re-pairing is needed after revocation, identity-key change or an explicit recovery condition. Suspicious identity change is rejected and shown clearly.

If QR scanning is unavailable, the devices may select each other from discovered candidates and use the same mutually confirmed verification-code ceremony. This fallback must not lower authentication requirements.

### 21.5 Retention and removal

Defaults are 30 days for transfer history, 30 days for connection history and 7 days for diagnostic logs. Users can delete retained history. Ordinary transfer history contains metadata only, never file bytes. Diagnostic export is user-initiated and supports redaction. App-private identity/trust/history/partial data is not backed up to cloud by default and is removed on app-data removal/uninstall where the OS permits; user-selected completed files remain. Platform-specific deletion behavior is defined in storage/privacy specifications.

### 21.6 Extensions, cloud and licensing

Initially only official PeerLink modules are supported. Third-party executable extensions, marketplace and their runtime/security model are deferred; modular boundaries remain. No account or cloud service is mandatory. Cloud relay, sync and backup remain future extensions. The repository remains private. Licensing is undecided; do not add a license or publish/release without owner authorization.

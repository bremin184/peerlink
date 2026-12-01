# Windows platform integration

## Support and process assumptions

Windows 10 version 22H2 and Windows 11 are supported floors. Windows-to-Android is the required first-release path; Windows-to-Windows is additional engineering coverage. Proposed initial host is Rust-native with shared engine in-process. UI framework selection remains deferred (see ADR-05). A separate broker/named-pipe IPC service is not initially required; if isolation/background needs justify it, specify pipe ACLs, peer authorization, message versioning, cancellation and upgrade lifecycle first.

## Adapter responsibilities

- Network: enumerate eligible interfaces, bind/listen and respond to network changes without altering routes/default gateway/firewall policy. Use the supported Win32 DNS-SD/DNS service APIs for publish/browse/resolve. Installation may require a firewall prompt; explain inbound behavior and allow user cancellation.
- Keys: use Windows-protected OS cryptographic provider (DPAPI/CNG or reviewed API) for non-exportable key operations where supported; exact algorithm/provider compatibility requires validation.
- Files: use user-selected destination, safe handles, no traversal/symlink escape, staging and atomic move where possible.
- Lifecycle: app owns engine runtime and clean shutdown; suspend/close checkpoints transfers within bounded deadline.
- Notifications: use supported Windows notification APIs with user controls; no content sharing absent grant.

## Packaging, updates and permissions

Choose MSIX or another signed distribution after UI/framework decision. Sign and verify artifacts through trusted Windows mechanisms. Publish firewall/network behavior, minimize requested privileges and avoid administrator requirement unless a reviewed feature requires it. Updates preserve DB migration compatibility and do not silently reset trust. Test firewall denial, multiple interfaces, sleep/wake, path edge cases and standard-user operation.

## Related

[Deployment](../architecture/deployment-architecture.md), [application contract](application-interface-contracts.md), ADR-05/06/18.

## Minimum-version caveats

Windows 10 version 22H2 remains a compatibility floor, but Microsoft ended standard support for Windows 10 Home/Pro on 2025-10-14. Do not silently raise the product floor; warn users that security updates depend on edition and any applicable Extended Security Updates enrollment. Test network and key APIs on Windows 10 22H2 and current supported Windows 11 releases. No support claim guarantees Microsoft security servicing for a particular installation.

References: [Microsoft Windows 10 end-of-support notice](https://learn.microsoft.com/en-us/lifecycle/announcements/windows-10-end-of-support), [Windows DNS-SD registration API](https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnsserviceregister).

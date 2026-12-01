# PL-IMP-004 — Validation matrix

| Area | Evidence required | Current result |
|---|---|---|
| Rust unit/integration | Workspace tests; real TCP loopback probe/ack; reject non-probe message; bounded shutdown of a silent socket; config bounds | Test code added. Local `cargo test --workspace --all-features --offline` did not complete: vendored Windows `protoc.exe` failed to start with Windows “Illegal System DLL Relocation” (OS error 623). The same failure blocked Clippy/test-target builds. Pending CI rerun. |
| Formatting and Clippy | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `cargo fmt --all -- --check` passed. `cargo check --workspace --all-features --offline` passed. Clippy did not reach crate diagnostics because the protocol build script could not launch vendored protoc (OS error 623). |
| Windows | Build/test workspace and run two harness instances on Windows; verify mDNS and direct TCP on an actual LAN | Workspace compile check succeeded on the Windows host. No two-instance or LAN mDNS run yet; Windows 10 22H2 and Windows 11 matrix remains open. |
| Ubuntu | CI workspace validation and protocol codegen | Pending remote CI. |
| Android | Compile Kotlin PoC adapter and Android test sources; run on API 29+ device/emulator; connect Android to Windows | `gradlew --offline --no-daemon :app:assembleDebug :app:compileDebugAndroidTestKotlin` passed. Device/emulator runtime, Rust-engine bridge, Android-to-Windows TCP and API lifecycle tests are not verified. |
| mDNS | Advertise, resolve, update, duplicate, removal/expiry, network change, malformed data and shutdown | Lifecycle handling and bounds are implemented; real network interop and adverse-record testing remain pending. |
| Transport faults | Refusal, timeout, cancellation, interrupted connection, malformed/oversized frame, concurrency ceiling, shutdown | Loopback tests added for successful exchange, unsupported message rejection and silent-peer shutdown. Remaining fault cases require runtime test and CI evidence. |
| Security boundary | Candidate is untrusted; no identity/trust/session; server accepts only probe; no app data | Source review confirms intended boundaries. PL-SEC-001 findings remain unchanged and open. |
| Docs/protocol | Schema generation, interop fixture, link checker and docs build | `python tools/check_doc_links.py` passed. Schema/probe fixture added. Reproducibility, Rust golden fixture execution and docs build remain pending after the Windows `protoc` failure. |
| Dependency audit | `cargo audit --deny warnings` on updated lockfile | Pending CI. New direct dependencies: `getrandom` 0.3.4 for probe IDs, `mdns-sd` 0.22.0 for desktop harness discovery; Tokio networking/I/O/macros features enabled. |

Do not treat compile-only evidence as runtime connectivity, or the loopback harness as cross-platform LAN success. Update each row with exact job/run links when remote CI is available.

# PL-IMP-003 platform cryptography proof projects

These standalone samples assess feasibility. They are not production PeerLink implementations and do not add identity, certificates, TLS sessions, pairing, trust, authentication or release packaging.

## Windows CNG

Run from repository root on Windows:

```powershell
cargo +1.100.1 fmt --manifest-path poc/windows-cng/Cargo.toml -- --check
cargo +1.100.1 test --manifest-path poc/windows-cng/Cargo.toml --locked
cargo +1.100.1 run --manifest-path poc/windows-cng/Cargo.toml --locked -- demo peerlink-plimp003-demo
cargo +1.100.1 run --manifest-path poc/windows-cng/Cargo.toml --locked -- delete peerlink-plimp003-demo
```

The demo uses the Microsoft Software KSP and creates a persisted alias. Delete it explicitly after a manual run. The source's unsafe blocks are limited to Windows NCrypt FFI; no private key export buffer is used. The Rustls check exercises its signing interface only, not a TLS handshake.

## Android Keystore

Use JDK 21 and Android SDK platform 35. Build the app and compile test sources with:

```powershell
cd poc/android-keystore
.\gradlew.bat :app:assembleDebug :app:compileDebugAndroidTestKotlin
```

Run `:app:connectedDebugAndroidTest` only with an explicitly selected emulator/device. On API 29–30, the platform cannot distinguish TEE from StrongBox in the available key info; the proof labels such keys secure-hardware-unspecified. StrongBox requests fail rather than falling back if unavailable.

Launching the demo app creates `peerlink-plimp003-demo` and logs non-secret results under `PeerLinkCryptoPoC`. Force-stop/relaunch to check persistence, then remove the demo alias with:

```powershell
adb shell am start -n com.peerlink.cryptopoc/.MainActivity --ez cleanup true
```

## Evidence and status

The validation scope, results and open review gates are in [PL-IMP-003 report](../docs/audits/PL-IMP-003-platform-cryptography-poc-report.md). Independent security review remains pending. No result here authorizes production key handling or pairing.

//! Portable contract for platform-backed identity signing.
//!
//! This crate defines no cryptographic implementation and contains no operating-system calls.
//! Platform adapters own opaque key references and return public-key metadata only.

#![forbid(unsafe_code)]

use std::fmt;

/// The only signing algorithm in the current PeerLink identity proposal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SigningAlgorithm {
    /// ECDSA over NIST P-256, hashing the supplied message with SHA-256.
    EcdsaP256Sha256,
}

/// Provider assurance reported from the OS API, not inferred from device type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyAssurance {
    /// Provider reports software storage/operations.
    Software,
    /// Provider reports Trusted Execution Environment or equivalent secure hardware.
    TrustedEnvironment,
    /// Older provider API reports secure hardware but cannot distinguish TEE from StrongBox.
    SecureHardwareUnspecified,
    /// Provider reports Android StrongBox.
    StrongBox,
    /// Provider reports a TPM.
    Tpm,
    /// The provider cannot establish an assurance level.
    Unknown,
}

/// Strength of the provider's private-key export restriction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Exportability {
    /// The provider policy denies private-key export, as queried by the adapter.
    ProviderPolicyNonExportable,
    /// Export restriction is unknown or could not be verified.
    Unknown,
}

/// Capabilities that differ across OS providers and devices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProviderCapabilities {
    /// Provider supports persistent user-profile key references.
    pub persistent_keys: bool,
    /// Provider can create or use P-256 ECDSA/SHA-256 keys.
    pub ecdsa_p256_sha256: bool,
    /// Provider can report a meaningful assurance level for a key.
    pub reports_assurance: bool,
    /// Provider can request hardware-backed keys; the request may still be unavailable.
    pub can_request_hardware: bool,
}

/// Public description of one signing key. No private-key representation is exposed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningKeyInfo {
    /// DER-encoded SubjectPublicKeyInfo for the public key.
    pub public_key_spki_der: Vec<u8>,
    /// The signing algorithm supported by this key.
    pub algorithm: SigningAlgorithm,
    /// Assurance reported by the OS provider.
    pub assurance: KeyAssurance,
    /// Provider's export-policy evidence.
    pub exportability: Exportability,
}

/// Typed provider failure. OS-specific numeric status belongs in `ProviderFailure::code`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderFailure {
    /// Stable operation category suitable for control flow and redacted diagnostics.
    pub kind: ProviderFailureKind,
    /// Optional OS/provider status code, without secret material.
    pub code: Option<i64>,
}

impl fmt::Display for ProviderFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(code) => write!(formatter, "{:?} (provider status {code:#x})", self.kind),
            None => write!(formatter, "{:?}", self.kind),
        }
    }
}

impl std::error::Error for ProviderFailure {}

/// Provider failure categories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProviderFailureKind {
    /// A new key could not be created.
    CreateFailed,
    /// A key reference could not be opened.
    OpenFailed,
    /// The provider could not return public-key metadata.
    PublicKeyUnavailable,
    /// The provider could not report key assurance or export policy.
    CapabilityUnavailable,
    /// A signature operation failed.
    SignFailed,
    /// A key deletion request failed.
    DeleteFailed,
    /// The requested algorithm or provider capability is unavailable.
    Unsupported,
    /// The key reference is malformed or belongs to another provider.
    InvalidKeyReference,
}

/// Opaque handle to an OS-backed signing key.
pub trait PlatformSigningKey: fmt::Debug + Send + Sync {
    /// Return public identity information; private key bytes are never returned.
    fn info(&self) -> &SigningKeyInfo;

    /// Sign the complete message and return a DER-encoded ECDSA signature.
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, ProviderFailure>;
}

/// Creates, opens and deletes persistent keys through an operating-system provider.
pub trait PlatformSigningProvider: fmt::Debug + Send + Sync {
    /// Stable provider identifier (for example `windows-cng-software-ksp`).
    fn provider_id(&self) -> &'static str;

    /// Capabilities supported by this adapter/provider pair.
    fn capabilities(&self) -> ProviderCapabilities;

    /// Open an existing key or create it if absent. The adapter must not silently weaken policy.
    fn open_or_create(
        &self,
        key_reference: &str,
    ) -> Result<Box<dyn PlatformSigningKey>, ProviderFailure>;

    /// Delete a persistent key by opaque provider reference.
    fn delete(&self, key_reference: &str) -> Result<(), ProviderFailure>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assurance_labels_do_not_collapse_platform_security_levels() {
        assert_ne!(KeyAssurance::Software, KeyAssurance::TrustedEnvironment);
        assert_ne!(KeyAssurance::TrustedEnvironment, KeyAssurance::StrongBox);
        assert_ne!(
            KeyAssurance::TrustedEnvironment,
            KeyAssurance::SecureHardwareUnspecified
        );
        assert_ne!(KeyAssurance::StrongBox, KeyAssurance::Tpm);
        assert_ne!(KeyAssurance::Unknown, KeyAssurance::Software);
    }
}

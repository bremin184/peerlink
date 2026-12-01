//! PL-IMP-003 Windows CNG software KSP proof of concept.
//!
//! Unsafe blocks in this isolated crate are limited to documented Windows FFI calls. Private
//! key export is never requested into a buffer: the export check is a size-only query with a
//! null output pointer. This PoC explicitly selects the Microsoft Software KSP and has no
//! provider fallback.

use peerlink_crypto_provider::{
    Exportability, KeyAssurance, PlatformSigningKey, PlatformSigningProvider, ProviderCapabilities,
    ProviderFailure, ProviderFailureKind, SigningAlgorithm, SigningKeyInfo,
};
use rustls::sign::SigningKey as RustlsSigningKey;
use rustls_cng::{key::NCryptKey, signer::CngSigningKey};
use std::{fmt, ptr};
use windows_sys::Win32::Security::Cryptography::{
    NCRYPT_KEY_HANDLE, NCRYPT_PROV_HANDLE, NCryptCreatePersistedKey, NCryptDeleteKey,
    NCryptExportKey, NCryptFinalizeKey, NCryptFreeObject, NCryptGetProperty, NCryptOpenKey,
    NCryptOpenStorageProvider, NCryptSetProperty,
};

const SOFTWARE_KSP: &str = "Microsoft Software Key Storage Provider";
const EXPORT_POLICY_PROPERTY: &str = "Export Policy";
const PROVIDER_IMPLEMENTATION_PROPERTY: &str = "Impl Type";
const PRIVATE_ECC_BLOB: &str = "ECCPRIVATEBLOB";
const PUBLIC_ECC_BLOB: &str = "ECCPUBLICBLOB";
const NCRYPT_SILENT_FLAG: u32 = 0x0000_0040;
const NCRYPT_IMPL_SOFTWARE_FLAG: u32 = 0x0000_0002;
const ERROR_SUCCESS: i32 = 0;
const NTE_EXISTS_STATUS: i32 = 0x8009_000f_u32 as i32;

/// Explicit Microsoft Software KSP adapter; no TPM or alternate provider is selected.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsSoftwareKsp;

impl PlatformSigningProvider for WindowsSoftwareKsp {
    fn provider_id(&self) -> &'static str {
        "windows-cng-microsoft-software-ksp-poc"
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            persistent_keys: true,
            ecdsa_p256_sha256: true,
            reports_assurance: true,
            can_request_hardware: false,
        }
    }

    fn open_or_create(
        &self,
        key_reference: &str,
    ) -> Result<Box<dyn PlatformSigningKey>, ProviderFailure> {
        validate_key_reference(key_reference)?;
        let key_name = wide(key_reference);
        let provider = ProviderHandle::open(SOFTWARE_KSP)?;
        let created = match KeyHandle::create(&provider, &key_name) {
            Ok(handle) => (handle, true),
            Err(status) if status == NTE_EXISTS_STATUS => (
                KeyHandle::open(&provider, &key_name)
                    .map_err(|status| os_error(ProviderFailureKind::OpenFailed, status))?,
                false,
            ),
            Err(status) => return Err(os_error(ProviderFailureKind::CreateFailed, status)),
        };
        let (handle, was_created) = created;
        if was_created {
            let no_exports = 0u32;
            set_dword_property(handle.0, EXPORT_POLICY_PROPERTY, no_exports)?;
            let status = unsafe { NCryptFinalizeKey(handle.0, 0) };
            if status != ERROR_SUCCESS {
                return Err(os_error(ProviderFailureKind::CreateFailed, status));
            }
        }

        let export_policy = get_dword_property(handle.0, EXPORT_POLICY_PROPERTY)?;
        if export_policy != 0 {
            return Err(ProviderFailure {
                kind: ProviderFailureKind::CapabilityUnavailable,
                code: Some(i64::from(export_policy)),
            });
        }

        let public_blob = export_public_key(handle.0)?;
        let public_key_spki_der = ecc_public_blob_to_spki(&public_blob)?;
        let export_probe_status = private_export_size_probe(handle.0);
        let exportability = if export_probe_status != ERROR_SUCCESS {
            Exportability::ProviderPolicyNonExportable
        } else {
            // A size response alone does not export key material. Do not follow it with an
            // output-buffer call; provider enforcement was not confirmed for this blob type.
            Exportability::Unknown
        };
        let key_info = SigningKeyInfo {
            public_key_spki_der,
            algorithm: SigningAlgorithm::EcdsaP256Sha256,
            assurance: provider_assurance(provider.0)?,
            exportability,
        };

        Ok(Box::new(CngPlatformKey { handle, key_info }))
    }

    fn delete(&self, key_reference: &str) -> Result<(), ProviderFailure> {
        validate_key_reference(key_reference)?;
        let key_name = wide(key_reference);
        let provider = ProviderHandle::open(SOFTWARE_KSP)?;
        let key = KeyHandle::open(&provider, &key_name)
            .map_err(|status| os_error(ProviderFailureKind::OpenFailed, status))?;
        key.delete()
    }
}

struct CngPlatformKey {
    handle: KeyHandle,
    key_info: SigningKeyInfo,
}

impl fmt::Debug for CngPlatformKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CngPlatformKey")
            .field("key_info", &self.key_info)
            .finish_non_exhaustive()
    }
}

impl PlatformSigningKey for CngPlatformKey {
    fn info(&self) -> &SigningKeyInfo {
        &self.key_info
    }

    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, ProviderFailure> {
        let key = NCryptKey::new_borrowed(self.handle.0);
        let rustls_key = CngSigningKey::new(key).map_err(|_| ProviderFailure {
            kind: ProviderFailureKind::SignFailed,
            code: None,
        })?;
        let signer = RustlsSigningKey::choose_scheme(
            &rustls_key,
            &[rustls::SignatureScheme::ECDSA_NISTP256_SHA256],
        )
        .ok_or(ProviderFailure {
            kind: ProviderFailureKind::Unsupported,
            code: None,
        })?;
        signer.sign(message).map_err(|_| ProviderFailure {
            kind: ProviderFailureKind::SignFailed,
            code: None,
        })
    }
}

/// Non-secret summary emitted by the demonstration CLI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DemoEvidence {
    /// Whether this invocation created a key or opened an existing one.
    pub key_was_created: bool,
    /// Named provider selected by the PoC.
    pub provider: &'static str,
    /// Reported software/hardware class.
    pub assurance: KeyAssurance,
    /// Export policy and size-query result.
    pub exportability: Exportability,
    /// Public SPKI byte length only; public key material is intentionally not logged.
    pub spki_len: usize,
    /// Rustls CNG signature passed verification using the exported public key.
    pub signature_verified: bool,
    /// A modified message was rejected.
    pub modified_message_rejected: bool,
    /// Closing and reopening the provider key handle preserved signing capability.
    pub reopened_key_verified: bool,
}

/// Run generation/open, sign/verify, tamper rejection, and close/reopen checks.
pub fn run_demo(key_reference: &str) -> Result<DemoEvidence, ProviderFailure> {
    let provider = WindowsSoftwareKsp;
    validate_key_reference(key_reference)?;
    let validated_name = wide(key_reference);
    let handle = {
        let software_provider = ProviderHandle::open(SOFTWARE_KSP)?;
        match KeyHandle::create(&software_provider, &validated_name) {
            Ok(handle) => {
                set_dword_property(handle.0, EXPORT_POLICY_PROPERTY, 0)?;
                let status = unsafe { NCryptFinalizeKey(handle.0, 0) };
                if status != ERROR_SUCCESS {
                    return Err(os_error(ProviderFailureKind::CreateFailed, status));
                }
                (handle, true)
            }
            Err(status) if status == NTE_EXISTS_STATUS => {
                let existing = KeyHandle::open(&software_provider, &validated_name)
                    .map_err(|status| os_error(ProviderFailureKind::OpenFailed, status))?;
                (existing, false)
            }
            Err(status) => return Err(os_error(ProviderFailureKind::CreateFailed, status)),
        }
    };

    let key = provider.open_or_create(key_reference)?;
    let message = b"PeerLink PL-IMP-003 CNG/Rustls signer proof";
    let signature = key.sign(message)?;
    let signature_verified =
        verify_der_signature(&key.info().public_key_spki_der, message, &signature);
    let modified_message_rejected = !verify_der_signature(
        &key.info().public_key_spki_der,
        b"PeerLink PL-IMP-003 altered message",
        &signature,
    );
    drop(key);
    drop(handle.0);

    let reopened = provider.open_or_create(key_reference)?;
    let reopened_signature = reopened.sign(message)?;
    let reopened_key_verified = verify_der_signature(
        &reopened.info().public_key_spki_der,
        message,
        &reopened_signature,
    );
    let evidence = DemoEvidence {
        key_was_created: handle.1,
        provider: provider.provider_id(),
        assurance: reopened.info().assurance,
        exportability: reopened.info().exportability,
        spki_len: reopened.info().public_key_spki_der.len(),
        signature_verified,
        modified_message_rejected,
        reopened_key_verified,
    };
    if !(signature_verified && modified_message_rejected && reopened_key_verified) {
        return Err(ProviderFailure {
            kind: ProviderFailureKind::SignFailed,
            code: None,
        });
    }
    Ok(evidence)
}

fn verify_der_signature(spki: &[u8], message: &[u8], signature: &[u8]) -> bool {
    if spki.len() != 91 || spki[spki.len() - 65] != 0x04 {
        return false;
    }
    ring::signature::UnparsedPublicKey::new(
        &ring::signature::ECDSA_P256_SHA256_ASN1,
        &spki[spki.len() - 65..],
    )
    .verify(message, signature)
    .is_ok()
}

fn validate_key_reference(reference: &str) -> Result<(), ProviderFailure> {
    if reference.is_empty()
        || reference.len() > 96
        || !reference
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(ProviderFailure {
            kind: ProviderFailureKind::InvalidKeyReference,
            code: None,
        });
    }
    Ok(())
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn os_error(kind: ProviderFailureKind, status: i32) -> ProviderFailure {
    ProviderFailure {
        kind,
        code: Some(i64::from(status)),
    }
}

struct ProviderHandle(NCRYPT_PROV_HANDLE);

impl ProviderHandle {
    fn open(name: &str) -> Result<Self, ProviderFailure> {
        let name = wide(name);
        let mut handle = 0usize;
        let status = unsafe { NCryptOpenStorageProvider(&mut handle, name.as_ptr(), 0) };
        if status != ERROR_SUCCESS {
            return Err(os_error(ProviderFailureKind::OpenFailed, status));
        }
        Ok(Self(handle))
    }
}

impl Drop for ProviderHandle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                let _ = NCryptFreeObject(self.0);
            }
        }
    }
}

struct KeyHandle(NCRYPT_KEY_HANDLE);

impl KeyHandle {
    fn create(provider: &ProviderHandle, name: &[u16]) -> Result<Self, i32> {
        let mut handle = 0usize;
        let algorithm = wide("ECDSA_P256");
        let status = unsafe {
            NCryptCreatePersistedKey(
                provider.0,
                &mut handle,
                algorithm.as_ptr(),
                name.as_ptr(),
                0,
                0,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(status);
        }
        Ok(Self(handle))
    }

    fn open(provider: &ProviderHandle, name: &[u16]) -> Result<Self, i32> {
        let mut handle = 0usize;
        let status = unsafe { NCryptOpenKey(provider.0, &mut handle, name.as_ptr(), 0, 0) };
        if status != ERROR_SUCCESS {
            return Err(status);
        }
        Ok(Self(handle))
    }

    fn delete(mut self) -> Result<(), ProviderFailure> {
        let status = unsafe { NCryptDeleteKey(self.0, NCRYPT_SILENT_FLAG) };
        if status == ERROR_SUCCESS {
            self.0 = 0;
            Ok(())
        } else {
            Err(os_error(ProviderFailureKind::DeleteFailed, status))
        }
    }
}

impl Drop for KeyHandle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                let _ = NCryptFreeObject(self.0);
            }
        }
    }
}

fn set_dword_property(
    handle: NCRYPT_KEY_HANDLE,
    property: &str,
    value: u32,
) -> Result<(), ProviderFailure> {
    let property = wide(property);
    let mut value = value;
    let status = unsafe {
        NCryptSetProperty(
            handle,
            property.as_ptr(),
            (&mut value as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
            0,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(os_error(ProviderFailureKind::CapabilityUnavailable, status));
    }
    Ok(())
}

fn get_dword_property(handle: NCRYPT_KEY_HANDLE, property: &str) -> Result<u32, ProviderFailure> {
    let property = wide(property);
    let mut value = 0u32;
    let mut actual_size = 0u32;
    let status = unsafe {
        NCryptGetProperty(
            handle,
            property.as_ptr(),
            (&mut value as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
            &mut actual_size,
            0,
        )
    };
    if status != ERROR_SUCCESS || actual_size != std::mem::size_of::<u32>() as u32 {
        return Err(os_error(ProviderFailureKind::CapabilityUnavailable, status));
    }
    Ok(value)
}

fn provider_assurance(provider: NCRYPT_PROV_HANDLE) -> Result<KeyAssurance, ProviderFailure> {
    let property = wide(PROVIDER_IMPLEMENTATION_PROPERTY);
    let mut implementation = 0u32;
    let mut actual_size = 0u32;
    let status = unsafe {
        NCryptGetProperty(
            provider,
            property.as_ptr(),
            (&mut implementation as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
            &mut actual_size,
            0,
        )
    };
    if status != ERROR_SUCCESS || actual_size != std::mem::size_of::<u32>() as u32 {
        return Err(os_error(ProviderFailureKind::CapabilityUnavailable, status));
    }
    if implementation & NCRYPT_IMPL_SOFTWARE_FLAG != 0 {
        Ok(KeyAssurance::Software)
    } else {
        Ok(KeyAssurance::Unknown)
    }
}

fn private_export_size_probe(handle: NCRYPT_KEY_HANDLE) -> i32 {
    let blob_type = wide(PRIVATE_ECC_BLOB);
    let mut required_size = 0u32;
    // Size-only query: output pointer is null, so no private-key bytes enter application memory.
    unsafe {
        NCryptExportKey(
            handle,
            0,
            blob_type.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            &mut required_size,
            NCRYPT_SILENT_FLAG,
        )
    }
}

fn export_public_key(handle: NCRYPT_KEY_HANDLE) -> Result<Vec<u8>, ProviderFailure> {
    let blob_type = wide(PUBLIC_ECC_BLOB);
    let mut required_size = 0u32;
    let status = unsafe {
        NCryptExportKey(
            handle,
            0,
            blob_type.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            &mut required_size,
            NCRYPT_SILENT_FLAG,
        )
    };
    if status != ERROR_SUCCESS || required_size == 0 || required_size > 1024 {
        return Err(os_error(ProviderFailureKind::PublicKeyUnavailable, status));
    }
    let mut blob = vec![0u8; required_size as usize];
    let status = unsafe {
        NCryptExportKey(
            handle,
            0,
            blob_type.as_ptr(),
            ptr::null(),
            blob.as_mut_ptr(),
            blob.len() as u32,
            &mut required_size,
            NCRYPT_SILENT_FLAG,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(os_error(ProviderFailureKind::PublicKeyUnavailable, status));
    }
    blob.truncate(required_size as usize);
    Ok(blob)
}

fn ecc_public_blob_to_spki(blob: &[u8]) -> Result<Vec<u8>, ProviderFailure> {
    if blob.len() != 8 + 32 + 32 {
        return Err(ProviderFailure {
            kind: ProviderFailureKind::PublicKeyUnavailable,
            code: None,
        });
    }
    let key_bits = u32::from_ne_bytes(blob[4..8].try_into().map_err(|_| ProviderFailure {
        kind: ProviderFailureKind::PublicKeyUnavailable,
        code: None,
    })?);
    if key_bits != 32 {
        return Err(ProviderFailure {
            kind: ProviderFailureKind::Unsupported,
            code: Some(i64::from(key_bits)),
        });
    }
    let mut point = Vec::with_capacity(65);
    point.push(0x04);
    point.extend_from_slice(&blob[8..]);
    let mut bit_string = Vec::with_capacity(66);
    bit_string.push(0);
    bit_string.extend_from_slice(&point);
    let algorithm = der(
        0x30,
        &[
            der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01]),
            der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07]),
        ]
        .concat(),
    );
    let encoded = der(0x30, &[algorithm, der(0x03, &bit_string)].concat());
    Ok(encoded)
}

fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(2 + content.len());
    encoded.push(tag);
    if content.len() < 128 {
        encoded.push(content.len() as u8);
    } else {
        let bytes = (content.len() as u32).to_be_bytes();
        let first_nonzero = bytes
            .iter()
            .position(|byte| *byte != 0)
            .unwrap_or(bytes.len() - 1);
        encoded.push(0x80 | (bytes.len() - first_nonzero) as u8);
        encoded.extend_from_slice(&bytes[first_nonzero..]);
    }
    encoded.extend_from_slice(content);
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    #[allow(clippy::expect_used)] // Test assertions use expect to make provider failures clear.
    fn software_ksp_key_signs_reopens_rejects_tampering_and_deletes() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock after unix epoch")
            .as_nanos();
        let alias = format!("plimp003-test-{}-{nonce}", std::process::id());
        let provider = WindowsSoftwareKsp;
        let key = provider.open_or_create(&alias).expect("create test key");
        assert_eq!(key.info().algorithm, SigningAlgorithm::EcdsaP256Sha256);
        assert_eq!(key.info().assurance, KeyAssurance::Software);
        assert_eq!(
            key.info().exportability,
            Exportability::ProviderPolicyNonExportable
        );
        assert_eq!(key.info().public_key_spki_der.len(), 91);

        let message = b"test provider signing";
        let signature = key.sign(message).expect("sign with CNG/Rustls adapter");
        assert!(verify_der_signature(
            &key.info().public_key_spki_der,
            message,
            &signature
        ));
        assert!(!verify_der_signature(
            &key.info().public_key_spki_der,
            b"changed message",
            &signature
        ));
        drop(key);

        let reopened = provider
            .open_or_create(&alias)
            .expect("reopen persisted key");
        let reopened_signature = reopened.sign(message).expect("sign after reopening");
        assert!(verify_der_signature(
            &reopened.info().public_key_spki_der,
            message,
            &reopened_signature
        ));
        drop(reopened);
        provider.delete(&alias).expect("delete test key");
    }
}

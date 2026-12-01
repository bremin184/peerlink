package com.peerlink.cryptopoc

import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import java.security.InvalidKeyException
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.Signature
import java.security.spec.ECGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException

enum class Assurance { SOFTWARE, TRUSTED_ENVIRONMENT, STRONGBOX, SECURE_HARDWARE_UNSPECIFIED, UNKNOWN }

data class ProofResult(
    val keyExistedAtStart: Boolean,
    val assurance: Assurance,
    val strongBoxRequested: Boolean,
    val publicSpkiBytes: Int,
    val signatureVerified: Boolean,
    val alteredMessageRejected: Boolean,
    val keyReloadedFromKeystore: Boolean,
    val sdkInt: Int,
)

class KeystoreProofException(message: String, cause: Throwable? = null) : Exception(message, cause)

object KeystoreProof {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val SIGNATURE_ALGORITHM = "SHA256withECDSA"
    const val DEFAULT_ALIAS = "peerlink-plimp003-demo"

    fun run(alias: String, requestStrongBox: Boolean = false): ProofResult {
        require(alias.matches(Regex("[A-Za-z0-9._-]{1,80}"))) { "invalid test key alias" }
        if (requestStrongBox && Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
            throw KeystoreProofException("StrongBox request requires API 28 or newer")
        }

        val store = loadStore()
        val keyExistedAtStart = store.containsAlias(alias)
        if (!keyExistedAtStart) generateKey(alias, requestStrongBox)

        val reloadedStore = loadStore()
        val certificate = reloadedStore.getCertificate(alias)
            ?: throw KeystoreProofException("Android Keystore did not return the key certificate")
        val privateKey = reloadedStore.getKey(alias, null) as? java.security.PrivateKey
            ?: throw KeystoreProofException("Android Keystore did not return a private signing handle")
        val keyInfo = try {
            java.security.KeyFactory.getInstance(privateKey.algorithm, KEYSTORE)
                .getKeySpec(privateKey, KeyInfo::class.java)
        } catch (error: Exception) {
            throw KeystoreProofException("could not inspect Android Keystore key information", error)
        }
        val assurance = reportAssurance(keyInfo)
        if (requestStrongBox && assurance != Assurance.STRONGBOX) {
            throw KeystoreProofException("StrongBox was requested but provider did not report StrongBox")
        }
        val message = "PeerLink PL-IMP-003 Android Keystore proof".toByteArray(Charsets.UTF_8)
        val signatureBytes = try {
            Signature.getInstance(SIGNATURE_ALGORITHM).run {
                initSign(privateKey)
                update(message)
                sign()
            }
        } catch (error: KeyPermanentlyInvalidatedException) {
            throw KeystoreProofException("key was permanently invalidated; explicit recovery is required", error)
        } catch (error: InvalidKeyException) {
            throw KeystoreProofException("Android Keystore rejected the signing key", error)
        } catch (error: Exception) {
            throw KeystoreProofException("Android Keystore signing operation failed", error)
        }

        val validSignature = Signature.getInstance(SIGNATURE_ALGORITHM).run {
            initVerify(certificate.publicKey)
            update(message)
            verify(signatureBytes)
        }
        val alteredMessageRejected = !Signature.getInstance(SIGNATURE_ALGORITHM).run {
            initVerify(certificate.publicKey)
            update("PeerLink PL-IMP-003 altered message".toByteArray(Charsets.UTF_8))
            verify(signatureBytes)
        }

        // The implementation receives only the platform PrivateKey handle. It never requests
        // getEncoded(), writes PKCS#8, or receives private-key bytes in app code.
        val freshStore = loadStore()
        val keyReloaded = freshStore.containsAlias(alias) && freshStore.getKey(alias, null) != null
        return ProofResult(
            keyExistedAtStart = keyExistedAtStart,
            assurance = assurance,
            strongBoxRequested = requestStrongBox,
            publicSpkiBytes = certificate.publicKey.encoded.size,
            signatureVerified = validSignature,
            alteredMessageRejected = alteredMessageRejected,
            keyReloadedFromKeystore = keyReloaded,
            sdkInt = Build.VERSION.SDK_INT,
        )
    }

    fun delete(alias: String) {
        val store = loadStore()
        if (store.containsAlias(alias)) store.deleteEntry(alias)
    }

    private fun generateKey(alias: String, requestStrongBox: Boolean) {
        try {
            val generator = KeyPairGenerator.getInstance("EC", KEYSTORE)
            val parameters = KeyGenParameterSpec.Builder(
                alias,
                KeyProperties.PURPOSE_SIGN or KeyProperties.PURPOSE_VERIFY,
            )
                .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
                .setDigests(KeyProperties.DIGEST_SHA256)
                .setUserAuthenticationRequired(false)
            if (requestStrongBox) parameters.setIsStrongBoxBacked(true)
            generator.initialize(parameters.build())
            generator.generateKeyPair()
        } catch (error: Exception) {
            // StrongBox requests intentionally fail instead of silently regenerating in software.
            throw KeystoreProofException("Android Keystore key generation failed", error)
        }
    }

    private fun loadStore(): KeyStore = try {
        KeyStore.getInstance(KEYSTORE).apply { load(null) }
    } catch (error: Exception) {
        throw KeystoreProofException("Android Keystore could not be opened", error)
    }

    private fun reportAssurance(info: KeyInfo): Assurance = when {
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> when (info.securityLevel) {
            KeyProperties.SECURITY_LEVEL_STRONGBOX -> Assurance.STRONGBOX
            KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT -> Assurance.TRUSTED_ENVIRONMENT
            KeyProperties.SECURITY_LEVEL_SOFTWARE -> Assurance.SOFTWARE
            else -> Assurance.UNKNOWN
        }
        info.isInsideSecureHardware -> Assurance.SECURE_HARDWARE_UNSPECIFIED
        else -> Assurance.SOFTWARE
    }
}

package com.peerlink.cryptopoc

import android.app.Activity
import android.os.Bundle
import android.util.Log

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        try {
            if (intent.getBooleanExtra("cleanup", false)) {
                KeystoreProof.delete(KeystoreProof.DEFAULT_ALIAS)
                Log.i("PeerLinkCryptoPoC", "demoAliasDeleted=true")
                return
            }
            val result = KeystoreProof.run(KeystoreProof.DEFAULT_ALIAS)
            Log.i(
                "PeerLinkCryptoPoC",
                "keyExisted=${result.keyExistedAtStart} assurance=${result.assurance} " +
                    "spkiBytes=${result.publicSpkiBytes} " +
                    "signatureVerified=${result.signatureVerified} " +
                    "tamperRejected=${result.alteredMessageRejected} " +
                    "keystoreReloaded=${result.keyReloadedFromKeystore} api=${result.sdkInt}",
            )
            check(result.signatureVerified && result.alteredMessageRejected && result.keyReloadedFromKeystore)
        } catch (error: Exception) {
            Log.e("PeerLinkCryptoPoC", "proof failed: ${error.javaClass.simpleName}: ${error.message}")
        } finally {
            finish()
        }
    }
}

package com.peerlink.cryptopoc

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class KeystoreProofTest {
    private val alias = "peerlink-plimp003-test-${System.nanoTime()}"

    @After
    fun cleanup() {
        KeystoreProof.delete(alias)
    }

    @Test
    fun generatesSignsVerifiesRejectsTamperingAndReloads() {
        val first = KeystoreProof.run(alias)

        assertFalse(first.keyExistedAtStart)
        assertTrue(first.assurance in Assurance.values())
        assertTrue(first.publicSpkiBytes > 0)
        assertTrue(first.signatureVerified)
        assertTrue(first.alteredMessageRejected)
        assertTrue(first.keyReloadedFromKeystore)

        val second = KeystoreProof.run(alias)
        assertTrue(second.keyExistedAtStart)
        assertTrue(second.signatureVerified)
    }
}

package com.peerlink.cryptopoc

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class LocalDiscoveryAdapterTest {
    @Test
    fun twoAdaptersRegisterDiscoverResolveLoseAndCloseWithoutLateCallbacks() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val context = instrumentation.targetContext
        val suffix = java.lang.Long.toHexString(System.nanoTime())
        val nameA = "pl-a-$suffix"
        val nameB = "pl-b-$suffix"
        val callbackA = RecordingCallback()
        val callbackB = RecordingCallback()
        var adapterA: LocalDiscoveryAdapter? = null
        var adapterB: LocalDiscoveryAdapter? = null

        try {
            instrumentation.runOnMainSync {
                adapterA = LocalDiscoveryAdapter(context, callbackA).also { it.start(nameA, 45560) }
                adapterB = LocalDiscoveryAdapter(context, callbackB).also { it.start(nameB, 45561) }
            }

            assertTrue("first registration callback", callbackA.registered.await(30, TimeUnit.SECONDS))
            assertTrue("second registration callback", callbackB.registered.await(30, TimeUnit.SECONDS))
            assertTrue("first browse callback", callbackA.discoveryStarted.await(30, TimeUnit.SECONDS))
            assertTrue("second browse callback", callbackB.discoveryStarted.await(30, TimeUnit.SECONDS))
            assertTrue("first adapter resolves peer", callbackA.awaitCandidate(nameB, 30))
            assertTrue("second adapter resolves peer", callbackB.awaitCandidate(nameA, 30))
            assertTrue("first adapter has no platform failure", callbackA.failures.isEmpty())
            assertTrue("second adapter has no platform failure", callbackB.failures.isEmpty())
            assertTrue("first adapter acquired multicast lock", callbackA.lockStates.contains(true))
            assertTrue("second adapter acquired multicast lock", callbackB.lockStates.contains(true))

            instrumentation.runOnMainSync {
                adapterB?.close()
                callbackB.markClosed()
            }
            assertTrue("peer receives service loss", callbackA.unavailable.await(30, TimeUnit.SECONDS))
            assertTrue("second adapter requested browse stop", callbackB.discoveryStopRequested.get() > 0)
            assertEquals(listOf(true, false), callbackB.lockStates.toList())

            instrumentation.runOnMainSync {
                adapterA?.close()
                callbackA.markClosed()
            }
            assertTrue("first adapter requested browse stop", callbackA.discoveryStopRequested.get() > 0)
            assertEquals(listOf(true, false), callbackA.lockStates.toList())
            Thread.sleep(2_000)
            assertEquals("no callback after close", 0, callbackA.lateCallbacks.get())
            assertEquals("no callback after close", 0, callbackB.lateCallbacks.get())
        } finally {
            instrumentation.runOnMainSync {
                adapterA?.close()
                adapterB?.close()
                callbackA.markClosed()
                callbackB.markClosed()
            }
        }
    }

    private class RecordingCallback : LocalDiscoveryAdapter.Callback {
        val registered = CountDownLatch(1)
        val discoveryStarted = CountDownLatch(1)
        val unavailable = CountDownLatch(1)
        val discoveryStopRequested = AtomicInteger()
        val lateCallbacks = AtomicInteger()
        val failures = CopyOnWriteArrayList<String>()
        val lockStates = CopyOnWriteArrayList<Boolean>()
        val updateFlags = CopyOnWriteArrayList<Boolean>()
        private val candidates = CopyOnWriteArrayList<String>()
        @Volatile private var closed = false

        override fun onServiceRegistered(serviceName: String) {
            if (closed) lateCallbacks.incrementAndGet()
            registered.countDown()
        }

        override fun onDiscoveryStarted() {
            if (closed) lateCallbacks.incrementAndGet()
            discoveryStarted.countDown()
        }

        override fun onCandidate(candidate: LocalDiscoveryAdapter.Candidate, updated: Boolean) {
            if (closed) lateCallbacks.incrementAndGet()
            candidates += candidate.serviceName
            updateFlags += updated
        }

        override fun onUnavailable(serviceName: String) {
            if (closed) lateCallbacks.incrementAndGet()
            unavailable.countDown()
        }

        override fun onFailure(stage: String, errorCode: Int) {
            if (closed) lateCallbacks.incrementAndGet()
            failures += "$stage:$errorCode"
        }

        override fun onDiscoveryStopRequested() {
            discoveryStopRequested.incrementAndGet()
        }

        override fun onMulticastLockChanged(held: Boolean) {
            lockStates += held
        }

        fun awaitCandidate(serviceName: String, timeoutSeconds: Long): Boolean {
            val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(timeoutSeconds)
            while (System.nanoTime() < deadline) {
                if (serviceName in candidates) return true
                Thread.sleep(100)
            }
            return false
        }

        fun markClosed() {
            closed = true
        }
    }
}

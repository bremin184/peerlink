package com.peerlink.cryptopoc

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.net.wifi.WifiManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.io.Closeable
import java.net.InetAddress

/**
 * PL-IMP-004 Android DNS-SD adapter proof. Every result is an untrusted locator, never identity.
 * This adapter is not yet connected to a production app or the Rust engine bridge.
 */
class LocalDiscoveryAdapter(
    context: Context,
    private val callback: Callback,
) : Closeable {
    interface Callback {
        fun onCandidate(candidate: Candidate, updated: Boolean)
        fun onUnavailable(serviceName: String)
        fun onFailure(stage: String, errorCode: Int)
        fun onServiceRegistered(serviceName: String) = Unit
        fun onDiscoveryStarted() = Unit
        fun onDiscoveryStopRequested() = Unit
        fun onMulticastLockChanged(held: Boolean) = Unit
    }

    data class Candidate(
        val serviceName: String,
        val addresses: List<InetAddress>,
        val port: Int,
        val version: Int,
    )

    private val nsd = context.getSystemService(Context.NSD_SERVICE) as NsdManager
    private val wifi = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
    private val multicastLock = wifi.createMulticastLock("peerlink-discovery").apply {
        setReferenceCounted(false)
    }
    private data class Observation(val candidate: Candidate, val observedAtElapsedMs: Long)

    private val known = LinkedHashMap<String, Observation>()
    private val resolving = HashSet<String>()
    private val expiryHandler = Handler(Looper.getMainLooper())
    private val expiryTask = object : Runnable {
        override fun run() {
            if (!started) return
            val now = SystemClock.elapsedRealtime()
            val expired = known.filterValues { now - it.observedAtElapsedMs >= CANDIDATE_TTL_MS }.keys.toList()
            expired.forEach { name ->
                known.remove(name)
                callback.onUnavailable(name)
            }
            expiryHandler.postDelayed(this, EXPIRY_SWEEP_MS)
        }
    }
    private var discovery: NsdManager.DiscoveryListener? = null
    private var registration: NsdManager.RegistrationListener? = null
    private var ownServiceName: String? = null
    private var started = false

    /** Starts advertising/browsing on the main looper; the caller owns this foreground scope. */
    @Suppress("DEPRECATION")
    fun start(instanceName: String, port: Int) {
        checkMainThread()
        require(instanceName.isNotBlank() && instanceName.length <= MAX_INSTANCE_NAME)
        require(instanceName.none(Char::isISOControl))
        require(port in 1..65535)
        check(!started) { "discovery already started" }
        started = true

        // Hold only while the caller's foreground discovery window is active, then release in close().
        // Older Android releases require this to receive mDNS on Wi-Fi.
        try {
            multicastLock.acquire()
        } catch (_: RuntimeException) {
            started = false
            callback.onFailure("multicast-lock", -1)
            return
        }
        callback.onMulticastLockChanged(true)
        expiryHandler.postDelayed(expiryTask, EXPIRY_SWEEP_MS)

        val service = NsdServiceInfo().apply {
            serviceName = instanceName
            serviceType = SERVICE_TYPE
            setPort(port)
            setAttribute("version", "1")
        }
        val registrationListener = object : NsdManager.RegistrationListener {
            override fun onServiceRegistered(info: NsdServiceInfo) {
                if (!started) return
                ownServiceName = info.serviceName
                callback.onServiceRegistered(info.serviceName)
            }
            override fun onRegistrationFailed(info: NsdServiceInfo, errorCode: Int) {
                reportFailure("registration", errorCode)
                close()
            }
            override fun onServiceUnregistered(info: NsdServiceInfo) = Unit
            override fun onUnregistrationFailed(info: NsdServiceInfo, errorCode: Int) {
                reportFailure("unregistration", errorCode)
            }
        }
        registration = registrationListener
        try {
            nsd.registerService(service, NsdManager.PROTOCOL_DNS_SD, registrationListener)
        } catch (_: RuntimeException) {
            callback.onFailure("registration", -1)
            close()
            return
        }

        val listener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(serviceType: String) {
                if (started) callback.onDiscoveryStarted()
            }
            override fun onServiceFound(info: NsdServiceInfo) {
                if (!started) return
                if (info.serviceType != SERVICE_TYPE || !validName(info.serviceName)) return
                if (info.serviceName == ownServiceName) return
                if (info.serviceName !in known && resolving.size >= MAX_CANDIDATES) return
                if (!resolving.add(info.serviceName)) return
                resolve(info)
            }
            override fun onServiceLost(info: NsdServiceInfo) {
                if (!started) return
                resolving.remove(info.serviceName)
                if (known.remove(info.serviceName) != null) callback.onUnavailable(info.serviceName)
            }
            override fun onDiscoveryStopped(serviceType: String) = Unit
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
                reportFailure("discovery-start", errorCode)
                close()
            }
            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {
                reportFailure("discovery-stop", errorCode)
            }
        }
        discovery = listener
        try {
            nsd.discoverServices(SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, listener)
        } catch (_: RuntimeException) {
            callback.onFailure("discovery-start", -1)
            close()
        }
    }

    @Suppress("DEPRECATION")
    private fun resolve(info: NsdServiceInfo) {
        try {
            nsd.resolveService(info, object : NsdManager.ResolveListener {
            override fun onResolveFailed(service: NsdServiceInfo, errorCode: Int) {
                resolving.remove(service.serviceName)
                reportFailure("resolve", errorCode)
            }

            override fun onServiceResolved(service: NsdServiceInfo) {
                resolving.remove(service.serviceName)
                if (!started || !validName(service.serviceName)) return
                val version = service.attributes["version"]?.toString(Charsets.UTF_8)
                    ?.toIntOrNull() ?: return
                val addresses = service.hostAddresses
                    .asSequence()
                    .distinct()
                    .take(MAX_ADDRESSES_PER_SERVICE)
                    .toList()
                if (version != 1 || service.port !in 1..65535 || addresses.isEmpty()) return
                val candidate = Candidate(service.serviceName, addresses, service.port, version)
                val old = known[service.serviceName]?.candidate
                if (old == null && known.size >= MAX_CANDIDATES) return
                known[service.serviceName] = Observation(candidate, SystemClock.elapsedRealtime())
                callback.onCandidate(candidate, old != null)
            }
            })
        } catch (_: RuntimeException) {
            resolving.remove(info.serviceName)
            reportFailure("resolve", -1)
        }
    }

    @Suppress("DEPRECATION")
    private fun stopDiscoveryOnly() {
        val listener = discovery ?: return
        discovery = null
        callback.onDiscoveryStopRequested()
        try {
            nsd.stopServiceDiscovery(listener)
        } catch (_: IllegalArgumentException) {
            // The platform can report a discovery start failure before it has registered the listener.
        }
    }

    @Suppress("DEPRECATION")
    override fun close() {
        checkMainThread()
        if (!started) return
        started = false
        expiryHandler.removeCallbacks(expiryTask)
        stopDiscoveryOnly()
        registration?.let { listener ->
            try {
                nsd.unregisterService(listener)
            } catch (_: IllegalArgumentException) {
                // Closing is terminal; do not invoke an asynchronous failure callback afterward.
            }
        }
        registration = null
        ownServiceName = null
        known.clear()
        resolving.clear()
        if (multicastLock.isHeld) {
            multicastLock.release()
            callback.onMulticastLockChanged(false)
        }
    }

    private fun reportFailure(stage: String, errorCode: Int) {
        if (started) callback.onFailure(stage, errorCode)
    }

    private fun checkMainThread() {
        check(Looper.myLooper() == Looper.getMainLooper()) {
            "LocalDiscoveryAdapter lifecycle must run on the main looper"
        }
    }

    private fun validName(name: String?): Boolean =
        !name.isNullOrBlank() && name.length <= MAX_INSTANCE_NAME && name.none(Char::isISOControl)

    private companion object {
        const val SERVICE_TYPE = "_peerlink._tcp."
        const val MAX_INSTANCE_NAME = 63
        const val MAX_CANDIDATES = 64
        const val MAX_ADDRESSES_PER_SERVICE = 8
        const val CANDIDATE_TTL_MS = 120_000L
        const val EXPIRY_SWEEP_MS = 5_000L
    }
}

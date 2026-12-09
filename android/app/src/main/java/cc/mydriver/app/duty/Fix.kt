package cc.mydriver.app.duty

import kotlin.math.asin
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * One position reading as the phone took it (UR-9: raw, high accuracy, nothing rounded). Positions are degrees times 10^7, the
 * form md-core stores; [elapsedMs] is the phone's monotonic clock, which every time rule below uses (the wall clock can be set).
 * [provider]: 0 gps, 1 network, 2 fused, 3 other (md-ffi's `FfiFixData`).
 */
data class GnssFix(
    val atMs: Long,
    val latE7: Int,
    val lonE7: Int,
    val accuracyM: Int,
    val mock: Boolean,
    val provider: Int,
    val elapsedMs: Long,
) {
    val lat: Double get() = latE7 / 1e7
    val lng: Double get() = lonE7 / 1e7

    /** The fix the pages' commands carry (`{lat, lng, accuracy, mock}`, md-driver's `attached_fix`). */
    fun toCommandJson(): Map<String, Any?> = mapOf("lat" to lat, "lng" to lng, "accuracy" to accuracyM.toLong(), "mock" to mock)

    /** The fix as one entry of a find record (md-ffi's `FfiFixData`). */
    fun toRecordJson(): Map<String, Any?> = mapOf(
        "at_unix_ms" to atMs, "lat_e7" to latE7.toLong(), "lon_e7" to lonE7.toLong(), "accuracy_m" to accuracyM.toLong(),
        "is_mock" to mock, "provider" to provider.toLong(), "elapsed_ms" to elapsedMs,
    )

    /** Metres to [other] (haversine). */
    fun distanceM(other: GnssFix): Double {
        val r = 6_371_000.0
        val dLat = Math.toRadians(other.lat - lat)
        val dLng = Math.toRadians(other.lng - lng)
        val a = sin(dLat / 2).pow(2) + cos(Math.toRadians(lat)) * cos(Math.toRadians(other.lat)) * sin(dLng / 2).pow(2)
        return 2 * r * asin(sqrt(a))
    }

    companion object {
        fun of(lat: Double, lng: Double, accuracyM: Float, atMs: Long, elapsedMs: Long, mock: Boolean, provider: Int = 2): GnssFix =
            GnssFix(atMs, Math.round(lat * 1e7).toInt(), Math.round(lng * 1e7).toInt(), Math.ceil(accuracyM.toDouble()).toInt().coerceAtLeast(0), mock, provider, elapsedMs)
    }
}

/** A fixed-size, thread-safe buffer between a platform callback and the core's `poll` (the oldest entry goes first when it is full). */
class BoundedQueue<T : Any>(private val capacity: Int) {
    private val items = ArrayDeque<T>()

    @Volatile
    var dropped: Int = 0
        private set

    @Synchronized
    fun offer(item: T) {
        if (items.size >= capacity) {
            items.removeFirst()
            dropped++
        }
        items.addLast(item)
    }

    @Synchronized
    fun poll(): T? = items.removeFirstOrNull()

    /** The newest entry; everything older is dropped (a reading the core did not ask for in time is stale). */
    @Synchronized
    fun takeLatest(): T? = items.removeLastOrNull().also { items.clear() }

    @Synchronized
    fun size(): Int = items.size
}

package cc.mydriver.app

/**
 * A small QR code encoder for the owner's invite code: byte mode, error correction level M, versions 1 to 6 (up to 106 bytes), the
 * best of the eight masks by the standard penalty. It draws only what the invite needs (the QR text is `mdinv1.` + 32 hex digits +
 * `.` + the code, 48 bytes, which is version 4). The app only scans with ML Kit; nothing else in the allowed downloads draws.
 */
object QrCode {
    class Matrix(val size: Int, private val cells: BooleanArray) {
        /** True for a dark module; [x] is the column and [y] the row. */
        operator fun get(x: Int, y: Int): Boolean = cells[y * size + x]
    }

    // Per version 1..6 at level M: data codewords, error correction codewords per block, blocks, alignment pattern centre (0: none).
    private val DATA = intArrayOf(16, 28, 44, 64, 86, 108)
    private val EC_PER_BLOCK = intArrayOf(10, 16, 26, 18, 24, 16)
    private val BLOCKS = intArrayOf(1, 1, 1, 2, 2, 4)
    private val ALIGN = intArrayOf(0, 18, 22, 26, 30, 34)

    const val MAX_BYTES = 106

    fun encode(text: String): Matrix {
        val bytes = text.toByteArray(Charsets.UTF_8)
        val version = (1..6).firstOrNull { bytes.size <= DATA[it - 1] - 2 } ?: throw IllegalArgumentException("too long for the QR code")
        val codewords = interleave(version, dataCodewords(version, bytes))
        return Builder(version).build(codewords)
    }

    /** Mode 0100, 8-bit count, the bytes, terminator, padding bytes 0xEC and 0x11. */
    internal fun dataCodewords(version: Int, data: ByteArray): ByteArray {
        val bits = ArrayList<Boolean>()
        fun add(value: Int, count: Int) { for (i in count - 1 downTo 0) bits.add(((value shr i) and 1) == 1) }
        add(4, 4)
        add(data.size, 8)
        for (b in data) add(b.toInt() and 0xff, 8)
        val capacity = DATA[version - 1] * 8
        repeat(minOf(4, capacity - bits.size)) { bits.add(false) }
        while (bits.size % 8 != 0) bits.add(false)
        val out = ByteArray(DATA[version - 1])
        for (i in 0 until bits.size / 8) {
            var v = 0
            for (k in 0 until 8) v = (v shl 1) or (if (bits[i * 8 + k]) 1 else 0)
            out[i] = v.toByte()
        }
        var pad = 0xEC
        for (i in bits.size / 8 until out.size) {
            out[i] = pad.toByte()
            pad = if (pad == 0xEC) 0x11 else 0xEC
        }
        return out
    }

    private fun interleave(version: Int, data: ByteArray): ByteArray {
        val blocks = BLOCKS[version - 1]
        val per = data.size / blocks
        val ecLen = EC_PER_BLOCK[version - 1]
        val dataBlocks = List(blocks) { data.copyOfRange(it * per, (it + 1) * per) }
        val ecBlocks = dataBlocks.map { reedSolomon(it, ecLen) }
        val out = ArrayList<Byte>()
        for (i in 0 until per) for (b in dataBlocks) out.add(b[i])
        for (i in 0 until ecLen) for (b in ecBlocks) out.add(b[i])
        return out.toByteArray()
    }

    // GF(256) with the QR polynomial x^8 + x^4 + x^3 + x^2 + 1.
    private val EXP = IntArray(512)
    private val LOG = IntArray(256)

    init {
        var x = 1
        for (i in 0 until 255) {
            EXP[i] = x
            LOG[x] = i
            x = x shl 1
            if (x >= 256) x = x xor 0x11D
        }
        for (i in 255 until 512) EXP[i] = EXP[i - 255]
    }

    private fun mul(a: Int, b: Int): Int = if (a == 0 || b == 0) 0 else EXP[LOG[a] + LOG[b]]

    /** The error correction codewords of [data]: the remainder of data(x) * x^n divided by the generator of degree n. */
    internal fun reedSolomon(data: ByteArray, n: Int): ByteArray {
        var gen = intArrayOf(1)
        for (i in 0 until n) {
            val next = IntArray(gen.size + 1)
            for (j in gen.indices) {
                next[j] = next[j] xor gen[j]
                next[j + 1] = next[j + 1] xor mul(gen[j], EXP[i])
            }
            gen = next
        }
        // gen is highest-degree-first here; divide.
        val rem = IntArray(n)
        for (b in data) {
            val factor = (b.toInt() and 0xff) xor rem[0]
            for (i in 0 until n - 1) rem[i] = rem[i + 1]
            rem[n - 1] = 0
            for (i in 0 until n) rem[i] = rem[i] xor mul(gen[i + 1], factor)
        }
        return ByteArray(n) { rem[it].toByte() }
    }

    /** The 15 format bits for level M and [mask]: BCH(15,5) with the standard XOR mask. */
    internal fun formatBits(mask: Int): Int {
        val data = mask // level M is 00
        var rem = data
        for (i in 0 until 10) rem = (rem shl 1) xor ((rem ushr 9) * 0x537)
        return ((data shl 10) or rem) xor 0x5412
    }

    private class Builder(val version: Int) {
        val size = 17 + 4 * version
        val dark = BooleanArray(size * size)
        val fn = BooleanArray(size * size)

        fun set(x: Int, y: Int, v: Boolean) { dark[y * size + x] = v; fn[y * size + x] = true }

        fun build(codewords: ByteArray): Matrix {
            drawFunctionPatterns()
            place(codewords)
            var best = 0
            var bestScore = Int.MAX_VALUE
            for (m in 0 until 8) {
                applyMask(m)
                drawFormat(m)
                val score = penalty()
                if (score < bestScore) { best = m; bestScore = score }
                applyMask(m)
            }
            applyMask(best)
            drawFormat(best)
            return Matrix(size, dark.copyOf())
        }

        fun drawFunctionPatterns() {
            for (i in 0 until size) { set(6, i, i % 2 == 0); set(i, 6, i % 2 == 0) }
            finder(3, 3); finder(size - 4, 3); finder(3, size - 4)
            val a = ALIGN[version - 1]
            if (a != 0) {
                for (dy in -2..2) for (dx in -2..2) set(a + dx, a + dy, maxOf(Math.abs(dx), Math.abs(dy)) != 1)
            }
            drawFormat(0)
        }

        fun finder(cx: Int, cy: Int) {
            for (dy in -4..4) for (dx in -4..4) {
                val x = cx + dx
                val y = cy + dy
                if (x < 0 || y < 0 || x >= size || y >= size) continue
                val d = maxOf(Math.abs(dx), Math.abs(dy))
                set(x, y, d != 2 && d != 4)
            }
        }

        fun drawFormat(mask: Int) {
            val bits = formatBits(mask)
            fun bit(i: Int) = ((bits shr i) and 1) == 1
            for (i in 0..5) set(8, i, bit(i))
            set(8, 7, bit(6)); set(8, 8, bit(7)); set(7, 8, bit(8))
            for (i in 9..14) set(14 - i, 8, bit(i))
            for (i in 0..7) set(size - 1 - i, 8, bit(i))
            for (i in 8..14) set(8, size - 15 + i, bit(i))
            set(8, size - 8, true)
        }

        fun place(codewords: ByteArray) {
            var i = 0
            val total = codewords.size * 8
            var right = size - 1
            while (right >= 1) {
                if (right == 6) right = 5
                for (vert in 0 until size) {
                    for (j in 0..1) {
                        val x = right - j
                        val upward = ((right + 1) and 2) == 0
                        val y = if (upward) size - 1 - vert else vert
                        if (!fn[y * size + x] && i < total) {
                            dark[y * size + x] = ((codewords[i ushr 3].toInt() shr (7 - (i and 7))) and 1) == 1
                            i++
                        }
                    }
                }
                right -= 2
            }
        }

        fun applyMask(m: Int) {
            for (y in 0 until size) for (x in 0 until size) {
                if (fn[y * size + x]) continue
                val flip = when (m) {
                    0 -> (x + y) % 2 == 0
                    1 -> y % 2 == 0
                    2 -> x % 3 == 0
                    3 -> (x + y) % 3 == 0
                    4 -> (x / 3 + y / 2) % 2 == 0
                    5 -> (x * y) % 2 + (x * y) % 3 == 0
                    6 -> ((x * y) % 2 + (x * y) % 3) % 2 == 0
                    else -> ((x + y) % 2 + (x * y) % 3) % 2 == 0
                }
                if (flip) dark[y * size + x] = !dark[y * size + x]
            }
        }

        fun penalty(): Int {
            var score = 0
            fun at(x: Int, y: Int) = dark[y * size + x]
            // N1: runs of five or more; N3: the 1:1:3:1:1 finder-like pattern with four light modules beside it.
            for (line in 0 until size) {
                for (vertical in listOf(false, true)) {
                    var run = 1
                    val seq = BooleanArray(size) { if (vertical) at(line, it) else at(it, line) }
                    for (i in 1 until size) {
                        if (seq[i] == seq[i - 1]) run++ else { if (run >= 5) score += 3 + (run - 5); run = 1 }
                    }
                    if (run >= 5) score += 3 + (run - 5)
                    val pattern = booleanArrayOf(true, false, true, true, true, false, true)
                    for (i in 0..size - 7) {
                        if ((0 until 7).all { seq[i + it] == pattern[it] }) {
                            val before = i >= 4 && (1..4).all { !seq[i - it] }
                            val after = i + 7 + 4 <= size && (0 until 4).all { !seq[i + 7 + it] }
                            if (before || after) score += 40
                        }
                    }
                }
            }
            // N2: 2x2 blocks of one colour.
            for (y in 0 until size - 1) for (x in 0 until size - 1) {
                val c = at(x, y)
                if (at(x + 1, y) == c && at(x, y + 1) == c && at(x + 1, y + 1) == c) score += 3
            }
            // N4: balance of dark modules.
            val darkCount = dark.count { it }
            val total = size * size
            val k = (Math.abs(darkCount * 20 - total * 10) + total - 1) / total - 1
            score += 10 * maxOf(k, 0)
            return score
        }
    }
}

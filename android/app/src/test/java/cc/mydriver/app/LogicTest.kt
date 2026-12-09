package cc.mydriver.app

import java.math.BigInteger
import java.net.ServerSocket
import java.security.AlgorithmParameters
import java.security.KeyFactory
import java.security.KeyPairGenerator
import java.security.MessageDigest
import java.security.Signature
import java.security.spec.ECGenParameterSpec
import java.security.spec.ECParameterSpec
import java.security.spec.ECPoint
import java.security.spec.ECPublicKeySpec
import java.util.Base64
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.md_ffi.NetTransportFfiException

/** Tests of the shell's own logic that run on a plain JVM (not the row's four ids). */
class LogicTest {
    private val p256: ECParameterSpec = AlgorithmParameters.getInstance("EC").run {
        init(ECGenParameterSpec("secp256r1"))
        getParameterSpec(ECParameterSpec::class.java)
    }

    private fun verify(sec1: ByteArray, message: ByteArray, raw: ByteArray): Boolean {
        require(sec1.size == 65 && sec1[0].toInt() == 4)
        val point = ECPoint(BigInteger(1, sec1.copyOfRange(1, 33)), BigInteger(1, sec1.copyOfRange(33, 65)))
        val key = KeyFactory.getInstance("EC").generatePublic(ECPublicKeySpec(point, p256))
        return Signature.getInstance("SHA256withECDSA").run {
            initVerify(key)
            update(message)
            verify(Ecdsa.rawToDer(raw))
        }
    }

    @Test
    fun der_signatures_become_raw_r_s_with_padding_and_sign_bytes_handled() {
        // r has a leading zero byte because its top bit is set (33 bytes), s is short (31 bytes): both must come out as 32.
        val r = ByteArray(32) { 0x80.toByte() }
        val s = ByteArray(31) { 0x11 }
        val der = byteArrayOf(0x30, (2 + 33 + 2 + 31).toByte(), 0x02, 33, 0) + r + byteArrayOf(0x02, 31) + s
        val raw = Ecdsa.derToRaw(der)
        assertEquals(64, raw.size)
        assertArrayEquals(r, raw.copyOfRange(0, 32))
        assertArrayEquals(byteArrayOf(0) + s, raw.copyOfRange(32, 64))
        assertArrayEquals(der.copyOf(), Ecdsa.rawToDer(raw))
        for (bad in listOf(byteArrayOf(), byteArrayOf(0x30, 0), byteArrayOf(0x31, 6, 2, 1, 1, 2, 1, 1), der.copyOf(der.size - 1), der + byteArrayOf(0))) {
            assertThrows(Ecdsa.FormatException::class.java) { Ecdsa.derToRaw(bad) }
        }
    }

    @Test
    fun a_real_ecdsa_signature_verifies_after_the_der_to_raw_conversion() {
        val pair = KeyPairGenerator.getInstance("EC").apply { initialize(ECGenParameterSpec("secp256r1")) }.generateKeyPair()
        val message = "the record bytes".toByteArray()
        repeat(40) { n ->
            val m = message + byteArrayOf(n.toByte())
            val der = Signature.getInstance("SHA256withECDSA").run { initSign(pair.private); update(m); sign() }
            val raw = Ecdsa.derToRaw(der)
            assertEquals(64, raw.size)
            assertTrue(verify(Ecdsa.sec1(pair.public as java.security.interfaces.ECPublicKey), m, raw))
            m[0] = (m[0] + 1).toByte()
            assertFalse(verify(Ecdsa.sec1(pair.public as java.security.interfaces.ECPublicKey), m, raw))
        }
        val spki = pair.public.encoded
        assertArrayEquals(Ecdsa.sec1(pair.public as java.security.interfaces.ECPublicKey), Ecdsa.sec1FromSpki(spki))
    }

    @Test
    fun cose_keys_and_attestation_objects_give_the_sec1_point() {
        val pair = KeyPairGenerator.getInstance("EC").apply { initialize(ECGenParameterSpec("secp256r1")) }.generateKeyPair()
        val sec1 = Ecdsa.sec1(pair.public as java.security.interfaces.ECPublicKey)
        val x = sec1.copyOfRange(1, 33)
        val y = sec1.copyOfRange(33, 65)
        // COSE_Key: {1: 2, 3: -7, -1: 1, -2: x, -3: y}
        val cose = byteArrayOf(0xA5.toByte(), 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 0x20) + x + byteArrayOf(0x22, 0x58, 0x20) + y
        assertArrayEquals(sec1, Ecdsa.sec1FromCose(cose))
        val credentialId = ByteArray(16) { it.toByte() }
        val authData = ByteArray(32) + byteArrayOf(0x45) + byteArrayOf(0, 0, 0, 0) + ByteArray(16) + byteArrayOf(0, 16) + credentialId + cose
        val attestation = byteArrayOf(0xA3.toByte(), 0x63) + "fmt".toByteArray() + byteArrayOf(0x64) + "none".toByteArray() +
            byteArrayOf(0x67) + "attStmt".toByteArray() + byteArrayOf(0xA0.toByte()) +
            byteArrayOf(0x68) + "authData".toByteArray() + byteArrayOf(0x59, 0, authData.size.toByte()) + authData
        val (id, key) = Ecdsa.credentialFromAttestation(attestation)
        assertArrayEquals(credentialId, id)
        assertArrayEquals(sec1, key)
    }

    @Test
    fun the_software_passkey_makes_an_assertion_the_servers_policy_accepts() {
        val nonce = ByteArray(32) { (it * 7).toByte() }
        val a = SoftwarePasskey().create(Endpoints.RP_ID, nonce)
        assertEquals(64, a.signature.size)
        val clientData = a.clientDataJson!!
        val authData = a.authenticatorData!!
        // What md-server's PasskeyPolicy::verify checks, in the same order.
        val cd = Json.parseObject(String(clientData))
        assertEquals("webauthn.get", cd["type"])
        assertEquals(Ecdsa.b64url(nonce), cd["challenge"])
        assertEquals("https://mydriver.cc", cd["origin"])
        assertTrue(authData.size >= 37)
        assertArrayEquals(MessageDigest.getInstance("SHA-256").digest("mydriver.cc".toByteArray()), authData.copyOfRange(0, 32))
        assertTrue((authData[32].toInt() and 1) == 1)
        val signed = authData + MessageDigest.getInstance("SHA-256").digest(clientData)
        assertTrue(verify(a.publicKey, signed, a.signature))
        assertEquals(65, a.publicKey.size)
    }

    @Test
    fun webauthn_json_is_built_and_read() {
        val create = Json.parseObject(WebAuthn.createRequest("mydriver.cc", ByteArray(32), ByteArray(16)))
        assertEquals("mydriver.cc", (create["rp"] as Map<*, *>)["id"])
        assertEquals(-7L, ((create["pubKeyCredParams"] as List<*>)[0] as Map<*, *>)["alg"])
        val get = Json.parseObject(WebAuthn.getRequest("mydriver.cc", byteArrayOf(1, 2, 3), byteArrayOf(9, 9)))
        assertEquals("AQID", get["challenge"])
        assertEquals("mydriver.cc", get["rpId"])

        val pair = KeyPairGenerator.getInstance("EC").apply { initialize(ECGenParameterSpec("secp256r1")) }.generateKeyPair()
        val sec1 = Ecdsa.sec1(pair.public as java.security.interfaces.ECPublicKey)
        val reg = Json.write(mapOf("id" to "AAEC", "rawId" to "AAEC", "response" to mapOf("publicKey" to Ecdsa.b64url(pair.public.encoded))))
        val (id, key) = WebAuthn.readRegistration(reg)
        assertArrayEquals(byteArrayOf(0, 1, 2), id)
        assertArrayEquals(sec1, key)

        val der = Signature.getInstance("SHA256withECDSA").run { initSign(pair.private); update(byteArrayOf(1)); sign() }
        val authn = Json.write(mapOf("response" to mapOf("clientDataJSON" to "e30", "authenticatorData" to "AQID", "signature" to Ecdsa.b64url(der))))
        val assertion = WebAuthn.readAssertion(authn, id, key)
        assertArrayEquals(Ecdsa.derToRaw(der), assertion.signature)
        assertEquals(64, assertion.signature.size)
    }

    @Test
    fun the_invite_code_is_eight_digits_shown_four_and_four() {
        assertEquals(8, InviteCode.CODE_LENGTH)
        assertEquals("4719 2058", InviteCode.display("47192058"))
        assertEquals("47192058", InviteCode.typed("4719 2058"))
        assertEquals("47192058", InviteCode.typed(" 4719-2058 "))
        assertNull(InviteCode.typed("4719 205"))
        assertNull(InviteCode.typed("4719 20589"))
        assertNull(InviteCode.typed(""))
        assertTrue(InviteCode.isQrPayload("mdinv1.00000000000000000000000000000001.47192058"))
        assertFalse(InviteCode.isQrPayload("47192058"))
        assertEquals("47192058", InviteCode.codeOf("mdinv1.00000000000000000000000000000001.47192058"))
        val payload = "mdinv1.00000000000000000000000000000001.47192058"
        assertEquals(payload, InviteCode.fromLink("mydriver.cc", "/join/$payload"))
        assertNull(InviteCode.fromLink("evil.example", "/join/$payload"))
        assertNull(InviteCode.fromLink("mydriver.cc", "/other/$payload"))
        assertNull(InviteCode.fromLink("mydriver.cc", "/join/not-a-code"))
    }

    @Test
    fun json_round_trips_and_refuses_bad_text() {
        val value = mapOf("a" to listOf(1L, 2L, mapOf("b" to null)), "c" to "q\"\n\u0001é", "d" to true)
        assertEquals(value, Json.parse(Json.write(value)))
        assertEquals(mapOf("x" to 1.5), Json.parseObject("""{"x": 1.5}"""))
        for (bad in listOf("", "{", "[1,]", """{"a" 1}""", "nul", "{} x", "\"abc")) assertThrows(Json.ParseException::class.java) { Json.parse(bad) }
    }

    @Test
    fun acts_are_parsed_and_checked() {
        assertEquals(Act.ScanQr, Act.parse("""{"act":"scan_qr"}"""))
        assertEquals(Act.Photo("selfie", "Look at the camera", true), Act.parse("""{"act":"photo","kind":"selfie","guide":"Look at the camera"}"""))
        assertEquals(Act.AskPermission("location"), Act.parse("""{"act":"ask_permission","which":"location"}"""))
        assertTrue(Act.parse("""{"act":"ask_permission","which":"camera"}""") is Act.Unknown)
        assertTrue(Act.parse("""{"act":"open_maps","lat":95,"lng":1}""") is Act.Unknown)
        assertEquals(Act.OpenMaps(31.5, 74.3, "School"), Act.parse("""{"act":"open_maps","lat":31.5,"lng":74.3,"label":"School"}"""))
        assertEquals(Act.CallOwner("+923001234567"), Act.parse("""{"act":"call_owner","number":"+923001234567"}"""))
        assertEquals(Act.CallOwner(null), Act.parse("""{"act":"call_owner","number":"abc; rm"}"""))
        assertTrue(Act.parse("nonsense") is Act.Unknown)
        assertEquals("exports_ok.csv", Share.safeName("../../exports_ok.csv"))
        assertEquals("a_b_.txt", Share.safeName("a b!.txt"))
        assertEquals("my-driver-export", Share.safeName("..."))
    }

    @Test
    fun the_net_transport_runs_a_k8_envelope_and_never_leaves_the_server() {
        // A one-thread HTTP server on the loopback (the JDK's own HttpServer is not visible to the Kotlin compiler here).
        val server = ServerSocket(0, 5, java.net.InetAddress.getByName("127.0.0.1"))
        val seen = java.util.concurrent.atomic.AtomicReference("")
        val serving = Thread {
            while (!server.isClosed) {
                try {
                    server.accept().use { s ->
                        val input = java.io.BufferedInputStream(s.getInputStream())
                        fun line(): String {
                            val sb = StringBuilder()
                            while (true) {
                                val c = input.read()
                                if (c < 0 || c == '\n'.code) break
                                if (c != '\r'.code) sb.append(c.toChar())
                            }
                            return sb.toString()
                        }
                        val request = line()
                        val headers = HashMap<String, String>()
                        while (true) {
                            val h = line()
                            if (h.isEmpty()) break
                            headers[h.substringBefore(':').lowercase()] = h.substringAfter(':').trim()
                        }
                        val body = ByteArray(headers["content-length"]?.toInt() ?: 0).also { input.readNBytes(it, 0, it.size) }
                        val target = request.split(' ')[1]
                        seen.set("${request.substringBefore(' ')} $target ${headers["authorization"]} ${headers["app-version"]} ${String(body)}")
                        val status = if (target.endsWith("?gone")) "404 Not Found" else "200 OK"
                        s.getOutputStream().write("HTTP/1.1 $status\r\nX-Test: 1\r\nContent-Length: 4\r\nConnection: close\r\n\r\npong".toByteArray())
                    }
                } catch (e: java.io.IOException) {
                    // closed
                }
            }
        }.apply { isDaemon = true; start() }
        try {
            val base = "http://127.0.0.1:${server.localPort}"
            val transport = HttpNetTransport(base, allowCleartext = true, appVersion = "9.9")
            val request = Json.write(mapOf("method" to "POST", "path" to "/v1/echo?x=1", "headers" to mapOf("Authorization" to "Bearer t", "Host" to "evil", "Content-Length" to "999"), "body" to Base64.getEncoder().encodeToString("ping".toByteArray())))
            val answer = Json.parseObject(String(transport.send(request.toByteArray())))
            assertEquals(200L, answer["status"])
            assertEquals("pong", String(Base64.getDecoder().decode(answer["body"] as String)))
            assertEquals("POST /v1/echo?x=1 Bearer t 9.9 ping", seen.get())
            assertEquals("1", (answer["headers"] as Map<*, *>)["X-Test"])
            // A non-2xx answer is an answer.
            val gone = Json.parseObject(String(transport.send("""{"method":"GET","path":"/v1/echo?gone","headers":{},"body":""}""".toByteArray())))
            assertEquals(404L, gone["status"])
            // Refusals, never a request.
            seen.set("")
            for (bad in listOf("""{"method":"TRACE","path":"/v1/echo"}""", """{"method":"GET","path":"http://evil.example/"}""", """{"method":"GET","path":"//evil.example/"}""", "nonsense", """{"method":"GET","path":"/v1/echo","body":"***"}""")) {
                assertThrows(bad, NetTransportFfiException.Refused::class.java) { transport.send(bad.toByteArray()) }
            }
            assertEquals("", seen.get())
            // Without cleartext permission the same server is refused (release behaviour).
            assertThrows(NetTransportFfiException.Refused::class.java) { HttpNetTransport(base, allowCleartext = false, appVersion = "1").send(request.toByteArray()) }
        } finally {
            server.close()
            serving.join(2000)
        }
        // Nobody listening: the core is told the server is unavailable (it reports "offline").
        assertThrows(NetTransportFfiException.Unavailable::class.java) {
            HttpNetTransport("http://127.0.0.1:1", allowCleartext = true, appVersion = "1", connectTimeoutMs = 500).send("""{"method":"GET","path":"/v1/x","headers":{},"body":""}""".toByteArray())
        }
    }

    @Test
    fun the_qr_encoder_follows_the_standard() {
        // Reed-Solomon over the QR field: the standard's HELLO WORLD example (version 1, level M).
        val data = intArrayOf(0x20, 0x5B, 0x0B, 0x78, 0xD1, 0x72, 0xDC, 0x4D, 0x43, 0x40, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11).map { it.toByte() }.toByteArray()
        val ec = QrCode.reedSolomon(data, 10).map { it.toInt() and 0xff }
        assertEquals(listOf(196, 35, 39, 119, 235, 215, 231, 226, 93, 23), ec)
        // Format information for level M: masks 0, 1 and 2 from the standard's table.
        assertEquals(0b101010000010010, QrCode.formatBits(0))
        assertEquals(0b101000100100101, QrCode.formatBits(1))
        assertEquals(0b101111001111100, QrCode.formatBits(2))
        // The invite's payload is 48 bytes: version 4 (33 modules), finder patterns at three corners, timing line, dark module.
        val payload = "mdinv1.0123456789abcdef0123456789abcdef.47192058"
        assertEquals(48, payload.length)
        val m = QrCode.encode(payload)
        assertEquals(33, m.size)
        for ((ox, oy) in listOf(0 to 0, 26 to 0, 0 to 26)) {
            for (i in 0 until 7) {
                assertTrue(m[ox + i, oy] && m[ox + i, oy + 6] && m[ox, oy + i] && m[ox + 6, oy + i])
            }
            assertTrue(m[ox + 3, oy + 3])
            assertFalse(m[ox + 1, oy + 1])
        }
        for (i in 8 until 25) assertEquals(i % 2 == 0, m[i, 6])
        assertTrue(m[8, 33 - 8])
        // Two payloads differ in the data area, and the same payload gives the same code.
        val other = QrCode.encode(payload.dropLast(1) + "9")
        assertTrue((0 until 33).any { y -> (0 until 33).any { x -> m[x, y] != other[x, y] } })
        assertTrue((0 until 33).all { y -> (0 until 33).all { x -> m[x, y] == QrCode.encode(payload)[x, y] } })
        assertThrows(IllegalArgumentException::class.java) { QrCode.encode("x".repeat(QrCode.MAX_BYTES + 1)) }
        assertEquals(41, QrCode.encode("x".repeat(QrCode.MAX_BYTES)).size)
    }
}

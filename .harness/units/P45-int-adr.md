Deliverable: .harness\units\P45-int-adr.md

# P45 read: what the ADRs fix about how a client talks to the server

Discovery only. Citations are `file:line — quote`. ADR paths are under `docs\architecture\adr\` (short names ADR-00n). AD = ADR-009 decision. All are text read in this run (verified-by-reading); nothing was run. Files read in full: ADR-001, 002, 004, 007; ADR-005 L44-113; ADR-009 L112-173; ARCHITECTURE L1-120. Searches: ADR-005, ADR-009, DEFINITION.md. No search hit in ADR-001, 002, 004 or 007 for "browser", "wasm" or "WebView" other than quoted below.

## 1. Where the owner app runs, and what runs the Rust core on the owner side

- ADR-001:61-65 (D1) — "One Rust core library, native shells." "It is exposed to thin native shells: Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS (employer app) (A2, A11)."
- ADR-001:138 (D12, P-1 accepted) — "There is **one Android app**; the user picks driver or owner at sign-up ... The employer's iPhone app stays separate."
- ADR-001:145 — "No WebView and no second runtime: the memory and size cost is the Rust library plus the shell".
- ADR-001:45 (option B) — Tauri 2 and Dioxus are "a WebView by default"; "rejected". ADR-001:46 Flutter rejected; ADR-001:47 KMP rejected.
- ADR-001:15, 26 — "Not reviewed (the user's ruling UR-12 ...)"; "X1: machinery only, no UI built or designed". A2 at ADR-001:22: "Driver app: Android. Employer app: Android **and** iPhone." No web client appears anywhere in A2.
- ARCHITECTURE:91 — owner side: "`md-ffi` cdylib (Android) or staticlib/XCFramework (iPhone)". ARCHITECTURE:25 — "Those crates are compiled into two artefacts: a native library for the phones (UniFFI, ADR-001 D1-D2) and the server binary (ADR-004 D1)". ARCHITECTURE:92 — the employer's phone runs "all, same crates (X3: `md-flags` and `md-ledger` run here too ...)".
- ADR-009:162 (AD-10) — `md-ffi` and `md-server` smoke tests; "no test uses the network".
- No wasm or browser build target is named in any file read (grep of ADR-005 and ADR-009 for browser, web, wasm, WebAssembly, WebView returned no browser or wasm line; ADR-009:171 lists containers "the Android app (both roles, A1:138), the employer iPhone app, the app server, PostgreSQL, the storage host, the map-build job"; no web client).

## 2. What the server may and may not hold or compute

- ADR-002:79 (D4) — "The server is a relay plus a durable archive; it does not decide content."
- ADR-002:81 — "Each event is signed by its device key; the server checks authorship and role only."
- ADR-002:117 (Consequences) — "The server is no longer a 'no server' design: it holds a durable per-household log, a blob store and, for location, long-term telemetry."
- ADR-009:145 (AD-8 conflict 7) — "The server relays and archives, verifies signatures, roles and attestation, and signs log heads and time anchors. It never authors household content." Amended: the driver phone "produces signed evidence ... and never verdicts"; the flag engine and pay effects "run on the employer's phone (accepted X3) and on our server".
- Plaintext: ADR-007:76 — "End-to-end encryption of records | rejected for R1 | the server must verify final pay, run the watchdog (UR-23), send traffic alerts (UR-24) and store location (UR-8); UR-9 removes any privacy reason". ADR-007:172 — "**No end-to-end encryption in R1.**" ADR-004:20 — "UR-9: no privacy limits; the server may read records". ADR-004:221 (C3 ruling) — "Per-household keys are not in R1 ... encryption at rest stays."
- Pay: ADR-009:144 — employer's device signs final pay; "The server and the driver's phone each recompute it and reject a mismatch: every party computes, none decides alone." ADR-007:135 same (OR-2).
- Documents: ADR-004:90 (D4) — receipts, NIC, licence, selfie, face-check photos "are content-addressed files on the storage host". ADR-007:147-151 same.
- Views or HTML: no rule found. Nothing in ADR-001, 002, 004, 005, 007, 009 lines read says the server serves views, HTML or pages. The only static serving named: ARCHITECTURE:98 — the server "serves PMTiles as static files". ADR-004:102 (D10): "Origin is not trusted for mobile clients; authentication is in the handshake [19]" (WebSocket handshake).
- Server jobs (ADR-004:94, D6): watchdog, traffic fetch, revoked-keys fetch, deletion deadlines, location archiving, fuel-price list, restore tests.
- Time anchor: ADR-002:194 (ruling 7) — "The relay signs time anchors, consistent with P35's server-signed log." ADR-004:155 (SRV-28).
- Archive: ADR-004:88 (D3) hot partitions then compressed files to the storage host; ADR-002:91, 101-102 (D5, D7).

## 3. Transport and format between phone and server

- Protocol and encoding: ADR-004:100 (D9) — "HTTPS plus JSON under one path version `/v1`; changes within it are additive only [12]; an app-version header and a minimum-version response. Every mutating request carries an `Idempotency-Key` ... reaped after 72 h. Edits of shared records use ETag plus If-Match (412) ... Errors use `application/problem+json` with stable type URIs". "Clients retry with exponential backoff and jitter, only on 503 or unavailable, honouring Retry-After".
- Records on the wire: ARCHITECTURE:108 — "records as canonical CBOR"; ADR-007:121-128 — "deterministic CBOR (or JWS compact over exact bytes)". ADR-009:112 — "Domain types do not derive `Serialize`. Only `md-wire` and `md-ffi` own serialisable counterparts". ARCHITECTURE:74 — `md-wire`: "canonical encodings, CBOR records, `/v1` JSON DTOs".
- Who owns bytes: ADR-001:79-82 (D4) — "the transport is the shell's, the protocol is the core's ... Bytes move through the `NetTransport` foreign trait: OkHttp or HttpURLConnection on Android, URLSession on iOS." "Rejected: a Rust HTTP and TLS stack inside the core." ADR-009:146 — "The shell's `NetTransport` port carries HTTPS and the duty WebSocket."
- Sync: ADR-002:81-83 (D4) — "Uploads are idempotent by (device_id, seq)"; "Pull from a cursor ... household version vector, device to max seq"; "Sync runs on app open, after each local write ..., and as periodic background work with exponential backoff." ADR-001:160 CLI-5 — "sync transport through the shell's HTTP stack; protocol, queue and backoff in the core".
- Upload unit: ADR-009:142 (AD-8 conflict 3) — "sealed chunk (about 5 min or 300 samples), uploaded in one batch every 30-60 s while on duty". ADR-004:88, 100, 110.
- Endpoint names: only the version prefix `/v1` is named (ADR-004:100). No per-endpoint path list is in the ADRs read. ARCHITECTURE:35-37 diagram labels only "HTTPS", "duty WS", "/live WS".
- TLS: ADR-004:106 (D12) — "A reverse proxy terminates TLS in front of axum." ADR-007:169 (D7) — "TLS 1.3 by default; TLS 1.2 only with ECDHE and AEAD; plain HTTP refused rather than redirected; 0-RTT off; idempotency keys on money writes; Android cleartext stays off. **No certificate pinning in R1** (ruling P-4)." ADR-005:101 — "WebSocket over TLS on 443."
- Live relay: ADR-004:102 (D10) — "WebSocket for the owner; batched HTTPS or WebSocket for the driver. One in-memory latest-value channel per car ... on reconnect the owner gets the current value; no resume or acknowledgements"; "Ping/pong keepalive, client reconnect with a random 0-5 s delay then exponential backoff, a cap on connections per household, frame size limits". ADR-005:98 (D8) — "While the owner's find screen is open, the owner app holds a WebSocket to our server".
- Polling vs push: ADR-005:61-62 (D2) — driver: "no Google push. Wake channel is our own WebSocket while on duty, and polling off duty." ADR-005:67 (D3) — employer Android: "FCM as a wake-only channel; UnifiedPush where the employer has a distributor; polling always." ADR-005:71 (D4) — iPhone APNs "sent direct from our server". ADR-005:55 (D1) — on every wake, app open and reconnect "the app runs 'sync since my last acked sequence'"; "A push payload carries a short display line plus the sequence number". ADR-005:104 — "Payloads stay under 4 KB". ADR-001:103 (D7) — employer notifications "delivered by polling when the app is opened, plus best-effort background refresh".
- ADR-009:162 — "no test uses the network" for md-ffi/md-server tests.

## 4. Identity

- Sign-in R1 (ADR-007:93-97, D1): "The owner signs up with a passkey through the platform credential managers (Android Credential Manager, Apple AuthenticationServices)". "The driver joins by an in-person invite code or a QR code shown on the owner's phone." "No SMS is sent in R1." Invite code: single use, valid 10 minutes, at least 8 characters, refused after 5 wrong tries (DEFINITION.md:165 D-48; :591 PROF-009).
- Device keys (ADR-007:101, D2): "Each phone generates a non-exportable P-256 signing key at enrolment. On Android it is in the Keystore (StrongBox if present, else the TEE). On iOS it is in the Secure Enclave". ADR-007:62 — "P-256 for device keys. Reason: the Secure Enclave supports only P-256 ...". Platform hook in core: `SecureKeyStore` (ADR-001:72).
- Attestation: ADR-007:102-110 — verified on our server (Android chain to Google roots, fresh challenge; iOS App Attest); "stored in the enrolment record as evidence of strength, not as a gate"; "Play Integrity is not used anywhere". ADR-007:189 (P-2) — a failing phone "is not refused. Its records are marked lower-assurance, and the employer is told".
- Records: ADR-007:116-136 (D3) — every ledger-relevant event "signed by its author's device key"; "Money confirmations and flag confirmations use a key that needs per-operation user authentication (Android `setUserAuthenticationParameters` per operation with BiometricPrompt and CryptoObject; iOS access control with user presence)".
- Phone-to-server auth: ADR-007:175 (D8) — "Access tokens are short-lived (minutes). Refresh is by a fresh device-key signature over a server nonce. No long-lived bearer refresh token is stored on the phone." "Re-authentication follows AAL2: a 24-hour overall limit for employers, with step-up for money actions". ADR-004:92 (D5) — tenant id "set per transaction (`SET LOCAL`) from the authenticated session". ADR-004:102 — WebSocket "authentication is in the handshake".
- Phone-to-phone: no direct channel. ADR-007:132-134 — handshake is two records, "The employer's entry E is signed by the employer's device. The driver's acknowledgement D signs hash(E)". ADR-007:142 — "The owner's and driver's devices therefore witness each other" through quoted tree heads of the server log. ADR-002:204 (P-a): QR handshake between offline phones is later, not R1.
- Log: ADR-007:139 (D4) — "per-household append-only Merkle log ... signed tree heads with an Ed25519 server key"; "Each client stores the last tree head it has seen and checks consistency on each sync." Log form open for P09 (ADR-007:140; ADR-009:133).
- Roles: ADR-007:158-165 (D6) — owner (one or more), delegate, driver; "The server enforces on every request, deny by default ... 404 (not 403) for cross-household access. Client-side checks are for display only."
- Where keys live: ADR-007:179 (D9) — "Signing keys are never backed up". ADR-007:171 — "the local database is encrypted with a key wrapped by a Keystore or Secure Enclave key". New driver device: owner's in-person approval; employer recovery: "the synced passkey (#5) or a second enrolled device, plus saved recovery codes". Server key: Ed25519 (ARCHITECTURE:96).
- Passkey sync note: ADR-007:348 (conflict 8) — "passkey sync runs through the platform vendor's cloud (inferred)".

## 5. Rules a browser-based owner client would break or need

Each is a rule as written; no verdict whether a browser breaks it.

1. Client technology list has no web target: ADR-001:61-63 "native shells: Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS"; ADR-001:45 and :145 "No WebView".
2. Rust core reaches the phone via UniFFI: ADR-001:67 — "The boundary is UniFFI ... Generate Kotlin and Swift bindings". No wasm binding is listed. ARCHITECTURE:91: "`md-ffi` cdylib ... or staticlib/XCFramework".
3. Business logic is in the core, shells hold none: ADR-001:71 — "The shells hold no business logic." ARCHITECTURE:92 — the owner side runs `md-flags`, `md-ledger` and the same crates; the pay function and verifier are meant to be one source (ARCHITECTURE:25).
4. Twelve platform traits the shell must implement, including `SecureKeyStore` and `NetTransport`: ADR-001:72-73, :144.
5. Key storage: ADR-007:101 — "non-exportable P-256 signing key ... Keystore ... Secure Enclave"; ADR-007:136 per-operation user authentication via BiometricPrompt / iOS user presence for money and flag confirmations; ADR-007:171 local database key wrapped by a Keystore or Secure Enclave key. A browser equivalent is not named anywhere.
6. Attestation: ADR-007:102-108 — Android key attestation and iOS App Attest verified on server; verifier "runs on the server and in the employer app" (ADR-007:112).
7. Passkey sign-in is the owner's R1 sign-up (ADR-007:94), "through the platform credential managers (Android Credential Manager, Apple AuthenticationServices)". Employer recovery by "a second enrolled device plus saved recovery codes" (ADR-007:181).
8. Records are signed on the author's device with canonical CBOR, record id `(device_id, seq)`, Lamport counter, hash of previous record (ADR-007:121-128; ADR-009:133). A signing device must hold the key; the server only "checks authorship and role" (ADR-002:81).
9. The server may see plaintext: no E2E in R1 (ADR-007:76, :172; ADR-004:20). So the "server never sees plaintext" rule does not exist in R1; the opposite is stated.
10. TLS: "plain HTTP refused rather than redirected; ... Android cleartext stays off" (ADR-007:169); TLS terminated by a reverse proxy (ADR-004:106). "Origin is not trusted for mobile clients" (ADR-004:102), no CORS or browser-origin rule stated anywhere read.
11. No certificate pinning in R1 (ADR-007:169, ruling P-4).
12. Network access goes through the shell, not a Rust stack: ADR-001:79-82; the core is synchronous and the shell calls it off the main thread (ADR-001:86).
13. Notifications: owner wake is FCM/UnifiedPush/APNs, "polling always" (ADR-005:67, :71); find-my-driver needs a WebSocket while the owner screen is open (ADR-005:98). No web-push is mentioned in ADR-005 lines read (search for "browser/web" returned nothing relevant).
14. Per-request session: access tokens "short-lived (minutes)", refreshed by device-key signature over a server nonce, "No long-lived bearer refresh token is stored on the phone" (ADR-007:175).
15. Endpoint protocol stability: `/v1` JSON additive-only; app-version header and minimum-version response; `Idempotency-Key` on every mutating request; `If-Match`/`ETag` for shared records (ADR-004:100). A client must send these.
16. Open items that touch this: record and log form open for P09 (ADR-007:261, ADR-009:133); hosting place open (ADR-004:180).

## 6. Test or acceptance rules about running the server

- ADR-004:84 (D1) — "one small Linux VM running one Rust binary on tokio and axum, with PostgreSQL on the same machine" plus a storage host. ARCHITECTURE:90 — "one application host (Linux, Rust binary, PostgreSQL on the same machine)".
- ADR-004:106 (D12) — "Hermetic builds (pinned toolchain, `--locked`) ..."; deploy "by replacing the binary and restarting under the service manager"; migrations are one-off processes; "A reverse proxy terminates TLS in front of axum."
- ADR-004:110 (D14) — "One load test to the breaking point and far beyond before launch ... this is a build-phase test, not an experiment now." Planning figure "20,000 active drivers, one batched upload per 30-60 s, about 330-670 requests per second". SRV-22 ADR-004:149.
- ADR-004:98 (D8) — weekly automated restore test to a scratch instance on the storage host (SRV-08).
- ADR-009:161 (AD-10) — "Store adapters: narrow integration tests against real SQLite and real PostgreSQL, never a substitute engine"; ADR-009:219 "a mock engine in place of SQLite or PostgreSQL in adapter tests" not taken.
- ADR-009:162 — "`md-ffi` and `md-server`: a few smoke and integration tests; slow tests gated by an environment variable at runtime; no test uses the network."
- ADR-009:164 — correctness from these checks, clippy `-D warnings` and the landing check.
- ADR-004:196 (R-11, device claims) — "How many phones upload at once, battery and network cost of batching, and WebSocket survival on Android background limits are device behaviour: none is verified here; they are for the field test." ORCHESTRATION §6: code yields candidates, device evidence yields conclusions.
- Not found: any rule naming ports for local runs, Docker, or a virtual machine for tests in ADR-001, 002, 004, 005, 007, 009 (grep for Docker, Linux, PostgreSQL, port, VM across ADR-001/002/005/007 found none beyond the lines above). ADR-005:105 only says one Rust process holds the duty sockets and 443 (:101).

DONE 2026-12-08 22:27:57 +0500

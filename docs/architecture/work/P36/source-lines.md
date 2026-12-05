Deliverable: docs\architecture\work\P36\source-lines.md

# P36 source lines (judgement-free digest)

Abbreviations. A1..A7 = `docs\architecture\adr\ADR-00n-*.md` (001-client-technology, 002-local-first-data, 003-offline-maps, 004-small-server, 005-notifications, 006-money-movement, 007-identity-keys). OS = `.harness\ORCHESTRATOR-STATE.md`. DEF = `docs\product\DEFINITION.md`. MN = `docs\plan\staged\build-kit\merge-note.md`. Cite `Ak:line`.

## ADRs (7 found)

### ADR-001 Client technology
- Decision: "D1. One Rust core library, native shells." (A1:61) "D2. The boundary is UniFFI (proc-macros, library mode, one pinned version)." (A1:67) "D3. Boundary shape: coarse, message-style, few crossings" (A1:69) "There is **one Android app**; the user picks driver or owner at sign-up." (A1:138)
- Named: one Rust workspace, single FFI crate (cdylib/staticlib) (A1:114); objects `Core`, `Session`, `Store` (A1:70); foreign traits `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaStore`, `Telephony` (A1:72), plus `GeofenceSource`, `ActivitySource`, `WifiSource`, `CameraFrames` (A1:73); Kotlin and Swift shells (A1:63); WorkManager (A1:95). Boundary: FFI; shells hold no business logic (A1:71). Protocol: core builds sync messages, shell moves bytes (A1:80).
- Open risks: OR-1 measured budgets; OR-2 battery FGS; OR-3 UniFFI sensor-batch cost; OR-4 networking; OR-5 sensor rate; OR-6 single library; OR-7 macOS; OR-8 iOS watchdog; OR-9 Play policy; OR-10 iOS background location; OR-11 all-Rust UI; OR-12 papers unread; OR-13 one package both roles; OR-14 LiteRT; OR-15 40 MB base (A1:211-225).

### ADR-002 Local-first data
- Decision: "D1. Device store: SQLite through the Rust core, two database files" (A2:58) "D2. Records are an append-only event log; state is a projection." (A2:65) "D3. Money is two-sided and single-writer per field" (A2:70) "D4. The server is a relay plus a durable archive; it does not decide content." (A2:79)
- Named: `records.db`, `telemetry.db` (A2:59-60); sealed telemetry chunks (A2:87); content-addressed image files (A2:94); object storage (A2:91); version vector, cursor pull (A2:82). Boundary: events signed by device key, server checks authorship and role (A2:81). Pay function shared with server (A2:115).
- Open risks (A2:153-167): replication learning gaps; Rust SQLite bindings; iOS backup; device claims; two devices one role; restored device_id; encryption at rest; hosting; location retention length; non-syncing phone; legal.

### ADR-003 Offline maps
- Decision: "D1. Map data: OpenStreetMap only, built on our server from the Geofabrik Pakistan extract" (A3:79) "D2. Basemap: vector tiles (MVT) in PMTiles files, served as static files" (A3:82) "D4. Road pack: our own compact routable road graph" (A3:88) "D5. Map matching runs on the driver's phone in the Rust core" (A3:98)
- Named: MapLibre Native (A3:85); Planetiler, PMTiles (A3:83); road pack, R-tree (A3:96); place index (A3:132); H3 cells (A3:118); fallback `valhalla-mobile` (A3:56); server build jobs (A3:146); MAP-01..19 (A3:160-179).
- Open risks (A3:213-224): OR-1 maxspeed coverage; OR-2 default limits; OR-3 file sizes; OR-4 matching quality; OR-5 parking GPS; OR-6 traffic feeds; OR-7 crowd density; OR-8 Urdu labels; OR-9 learning gaps/legal; OR-10 own matcher; OR-11 appendix ids; OR-12 interpolation.

### ADR-004 Small server
- Decision: "D1. Server set. One application host (one small Linux VM running one Rust binary on tokio and axum, with PostgreSQL on the same machine) and one storage host" (A4:84) "D2. PostgreSQL, not SQLite." (A4:86) "D5. Tenancy. Pooled; one database; every tenant table has ENABLE and FORCE ROW LEVEL SECURITY" (A4:92)
- Named: tokio, axum, PostgreSQL, job table (A4:94), WebSocket relay (A4:102), `/v1` HTTPS+JSON, Idempotency-Key (A4:100), storage host, watchdog router (A4:96), SRV-01..32 (A4:128-159). Boundaries: RLS tenant per transaction (A4:92); attestation verifier, Merkle log, signing key, time anchors (A4:153-156).
- Open risks (A4:178-194): R-1 capacity; R-2 hosting; R-3 host operations; R-4 monitoring; R-5 pooling; R-6 traffic sources; R-7 sensor volume; R-8 notification delivery; R-9 single host; R-10 PostgreSQL settings; R-11 device claims; R-12 legal; R-13 file backup; R-14 retention; R-15 sizing; R-16 upload form.

### ADR-005 Notifications
- Decision: "D1. One source of truth: a per-recipient server outbox; every push channel only wakes the app." (A5:53) "D2. Driver role (Android only, A2): no Google push. Wake channel is our own WebSocket while on duty, and polling off duty." (A5:60) "D3. Employer app on Android: FCM as a wake-only channel" (A5:66) "D4. Employer app on iPhone (A2): APNs, sent direct from our server." (A5:70)
- Named: outbox, `WakeChannel` (A5:112), duty WebSocket in location service (A5:62), FCM, APNs, UnifiedPush, WorkManager, watchdog router tiers urgent/daily/record (A5:75-79), NTF-1..17 (A5:123-139).
- Open risks (A5:162-172): R-a OEM killers; R-b off-duty latency; R-c carrier NAT; R-d Play policy; R-e FCM deprioritisation; R-f dependencies; R-g ledger difference; R-h learning gaps; R-i papers; R-j capacity; R-k id re-map.

### ADR-006 Money movement
- Decision: "M1. Recorded rails behind the PaymentRail port." (A6:68) "A record that says the recorder paid the other party is pending until that party acknowledges it" (A6:99) "M5. The advances and loans ledger (UR-19)." (A6:124) "M6 ... one pure function in the shared Rust core." (A6:140)
- Named: PaymentRail port; `RecordedBankTransfer`, `RecordedWalletTransfer`, `RecordedCash` (A6:70-72); posting device (A6:110); reserved wallet accounts (A6:173); receipt blobs (A6:120); MNY-01..10 (A6:219-228). Boundary: device signatures on records and acknowledgements (A6:110).
- Open risks (A6:242-256): SBP texts unread; labour law; interest-free loans; forged receipts; device behaviour; wallet/Raast specifics; 72 h default; rulings numbered twice.

### ADR-007 Identity, keys, encryption
- Decision: "D1. Sign-in without a third-party identity provider" (A7:91) "D2. One hardware key per device per person, and that key is the signer" (A7:98) "D3. Records are signed by the actor's device key; handshakes are two signed records" (A7:113) "D4. A tamper-evident log per household" (A7:136)
- Named: P-256 device key (Keystore/Secure Enclave) (A7:99); App Attest (A7:106); passkey (A7:94); Merkle log, Ed25519 server key (A7:137); TLS 1.3, per-object encryption (A7:165-167); roles owner/delegate/driver (A7:154-157); verifier on server and employer app (A7:110); relay time anchors (A7:127); IDK-01..19 (A7:206-224). Boundaries: household isolation, 404 across households (A7:160); no pinning (A7:165).
- Open risks (A7:244-265): device claims; shared phones; SIM swap; legal value of signatures; employer abuse; clock claims; record and log form; SMS gateway; hosting; learning gaps.

## User's rulings (27 found; section header OS:17)
Flags: ARCH architecture/crates/modules, PAR parallel, SRV server, SYNC sync, MON money, DEV devices, SENS sensing (keyword mention only).
- UR-1..8 (OS:18, one line): "phone location services allowed, Google Maps cloud APIs not; the employer sets any deduction floor; face-check photos deleted 30 days after the flag closes; a failed face check goes to the employer; no league in R1; no driver location pause; location kept long term on our own cheap-storage server." SRV, MON, DEV
- UR-9 (OS:19): "NO PRIVACY LIMITS. Fully transparent"
- UR-10 (OS:20): "every flag goes to the employer; pay is cut only when the employer confirms." MON
- UR-11 (OS:21): planners decide minor proposals.
- UR-12 (OS:22): no refute or review sessions.
- UR-13 (OS:23): all coding on Sonnet, medium or high.
- UR-14 (OS:24): "no payments partner in R1; the app records payments made by bank or wallet." MON
- UR-15 (OS:25): "our server may fetch Google's public revoked-keys list daily." SRV
- UR-16 (OS:26): "the architecture split should be optimized to the maximum for parallelism and different writers on the same file the stuff we proved that is safe and works and is fast compared to one writer". ARCH, PAR
- UR-17 (OS:27): save-point and kit-unit commits on `build` branch allowed.
- UR-18 (OS:29): "no gateway in R1 (later; keep room)" bank/wallet receipt handshake, cash acknowledgement. MON
- UR-19 (OS:30): advances and loans ledger, instalments, automatic final pay. MON
- UR-20 (OS:31): onboarding photos, NIC, licence, selfie.
- UR-21 (OS:32): owner first.
- UR-22 (OS:33): "driving performance from phone sensors". SENS, DEV
- UR-23 (OS:34): owner notifications as ranked watchdog.
- UR-24 (OS:35): traffic alerts, "public sources via our server". SRV
- UR-25 (OS:36): find my driver, live. DEV
- UR-26 (OS:37): "one-tap call/WhatsApp through the phone's apps". DEV
- UR-27 (OS:38): driver profiles not R1, keep room.
Outside the section: OS:64 "Design for UR-16: many small crates with contracts fixed up front; shared files through kit-unit; hotspot files get per-unit blocks, append-only or sorted." (ARCH, PAR)

## DEFINITION §1.2 (heading DEF:55; table DEF:59-87)
UR-1 phone location services allowed (DEF:61); UR-2 R1 records outside-rail payouts (62); UR-3 employer sets deduction floor (63); UR-4 face photos deleted 30 days (64); UR-5 failed face check to employer (65); UR-6 league not R1 (66); UR-7 no driver pause (67); UR-8 own cheap-storage server (68); UR-9 no privacy limits (69); UR-10 flags to employer (70); UR-11 P08 decides minor proposals (71); UR-12 no review (72); UR-13 Sonnet coding (73); UR-14 no payments partner (74); UR-15 revoked-keys fetch (75); UR-16 maximum parallel building (76); UR-17 build-branch commits (77); UR-18 payments handshake no gateway (78); UR-19 advances and loans ledger (79); UR-20 onboarding documents (80); UR-21 owner first (81); UR-22 driving performance (82); UR-23 owner watchdog (83); UR-24 traffic alerts (84); UR-25 find my driver (85); UR-26 one-tap call/WhatsApp (86); UR-27 driver profiles later (87).

## merge-note
- MN:120 "## 6. What each gate refuses from the moment it is wired"; first line MN:122 "**fan-out gate (every `Agent`/`Task` start, in every session and helper, from the message after placement).** Refuses a start when any of these holds:"
- MN:169 "## 8. The landing check (NEW CODE, not a port) and the kit configuration"; first line MN:171 "`tools\landing-check.mjs` is **new code written for this project**."

## Conflicts seen (no verdict)
1. UR numbering. OS:18 packs UR-1..8 in one line; DEF:63-64: UR-3 = "no legal deduction floor", UR-4 = face photos 30 days. A2:16 "UR-3: face-check photos deleted 30 days" (OS numbering); A5:195 cites DEF numbering; A6:257 notes mismatch.
2. Selfie/documents. DEF:103 (D-09): "the selfie stays on the driver's phone and the employer may fetch any selfie on demand". A7:146: "The NIC, licence and selfie are stored on the server"; A4:90 stores them on the storage host.
3. Location upload form. A2:88 "One BLOB row per chunk of about 5 min or 300 samples"; A4:88 monthly-partition ping rows; A4:110 "one batched upload per 30-60 s". A4:194 hands to P09.
4. Record/log form. A2:66 "id = (device_id, per-device seq), plus a Lamport counter"; A7:119-126 canonical CBOR, device counter, previous-record hash; A7:137 server Merkle log. A7:257 P09 task.
5. Posting device. A6:110 "The posting device (PAY-007) posts or leaves pending accordingly." A2:176 "only the employer writes money events"; A2:174 quotes PAY-007 as conflict.
6. Final pay computed by. A2:73 "computed identically on both phones and on the server"; A6:148 "Both phones compute the figure"; A7:133 "computed by the server from signed records only".
7. Server role. A2:79 "it does not decide content"; A4:153-156 server verifies attestation, signs heads and anchors, runs flag engine.
8. Driver downlink. A1:96 "the server cannot wake the driver app. Live data flows outward from the running service only"; A5:62 duty WebSocket carries "outbox notices and live traffic alerts down".
9. Transport. A1:160 (CLI-5) "sync transport through the shell's HTTP stack"; A5:150 assumes shells carry a duty WebSocket and push registration; A4:102 WebSocket relay.
10. Employer push. A1:103 "polling when the app is opened, plus best-effort background refresh"; A5:67,71 FCM data messages and APNs alerts.
11. Size. A1:125 "on-device size under 40 MB"; A1:126 base install only; A3:83 phones download per-city PMTiles.
12. SMS gateway. A7:96 sign-in pending user's answer against answer A7 "no third-party cloud APIs" (A7:344); OS:50 open with the user.

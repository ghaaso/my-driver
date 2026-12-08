# INTEGRITY: location, time and device integrity, and tamper-evident records

Design paper for domain L02, brief `archive\docs\plan\briefs\P22-step2.md` (the version cited). Machinery only (X1): no screen is designed; screens are named only as consumers.

**Authorship.** The decisions D1-D11 below were taken by the P22 learner (session 72a7472f, kind analyse) and are fixed in `archive\.harness\P22-STATE.md`. This paper was written by a successor session with no learned state of its own, from that file, the learning record `docs\learning\P22-learning-record.md`, the user's words (`docs\plan\product-timeline.md` L15-94), the L02 sections of the planner's maps, the port ledger and gap scan rows owned by P22, and the source ranges named below. **No decision is changed and none is added.** Where the state file is silent and the sources hold a settled verdict (the EMS port ledger, P01, DONE), that verdict is carried with its row id and marked as the ledger's, not as a P22 decision. Points neither settles are written as "Assumes <point>; if not: <what changes>" (Appendix D).

**Citation keys.**
- `D<n>`: decision n of `archive\.harness\P22-STATE.md`.
- `H<n>`: point n of "What I now hold", `R<n>`: resource row n, both in `docs\learning\P22-learning-record.md` (L25-44, L9-21).
- `A<n>`, `X<n>`: the user's answers and rules, `docs\plan\product-timeline.md` §3.0 (L75-93).
- `EI:L<n>`: `archive\docs\scout\ems-feature-inventory.md`; `ML:L<n>`: `docs\research\market-landscape.md`; `PL <row>`: `docs\product\EMS-PORT-LEDGER.md`; `GS <row>`: `docs\product\EMS-GAP-SCAN.md`.

**Evidence marks (DOC §6 L155).** `v` verified: the cited line was read in this step (EI:L381-410, ML:L168-197, the PL and GS rows, the timeline, the state file, the learning record). `w` web: rests on the learner's web reading (H/R numbers; the learner read pages through a fetch helper's close notes, record L56). `i` inferred: reasoned, or a source line cited from the planner's map (`archive\docs\plan\work\replan\domains-ei.md` L89-146, `domains-ml.md` L39-66) and not re-read here; such lines are tagged `i (map)`.

## 1. The problem

The product statement asks for monitoring "with anti-spoofing so fuel and mileage cannot be lied about" and for "little dependence on cloud APIs" (timeline L17, v). The user's answers fix the terrain:

- The driver uses **their own Android phone** (A2, A3, v): the app cannot choose, lock or provision the device, and the person with most motive to falsify location and time holds root-level control of it if they want it. "A driver has strong motive to spoof location for fuel claims" (EI:L603, i (map); PL S11-13, v).
- **No device in the car now**; room is left for it (A4, v).
- **Data lives on the phones**, no big servers, **no third-party cloud APIs**; Play Integrity is skipped if skipping costs less than it saves, and the trade-off must be shown (A7, v).
- **Flag with evidence, never a driver explanation in the app**; the employer confirms a deduction and the driver receives "all of the evidence ... with full explanation and full clarity" (A8, v; user's words timeline L71, v). The evidence therefore has to hold when it is read by the person it is used against.
- Retention: location trails 90 days; attendance, fuel, expense, reward records 2 years; stored compactly on the phones (A10, v).

What the market shows: a mock-location app needs no root; root plus LSPosed hooks hide `isMock()`; system-wide Xposed, emulators, device farms and rooted phones "to simulate driving" are in use (ML:L154-159, i (map); ML:L168 "Limit: trivially hooked on rooted devices", v). "No client-side flag survives a rooted or jailbroken phone; Grab, Gojek and Uber all rely on server-side behaviour detection plus device intelligence" (ML:L197, v). Play Integrity has a default quota of 10,000 requests a day per Cloud project that apps outside Play cannot raise, and "budget phones with old patches would fail STRONG" (ML:L170, v).

What EMS had and lacked: EMS follows "flag, never block; data with context, never an auto-accusation", stores every signal raw, computes all flags in one place (EI:L383, v), and keeps a hash-chained money log whose head hash is emailed as an anchor, with the documented limit that "tail truncation is detectable only against the anchor or backup" (EI:L397, v). It had **no** Play Integrity, root detection or device binding, no tamper detection on the phone's local queue ("AsyncStorage is plain JSON") and **no signing of client payloads** (EI:L401-406, v). In EMS a server was authoritative for time (`server_time`, EI:L389, v); in My Driver the data lives on the phones (A7), so the time authority has to be re-decided (PL S6-03 note, v).

The task (brief §1): detect and record falsified location, time and device tampering on the driver's own phone without Play Integrity if possible, and make records tamper-evident so the evidence package behind a flag and a deduction holds.

## 2. The design

The design has one idea: **the driver's phone produces signed, hash-chained raw evidence and never a verdict; other parties hold the chain heads and judge.** Integrity is graded, recorded and shown, never enforced as a lock-out.

### 2.1 Device integrity without Play Integrity (D1)

- **Enrolment.** The driver app generates a non-exportable EC P-256 signing key, in StrongBox if present, else in the TEE, bound to a fresh challenge of at least 16 random bytes, single use, issued by the verifier (D1; H8, H9, R1, R2; w).
- **Verification off the phone.** The certificate chain is verified by the product's small relay, and the Rust core inside the employer app repeats the check (D1). Verifying on the same device is explicitly unsafe (H9, R1; w).
- **Checks** (D1; H9, R1, R2; w): every signature up to a Google attestation root (both the RSA root and the ECDSA P-384 "Key Attestation CA1" root); the revocation list (android.googleapis.com/attestation/status); only the first occurrence of the attestation extension; `attestationSecurityLevel` is TrustedEnvironment or StrongBox; `attestationChallenge` matches; `attestationApplicationId` holds our package name and our signing-certificate SHA-256; RootOfTrust has `deviceLocked=true` and `verifiedBootState=Verified`. `osPatchLevel` is recorded.
- **What it proves** (H10, w): the key lives in certified hardware, on a device that booted a verified, locked image of a known patch level, for our named, signed app. It does **not** prove the reported location or time, nor that a rooted-but-hidden runtime is unhooked beyond what boot state shows; a software-level attestation proves nothing (its key is public in AOSP).
- **Rejected:** Play Integrity (a Google service with quotas, lock-in and a per-check cloud call; A7; H17, H7, R6; ML:L170, v); client-side root and emulator checks as the verdict ("the reverse engineer always wins", H6, R7); doing nothing (D1).

**Trade-off shown (A7).**

| | Key attestation, own verifier (chosen) | Play Integrity |
|---|---|---|
| Cloud call per check | none; two static public files fetched and cached by the relay (root list, revocation status) (D1) | yes, Google API (H17, w) |
| Quota | none | 10,000/day per Cloud project by default; not raisable outside Play (ML:L170, v) |
| Trust root | Google attestation roots + OEM TEE (H9, w) | Google |
| App identity | signing-certificate digest in `attestationApplicationId` (H11, w) | app-recognition verdict (H17, w) |
| Lost by skipping | Google-side signals: app-recognition verdict, licensing, "recent device activity" (D1; H17, w) | — |
| Budget phones | still attest at TEE level if launched on Android 8+ (assumption D-3) | old patches fail STRONG; DEVICE is the realistic bar (ML:L170, v) |

Verdict (D1): skipping costs less than it saves, so **Play Integrity is not used**. This is the device-integrity choice for the architecture's ADR (Appendix C row C-1).

### 2.2 Integrity levels, recorded not enforced (D2)

Each device key carries a level, and every record carries the level current when it was made (D2):

| Level | Condition (D2) |
|---|---|
| L-hardware | passes every check of §2.1 |
| L-unlocked | chain valid, but `deviceLocked=false` or boot state not Verified |
| L-software | software-level attestation, or no Google root |
| L-none | the device cannot attest |

The app works at every level; the employer sees the level beside every flag; evidence from below L-hardware is marked weaker (D2). Reasons: the phones are the drivers' own (A3); resilience checks give false positives and exclude legitimate users on other Android flavours (H7, R6, w); software-enforced fields, the app id included, are trustworthy only on a locked, Verified device (H9, H10, R2, w). This is also EMS's rule, "flag, never block" (EI:L383, v), carried by the ledger as port-as-is (PL S2-21, S4-05, S7-09, v). Rejected: blocking unattested or rooted phones (D2).

### 2.3 Fresh attestation per shift (D3)

At each shift start the app generates a new short-lived attested signing key (purpose SIGN only) against a new verifier challenge; the previous key signs a hand-over to the new key, so the keys form a linked chain (D3). An attestation is a snapshot at key generation (R7, H9, w); a per-shift key refreshes boot state and patch level, and short-lived keys limit damage from a leaked key (R1, w). Rejected: one key for life (D3).

### 2.4 Signed, hash-chained records on the phone (D4)

- Every record is signed by the current device key: location fixes, attendance and fuel events, integrity signals and time anchors (D4; H12, w).
- Each record holds the hash of the previous one: a per-device append-only chain (D4).
- The chain is periodically summarised as a Merkle tree head signed by the device, at least once per shift and once per day (INT-06); leaf and node hashes are domain-separated with 0x00 and 0x01 (D4; H13, R3; the prefix convention is from Roughtime, record L55, w).
- Any edit, deletion or reorder becomes evident; the Merkle head gives O(lg N) inclusion proofs for the records behind a flag and consistency proofs between heads (D4; H13, R3, R4, w). Data stays on the phones (A7, A10).
- Rejected: unsigned local records (EMS's plain-JSON queue, EI:L405, v, and no payload signing, EI:L406, v); a server database as the only copy (contradicts A7, A10); a full transparency-log service (D4).
- Corrections are new events, never edits: EMS's insert-only evidence rule, carried by the ledger (EI:L396, v; PL S6-10, v). It fits the append-only chain without change (i).

### 2.5 Witnesses hold the heads (D5)

The driver app sends each signed head to the employer app and to the relay; the relay stores heads only, a few hundred bytes per device per day (D5). Each witness keeps the last head and accepts a new one only with a valid consistency proof; a failed proof raises a **hard** integrity flag (D5). A log without witnesses can show different histories to different parties; comparing heads forces a liar onto a "permanent alternate timeline" that can be detected (H13, R3, R4, w); two independent holders satisfy the "same view" check (R4, w). Rejected: heads kept only on the driver's phone (D5).

This closes the limit EMS documented for its own chain, where tail truncation was "detectable only against the anchor or backup" (EI:L397, v): here the anchor is held continuously by two witnesses (i).

### 2.6 Time: the wall clock is never trusted (D6)

- Every record carries four times (D6): `elapsedRealtime` with a boot identifier; wall time, as data only; GNSS time (GnssClock or the GPS fix time) when available; and its position after the last **time anchor**.
- **Time anchor** (D6): the relay signs (current chain-head hash as nonce, server time, radius) in the Roughtime manner, proving the head existed before that time; the next record includes the anchor, proving everything after it came later. Anchors are taken at shift start and end and whenever the device is online.
- **Reboots and gaps** (D6): a reboot or GNSS discontinuity starts a new `elapsedRealtime` segment, recorded as a "time gap" event; time inside an unanchored segment is marked "device-claimed".
- Reasons: the wall clock is user- and network-settable (H1, H2, R8, w); the network-time clock is "insecure, not for security" (H2, w); a device cannot attest its own clock (H14, w); a nonce-bound signed time gives "existed before" and including the anchor gives "after" (H14, R9, R10, w); GNSS time does not move with the wall clock but on a rooted device is only as strong as the integrity level (H3, w).
- Rejected: trusting `currentTimeMillis` or the network-time clock; RFC 3161 with an outside TSA (a third-party service under A7) (D6).
- EMS's time rules (`server_time` authoritative, drift flagged at ≥ 120 s, trust windows 24 h / 240 h / 48 h back and 2 min forward, EI:L389, v) are ported by the ledger with the note that "the time authority is re-decided with local-first data" (PL S6-03, S4-03, S4-14, S3-33, S12-07, v). D6 is that re-decision: the relay anchor (and the receipt time of a witness) takes the place of `server_time`. How the EMS windows and the 120 s drift flag are measured against an anchor is not fixed by the decisions: Appendix D, D-5.

### 2.7 Location falsification: raw signals on the phone, flags off it (D7)

- **The phone records raw signals and no verdict** (D7): `isMock`; provider; accuracy (68th percentile); speed and speed accuracy; `elapsedRealtime` age; from GNSS measurements where the chipset supports them, per-satellite C/N0 spread, AGC level, satellite count and constellation set, and multipath; the clock-discontinuity count; the integrity level of §2.2 (H15, R5, w).
- **The employer app and the relay compute the flags** (D7), in one shared engine of the Rust core, so every consumer agrees (EMS computed all flags in one place, EI:L383, v; GS G-39, v; one Rust core on every client, PL S2-22, v).
- **Hard flags** (D7): `isMock=true` on an L-hardware device; a chain or signature break; a failed consistency proof; an attestation failure at shift start; a time anchor that contradicts the chain.
- **Mock flag on every level** (EMS `flag_mock_gps`, ported as is: EI:L387, v; PL S6-01, v; repair of review finding B-INT-1): a fix with `isMock=true` raises a mock-location flag with its evidence on every integrity level, never a block. It is hard on L-hardware as D7 decides, and soft on L-unlocked, L-software and L-none (INT-33).
- **Soft flags** (D7), plausibility anomalies: implied speed between fixes beyond what a car can do; accuracy too good; GNSS disagreeing with the network provider; uniform C/N0; an AGC drop; unexplained time gaps.
- Reasons: the falsification ladder, from a mock app without root up to RF spoofing that software cannot see (H5, w; ML:L184-195, v); client checks only raise cost (H6, w); the available signals (H15, R5, w). Rejected: trusting `isMock` alone, because hooks and repackaging make it lie (H4, H5, w; ML:L168, v); an on-device verdict; an ML score with unstudied thresholds (D7). The thresholds are not learned (Appendix D, R-1).
- **EMS evidence rules carried by the ledger** (port as is, PL rows, v), which the flag engine applies alongside D7: a mock fix makes the geofence verdict `unknown` and is excluded from fuel path-sums (EI:L387, v; PL S6-01, S4-08); the confidence-circle rule, a fix over 100 m or straddling the edge cannot claim "inside" (EI:L390, v; PL S2-10, S6-04); Wi-Fi BSSID corroboration may promote `unknown` to `inside`, never demotes, never for a mock fix (EI:L388, v; PL S2-07, S6-02); passive crossings logged without a punch expose punches made from outside (EI:L392, v; PL S6-06, S3-03, S3-19); coverage honesty, gaps become `no_data` and a silenced tracker is visible (EI:L393, v; PL S6-07); the three-state verdict rule with cross-runtime test vectors (PL MV-1, S2-06, S12-01). The teleport/jitter filter (35 m/s, 10 m, EI:L394, v) and origin sanity (EI:L395, v) belong to fuel distance, not to this paper's ledger rows (i).

### 2.8 App tamper resistance as defence in depth only (D8)

Ship with v2 and v3 APK signing; rely on `attestationApplicationId`: a repackaged app has a different signing-certificate digest and cannot obtain an L-hardware key that passes §2.1 (D8; H11, R11, w). Scattered root, hook and emulator checks across the Java, native and Rust layers are reported as **soft signals**, never enforced on the phone (D8; H6, H7, R6, R7, w). Rejected: a commercial RASP product, or anti-tamper as the security boundary (D8). Market practice agrees that client flags do not survive root (ML:L197, v); installed-spoofer package lists are "easy to evade by renaming" and `QUERY_ALL_PACKAGES` is Play-restricted (ML:L169, v), so no such list is a hard signal (i).

### 2.9 Device binding and continuity (D9)

Keys are non-exportable, so copied app data cannot sign on another phone (D9; H8, H12, R2, R7, w). A reinstall, a new phone or a factory reset means re-enrolment, shown to the employer as a "new device chain" event; the old chain's last witnessed head closes it (D9). This supplies the device binding EMS lacked (EI:L402, v; PL NP-01, v).

### 2.10 Privacy minimisation in integrity data (D10)

No ID attestation (IMEI and serial need privileged access and are not needed); no `uniqueId` and no device fingerprinting beyond §2.7's signals; integrity signals are kept only as long as the record they belong to (D10; H7, R6 MASVS PRIVACY 1-4, w; A10, v).

### 2.11 The evidence package for a flag and a deduction (D11)

The package holds (D11): the flagged records; their inclusion proofs to a witnessed signed head; the consistency proofs to the employer-held head; the attestation chain and integrity level at the time; the time anchors on either side; the hard or soft grading with the computed reason. It can be verified offline by the employer app, the driver app or any third party with the open verification code; the same package goes to the driver on deduction (D11; A8, v). Reason: logs prove structure, not truth, so whoever judges must be able to read and verify the evidence (H13, R4, w). The pay document carries the evidence flags beside the deduction (GS G-02, owner P26, v). The per-day evidence detail with corrections that EMS showed the manager (PL B7.7, v) is a query over the same records; its screen is named, not designed (X1).

### 2.12 Flow in one shift (summary of D1-D11, i)

1. Shift start: verifier challenge → new attested key (§2.3) → verifier checks (§2.1) → level set (§2.2) → hand-over signed by the old key → time anchor (§2.6).
2. During the shift: each fix and event → raw signals (§2.7) → signed, chained record (§2.4); heads to witnesses when online (§2.5); anchors when online (§2.6).
3. Shift end: anchor; signed Merkle head; heads to both witnesses.
4. Off the phone: flag engine grades hard/soft (§2.7) → the employer is prompted (A8) → on confirmation the package (§2.11) goes to the driver.

## 3. From the learning

| Choice | Learning-record numbers it rests on |
|---|---|
| D1 key attestation, verified off the phone; Play Integrity rejected | H9, H10, H17, H6, H7; R1, R2, R6, R7 |
| D2 integrity levels, record not lock | H7, H9, H10; R2, R6 |
| D3 per-shift attested key | H9; R1, R7 |
| D4 signed hash chain, Merkle heads | H12, H13; R3, R4 (prefix bytes from R9, record L55) |
| D5 witnesses | H13; R3, R4 |
| D6 time anchors, four clocks | H1, H2, H3, H14; R8, R9, R10 |
| D7 raw signals, hard/soft flags off the phone | H4, H5, H6, H15; R5, R7 |
| D8 signing identity, soft tamper checks | H6, H7, H11; R6, R7, R11 |
| D9 binding and re-enrolment | H8, H12; R2, R7 |
| D10 minimisation | H7; R6 |
| D11 evidence package | H13; R4 |
| Failure modes avoided (client verdicts, on-device verification, reused challenges, unlocked softwareEnforced fields, wall clock, `isMock()==false` as proof, single time server, unwitnessed logs, unread entries, false positives) | H18 |

Gaps the learner recorded (record L46-56) are carried as open risks R-1 to R-5 in Appendix D.

## 4. EMS mapping (ledger rows owned by P22)

| Row(s) | Ledger verdict (v) | Where here |
|---|---|---|
| MV-1, S2-06, S12-01 | port as is: three-state verdict + test vectors | §2.7, INT-21 |
| S2-07, S6-02 | port as is: BSSID promotion, normalisation | §2.7, INT-22 |
| S2-10, S6-04 | port as is: 100 m ceiling, confidence circle | §2.7, INT-23 |
| S2-21, S4-05, S7-09 | port as is: flag, never block | §2.2, INT-24 |
| S2-22 | do not port: phone's raw point-in-radius | §2.7 (one Rust core) |
| S3-03, S3-19, S6-06 | port (with changes): presence vs punch variance | §2.7, INT-25 |
| S3-33, S4-03, S4-14, S6-03, S12-07 | port: trust windows, drift flag; time authority re-decided | §2.6, INT-26, D-5 |
| S4-08, S6-01 | port as is: mock → unknown, excluded from path-sums | §2.7, INT-27 |
| S6-07 | port as is: coverage honesty | §2.7, INT-28 |
| S6-10 | port as is: insert-only evidence | §2.4, INT-29 |
| MV-4 | port with changes: the anti-spoof evidence model | §2.1-§2.7 |
| NP-01, S11-13, C-11 | new: device integrity without Play Integrity | §2.1-§2.3, INT-01..05 |
| NP-02 | new, later: motion cross-check | INT-30 |
| NP-04 | new: tamper detection of the local queue | §2.4, INT-06 |
| B7.7 | port as is: per-day evidence detail and corrections | §2.11, INT-31 |
| GS G-39 | port as is: flags computed in one function | §2.7, INT-32 |

**Do not port** (i, from the lines cited): the phone-side raw point-in-radius (PL S2-22, v); a local queue in plain JSON and unsigned client payloads (EI:L405-406, v); an anchor held only by e-mail, where tail truncation is visible only against it (EI:L397, v), replaced by witnesses (§2.5).

## 5. Proposals (X3, from the state file; not applied)

- **P-INT-1:** a soft flag alone never prompts a deduction. Only a hard flag, or soft flags confirmed by the employer's own evidence, may reach the "confirm to deduct" prompt. This would refine A8. Supporting practice: Uber "no account is ever deactivated automatically" (ML:L180, v); ML M8 "no automatic penalties" (ML:L420, i (map)).
- **P-INT-2:** show the employer the driver's integrity level at hiring time, so that a low-integrity phone is a known condition rather than a later dispute.

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release (R1 / later) | Source (path:line) | Depends on (U-id or other Id) |
|---|---|---|---|---|
| INT-01 | Enrolment produces a hardware-attested EC P-256 signing key bound to a verifier-issued single-use challenge of ≥ 16 random bytes, in StrongBox if present, else the TEE. | R1 | D1; H9, R1, R2 (w); A7 timeline:L83 (v) | — |
| INT-02 | An off-phone attestation verifier in the Rust core, run on the relay and in the employer app, applies every check of §2.1 and records `osPatchLevel`. | R1 | D1; H9, R1 (w); A2, A11 timeline:L78, L87 (v) | INT-01, D-2 |
| INT-03 | The verifier keeps the Google attestation root list and revocation list cached and refreshed per their Cache-Control. | R1 | D1, state INT-03; R1 (w); refresh rule i (see Journal, corrections) | D-1 |
| INT-04 | Each key stores one of L-hardware, L-unlocked, L-software, L-none, and every flag shows the level current when its records were made. | R1 | D2; H9, H10, R2 (w); A3 timeline:L79 (v) | INT-02 |
| INT-05 | At each shift start a new SIGN-only attested key is generated against a fresh challenge and the previous key signs the hand-over. | R1 | D3; R1, R7, H9 (w) | INT-01 |
| INT-06 | Every record is signed by the current key and holds the previous record's hash, and a signed Merkle head (leaf 0x00, node 0x01) is produced at least once per shift and once per day. | R1 | D4; H12, H13, R3 (w); EI:L405-406 (v); PL NP-04 (v) | INT-05 |
| INT-07 | Each head is pushed to the employer app and the relay, a witness accepts it only with a valid consistency proof, and a failed proof raises a hard flag. | R1 | D5; H13, R3, R4 (w); EI:L397 (v) | INT-06, D-2 |
| INT-08 | Every record carries `elapsedRealtime` with a boot id, wall time as data, GNSS time when available, and its last-anchor reference. | R1 | D6; H1, H3, R5, R8 (w) | INT-09 |
| INT-09 | The relay signs time anchors over the chain-head hash as nonce with server time and radius, at shift start and end and whenever the device is online. | R1 | D6; H14, R9 (w) | D-2 |
| INT-10 | Reboots and GNSS clock discontinuities are recorded as time-gap events, and time in an unanchored segment is marked device-claimed. | R1 | D6; H1, H3 (w) | INT-08 |
| INT-11 | Each fix captures the raw signals of §2.7, with GNSS measurements where the chipset supports them, and no on-phone verdict. | R1 | D7; H15, R5 (w); EI:L383 (v) | R-7 |
| INT-12 | One flag engine in the Rust core, run in the employer app and on the relay, grades flags hard or soft exactly as D7 lists them, plus the mock flag of INT-33. | R1 | D7; H5, H6 (w); ML:L197 (v); GS G-39 (v) | INT-11, INT-33, R-1 |
| INT-13 | The evidence package of §2.11 is produced for every flag, verifiable offline by either app or a third party, and sent to the driver on deduction. | R1 | D11; H13, R4 (w); A8 timeline:L84 (v) | INT-06, INT-07, INT-09 |
| INT-14 | Releases use v2 and v3 APK signing, and the verifier pins the signing-certificate SHA-256. | R1 | D8; H11, R11 (w) | INT-02 |
| INT-15 | Scattered root, hook and emulator checks in the Java, native and Rust layers are reported only as soft signals. | R1 | D8; H6, H7, R6, R7 (w); ML:L169 (v) | INT-12 |
| INT-16 | Re-enrolment after reinstall, new phone or reset creates a new chain linked to the old chain's last witnessed head and shown to the employer as a new-device-chain event. | R1 | D9; H8, H12 (w) | INT-07 |
| INT-17 | No ID attestation, no `uniqueId` and no fingerprinting beyond INT-11; integrity data is kept no longer than its record. | R1 | D10; H7, R6 (w); A10 timeline:L86 (v) | — |
| INT-18 | Hardware in the car is admitted as an additional attested signer and witness. | later | state INT-18; A4 timeline:L80 (v); EI:L69 (i (map)) | — |
| INT-19 | A second, independent time-anchor operator lets chained anchors prove a lying anchor. | later | state INT-19; R9 (w) | INT-09 |
| INT-20 | Galileo OSNMA status, where a phone exposes it, is added as a signal. | later | state INT-20; H16 (w, search summaries only) | R-5 |
| INT-21 | The three-state geofence verdict rule (inside if d+a ≤ r, outside if d−a > r, else unknown) runs from one Rust implementation with cross-runtime test vectors. | R1 | PL MV-1, S2-06, S12-01 (v; ledger verdict) | — |
| INT-22 | Wi-Fi BSSID corroboration promotes unknown to inside on punches and crossings only, never demotes, never for a mock fix, with BSSID normalisation. | R1 | EI:L388 (v); PL S2-07, S6-02 (v; ledger verdict) | INT-21 |
| INT-23 | A fix over 100 m accuracy, with accuracy 0, or straddling the fence edge cannot claim inside. | R1 | EI:L390 (v); PL S2-10, S6-04 (v; ledger verdict) | INT-21 |
| INT-24 | No integrity or geofence check blocks an action taken in the field; each yields a flag. | R1 | EI:L383 (v); PL S2-21, S4-05, S7-09 (v; ledger verdict); D2 | — |
| INT-25 | Passive geofence crossings are logged without a punch and lined up against punches in a variance result. | R1 | EI:L392 (v); PL S3-03, S3-19, S6-06 (v; ledger verdict) | INT-21 |
| INT-26 | EMS's clock-trust windows and ≥ 120 s drift flag are applied with the relay anchor or witness receipt time in place of `server_time`. | R1 | EI:L389 (v); PL S3-33, S4-03, S4-14, S6-03, S12-07 (v; ledger verdict); D6 | INT-09, D-5 |
| INT-27 | A mock fix makes the verdict unknown and is excluded from fuel path-sums. | R1 | EI:L387 (v); PL S4-08, S6-01 (v; ledger verdict) | INT-11 |
| INT-28 | Gaps become `no_data`, unjudged fixes `unknown`, and a silent or stale sampler is visible as such. | R1 | EI:L393 (v); PL S6-07 (v; ledger verdict) | INT-10 |
| INT-29 | Records are never edited; a correction is a new signed event with the author and reason. | R1 | EI:L396 (v); PL S6-10 (v; ledger verdict); D4 | INT-06 |
| INT-30 | An on-phone motion (accelerometer) cross-check strengthens "the car moved" evidence. | later | EI:L403 (v); PL NP-02 (v; ledger verdict) | — |
| INT-31 | A per-day evidence query returns the day's records, verdicts, mock flags, crossings and corrections for the employer and driver views (screens named, not designed). | R1 | PL B7.7 (v; ledger verdict); X1 timeline:L91 (v) | INT-13 |
| INT-32 | Every consumer (pay, board, evidence package) takes its flags from the one engine of INT-12. | R1 | EI:L383 (v); GS G-39 (v; scan verdict) | INT-12 |
| INT-33 | Every fix with `isMock=true`, on every integrity level, raises a mock-location flag (`flag_mock_gps`) with its evidence and never blocks the action; the flag is hard on L-hardware (D7) and soft on L-unlocked, L-software and L-none. | R1 | EI:L387 (v); PL S6-01 (v; ledger verdict, port as is); D7; review B-INT-1 | INT-11, INT-12, INT-24, INT-27 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by (driver / employer / product server / nobody) | Retention suggested |
|---|---|---|---|---|
| Device key (per shift) | public key, attestation chain, challenge, `osPatchLevel`, level, previous-key hand-over signature, shift id | driver app + verifier | driver, employer, product server (relay) | as long as the longest record it signed (2 years, A10) (i) |
| Integrity level | key id, level (L-hardware/-unlocked/-software/-none), reason fields from RootOfTrust | verifier | driver, employer | with its key (i) |
| Signed record | type (fix, attendance, fuel, integrity signal, time anchor, correction), payload, prev hash, signature, four times (INT-08) | driver app | driver, employer | location 90 days; attendance, fuel, expense, reward 2 years (A10, v) |
| Raw location signals | `isMock`, provider, accuracy, speed(+acc), age, GNSS measures, discontinuity count, level | driver app | driver, employer | with the fix (D10) |
| Signed chain head | tree size, root hash, signature, key id | driver app | driver, employer, product server | heads only, a few hundred bytes per device per day (D5); kept for the span of the records they cover (i) |
| Time anchor | nonce (head hash), relay time, radius, relay signature | relay | driver, employer, product server | with the records it anchors (i) |
| Chain event | new-device-chain, time-gap, closing head of old chain | driver app / verifier | driver, employer | with the chain (i) |
| Flag | records referenced, grade (hard/soft), computed reason, level | flag engine (employer app, relay) | employer; driver on deduction (A8) | as the records it rests on (i) |
| Evidence package | flagged records, inclusion and consistency proofs, attestation chain, level, anchors either side, grade and reason | employer app | employer, driver (A8) | 2 years, as pay records (A10; i) |

The relay never holds records, only heads, anchors and attestation results (D5, D6; A7).

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| C-1 Device integrity (ADR for P36) | Android hardware key attestation verified by the relay and the employer app's Rust core (D1) | Play Integrity (Google; per-check call, 10,000/day quota, ML:L170) | **Key attestation; Play Integrity not used** (D1). Residual Google dependency: trust in its attestation roots and two static public files (D-1). |
| C-2 Attestation roots and revocation | roots pinned in each release, revocation updated per release (weaker vs leaked keys) | periodic fetch of Google's public root list and android.googleapis.com/attestation/status, cached by the relay | fetch and cache (D1), as a static download, not a per-check API (D-1) |
| C-3 Trusted time | relay anchors in the Roughtime manner (D6); GNSS time as a further signal | RFC 3161 outside TSA; network time (insecure) | relay anchors (D6); a second operator later (INT-19) |
| C-4 Witnesses for chain heads | employer app + relay (D5) | a public transparency-log service | employer app + relay (D5) |
| C-5 Location falsification signals | platform Location / GnssMeasurement / GnssClock APIs (H15, R5) | vendor device-intelligence services (inDrive/Swiggy use SHIELD, ML:L105, L182) | platform APIs; flags in our engine (D7) |
| C-6 App identity | signing-certificate digest in attestation (D8) | Play Integrity app verdict | signing-certificate digest (D8) |
| C-7 Verifier on the iPhone employer app (A2) | Rust core's ASN.1/X.509 path compiled for iOS | — | assumed feasible (D-4) |

## Appendix D. Assumptions and open risks

**Assumptions** (D-1 to D-3 from the state file; D-4 to D-6 written by this successor where the decisions are silent).

- **D-1.** Assumes fetching Google's public attestation root and revocation files is acceptable under A7's "no third-party cloud APIs", being a static public download, not a per-check API; if not: roots are pinned in each release and revocation updated per release, which is weaker against leaked keys.
- **D-2.** Assumes a small relay operated by the product exists (A7 "no big servers"; A10 long-term server); if not: the employer app is the only verifier, witness and time anchor, so time proofs rest on the employer's phone clock and the evidence depends on the two parties alone.
- **D-3.** Assumes most drivers' phones launched with Android 8 or later, when attestation became required (R1, w); if not: more drivers sit at L-none and evidence weakens. ML:L455 (i (map)) notes Android dominates on budget phones.
- **D-4.** Assumes the Rust core's attestation verifier (ASN.1, X.509, CBOR) runs on the iPhone employer app (A2); if not: the iPhone employer app relies on the relay's verification result alone.
- **D-5.** Assumes the EMS trust windows (24 h back / 2 min forward, 240 h, 48 h) and the ≥ 120 s drift flag (EI:L389) are measured against the nearest relay anchor or witness receipt time, as the ledger's "time authority re-decided" note implies (PL S6-03); if not: the ledger's port-as-is rows S3-33, S4-03, S4-14, S6-03 and S12-07 have no time authority in a local-first design and must be re-ruled by P08.
- **D-6.** Assumes D7's hard flag "an attestation failure at shift start" means a check that fails (bad chain, challenge, app id, revoked key, or a level lower than the device's enrolled level), not a device that has been L-none or L-software since enrolment; if not: every driver on a phone that cannot attest raises a hard flag each shift, which contradicts D2 ("the app still works at every level").

**Open risks.**

- **R-1 (learning gap).** Plausibility thresholds for D7's soft flags were not learned from a non-paper source (record L51); their scoring is unvalidated. Soft flags must not prompt a deduction alone until field-tested (P-INT-1). EMS's 35 m/s teleport filter (EI:L394, v) is a distance filter, not a validated spoof threshold. Settled by: field test (TL Phase 5). Severity: high (A8 deductions).
- **R-2 (learning gap).** GNSS RF spoofing and Wi-Fi beacon spoofing are invisible to software and can produce fake tracks with no hard flag (H5, w; ML:L193, v, "rare"). Settled by: in-car hardware later (INT-18).
- **R-3 (learning gap).** No formal threat model (OWASP cheat sheet / STRIDE not read, record L48). Settled by: a threat model in the architecture or build phase.
- **R-4 (learning gap).** Only MASTG v1.5.0 was read; Magisk DenyList, Zygisk and leaked-keybox attacks are not covered (record L53; ML:L170, v, "leaked-keybox bypasses reported ... UNVERIFIED").
- **R-5 (learning gap).** Play Integrity details and Galileo OSNMA known only from search summaries (record L50).
- **R-6.** Leaked attestation keys let a rooted device forge L-hardware until revocation, which takes "several days" or longer (R1, w); RKP narrows this. Settled by: revocation refresh cadence (INT-03) and field evidence.
- **R-7 (device evidence; DOC §6 L157).** Behaviour on drivers' real phones is unknown: share of devices with TEE or StrongBox, GNSS-measurement support, battery cost of raw GNSS, OEM time quirks. A candidate signal from the market, "a Location fix with no matching satellite-measurement stream suggests a software-generated fix", is **UNVERIFIED and worth testing** (ML:L175, v) and is not one of D7's flags. Settled by: the field-test fleet (timeline-partD P-29).
- **R-8 (legal).** False positives leading to pay deductions under A8 harm drivers: open labour-law risk on deductions (EI L679, ML L280, as cited by A8, not read here); certainty: unknown, needs Pakistani legal advice.
- **R-9.** A single time-anchor operator cannot be proven to lie (R9, w). Settled by: INT-19.
- **R-10.** Rebooting or going offline creates unanchored stretches a driver could exploit (D6 marks them device-claimed). Settled by: field data on gap frequency.
- **R-11 (policy).** Play Store policy for background location and a declared monitoring app (A12) is not studied here.
- **R-12.** The state file's author did not read the EMS inventory, the market landscape, the maps, the ledger or the gap scan; this successor traced them in §1, §4 and Appendix A, but no decision was re-examined against them.
- **R-13 (device evidence).** The relay's and employer app's verification cost and the per-shift key generation time on budget phones are unmeasured (X2 efficiency). Settled by: build-phase measurement.

## Journal (decisions / ruled out / corrections)

- 2026-12-05, successor: written from `archive\.harness\P22-STATE.md` without changing D1-D11, INT-01..20, D-1..D-3 (state "Assumptions"), R-1..R-13 (state open risks 1-13, renumbered and extended with sources), P-INT-1, P-INT-2.
- Added, as carried ledger verdicts and not as P22 decisions: INT-21..INT-32 (PL and GS rows owned by P22). Added assumptions D-4 (from state open risk 13), D-5 and D-6 where the decisions are silent or ambiguous.
- Ruled out: nothing new.
- Corrections noted, not applied (decisions are fixed): (1) D7 grades `isMock=true` hard only on L-hardware and lists no grade for `isMock=true` below L-hardware; the ledger's port-as-is rule (mock → unknown, PL S6-01) still applies there, but the flag grade is unset. Repaired 2026-12-05 after review finding B-INT-1: INT-33 carries the ported `flag_mock_gps` rule on every level (soft below L-hardware; D7's hard flag on L-hardware unchanged). (2) INT-03's "refreshed per their Cache-Control" is not in the learning record's H points; marked inferred. (3) D-6 ambiguity of "attestation failure at shift start".

DONE 2026-12-05 16:56:15 +05:00 (repair of B-INT-1; first draft done 2026-12-05 16:48:16 +05:00)

# P09-r3: read of the product definition (judgement-free map)

Paths are under `C:\Users\User\OneDrive\Documents\My Driver\`. D = `docs\product\DEFINITION.md`, P = `docs\product\PRINCIPLES.md`, O = `docs\product\OPEN-RISKS.md`. Files opened: D, P, O, and `docs\orchestration\ORCHESTRATION.md` (357 lines, in full, because the read-gate hook refused every other call until it was read). No other file opened. Row counts below were computed by a script over D lines 203-636 (the §3 tables); the totals in D's own "Counts" table differ (see 3).

## 0. State of DEFINITION.md (read at `date` = Sat Dec 5 20:30 PST 2026)
- D has 1143 lines (earlier in this read the heading grep showed 1115 in the brief; the file grew). It ends with a DONE line: `D:1142 — "DONE 2026-12-05 17:18 (P08); amended by P37 2026-12-05 20:15"`. P:87 and O:429 end with the same DONE line.
- No "pass 2" / "pass-2" marker: grep for `pass 2|pass-2|pass two` in D found nothing.
- The DONE line is older than some content: `D:57 — "UR-28: the user's answer of 2026-12-05 about 20:20 to ADR-007's conflict 8, relayed by the orchestrator to P37's successor."` and `D:88` is the UR-28 row (20:20 is after the 20:15 stamp). So D has been edited after its DONE stamp; an edit session may be running or have finished without re-stamping. Recorded, not waited on.
- D's "Counts" table is stale against the rows: it says 338 rows / 275 R1 (`D:655 — "| Total | 338 | 275 | 47 | 15 | 1 |"`); the script count of §3 rows is 356 rows / 292 R1. Differences: LOCATION-PRESENCE 50 not 47 (MOV-048..050 added), PROF 11 not 6, WATCH 9 not 7, TRAF 5 not 4, FIND 6 not 5, PAY 46 not 40 (PAY-041..046 added). `D:657 — "P37 added 37 rows (32 R1, 5 later)"` is also stale.
- D:663 `Unsettled` — "none". D:1131 §8 "Questions for the user" ends "No question is open" (D:1141 region: "Answered since (P37): ... No question is open").

## 1. Heading map of DEFINITION.md (heading, line)
- 1 `# My Driver: product definition`
- 7 `## 0. Index of the set`
- 29 `## 1. The user's answers, rulings, decisions and proposals`
- 31 `### 1.1 Product statement and answers (binding)` (A1-A12, X1-X3 table)
- 55 `### 1.2 The user's later rulings (binding...)` (UR table)
- 92 `### 1.5 The orchestrator's rulings on the ADR sessions' proposals and conflicts` (OA-1..OA-9) (placed before 1.3)
- 108 `### 1.3 Decisions taken by P08` (D-01..)
- 165 `### 1.4 Proposals (X3), decided by P08 under UR-11`
- 191 `## 2. The product in one page`
- 203 `## 3. Scope and acceptance criteria`
- 207 `### 1. LOCATION-PRESENCE`; 262 `### 2. INTEGRITY`; 300 `### 3. FUEL-MILEAGE`; 343 `### 4. FACE-CHECKS`; 372 `### 5. WORKFLOW`; 416 `### 6. PAY-LEDGER`; 467 `### 7. REWARDS`; 496 `### 8. PRIVACY`; 532 `### 9. EMS-GAP-SCAN (R1 rows)`; 573 `### 10. DRIVER-PROFILE (P37)`; 591 `### 11. DRIVING (P37)`; 602 `### 12. WATCHDOG (P37)`; 616 `### 13. TRAFFIC (P37)`; 626 `### 14. FIND-MY-DRIVER (P37)`
- 637 `### Counts`; 661 `### Unsettled`
- 665 `## 4. Feature specification per domain (R1)`
- 687 `## 5. Non-goals (R1)`
- 709 `## 6. EMS trace`; 711 `### 6.1 Every R1 row of the port ledger (PL) and the gap scan (GS)`; 713 `#### Counts`; 720 `#### Trace`; 1065 `### 6.2 P08's mapping of the rows the raw trace left without an id`
- 1108 `## 7. Conflicts between papers, settled`
- 1131 `## 8. Questions for the user (at most three; the orchestrator asks them)`

## 2. Id schemes, where criteria live, how R1 is marked
- §3 requirement prefixes (header `D:209 — "| Id | Requirement | Release | Changed by | Acceptance criterion | Source |"`, same header in every §3 table): `MOV-nnn` (D:211), `INT-nn` (D:266), `FUEL-nnn` (D:304), `FACE-nn` plus `LT-1..3` (D:347, D:368-370), `WF-nn` (D:376), `PAY-nnn` (D:420), `RWD-nn` (D:471), `PRV-nnn` (D:500), `G-nn` (gap-scan rows, D:538), `PROF-nnn` (D:579), `DRIVE-nnn` (D:595), `WATCH-nnn` (D:606), `TRAF-nnn` (D:620), `FIND-nnn` (D:630).
- Other id families: answers `A1-A12`, rules `X1-X3` (D:37-53); rulings `UR-1..UR-28` (D:59-88; the brief says 27, the table has 28); `OA-1..OA-9` (D:96-106); decisions `D-01..` (D:110); principles `PR-n`, red lines `RL-nn` (P:16, P:34); risks `OR-n`, `LR-n`, `AR-n`, `P37-n` and paper refs (O:11, O:57); ADR ids `MNY-01..10`, `MAP-n` (D:104, D:105).
- Release marker: the third column "Release" holds `R1`, `later`, `out`, or (one row) `not ported (replaced by WF-12)` (G-03, D:540). R1 = the word `R1` in that column. Only R1 rows have an acceptance criterion; `later`/`out` rows hold `—`. `D:205 — "the acceptance criterion is the test for every R1 row (later and out rows have none)"`. Script check: every R1 row has a non-`—` criterion, no other row does.
- Acceptance criteria are in the fifth column of each §3 row, one sentence per row, usually fixture-style. Two examples:
  - `D:218` MOV-008: "A test route stopping 5 minutes changes the state to stopped; moving 200 m from the stop point returns it to moving."
  - `D:219` MOV-009: "Staying within 100 m for 5 minutes writes one stop record; leaving at 4 minutes writes none."
- §4 (D:665-685) groups R1 ids into features; `D:667 — "its acceptance criteria are those rows' criteria in §3"`. Architecture-owned items: `D:685 — "EMS gap rows G-21, G-36, G-45, G-48, G-49 and the 115 architecture-owned ledger rows of §6"` (no product requirement). §6 maps EMS rows to ids (D:720 onward).

## 3. Table: area, ids, criteria, R1 (script count over §3 rows; D's own Counts table at D:639-655 is stale, see section 0)
| Area (D line) | Rows (ids) | Criteria | R1 | later / out | First id (line) | Last id (line) |
|---|---|---|---|---|---|---|
| 1 LOCATION-PRESENCE (207) | 50 | 48 | 48 | 2 / 0 | MOV-001 (211) | MOV-050 (260) |
| 2 INTEGRITY (262) | 33 | 29 | 29 | 4 / 0 | INT-01 (266) | INT-33 (298) |
| 3 FUEL-MILEAGE (300) | 38 | 28 | 28 | 7 / 3 | FUEL-001 (304) | FUEL-038 (341) |
| 4 FACE-CHECKS (343) | 24 | 18 | 18 | 6 / 0 | FACE-01 (347) | LT-3 (370); last FACE-nn is FACE-21 (366) |
| 5 WORKFLOW (372) | 39 | 37 | 37 | 2 / 0 | WF-01 (376) | WF-39 (414) |
| 6 PAY-LEDGER (416) | 46 | 37 | 37 | 9 / 0 | PAY-001 (420) | PAY-046 (465) |
| 7 REWARDS (467) | 24 | 15 | 15 | 9 / 0 | RWD-01 (471) | RWD-24 (494) |
| 8 PRIVACY (496) | 31 | 19 | 19 | 3 / 9 | PRV-001 (500) | PRV-031 (530) |
| 9 EMS-GAP-SCAN (532) | 34 | 29 | 29 | 1 / 3, +1 not ported | G-01 (538) | G-52 (571) (ids sparse) |
| 10 DRIVER-PROFILE (573) | 11 | 8 | 8 | 3 / 0 | PROF-001 (579) | PROF-011 (589) |
| 11 DRIVING (591) | 6 | 5 | 5 | 1 / 0 | DRIVE-001 (595) | DRIVE-006 (600) |
| 12 WATCHDOG (602) | 9 | 8 | 8 | 1 / 0 | WATCH-001 (606) | WATCH-009 (614) |
| 13 TRAFFIC (616) | 5 | 5 | 5 | 0 / 0 | TRAF-001 (620) | TRAF-005 (624) |
| 14 FIND-MY-DRIVER (626) | 6 | 6 | 6 | 0 / 0 | FIND-001 (630) | FIND-006 (635) |
| Total | 356 | 292 | 292 | | | |
Note: the only R1 total published in D is 275 (D:655); P37's later rows (PAY-041..046, PROF-008..011, WATCH-008/009, TRAF-005, FIND-006, MOV-048..050) are not in it. Numbering inside areas has gaps in the sections 9 (G ids) only; others are consecutive.

## 4. Acceptance criteria that need more than pure Rust unit tests (quoted from the criterion column; line = row line)
Real phone / reference low-cost phones / field measurement:
- DRIVE-001 (595): "On the labelled reference drive set (recorded on the reference low-cost phones, mounted and loose in the car), each harsh event type is detected with recall and precision of at least 80 %" — real drive recordings, accelerometer/gyro.
- DRIVE-005 (599): "The battery report from the reference phone gives the extra use of a duty day with capture on against off, against 5 percentage points" — battery measurement on a device; also "no motion sensor is read with duty off".
- FACE-14 (360): "decision latency on the reference phone is measured and reported against 1 s"; FACE-05 (351): "On the labelled pair set the chosen threshold gives FMR <= 1:10,000 and FRR <= 5%"; FACE-15 (361): "The calibration report shows FRR < 6% in every group ... low-light and harsh-sun conditions separate" — face/camera, labelled image sets, a calibration crew (O:169 AS-5).
- FACE-13 (359): "A virtual-camera or rooted test device raises a flag and the check still runs." (rooted/virtual-camera device); FACE-06 (352) liveness (camera); FACE-03 (349) enrolment frames (camera).
- WATCH-006 (611): "The field-test report gives the delay from the triggering record's arrival to the push for every urgent item, with the 95th percentile against 2 minutes." — push over the network, notifications, field test.
- FIND-001 (630): "on the reference phones the guidance updates at least every 5 s"; FIND-002 (631) "fixes arrive about every 5 s" — phone location and compass; FIND-004 (633): employer app location permission (Android and iPhone).
- MOV-005 (215) foreground service; MOV-004 (214) and MOV-008 (218) activity recognition; MOV-019 (229) OS geofence registration re-registered at reboot / data clear; MOV-039 (249), MOV-040 (250) permission order, battery exemption and per-vendor guidance — Android OS behaviour.
- MOV-006 (216), MOV-007 (217) HIGH/BALANCED priority requests; MOV-016 (226), MOV-041 (251) local notifications at shift start; PROF-004 (582) system dialler and WhatsApp intents; MOV-049 (259) `geo:` intent opens default maps app.
Network capture (needs a capture harness, not just unit tests): MOV-038 (248), MOV-046 (256), MOV-048 (258), FUEL-018 (321), FUEL-023 (326), FUEL-034 (337), FACE-04 (350), FACE-07 (353), PRV-010 (509), PRV-014 (513), WATCH-005 (610), TRAF-001 (620), PROF-008 (586), FIND-004 (633); also build-time dependency-list checks in FACE-04, PRV-010, WATCH-005.
Hardware attestation / key store: INT-01 (266), INT-02 (267), INT-05 (270), INT-14 (279, "release APK verifies under v2 and v3") — criteria use fixture chains, but the keys (StrongBox/TEE) are real-device facts.
Server / database / relay / archive: MOV-035 (245) relay forwards position; MOV-036 (246) "A 91-day-old trail day leaves the phone only after the archive acknowledges its hash ..."; INT-09 (274) relay-signed anchor; INT-03 (268) cached revocation list; PAY-021 (440), PAY-025 (444), PRV-027 (526), FACE-11 (357), FUEL-017 (320), PAY-029 (448) archive/relay heads; PRV-001 (500) cross-household read; TRAF-001, TRAF-005 (624) server collection of public feeds (external sources, O:30 P37-1).
Money movement / records of payouts (no gateway, so mostly ledger logic): PAY-032 (451, receipt photo or PDF stored), PAY-033 (452), PAY-034 (453), PAY-036 (455, instalments), PAY-038 (457), PAY-039 (458) — money arithmetic fixtures; no real money moves in R1 (P:55 RL-20).
Camera / photo: FUEL-001 (304, "a gallery import is refused"), FUEL-015 (318), FIND-006 (635, photo attach), PROF-001 (579, "a gallery image is refused for every item").
Time passing (needs injectable clock): MOV-003 (212, 14 h), MOV-009 (219, 5 min), MOV-036 (246, 91 days), FACE-12 (358, 30 days), WF-31 (406, 3 days), WF-32 (407, 30 days), PAY-034 (453, 73 hours), WATCH-008 (613, 25 hours), PRV-019 (518, 72 hours), FIND-002 (631, 15 minutes), PROF-003 (581, licence expiry), RWD-06 (476, week close plus window); INT-10 (275) "A simulated reboot".
Offline/online: MOV-014 (224), MOV-034 (244), WF-30 (405), FUEL-029 (332), MOV-048 (258, "both work with the network off").
Notifications / push: WATCH-001 (606, "an urgent item produces a push"), WATCH-003 (608), WATCH-009 (614), PAY-034 (453), MOV-004 (214), MOV-016 (226), MOV-041 (251).
Not read in detail: the full criterion text of every other row; this list uses keyword hits plus the rows I read, so rows not named may also depend on a device or the network.

## 5. User rulings §1.2 (D:59-88). The table has UR-1 to UR-28 (the brief said 27)
- UR-1 (61) phone location services allowed; Google Maps cloud APIs not
- UR-2 (62) without a licensed custodian R1 only records payouts
- UR-3 (63) no legal deduction floor; employer sets it
- UR-4 (64) face-check evidence photos deleted 30 days after flag closes
- UR-5 (65) failed face check goes to the employer as a flag
- UR-6 (66) league not in R1; room kept
- UR-7 (67) driver may not pause location on duty
- UR-8 (68) long-term location storage on a separate cheap-storage server
- UR-9 (69) no privacy limits; everyone consents (face photos excepted)
- UR-10 (70) every flag to the employer; pay cut only on employer confirmation
- UR-11 (71) P08 decides minor proposals itself
- UR-12 (72) no review of this deliverable; commit nothing
- UR-13 (73) all coding on Sonnet, medium or high
- UR-14 (74) no payments partner in R1; app records bank or wallet payments
- UR-15 (75) our server may fetch Google's revoked-keys list daily
- UR-16 (76) maximum parallel building
- UR-17 (77) save-point and kit-unit commits on a `build` branch allowed
- UR-18 (78) payments without a gateway; receipt, driver handshake, cash acknowledgement
- UR-19 (79) advances and loans ledger; instalments; final pay computed
- UR-20 (80) driver onboarding: photos, NIC, licence, selfie
- UR-21 (81) owner first
- UR-22 (82) driving performance metrics and events
- UR-23 (83) owner notifications as a watchdog
- UR-24 (84) traffic alerts, no Google Maps cloud API
- UR-25 (85) find my driver
- UR-26 (86) one-tap call and WhatsApp through the phone's own apps
- UR-27 (87) driver profiles as a network: not in R1
- UR-28 (88) owner passkey sign-up; driver invite code or QR; paid SMS later
- UR-16 in full, `D:76`: "| UR-16 | Maximum parallel building: the architecture split is optimised for parallelism, with different writers on the same file where proven safe. | Process (architecture and build); no product row. |"
- Numbering note `D:90`: UR-1 to UR-8 here differ from the ADRs' numbering; "Cite UR-1 to UR-8 by this table's number." Also OA-1..OA-9 rulings at D:98-106 (OA-4 navigation handed to the phone's maps app; OA-8 offline maps, polygon places; OA-9 server archive R1).

## 6. PRINCIPLES.md: items that constrain code, tests or build
Principles (P:18-30):
- PR-1 (18) evidence not verdicts: never deducts pay, changes score or status by itself.
- PR-2 (19) deduction only after employer confirms one flag.
- PR-3 (20) consent up front, transparent.
- PR-4 (21) phones first, one small own server (relay and household archive).
- PR-5 (22) no third-party cloud APIs (Google Maps cloud, cloud face, analytics, ads); Google push and Play Integrity skipped unless architecture shows otherwise; own server may fetch public lists.
- PR-6 (23) never block the driver in the field: failed check is a flag or warning.
- PR-7 (24) append-only records; corrections are new signed events.
- PR-8 (25) one flag engine in the Rust core, one constants table, same result on every device and server.
- PR-9 (26) rewards are the employer's.
- PR-10 (27) efficient, cheap to run at 10,000-30,000 users.
- PR-11 (28) machinery only, screens named not designed.
- PR-12 (29) English first, Urdu available for driver-facing text.
- PR-13 (30) owner first.
Red lines (testable; P:36-62): RL-01 no fix stored outside duty, no "locate now" (36; the find session is the later exception via MOV-002/FIND-003); RL-02 no pause (37); RL-03 persistent notification (38); RL-04 no deduction without employer confirmation (39); RL-05 every flag to the employer (40); RL-06 evidence and explanation in English and Urdu after confirmation (41); RL-07 no driver free-text or voice field (42); RL-08 no check blocks the driver (43); RL-09 root/hook/emulator/virtual-camera are soft signals only (44); RL-10 no edit or delete, no writable balance (45); RL-11 duty never auto-closed (46); RL-12 cited evidence cannot be deleted (47); RL-13 nothing unreadable with age, archive hash confirm (48); RL-14 no cross-household read (49); RL-15 no Google Maps cloud API, in-house distance (50); RL-16 no analytics/ads SDK, no ML Kit, no GPU delegate (51); RL-17 face data on phone only, photos deleted after 30 days (52); RL-18 face consent separate (53); RL-19 product never funds pay (54); RL-20 R1 holds no money (55); RL-21 flag never debits paid money (56); RL-22 no shaming notification (57); RL-23 live position only through own relay on duty (58); RL-24 replayed "given" never re-grants consent (59); RL-25 driver under 18 refused (60); RL-26 all consumers use the one flag engine (61); RL-27 only the driver's signed tap sets "received" (62). Each carries a "How it is checked" test sentence in P:34-62.
- P:3 "Amended ... PR-13 (owner first, UR-21), PR-5 and RL-20 extended, RL-27 added".
- P:66-81 §3 lists removed rules (not to be reintroduced), e.g. P:70 PRIVACY RL3 / PRV-009, P:74 PRV-016 compaction, P:75 PRV-022 coarse location. P:83-85 §4: "three things per page" UI rule parked.

## 7. OPEN-RISKS.md: risks touching build, tests, device evidence or architecture (id, line, one line, what settles it)
§1 (O:11-45):
- AR-1 (22) archive keeps everything, cost at 10,000-30,000 users; settle: P09 storage sizing.
- AR-2 (23) archive keys and recovery not designed; settle: an ADR on archive encryption and key recovery.
- AR-3 (24) phone fills up when long offline; settle: storage measurements on the reference phone over 90 days; build, field test.
- AR-4 (25) fetch fails while phone off; settle: sync design and field measurement.
- FS-1 (26) station check needs marked stations; settle: field data.
- SC-1 (27) early statistical flags noisy; settle: false-flag rate per interval count in field test.
- CF-1 (28) "present, not at place" read as late; settle: employer feedback.
- CF-2 (29) background location for sampler restart; settle: restart tests on reference phones and Play review.
- P37-1 (30) no public machine-readable traffic source for launch cities, "top severity for §3.13: blocks building TRAF until settled"; settle: survey listing one fetchable source per city.
- P37-2 (31) speed-limit coverage poor; settle: share of driven km with known limit.
- P37-3 (32) harsh-event detection on a loose phone, 80 % targets unshown; settle: labelled reference drive set on reference phones.
- P37-4 (33) battery and data of motion sensing and find-my-driver; settle: DRIVE-005 battery report and a measured find session.
- P37-5 (34) find my driver in parking, poor satellite fix; settle: field trials in covered parking.
- P37-6 (35) employer phone location and compass on Android and iPhone; settle: tests on an iPhone and an Android employer phone.
- P37-7 (36) urgent push within 2 minutes vs A7 skipping Google push; iPhone needs Apple push; settle: P33 notification ADR with measured delays.
- P37-8 (37) watchdog noise; settle: field test pushes per household-day.
- P37-9 (38) receipts unchecked, handshake is the check; settle: field answer rates.
- P37-14 (43) traffic relevance without routing; settle: P31 offline map data, own offline router.
- OR-4 and OR-5 closed (16, 17). Legal ones (LR-1..4, P37-10..12, P37-13, P37-16) are not build items; P37-13 and P37-16 wait on the user (42, 45).
§2 device-evidence / third-party / cost items (O:65-91, 97-115, 126-148, 171-175, 184, 208-211, 243, 277, 322-323, 346-347, 372, 377, 401):
- LOCATION: R-1 (65) battery of HIGH foreground service; R-2 (66) OEMs kill the service; R-3 (67) geofence latency 2-6 min; R-4 (68) GNSS error; R-5 (69) activity recognition latency; R-6 (70) low-RAM phones; R-7 (71) Play policy; R-17 (81); OBJ-1 (83) 5 s HIGH vs elastic filter; OBJ-3 (85) restart after OEM kill; OBJ-4 (86) ENTER may not fire if already inside; OBJ-5 (87) only copy of trail on the phone; OBJ-9 (91) 20 s re-check constant. Settle: device tests on the reference phones (build Phase 4), then field test.
- INTEGRITY: D-1 (97) revocation/root fetch under A7 (open here, but UR-15 answers it at D:75); D-2 (98) relay assumed; D-3 (99) Android 8+ assumed; R-2 (104) GNSS/Wi-Fi spoofing invisible; R-6 (108) leaked keys; R-7 (109) real-phone TEE/StrongBox share; R-10 (112) unanchored stretches; R-13 (115) verifier and key generation cost on budget phones.
- FUEL: FUEL-LG-1 (126), FUEL-PH-1..5 (135-139), FUEL-DET-5 (144): OEM battery managers, sampling battery, mock flag bypass, GPS accuracy in Pakistani cities, band width; settle: field test and device evidence.
- FACE: R-1 (171) insider attacker with rooted phone; R-2 (172) no measured latency; R-3 (173) light conditions; R-4 (174) demographic differentials (FACE-15); R-5 (175); AS-5 (169) calibration crew; AS-6 (170) Rust core to LiteRT C API, "P09 chooses the binding (ONNX Runtime fallback)"; FACE-LG-5 (184). Settle: benchmark on reference phone, field test, P09.
- WORKFLOW: D-D1 (208) timers fire without Google push; D-D2 (209) monotonic time across restart; D-D3 (210) wizard drafts survive process death; D-D4 (211) accuracy in garages.
- PAY: PAY-DEV (243) late sync, lost posting device, clock skew; REWARDS OR-8 (277) local notification delivery when app killed, clock tampering; PRIVACY F-1 (322) foreground location battery, F-2 (323) face false rejects; L-3 (308) Play and "enterprise management".
- Reviews: P11-R-2 (342) FCM do-not-port vs A7, settle: ADR-005 showing the trade-off; P11-L7-2..4 (345-347); P12-INT-L1 (372) and P12-OR-4 (401) attestation fetch (UR-15 now answers); P12-FUEL-L3 (377).
- Architecture-owned "P09 ADRs" / "P09 / build planner" items: AS-1..AS-6 (59-64), AS-5 (63), R-9 (73), R-11 (75), D-4 (100), D-5 (101) EMS trust windows against relay anchor, R-3 (105) no threat model, D-A1..A7 (198-204) assumptions, D-R3 (213).
- O:409-429 Counts of §2; `O:5` rule: "a top-severity open risk blocks the phase that touches its area until settled" (P37-1 is the one marked top severity in §1).
- Not read line by line: O:230-408 §2 sections 6-10 rows outside the keyword filter; the filter caught only rows whose Kind column says device evidence, third-party dependency or cost/scale.

## Could not find
- No explicit "pass 2" marker in D.
- No single published R1 total that matches the rows (D:655 stale).
- No per-id "needs device" tag in D; section 4 above is my keyword read of the criterion text.

DONE Sat Dec  5 20:32 PST 2026

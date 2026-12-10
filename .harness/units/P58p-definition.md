# P58p: DEFINITION.md features and rules for the test plan

Source: `docs\product\DEFINITION.md` (1162 lines). Cited as `D:line`. Rows `D:line` = the row's own line. Actors: O owner/employer (Android + separate iPhone app, PROF-007), Dr driver phone, S server/relay, B both phones, Core = shared Rust core. Release R1 unless stated. Facts only, no judgement. Lines 851-1072 (EMS trace table, 6.1) read only as the trace (maps PL/GS rows to ids; no new requirement) and 1073-1114 (6.2 map).
Id inventory: 358 requirement rows (§3 Counts D:661: 292 R1, 49 later, 16 out, 1 other) = MOV 50, INT 33, FUEL 38, FACE 21 + LT-1..3, WF 39, PAY 46, RWD 24, PRV 31, G-rows 34, PROF 11, DRIVE 8, WATCH 9, TRAF 5, FIND 6; plus A1-A12, X1-X3 (D:37-53), UR-1..29 (D:59-89), OA-1..12 (D:97-110), D-01..D-50 (D:116-167), proposals P-1,P-2,P1-P3,PR-1,X3-1..3,GS-Prop-1,P-a..P-c,P-INT-1/2,WF-P1..4,AD-07,P08-1 (D:171-193), conflicts 1..29 (D:1120-1148), non-goals (D:695-715). About 540 ids; all listed below (grouped where trivial). Criteria in §3 of the file are stated per row as "Acceptance criterion"; "AC" below = that column of the same line.

## 1. Table of ids

### 1a. Settled answers, rulings, orchestrator rulings (binding)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| A1 | Pakistan launch; English and Urdu, English primary | both | both languages available | - | D:39 |
| A2 | Driver Android; employer Android + iPhone (read via OA-1) | both | PROF-007 | - | D:40 |
| A3 | Driver's own phone only | Dr | - | - | D:41 |
| A4 | No device in the car; room for hardware later | - | no OBD/beacon code | - | D:42 |
| A5 | App holds/pays money (narrowed by UR-2: record-only) | - | see PAY | - | D:43 |
| A6 | Own-past progress; league opt-in later (UR-6); no public ranking | Dr | - | - | D:44 |
| A7 | Data on phones, no big servers, 10k-30k users, no third-party cloud APIs, push/Play Integrity skipped if possible | S | no third-party host in capture | 10,000-30,000 users | D:45 |
| A8 | No driver explanation in app; flag with evidence; employer confirms deduction; disputes outside | B | no free-text/voice on driver side | - | D:46 |
| A9 | Selfies and face recognition in scope | Dr | - | - | D:47 |
| A10 | Trails 90 d, records 2 y, long-term 2-3 y on server (changed UR-8/9, OA-9) | B,S | MOV-036 | 90 d, 2 y | D:48 |
| A11, A12, X1, X2, X3 | core Rust; Google Play as monitoring app; machinery only (no UI design); efficiency; proposals only | - | PRV-021 | - | D:49-53 |
| UR-1 | Phone location services OK; Google Maps cloud APIs not | B | no Google Maps host in capture | - | D:61 |
| UR-2 | Without custodian R1 only records outside-rail payouts | O | PAY-009/011/015, RWD-08 record-only | - | D:62 |
| UR-3 | No legal deduction floor; employer sets floor | O | PAY-010 | - | D:63 |
| UR-4 | Face-check evidence photos deleted 30 d after flag closes | S,Dr | FACE-12, WF-32 | 30 d | D:64 |
| UR-5 | Failed face check = flag to employer | O | FACE-08/09/10 | - | D:65 |
| UR-6 | League not in R1 (seams kept) | - | RWD-11..17, PRV-013 later | - | D:66 |
| UR-7 | Driver may not pause location on duty | Dr | no pause control | - | D:67 |
| UR-8 | Long-term storage on own cheap server | S | MOV-036, PAY-025, FUEL-017 | - | D:68 |
| UR-9 | No privacy limits; all consent; exception face photos 30 d | B | PRIVACY rows dropped (D-23) | - | D:69 |
| UR-10 | Every flag goes to employer; pay cut only on employer confirmation; nothing automatic | O | no deduction without confirmation | - | D:70 |
| UR-11, UR-12 | P08 decides minor rows; no review of the deliverable | - | process | - | D:71-72 |
| UR-13, UR-16, UR-17, UR-29 | process rulings (Sonnet coding; max parallel build; build-branch commits; planning team builds nothing, teammate builds from repo) | - | process, no product row | - | D:73,76,77,89 |
| UR-14 | No payments partner in R1; app records bank/wallet payments | O | PAY-032 | - | D:74 |
| UR-15 | Server may fetch Google revoked-keys list daily | S | INT-03 | daily | D:75 |
| UR-18 | R1 payments without gateway: receipt + driver handshake; cash: employer enters, driver acknowledges | O,Dr | PAY-032..034, PAY-040 later | - | D:78 |
| UR-19 | Advances and loans ledger; instalments; final pay formula | O,Dr | PAY-035..039 | - | D:79 |
| UR-20 | Onboarding: photos, NIC, licence, selfie | Dr | PROF-001..003 | - | D:80 |
| UR-21 | Owner first | O | PR-13 | - | D:81 |
| UR-22 | Driving performance metrics/events | Dr,O | DRIVE-001..005 | - | D:82 |
| UR-23 | Owner watchdog notifications, ranked | O | WATCH-001..006 | - | D:83 |
| UR-24 | Traffic alerts from public sources; no Google Maps | S | TRAF-001..004 | - | D:84 |
| UR-25 | Find my driver after drop-off | O | FIND-001..005 | - | D:85 |
| UR-26 | One-tap call/WhatsApp; no in-app call/chat | B | PROF-004 | - | D:86 |
| UR-27 | Driver professional network not R1 | - | PROF-006 later | - | D:87 |
| UR-28 | Owner passkey sign-up; driver joins by in-person invite code/QR; new driver phone needs owner in-person approval; paid SMS later; no SMS in R1 | O,Dr | PROF-008..010 | see PROF-009 | D:88 |
| OA-1 | One Android app, role picked at sign-up; iPhone employer app separate | B | PROF-007 | - | D:99 |
| OA-2 | Owner sees each driver phone's last sync (WATCH-008) | O | WATCH-008 | - | D:100 |
| OA-3 | QR payment confirmation between offline phones later (PAY-046) | - | - | - | D:101 |
| OA-4 | Navigation handed to phone's maps app; no turn-by-turn | B | MOV-049 | - | D:102 |
| OA-5 | Parked location saved automatically at trip's last stop; optional photo | Dr | FIND-006 | - | D:103 |
| OA-6 | Own fleet slow-speed reports are a traffic source | S | TRAF-005 | - | D:104 |
| OA-7 | ADR-006 money movement MNY-01..09 R1, MNY-10 later; X3-1, X3-2 R1; X3-3, X3-4 later | O,Dr | PAY-032..046 | - | D:105 |
| OA-8 | Offline maps: map matching, polygon places, offline index R1; find session supersedes MOV-002/035, PRV-007; three-state verdict kept | B | FUEL-019, MOV-018/048 | - | D:106 |
| OA-9 | Server archive R1; photos upload to our storage; no trail compaction; floor carry-forward; 90 d on phones | B,S | MOV-036, FUEL-017, PAY-021 | 90 d | D:107 |
| OA-10 | Selfies, face photos, onboarding docs on our server, employer sees them; evidence photos deleted 30 d after flag close | S | FACE-01, FACE-21 | 30 d | D:108 |
| OA-11 | GPS 1 s while moving on duty, trail ~5 s; inferred limits count and are labelled; weekly score 0-100 not a pay input; inferred-limit speeding flags daily | Dr,O | MOV-006, DRIVE-002/007 | 1 s, 5 s | D:109 |
| OA-12 | One key per device; phone produces signed evidence only; flags/pay effects computed by owner phone and server; no Play Integrity; hardware key attestation + revoked list + signing digest | B,S | INT-03/12/14 | - | D:110 |

### 1b. Decisions D-01..D-50 (testable ones; each one-line, file lines)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| D-01..D-06 | later/out items: PAY-016/018/022 later; PAY-010 floor is employer setting set before first deduction; PAY-029 head to non-posting party + relay (INT-07); PAY-030 later (daily wage pro-rated by attendance in run); FUEL-030..035 later; FUEL-033/036/037 out | O | floor unset -> deduction does not post | - | D:118-123 |
| D-07..D-09 | FUEL-034 media pipeline R1 (OA-9); selfie flag FACE-21 R1; selfie on server (OA-10) | Dr,S | selfie on server, not deleted | - | D:124-126 |
| D-10 | non-biometric fallback = FACE-09 manual presence check | O | - | - | D:127 |
| D-11, D-20 | RWD-23/24 later; league group size later | - | - | - | D:128,137 |
| D-13 | records/trails/photos 90 d on phones then server; phones keep projections so pay computes offline | B,S | pay figure equal offline vs online | 90 d | D:130 |
| D-14..D-16 | PRV-030, PRV-031, family consent out | - | - | - | D:131-133 |
| D-17 | no locate-now; on-duty live view only; find session the one other (OA-8) | O | MOV-035, FIND-003 | - | D:134 |
| D-18 | place radius default 150 m, under 100 m refused | O | 99 m refused, 100 accepted | 150, 100 m | D:135 |
| D-19 | INT-12 attestation failure at shift start: failing check hard; device L-none/L-software since enrolment is not | S | - | - | D:136 |
| D-21 | present-not-at-place: late until arrival, flagged if never reached | S | - | - | D:138 |
| D-22 | PAY-031 rates snapshot | O | - | - | D:139 |
| D-23 | PRIVACY rows under UR-9: out PRV-003,009,015,016,020,022,023; PRV-006 changed; PRV-001,002,004,005,007,008,010,011,012,014,017,018,019,021,024,025,029 kept | - | - | - | D:140 |
| D-24 | RWD-06 "confirmed" = flag status confirmed (WF-33) | O | - | - | D:141 |
| D-25, D-26 | conflicts settled in §7; 38 ledger rows mapped in 6.2 | - | - | - | D:142-143 |
| D-27 | all UR-20 images taken with app camera as signed captures | Dr | gallery image refused | - | D:144 |
| D-28 | expired licence not refused; told to employer 30 d before and on the day | O | PROF-003 | 30 d | D:145 |
| D-29 | payment handshake: two taps received/not received, no free text; "not received" is urgent watchdog not flag; receipt on another live record refused; payout pending until other answers, employer may post past window | O,Dr | PAY-033/034 | - | D:146 |
| D-30 | driving defaults: speeding over limit by >10 km/h for 10 s; no limit -> employer max default 100 km/h; flag margin 20 km/h; recall and precision >=80 % per harsh type; battery 5 pp per 8 h duty | Dr,O | DRIVE-001..005 | 10 km/h, 10 s, 100, 20, 80 %, 5 pp, 8 h | D:147 |
| D-31 | no loan interest in R1 | O | no interest/fee field | - | D:148 |
| D-32 | watchdog = deterministic rules + own baselines in Rust core; 3 tiers; 30-min grouping; no cloud AI | O | WATCH-001..005 | 30 min | D:149 |
| D-33 | find sampling high-priority only while open, max 15 min; session on or off duty; notification entire length | Dr | FIND-002/003 | 15 min | D:150 |
| D-34 | traffic relevance 2 km, default expiry 3 h, duplicates within 300 m/30 min shown once, city-only at record tier | S | TRAF-002/004 | 2 km, 3 h, 300 m, 30 min | D:151 |
| D-35 | one-tap call/WhatsApp both directions | B | PROF-004 | - | D:152 |
| D-36 | driving metrics not a score input in R1 | - | DRIVE-006/007 | - | D:153 |
| D-37 | new ids PAY-032..040, PROF, DRIVE, WATCH, TRAF, FIND | - | - | - | D:154 |
| D-38 | final payment = each period's net (PAY-038) and settlement at end of employment (PAY-039) | O | - | - | D:155 |
| D-39 | cash = outside-rail payout, no receipt; RL-20 amended | O | cash saves with no receipt | - | D:156 |
| D-40 | off-duty car use not added; tracking tied to duty | - | no off-duty fix | - | D:157 |
| D-41 | receipt hash on another live record refused; after void (reversal) may be reattached | O | PAY-032 | - | D:158 |
| D-42 | period statement "Confirmed"/"Not confirmed", no free text; "Not confirmed" daily-tier item | Dr,O | PAY-044 | - | D:159 |
| D-43 | fleet jam: edge below 40 % of usual speed for time bucket in reports from >=3 cars within 15 min; no identity | S | TRAF-005 | 40 %, 3 cars, 15 min | D:160 |
| D-44 | last-sync alert: phone unsynced 24 h including a scheduled duty day = daily item | O | WATCH-008 | 24 h | D:161 |
| D-45 | pay computes offline after 90-day move; phones keep balances/open items | B | PAY-038 | 90 d | D:162 |
| D-46 | find session only by employer, max 15 min, notification throughout, one find record; parked fix = best-accuracy fix of last stop's first 3 min | O,Dr | FIND-003/006 | 15 min, 3 min | D:163 |
| D-47 | polygon verdict three states like MOV-020 | Core | MOV-018 | - | D:164 |
| D-48 | invite code single use, valid 10 min, >=8 chars, refused after 5 wrong tries per invite; owner recovery by synced passkey or second device plus single-use recovery codes | O,Dr | PROF-008/009 | 10 min, 8 chars, 5 tries | D:165 |
| D-49 | driver emergency (WATCH-009): on duty only, one tap with kind, no text, latest fix, urgent to every owner, not a flag | Dr,O | WATCH-009 | - | D:166 |
| D-50 | "car moving outside duty" not added to urgent list | - | - | - | D:167 |
| Proposals | P-1,P-2 (UR-2,UR-3); P1 evidence photos (UR-4); PR-1 league later; X3-1 pause rejected (UR-7); GS-Prop-1 head to other phone (D-03); P-a dwell later; P-b BLE beacon later; P-c family trip share later; P-INT-1 rejected; P-INT-2 integrity level shown at hiring (INT-04); P2 contract states flags are evidence (PRV-024); P3 one face check per shift default, random re-checks off (FACE-01); X3-2 driver "seen" receipt on deduction notices (PAY-012 notice); X3-3 superseded by UR-20; WF-P1 note step rejected; WF-P2, WF-P3 later; WF-P4 = WF-38; AD-07 later; P08-1 = FUEL-038 | - | see rows | - | D:173-193 |

### 1c. LOCATION-PRESENCE (MOV)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| MOV-001 | Duty starts/stops only by driver's tap; record has fix, accuracy, isMock, BSSID, time | Dr | one record per tap; none without tap | - | D:215 |
| MOV-002 | No location off duty except find session; no locate-now | Dr | zero fixes off duty over a test day | - | D:216 |
| MOV-003 | Open duty at shift cap never auto-closed; sampler_state expired; flag | Dr,S | stays open, expired, one flag | cap default 14 h | D:217 |
| MOV-004, MOV-005 | persistent notification while on duty; location-type foreground service started in the tap's call | Dr | notification present/absent; no start without visible app | - | D:218-219 |
| MOV-006 | Moving on duty: HIGH priority 1 s requests; trail ~1 fix per 5 s; batching only when no live view | Dr | cadence | 1 s, 5 s | D:220 |
| MOV-007 | Stopped/waiting: BALANCED every 5 min (except find open) | Dr | cadence | 5 min | D:221 |
| MOV-008 | Moving/stopped via Activity Recognition Transition, 5-min stop timer, ~200 m exit | Dr | stop 5 min -> stopped; 200 m -> moving | 5 min, 200 m | D:222 |
| MOV-009 | Stop recorded within ~100 m for >=5 min or STILL past timer | Dr | 5 min writes one; 4 min none | 100 m, 5 min | D:223 |
| MOV-010 | Trip record: start, stop, waypoints, purpose, passengers, waiting time | Dr | six fields | - | D:224 |
| MOV-011 | Stop away from home on duty -> waiting | Dr | outside home waiting; inside not | - | D:225 |
| MOV-012 | Trip distance = matched edge lengths + haversine for unmatched (drop mock, >50 m acc, <10 m, >35 m/s segments; >=5 samples); share per method | Core | fixture sums | 50 m, 10 m, 35 m/s, 5 | D:226 |
| MOV-013 | Sampling gap >2x cadence -> partial distance and gap flag | Core | partial=true, one flag | 2x | D:227 |
| MOV-014 | One trip-state authority; trip not started twice online or offline | Dr | two starts -> one trip | - | D:228 |
| MOV-015 | Arrival time = first confirmed inside fix, never moved | Core | stable after later event | - | D:229 |
| MOV-016 | Leaving place on duty prompts trip start; entering home prompts return; debounce 1 h and 10 min; local notification | Dr | second within 1 h none | 1 h, 10 min | D:230 |
| MOV-017, MOV-024, MOV-047 | many named circular places; radius default 150 m; under 100 m refused | O | >=5 places; 99 m refused | 150 m, 100 m | D:231,238,261 |
| MOV-018 | Polygon places (holes), validated, three-state verdict | Core | self-intersecting refused; hole = outside | - | D:232 |
| MOV-019 | Places registered with OS geofencing only on duty; re-registered at duty start, reboot, data clear, GEOFENCE_NOT_AVAILABLE | Dr | none off duty; 4 re-register events | - | D:233 |
| MOV-020, INT-21 | Every OS geofence event confirmed with fresh HIGH fix; inside d+a<=r, outside d-a>r, else unknown; unknown if accuracy missing/<=0/>100 m/mock | Core | formula; same vectors every runtime | accuracy 100 m | D:234,290 |
| MOV-021, INT-22 | BSSID match promotes unknown to inside on crossings only; never demotes; never for mock | Core | - | - | D:235,291 |
| MOV-022 | Departure beyond max(1.5 r, r+40 m); repeat events debounced 3 min; 20 s re-check; contradicted crossing confirmed=false | Core | fixtures | 1.5r/r+40 m, 3 min, 20 s | D:236 |
| MOV-023 | Presence event time = confirming fix time | Core | delayed-alert fixture | - | D:237 |
| MOV-025 | Phone arrival check warns, never blocks | Dr | action completes | - | D:239 |
| MOV-026, MOV-042 | O places/edits places on map; today/month/day/trip views with provenance (machinery only) | O | data returned | - | D:240,256 |
| MOV-027 | Shift: start, end, weekday mask, grace (default 10 min), overnight or split | O | all fields returned | grace 10 min | D:241 |
| MOV-028 | Day class present (first place within grace) / late / no-show | S | fixtures | grace 10 min | D:242 |
| MOV-029 | Nothing tracked on rest day unless driver starts duty | Dr | zero fixes | - | D:243 |
| MOV-030 | Corrections are new events with reason | B | earlier unchanged | - | D:244 |
| MOV-031 | duty_intervals and sampler_state port EMS logic and tests | Core | ported tests pass | - | D:245 |
| MOV-032, MOV-033 | time outside home covered by trip not flagged away; coverage gaps/stale sampler/permission changes/contradicted crossings/shift cap/mock raise flags to employer, no driver explanation | S,O | one flag each | - | D:246-247 |
| MOV-034 | Duty badge neutral when offline/loading | Dr | neutral | - | D:248 |
| MOV-035 | O sees live position via relay only while on duty or find session | S | none after duty stops/session ends | - | D:249 |
| MOV-036 | Trail on phone 90 d then archive; phone drops day only after archive confirms hash | Dr,S | 91-day day leaves only after ack; byte-identical fetch | 90 d | D:250 |
| MOV-037 | Each ping stores captured_at and received_at, ordered by monotonic elapsed time | Dr,S | out-of-order delivered, read back ordered | - | D:251 |
| MOV-038, MOV-046 | Tiles self-hosted/bundled; no Google Maps cloud API | B | no third-party host in capture | - | D:252,260 |
| MOV-039, MOV-040, MOV-041 | Onboarding asks notifications, then foreground location (+activity recognition), battery exemption last, never blocks; re-offered on duty with per-vendor guidance; shift-start reminder; arrival prompts only on duty | Dr | refusal never blocks | - | D:253-255 |
| MOV-043 | Presence events arrive/depart with confirmed | Core | - | - | D:257 |
| MOV-044 | later: dwell rule | - | - | - | D:258 |
| MOV-045 | Late-syncing data marks the pay windows it touches | S | marker set | - | D:259 |
| MOV-048, MOV-049 | Offline place index (English/Urdu, reverse lookup, prefix search) works with network off; navigation via geo: URI/maps URL, no routing call, not offered without a maps app | Dr,O | - | - | D:262-263 |
| MOV-050 | later: turn-by-turn | - | - | - | D:264 |

### 1d. INTEGRITY (INT)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| INT-01 | Enrolment: hardware-attested EC P-256 key, single-use challenge, StrongBox else TEE | Dr,S | reused challenge rejected | >=16 random bytes | D:270 |
| INT-02, INT-03 | Off-phone attestation verifier; roots pinned per release; relay fetches revocation list per Cache-Control, shares daily; on fetch failure uses last or pinned list, records age | S,O | revoked fixture fails; stale list used | daily | D:271-272 |
| INT-04 | Each key one level L-hardware/L-unlocked/L-software/L-none; flag shows level at the time; employer sees level at enrolment | O | - | - | D:273 |
| INT-05 | out: per-shift key | - | - | - | D:274 |
| INT-06 | Every record signed + previous hash; signed Merkle head per shift and per day | Dr | tamper breaks verification | per shift, per day | D:275 |
| INT-07 | Heads pushed to employer and relay; witness accepts only with consistency proof; failed proof = hard flag | S,O | invalid proof refused | - | D:276 |
| INT-08..INT-11 | time fields (elapsedRealtime+boot id, wall time, GNSS, anchor ref); relay signs time anchors over head hash at shift start/end/whenever online; reboot/GNSS discontinuity -> time-gap event, unanchored segment marked device-claimed; raw signals per fix, no on-phone verdict | Dr,S | simulated reboot writes time-gap event | - | D:277-280 |
| INT-12, INT-32, INT-33 | One flag engine (employer app + relay), same grades on same fixtures; phone makes no flag; every mock fix flags (hard on L-hardware, soft otherwise), never blocks | O,S | identical flags both places | - | D:281,301,302 |
| INT-13 | Evidence package per flag, verifiable offline, sent to driver on deduction | O,Dr | verifies offline | - | D:282 |
| INT-14 | Release v2+v3 APK signing; verifier pins cert SHA-256 | S | other digest fails | - | D:283 |
| INT-15 | Root/hook/emulator checks only soft signals | Dr | soft, no hard flag | - | D:284 |
| INT-16 | Re-enrolment: new chain linked to old last witnessed head, new-device-chain event; only after owner approval (PROF-010) | O,Dr | - | - | D:285 |
| INT-17 | No ID attestation/uniqueId/fingerprinting beyond INT-11 | Dr | - | - | D:286 |
| INT-18,19,20,30 | later: car hardware signer, 2nd anchor operator, OSNMA, accelerometer cross-check | - | - | - | D:287-289,299 |
| INT-23, INT-24 | accuracy >100 m, 0, or straddling edge cannot claim inside; no integrity check blocks field action | Core | - | 100 m | D:292-293 |
| INT-25..INT-29 | passive crossings logged without punch; clock-trust windows and >=120 s drift flag vs anchor; mock fix -> unknown and excluded from fuel path-sum; gaps = no_data, stale sampler visible; records never edited, corrections new signed events | Core | 120 s drift flagged; edit refused | 120 s | D:294-298 |
| INT-31 | per-day evidence query returns records, verdicts, mock flags, crossings, corrections | O,Dr | five lists | - | D:300 |

### 1e. FUEL-MILEAGE (FUEL)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| FUEL-001, 002 | Fuel event: litres, amount, type, full flag, odometer photo, pump photo; in-app camera only, hashed; elapsed-realtime, location, accuracy, mock flag | Dr | gallery import refused | - | D:308-309 |
| FUEL-003 | Odometer reading at shift start/end/each fuel event; lower reading refused | Dr | - | - | D:310 |
| FUEL-004, FUEL-026, FUEL-027 | vehicle profile (tank, fuel type, rated economy, photos); several vehicles per household, driver assignment, per-vehicle fences; own odometer/service/baseline history | O | two vehicles independent | - | D:311,333-334 |
| FUEL-005, FUEL-006 | phone trip distance with accuracy gate, Doppler stationary gate, ordering, uncertainty band; odometer vs GPS mismatch flags | Core | outside band flagged | - | D:312-313 |
| FUEL-007, FUEL-008, FUEL-010, FUEL-011 | baseline from full-to-full (median, MAD) stratified by urban share/season; fuel gap only between full fills; modified z >3.5 + CUSUM; flags reach employer with confirm from first interval, "baseline provisional" until ~5 intervals | Core,O | z>3.5 flagged; <5 intervals provisional | 3.5, 5 | D:314-315,317-318 |
| FUEL-009, FUEL-038 | D6 rule flags (8 conditions); station check uses employer-marked station places; skipped if none | Core | each fixture raises its flag | 8 conditions | D:316,345 |
| FUEL-012..014 | immutable evidence bundle in English and Urdu; employer confirm-to-deduct writes deduction entry; driver notified with full bundle, no reply path | O,Dr | no entry without confirmation | - | D:319-321 |
| FUEL-015 | Employer odometer spot-check photo | O | kind = employer spot check | - | D:322 |
| FUEL-016, FUEL-017 | fuel log hash-chained, replicated to employer; nothing purged: 90 d on phone then server; phone drops photo only after server confirms hash | Dr,S | 91-day event fetched intact | 90 d | D:323-324 |
| FUEL-018 | Price check from official notified list, no third-party API | S | no price API in capture | - | D:325 |
| FUEL-019 | Map matching on phone (HMM/Viterbi) offline; labels matched/interpolated/unmatched; >=95 % of matched fixes on true edge | Dr | network off works | 95 % | D:326 |
| FUEL-023, FUEL-024, FUEL-025 | in-house distance; path-sum needs 5 trusted samples, excludes mock, >50 m, <10 m, >35 m/s; sampler whole shift (no 4-h cap) | Core | 10 h shift sampled | 5, 50 m, 10 m, 35 m/s | D:330-332 |
| FUEL-028, FUEL-029 | photo counts only after stored bytes verified; offline fuel entry pending, counted in balance until sync, identical pending raises duplicate warning | Dr | - | - | D:335-336 |
| FUEL-034 | Photos upload under hash to our storage; hash-verified | Dr,S | no third-party storage host | - | D:341 |
| FUEL-020,021,022,030,031,032,035 later; FUEL-033,036,037 out | - | - | - | - | D:327-329,337-340,342-344 |

### 1f. FACE-CHECKS (FACE, LT)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| FACE-01, FACE-20, FACE-21 | employer sets mode per driver (off/selfie/on-device match), schedule, evidence photos; missing selfies listed; `no selfie` flag + 14-day report computed by employer phone and server from signed check records | O,S | mode off runs nothing | 14 days | D:351,370,371 |
| FACE-02, FACE-03 | separate recorded consent; withdrawal deletes template, moves to manual check-in; enrolment needs employer one-time code in person, quality gates, 3-5 captures, "failure to enrol" after 3 failed transactions | Dr,O | - | 3-5 captures, 3 | D:352-353 |
| FACE-04..FACE-07 | on-device BlazeFace + Face Landmarker LiteRT CPU, no ML Kit/GPU; 1:1 MobileFaceNet-class <=5 MB, FMR<=1:10,000, FRR<=5 %; liveness = random 2-3 landmark-action + passive PAD both; template encrypted with Keystore, never leaves phone or backup | Dr | no face data in capture | 5 MB, 1:10,000, 5 % | D:354-357 |
| FACE-08 | transaction <=3 attempts within 30 s; window <=5 attempts; then lock, employer gets "face check could not verify" with attempt log | Dr,O | 6th attempt refused | 3/30 s/5 | D:358 |
| FACE-09, FACE-10 | employer manual presence confirmation "verified by employer"; failed check = flag with confirm option | O | - | - | D:359-360 |
| FACE-11 | local check record (8 fields, no template/frame) 90 d then server | Dr,S | - | 90 d | D:361 |
| FACE-12 | evidence photo one low-res frame for flagged check where enabled; deleted 30 d after flag closes | Dr,S | deleted at 30 d | 30 d | D:362 |
| FACE-13..FACE-16 | frames only from camera pipeline, nonce, root/emulator/virtual-camera flags not blocks; model <=~15 MB, decision <1 s on reference low-cost phone; launch calibration FRR <6 % per group; model version on records, model change needs re-enrolment | Dr | latency measured vs 1 s | 15 MB, 1 s, 6 % | D:363-366 |
| FACE-17,18,19 later; LT-1,LT-2,LT-3 later (selfie upload pipeline details, 5 MiB, 24 h grace) | - | - | - | 5 MiB, 24 h | D:367-369,372-374 |

### 1g. WORKFLOW (WF)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| WF-01, WF-02, WF-03 | append-only events; device-made unique id, replay changes nothing; each event has device time, monotonic offset, author, version, location where required | B | same event twice -> same state | - | D:380-382 |
| WF-04, WF-05 | correction = new event with required reason; duty rule sets versioned with valid_from, edit never changes earlier days | B | - | - | D:383-384 |
| WF-06..WF-12 | rule set (7-day mask, segments, overnight, grace, time zone id, fixed workweek start); hours attributed to day planned segment starts; forgotten end never auto-punched (open_duty, computed to planned end); classify_day pure function; waiting time counts unless rule off; Punjab preset 8 h/day, 48 h/week, max 56 h; minutes, no rounding | Core | fixtures per class; 1 h waiting adds 1 h | 8/48/56 | D:385-391 |
| WF-13, WF-14 | flags over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty never block; employer approves hours per period, later correction new revision | O | 8 flags; revision n+1 | - | D:392-393 |
| WF-15..WF-27 | leave request/approval suppresses duty-bound instances; checklist templates (check, choice, number, photo, place, time); published version immutable; six starter templates; 5 pause points or schedule; recurrence forms DAILY/WEEKLY/MONTHLY/INTERVAL/COUNT/UNTIL with exceptions, local time + zone id; instances ahead default 7 days and reach driver before window; forbidden transitions refused on device and merge; done_with_gaps never blocks; wizard resumes after process death, forward only, replay never overwrites; photo step needs bytes+hash; min photo count, camera only; one shared constants table | Dr,O | forced process kill resumes; replay cannot overwrite | horizon 7 d | D:394-406 |
| WF-28 | Errand states requested, accepted, en_route, at_place, waiting, done/abandoned/cancelled; wait/abandon reason from fixed list | Dr | no reason refused | - | D:407 |
| WF-29 | No free text or voice from driver as explanation | Dr | no such field | - | D:408 |
| WF-30, WF-31 | duty day closable offline with pending evidence listed; evidence-gap report for items pending >N days after close (default 2) to both | B | 3 d appears, 1 d not | N=2 d | D:409-410 |
| WF-32 | evidence cited by a flag cannot be deleted (except face-check photos, 30 d) | B | - | 30 d | D:411 |
| WF-33 | each flag reaches employer with evidence + confirm prompt; on confirmation driver gets evidence and generated plain explanation (EN/UR) | O,Dr | no deduction until confirm | - | D:412 |
| WF-34, WF-35 | daily "needs attention" digest; hand-over of approved hours, classifications, flags to pay | O | digest = open flags of day | - | D:413-414 |
| WF-38, WF-39 | employer waiver with reason excludes from flags; driver-added items pending_review until approval; duplicates merged by merged_into event | O | - | - | D:417-418 |
| WF-36, WF-37 | later | - | - | - | D:415-416 |

### 1h. PAY-LEDGER (PAY, G-rows pay)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| PAY-001..PAY-006 | double-entry typed accounts, atomic, sum zero; balances derived; posted entries never edited (reversal keeps date); unsigned 64-bit paisa, remainder to last part; client-made 128-bit time-based ids (replay -> exists, same id different fields = fault, new id after failure); replicated on employer devices + driver phone, merge by union of ids | B | split 100/3 = 33,33,34; replay returns exists | - | D:424-429 |
| PAY-007 | one designated posting device per household enforces no-overdraft, resolve-once, period close; others only propose | B | non-posting cannot post | - | D:430 |
| PAY-008 | pay run per period, idempotent per household+period, revisions | O,S | run twice -> one run | - | D:431 |
| PAY-009, PAY-010, PAY-011 | release reserves net as pending payable then paid/partly paid/voided/held (max age -> flag); floor before first deduction; advances with limit formula, linked transfer | O | deduction with no floor does not post | - | D:432-434 |
| PAY-012, PAY-013 | flag -> proposed deduction, posts only on employer confirmation, id derived from flag id (second confirm posts nothing); withdrawal posts reversal, delivered at driver's next sync | O,Dr | - | - | D:435-436 |
| PAY-014, PAY-015 | expense float, approval, out-of-pocket reimbursed next run; rewards booked employer expense | O | - | - | D:437-438 |
| PAY-017 | PaymentRail port forwards idempotency key; failure leaves no money row | S | retry with same key no double pay | - | D:440 |
| PAY-019..PAY-021 | book checks (balance, age of clearing items, completeness); each transaction signed by originating device key; 90 d on phones then server; projections so pay computes offline | B,S | offline figure equals online | 90 d | D:442-444 |
| PAY-025..PAY-029 | archive without auto deletion; SHA-256(version,payload,prev) chain, gapless sequence; verify under posting device daily; weekly/monthly comparison with kept head; head anchored to non-posting phone and relay with consistency proof | S | cut chain detected | daily, weekly, monthly | D:448-452 |
| PAY-031 | pay run snapshots rates | O | - | - | D:454 |
| PAY-032 | every outside-app money movement one payment record; bank/Raast/wallet need receipt (SHA-256); cash none; hash on another live record refused | O | - | - | D:455 |
| PAY-033, PAY-034 | payout to driver pending until "Received"; employer repayments post at once; "Not received" = urgent watchdog item; no answer past window (default 72 h) = daily item + daily reminder; employer may post without ack | O,Dr | fixture at 73 h | 72 h | D:456-457 |
| PAY-035..PAY-037 | advances/loans book; loan plan (instalment amount or count, first period), last takes remainder; plan changes versioned, closed periods unchanged, early repayment recomputes | O,Dr | Rs 50,000/6 -> 5x8,333.33 + 8,333.35; Rs 40,000/4 with 15,000 early -> 10,000/10,000/5,000/0 | - | D:458-460 |
| PAY-038 | pay run pure function (gross - advance recovery - instalments - confirmed deductions - amounts paid; floor order); phone recomputes and records mismatch; "pay so far" preview | Core | Rs 40,000/3,000/5,000/2,000 floor 0 -> 30,000; floor 35,000 -> 35,000 | - | D:461 |
| PAY-039 | final settlement; negative result = receivable | O | Rs 30,000 day 20 -> 20,000; Rs 12,000 loan -> 8,000 | 30-day month | D:462 |
| PAY-041..PAY-044 | allocation lines (unallocated credit carried forward); daily expected-item check; pay instructions with reference code, step-up for detail change; one-tap statement Confirmed/Not confirmed | O,Dr | Rs 50,000 payout, 40,000 allocated -> 10,000 credit | - | D:464-467 |
| PAY-016,018,022,023,024,030,040,045,046 | later | - | - | - | D:439,441,445-447,453,463,468-469 |
| G-01..G-02, G-04..G-14, G-16..G-18, G-20, G-23..G-25, G-39..G-41, G-52 | EMS gap rows R1: pay week/cut time in household zone (G-01); flags in pay data (G-02); one file per period, revisions (G-04); late-sync audit >24 h (G-05); kinds/signs, amount>0 (G-06); occurred_on vs created_at (G-07); mandatory note (G-08); void reason <=512 chars, double void no-op (G-09); balance one function (G-10); advance available = max(0,min(balance, accrued x bps/10000, cap)), cooldown, policy off (G-11,12,13); exactly-once disbursement (G-14); per-household lock (G-16); hash chain genesis 64 zeros (G-17,18,20); trust window (G-23); rate snapshot (G-24); one rounding rule (G-25); one flag function (G-39); phone arrival gate warns (G-40); stable outbox ids, repeat tap last-write-wins (G-41); PAY-008/009/010/012 (G-52) | B,S | see D | 24 h, 512 chars, 250 m (G-40) | D:542-575 |
| G-03, G-38, G-42, G-43, G-44 | not ported / later / out | - | - | - | D:544,565,569-571 |
| G-21, G-36, G-45, G-48, G-49 | architecture-owned: no recompute chain after migration; constant-time compare, non-ASCII returns failure; late payment accepted and flagged never rejected; server in users' region; jobs single-replica, idempotent, failing job does not stop others | S | D:560,564,572,573,574 | - | D:560,564,572-574 |

### 1i. REWARDS (RWD)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| RWD-01, RWD-02 | weekly score from on-time attendance, trips with trail, reconciled fuel/expense, flag-free days per scheduled day; baseline = mean of best 8 of last 20 weeks, provisional if <20 | Core | 20 weeks vs 19 | 8 of 20 | D:475-476 |
| RWD-03..RWD-05 | goal exists only with employer number + driver acceptance stored with time; progress from day 1; streak counts scheduled work days, off/leave/holiday neither count nor break, monthly freeze automatic | Dr,O | - | monthly freeze | D:477-479 |
| RWD-06 | reward = pending ledger entry, payable after week close + flag-review window, cancelled by confirmed flag in window | O | - | - | D:480 |
| RWD-07..RWD-10 | budget, cap, rules stored before period; paid in run or at once as recorded payouts, step-up for payout detail change; notification set fixed, generated on device, never names another driver; employer queries only own driver | O | late rule not applied | - | D:481-484 |
| RWD-18..RWD-22 | records 90 d on phone then server; rules readable by driver; daily earned/owed (gross and net apart, day boundary follows shift in local time, silence on zero day); goal reward proposal, employer approval writes money; thresholds reachable in ~3-5 weeks | Dr,O | zero-activity day no notice | 90 d, 3-5 weeks | D:492-496 |
| RWD-11..RWD-17, RWD-23, RWD-24 | later (league, rolling window, push on increase) | - | - | - | D:485-491,497-498 |

### 1j. PRIVACY (PRV)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| PRV-001, PRV-002 | household isolated with own keys; roles employer / delegate (named record types) / driver (own data) | S | A's key cannot read B | 3 roles | D:504-505 |
| PRV-004, PRV-005, PRV-006 | versioned hashed notice EN/UR before each permission; consent log append-only hash-chained on both phones; withdrawal flags employer, effective at next duty end, next duty refused until consent | Dr,O | - | - | D:507-509 |
| PRV-007, PRV-008 | location only between shift start/end (or find); persistent notification, no hidden mode | Dr | - | - | D:510-511 |
| PRV-010, PRV-011, PRV-012, PRV-014 | no analytics/ads SDK; deduction only on explicit confirmation; flags never act alone; face matching on device with separate consent and fallback | B | - | - | D:513-517 |
| PRV-017..PRV-019 | driver self-export JSON/CSV/summary without approval; employer export household only; breach procedure notifies within 72 h with record | B | simulated breach | 72 h | D:520-522 |
| PRV-021, PRV-024, PRV-025, PRV-027, PRV-029 | Play package of five items; contract record with monitoring clause before duty start; driver under 18 refused or limited; household archive readable by roles; consent replay never re-grants | B,S | replayed old "given" leaves withdrawn | under 18 | D:524,527-528,530,532 |
| PRV-003,009,015,016,020,022,023,030,031 out; PRV-013,026,028 later | - | - | - | - | D:506,512,516,518-519,523,525-526,529,531,533-534 |

### 1k. DRIVER-PROFILE, DRIVING, WATCHDOG, TRAFFIC, FIND (P37 rows)
| id | statement | actors | testable condition | constants | line |
|---|---|---|---|---|---|
| PROF-001 | join request carries driver photo, NIC number (13 digits) with front/back photos, licence number + expiry + photos, selfie; app camera only | Dr | missing item refused | NIC 13 digits | D:583 |
| PROF-002 | employer accepts/declines; before acceptance driver cannot start duty for that household; profile change = new version | O,Dr | version 2, v1 unchanged | - | D:584 |
| PROF-003 | licence expiry: daily item 30 d before, urgent on the day; expired licence submitted and shown expired | O | - | 30 d | D:585 |
| PROF-004 | one-tap call / WhatsApp via phone's own apps; no product traffic; no contacts/call-log permission | B | WhatsApp not offered if not installed | - | D:586 |
| PROF-007 | one Android app, role picked at sign-up, other role's functions unreachable; iPhone employer app separate | B | owner-only commands refused in driver install | - | D:589 |
| PROF-008 | owner passkey sign-up via credential manager; no SMS; recovery by synced passkey or second device + single-use recovery codes | O | code works once | - | D:590 |
| PROF-009 | driver joins by invite code/QR shown in person (single use, valid 10 min, >=8 chars, refused after 5 wrong tries); enrols key and opens join request | Dr,O | used/10 min old/6th wrong try refused | 10 min, 8, 5 | D:591 |
| PROF-010 | new driver phone only by owner's in-person approval (signed record adds key, old key revoked, both notified, chain linked INT-16) | O,Dr | records refused before approval, old key refused after | - | D:592 |
| PROF-005,006,011 | later | - | - | - | D:587,588,593 |
| DRIVE-001 | on duty and moving: speeding, harsh accel/braking/cornering events with trip, time, place, peak, duration | Dr | recall and precision >=80 % per type | 80 % | D:599 |
| DRIVE-002 | speeding = over limit by >tolerance (default 10 km/h) for >=10 s; limit posted/inferred else employer max (default 100); labelled | Dr | 60 limit: 75 for 12 s=1 event, 68 for 60 s none, 75 for 8 s none; 115 for 12 s no limit = 1 | 10, 10 s, 100 | D:600 |
| DRIVE-003, DRIVE-004 | per trip/week metrics beside previous 4 weeks; flag when >margin (default 20 km/h) or severe harsh; others metric only | O | 25 over = flag; 15 over none | 4 weeks, 20 km/h | D:601-602 |
| DRIVE-005 | capture only on duty while moving; battery extra use measured against 5 pp over 8-h duty on reference phone | Dr | no sensor read off duty or stopped | 5 pp, 8 h | D:603 |
| DRIVE-007 | weekly driving score 0-100 beside previous 4 weeks; not input to pay/reward/goals | O | - | 0-100 | D:605 |
| DRIVE-006, DRIVE-008 | later | - | - | - | D:604,606 |
| WATCH-001 | three tiers urgent (push), daily (digest), record (in app); every flag in flag list | O | - | - | D:612 |
| WATCH-002 | default urgent list (no duty start by shift+grace; hard integrity flag; failed face check; driving flag except inferred-limit speeding; no location >15 min on duty; duty past shift cap; "not received"; licence expiring that day; traffic affecting trip in progress or pickup within 2 h; driver emergency); employer can move kinds | O | - | 15 min, 2 h | D:613 |
| WATCH-003 | urgent items of one kind per driver within 30 min grouped into first push with count | O | 5 within 20 min = one push; 6th at 31 min = second | 30 min | D:614 |
| WATCH-004 | daily notice (not a flag) when day's distance >1.5x median of same weekday over last 4 weeks, or duty start/end >1 h outside shift window | O | 61 km vs 40 notice; 59 none; <4 past weekdays none | 1.5x, 4 weeks, 1 h | D:615 |
| WATCH-005, WATCH-006 | deterministic, in Rust core; each item stores kind, tier, employer action; urgent item reaches phone within 2 min of record reaching relay (95th percentile measured) while online | O,S | p95 < 2 min | 2 min | D:616-617 |
| WATCH-008 | each driver phone's last sync time; >24 h including scheduled duty day = daily item | O | 25 h over duty day = item; over rest day none | 24 h | D:619 |
| WATCH-009 | on-duty emergency one tap with kind (accident/breakdown/other), signed event with latest fix, urgent to every owner, not a flag | Dr,O | not offered off duty | - | D:620 |
| WATCH-007 | later | - | - | - | D:618 |
| TRAF-001 | server collects public traffic news; expiry 3 h after time when none; apps call no traffic service | S | - | 3 h | D:626 |
| TRAF-002 | item reaches household if within 2 km of relevant place or on recent matched-trip corridor; city-only at record tier | S | 1.5 km yes, >2 km no | 2 km | D:627 |
| TRAF-003, TRAF-004 | owner alert from owner's side, urgent for trip in progress or pickup within 2 h else daily; expired items not delivered; duplicate within 300 m/30 min shown once | O,Dr | 90 min urgent, 5 h daily | 2 h, 300 m, 30 min | D:628-629 |
| TRAF-005 | phones upload per-edge speed summaries; jam when <40 % of usual speed from >=3 cars within 15 min; no identity | Dr,S | 3 cars at 35 % = jam; 2 cars or 45 % none | 40 %, 3, 15 min | D:630 |
| FIND-001 | owner open find my driver on or off duty: direction and distance range (distance +/- sum of accuracy radii), live | O | distance within 1 m, bearing within 1 deg; updates at least every 5 s | 1 m, 1 deg, 5 s | D:636 |
| FIND-002, FIND-003 | while open: HIGH priority ~5 s, batching off, on/off duty, stops on close or after 15 min; only employer starts; notification on driver phone throughout; fixes stored as one find record | O,Dr | none after close/15 min; driver cannot start one | 5 s, 15 min | D:637-638 |
| FIND-004 | direction from phones' own location and compass; employer location permission first asked at first find | O | no third-party host | - | D:639 |
| FIND-005 | within ~50 m or overlapping accuracy radii -> "close" with parked fix and call/WhatsApp; parked fix used when live accuracy worse; low-accuracy notice >30 m | O | 40 m pair -> close | 50 m, 30 m | D:640 |
| FIND-006 | parked fix = best-accuracy fix of last stop's first 3 minutes; optional one-tap photo | Dr | 25/6/40 m -> 6 m | 3 min | D:641 |

## 2. State machines and lifecycles stated in the file
- Duty: off -> on only by driver tap (MOV-001, D:215); open at shift cap -> stays open, sampler_state expired + flag (MOV-003, D:217); forgotten end -> computed to planned end, open_duty flag (WF-08, D:387). Stop timer: moving -> stopped after 5 min/within 100 m; stopped -> moving at ~200 m (MOV-008/009, D:222-223); stopped away from home -> waiting (MOV-011, D:225). Consent withdrawal: takes effect at next duty end, then duty cannot start until consent (PRV-006, D:509).
- Trip: one trip-state authority, no double start (MOV-014, D:228); arrival fixed at first confirmed inside verdict (MOV-015, D:229); start/return prompts debounced (MOV-016, D:230).
- Geofence verdict: inside / outside / unknown; BSSID promotes unknown to inside on crossings only (MOV-020/021, D:234-235); crossing confirmed true/false (MOV-022, D:236). Presence day: present / late / no-show (MOV-028, D:242). Day class: rest, holiday, leave, absent, half, present (+late, order_violation) (WF-09, D:388).
- Errand: requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled (WF-28, D:407). Checklist instance: done_with_gaps, waived, pending_review, merged_into (WF-23/38/39, D:402,417-418); transition table, forbidden transitions refused (WF-22, D:401).
- Flag: raised -> reaches employer -> confirmed by employer -> deduction posts (PAY-012, D:435); status confirmed (D-24, D:141); flag closes -> face evidence photo deleted after 30 d (FACE-12, D:362); hard vs soft grade (INT-12/33, D:281,302).
- Payment record: pending (until answered) -> posted / posted without acknowledgement / voided (PAY-033/034, D:456-457); answer "Received"/"Not received" (driver), "Handed over"/"Not received" (employer for driver repayment or float return) (D:456); employer-recorded repayment from driver posts at once (D:456); no answer past 72 h -> daily item, reminder daily (D:457). Release: pending payable -> paid / partly paid / voided / held with max age (PAY-009, D:432). Statement: sent -> Confirmed / Not confirmed (PAY-044, D:467). Pay run: numbered revisions, idempotent per household+period (PAY-008, D:431); hours record revision n+1 after approval (WF-14, D:393). Loan plan: versions with reason, effective from period (PAY-037, D:460). Employment end -> final settlement; negative -> receivable (PAY-039, D:462).
- Reward: pending ledger entry -> payable after week close + flag window -> cancelled by confirmed flag (RWD-06, D:480); goal exists only after acceptance (RWD-03, D:477).
- Sync/offline: pending fuel entry counted in balance until sync (FUEL-029, D:336); photo dropped from phone only after server hash ack (FUEL-017, MOV-036, D:250,324); heads need valid consistency proof (INT-07, D:276, PAY-029, D:452).
- Sign-up/join/auth: owner passkey sign-up (PROF-008, D:590); driver invite code/QR single use 10 min, 5 tries, enrols key, opens join request (PROF-009, D:591); employer accepts/declines profile (PROF-002, D:584); new phone: owner approval record, old key revoked (PROF-010, D:592); INT-16 new-device chain (D:285); attestation level L-hardware/L-unlocked/L-software/L-none per key (INT-04, D:273); enrolment challenge single-use >=16 bytes (INT-01, D:270).
- Notifications: tiers urgent/daily/record, 30-min grouping, employer moves kinds (WATCH-001..003, D:612-614); item stores kind, tier, action (opened, dismissed, deduction confirmed) (WATCH-005, D:616).
- Face check: attempts 3 per transaction within 30 s, 5 per window, then lock + flag (FACE-08, D:358); enrolment 3 failed transactions = failure to enrol (FACE-03, D:353).
- Find session: opened only by employer, stops on close or 15 min (FIND-002/003, D:637-638).

## 3. Households with more than one driver, driver serving more than one household, roles
- One household with several vehicles and assignment: "several vehicles per household, the driver-to-vehicle assignment" (FUEL-026, D:333); "Two vehicles with different drivers and parking fences" (D:333).
- Roles: employer (all household records), delegate (only named record types), driver (own data) (PRV-002, D:505); "to every owner of the household" (WATCH-009, D:620, D:166), i.e. several owners per household; "the employer's phones" plural (PAY-006, D:429; PROF-002, D:584); "The owner sees, for each driver phone" (WATCH-008, D:619); "weekly ... per driver" (DRIVE-007, D:605); "Each driver has an advances-and-loans book" (PAY-035, D:458); face-check mode per driver (FACE-01, D:351).
- One designated posting device per household; one writer per household ledger (PAY-007, D:430; G-16, D:556); one pay file per household+period (PAY-008, D:431).
- Driver identity independent of household kept for later (PROF-006, D:588); league identity same (UR-6, D:66). A driver joining a household by invite (PROF-009, D:591) and "Before acceptance the driver cannot start duty for that household" (PROF-002, D:584) imply per-household acceptance; no row states a driver in two households simultaneously.
- Household isolation: "no read crosses households" (PRV-001, D:504); archive "by no other household" (PRV-027, D:530); employer export "no other household's" (PRV-018, D:521); employer queries "only their own driver" (RWD-10, D:484); fleet jam items carry no household/driver/car identity (TRAF-005, D:630; D-43, D:160).
- Exactly-one assumptions: "A driver" per phone and "One key per device" (OA-12, D:110); single driver app install role (PROF-007, D:589); "The driver's own phone only" (A3, D:41); "One Android app" per user picking one role (OA-1, D:99).
- Rules per driver stated: "the driver's own average of the previous 4 weeks" (DRIVE-003, D:601); "grouped ... of one kind about one driver" (WATCH-003, D:614); leave and rest per driver (WF-15). File states no rule for a vehicle shared by two drivers, nor for two drivers' duty overlapping.

## 4. Offline, conflicts, retries, idempotency, clocks, GPS, battery, low-end phones
- Offline: trip start idempotent online and offline (MOV-014, D:228); duty badge neutral offline (MOV-034, D:248); day closed offline lists pending evidence (WF-30, D:409); evidence-gap report >2 d (WF-31, D:410); pay computes offline after 90-day move (PAY-021, D:444; D-45, D:162); fuel entry pending counted until sync (FUEL-029, D:336); offline map matching and place index with network off (FUEL-019, D:326; MOV-048, D:262); face check/match/liveness on device (FACE-04, D:354); WORKFLOW instances reach driver before window opens, horizon 7 d (WF-21, D:400); offline-queued punch replays ungated (G-40, D:567); "provenance" (MOV-042). Employer verification of an evidence package offline (INT-13, D:282); QR confirmation between two offline phones later (PAY-046, D:469).
- Conflicts/merge: replicas merge by union of ids (PAY-006, D:429); forbidden transition refused "on the device and on merge" (WF-22, D:401); replayed step never overwrites later answer (WF-24, D:403); consent ordering guard (PRV-029, D:532); G-41 repeated tap last-write-wins (D:568); duplicates by merged_into (WF-39, D:418); one writer serialises money decisions (G-16, D:556).
- Retries/idempotency: WF-02 (D:381); PAY-005 ids (D:428); PAY-012 id from flag id (D:435); PAY-017 key (D:440); G-14 exactly-once (D:555); G-49 jobs idempotent, single replica (D:574); PAY-008 (D:431); G-45 late payment accepted and flagged (D:572); late-sync marks pay windows (MOV-045, D:259; G-05, D:546).
- Clocks/time zones: elapsedRealtime + boot id, wall time as data, GNSS time, anchor ref (INT-08, D:277); relay time anchors (INT-09, D:278); reboot time-gap events (INT-10, D:279); >=120 s drift flag (INT-26, D:295); captured_at/received_at, monotonic order (MOV-037, D:251); presence event time = confirming fix (MOV-023, D:237); rule sets carry time zone id (WF-06, D:385); schedules local time + zone id (WF-20, D:399); pay week cut time in household zone (G-01, D:542); day boundary follows shift in local time (RWD-20, D:494); every job trigger carries household zone (G-49, D:574); UTC 6-digit micros in hash (G-17, D:557); PAY-005 time-based ids.
- GPS/location: HIGH 1 s moving / BALANCED 5 min stopped (MOV-006/007, D:220-221); mock fix handling (INT-33, D:302; INT-27, D:296); accuracy limits 100 m / 50 m (MOV-020, MOV-012); coverage gap 2x cadence (MOV-013, D:227); find session ~5 s (FIND-002, D:637); verdict three-state with accuracy (D-47, D:164); low-accuracy notice >30 m (FIND-005, D:640); no tile requests off-device (MOV-038, D:252).
- Battery/background: location-type foreground service started from tap while app visible (MOV-005, D:219); persistent notification (MOV-004, D:218); battery exemption asked last, re-offered with per-vendor guidance (MOV-039/040, D:253-254); batching only when no live view (MOV-006, D:220); re-registration of geofences after reboot/data clear (MOV-019, D:233); DRIVE-005 5 pp per 8-h duty day (D:603); D-33 battery X2 (D:150).
- Phone requirements/low-end: reference low-cost phone: FACE-14 decision <1 s, model <=~15 MB (D:364); DRIVE-001 reference drive set on reference low-cost phones, mounted and loose (D:599); DRIVE-005 (D:603); FACE-04 single-threaded LiteRT CPU, no GPU (D:354); FIND-001 reference phones update every 5 s (D:636); hardware attestation StrongBox else TEE (INT-01, D:270); Android only for driver (A2, D:40); device attestation and level (INT-04, D:273); "10,000 to 30,000 users" (A7, D:45); WATCH-006 field-test measured delay (D:617).

## 5. Out of scope, parked, deferred
- Out (16): INT-05 (D:274); FUEL-033, 036, 037 (D:340,343,344); PRV-003, 009, 015, 016, 020, 022, 023, 030, 031 (D:506,512,518,519,523,525,526,533,534); G-42, G-43, G-44 (D:569-571); G-03 not ported (D:544).
- Later (49): MOV-044, 050; INT-18, 19, 20, 30; FUEL-020, 021, 022, 030, 031, 032, 035; FACE-17, 18, 19, LT-1..3; WF-36, 37; PAY-016, 018, 022, 023, 024, 030, 040, 045, 046; RWD-11..17, 23, 24; PRV-013, 026, 028; G-38; PROF-005, 006, 011; DRIVE-006, 008; WATCH-007 (rows per §1).
- Non-goals R1 (D:695-715): no UI design, three-things-per-page rule parked (D:195, 695); no in-car device; app holds no money (no wallet book, custody, reconciliation); no league; no driver explanation/reply/note/voice; no automatic deduction; no third-party cloud API; no pause on duty; no mic/screen/messages/contacts access; no OCR/OSNMA/second anchor/model certification/screen-light challenge; no payment gateway, no QR confirmation offline; no in-app call/chat; no turn-by-turn; no SMS sign-in; no professional network; no learned/cloud-AI watchdog; no NIC/licence check against NADRA; no car tracking off duty (carried as OPEN-RISKS P37-13); no per-km auto fuel/tank model; no statutory deductions, multi-currency, other countries' presets; no customer billing.
- Unsettled: "none" (D:669). No open question (D:1159). Open risks live in OPEN-RISKS.md, not read (D:13).
- Other statements: FACE-15 launch calibration on "launch-population crew" is before launch (D:365); FACE-14, DRIVE-005, WATCH-006 are targets measured in a field test, not pass/fail (D:364,603,617).

DONE 2026-12-10 03:27

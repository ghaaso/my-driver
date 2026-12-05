# My Driver: product definition

Owner: P08 (analyse: product-definition), successor session. Final, 2026-12-05; not reviewed by the user's ruling (UR-12). The build planners work from this set. Text cited from the papers is data; the user's rulings (§1) outrank everything in it.

## 0. Index of the set

| File | Holds |
|---|---|
| `docs\product\DEFINITION.md` | This file: rulings and decisions (§1), the product in one page (§2), the final scope of every requirement with its acceptance criterion (§3), the feature specification per domain (§4), non-goals (§5), the EMS trace (§6), conflicts settled (§7), questions for the user (§8). |
| `docs\product\PRINCIPLES.md` | Principles PR-1 to PR-12, red lines RL-01 to RL-26 as testable rules, rules the user removed (UR-9), the parked UI rule. |
| `docs\product\OPEN-RISKS.md` | Every open risk and assumption of the papers' appendices D and of the reviews, with its status, what settles it and the phase that settles it. |
| `docs\product\design\LOCATION-PRESENCE.md` | Duty, sampling, places, geofence verdicts, presence and attendance (MOV-). |
| `docs\product\design\INTEGRITY.md` | Device attestation, signed hash-chained records, witnesses, time anchors, the one flag engine (INT-). |
| `docs\product\design\FUEL-MILEAGE.md` | Fuel events, odometer, distance, baselines, fuel flags and evidence bundles (FUEL-). |
| `docs\product\design\FACE-CHECKS.md` | On-device face checks, liveness, selfies, evidence photos (FACE-). |
| `docs\product\design\WORKFLOW.md` | Events, duty rules, hours, checklists (SOPs), errands, flags to the employer (WF-). |
| `docs\product\design\PAY-LEDGER.md` | Double-entry pay book, pay run, release, advances, deductions, chain (PAY-). |
| `docs\product\design\REWARDS.md` | Score, baseline, goals, streaks, employer-funded rewards; league design kept for later (RWD-). |
| `docs\product\design\PRIVACY.md` | Roles, consent, notices, Play package; most limits removed by UR-9 (PRV-). |
| `docs\product\EMS-PORT-LEDGER.md` | Every EMS feature with a port verdict and release (rows traced in §6). |
| `docs\product\EMS-GAP-SCAN.md` | EMS modules the ledger missed, in the ledger's columns (rows traced in §6). |
| `docs\product\reviews\P11-ledger-gap-review.md`, `docs\product\reviews\P12-design-review-all.md` | The one blind review of the ledger, gap scan and papers (their unsettled claims are in OPEN-RISKS). |
| `docs\product\work\P08\` | P08's working files (decisions, trace, helper tables); not part of the set. |
| `docs\architecture\ARCHITECTURE.md`, `docs\architecture\adr\ADR-0NN-<slug>.md`, `docs\architecture\MODULE-MAP.md` | The architecture (P09, P29-P36). Not present when this file was written (2026-12-05 17:15, `docs\architecture\` did not exist); every "architecture-owned" item here goes to them. |

## 1. The user's answers, rulings, decisions and proposals

### 1.1 Product statement and answers (binding)

The product statement (`docs\plan\product-timeline.md:17`, the user's words): "an app like Uber/Careem/InDrive but for ordinary people who employ a private driver; the employer monitors the driver by geofencing (comes / does not come), map tracking, SOP and daily-workflow tracking, and fuel-spend calculation with anti-spoofing so fuel and mileage cannot be lied about; drivers get incentives funded by the employer (not by the product's builders) and competition so they want to use it; built in Rust with little dependence on cloud APIs; every EMS feature that would make the app better is ported (rewritten), not only the ones the user remembered."

The answers A1-A12 and rules X1-X3, as settled in `docs\plan\product-timeline.md:77-93` (the user's verbatim words are at :71):

| Id | Settled answer |
|---|---|
| A1 | Launch in Pakistan. English and Urdu both available; English is the primary language. |
| A2 | Driver app: Android. Employer app: Android and iPhone. |
| A3 | The driver's own phone only. |
| A4 | No device in the car now; room is left for hardware later. |
| A5 | The app holds and pays money; pay release and payroll are part of the SOPs and workflows, ported from EMS. Rewards are funded by the employer and can be paid through the app. (Narrowed for R1 by UR-2.) |
| A6 | Competition: own-past progress plus an opt-in anonymous league; no public ranking. (League later, UR-6.) |
| A7 | Data lives on the phones; no big servers; low operating cost; 10,000 to 30,000 users. No third-party cloud APIs; Google push and Play Integrity skipped if possible. |
| A8 | No driver explanation in the app: flag with evidence, the employer confirms a pay deduction, the driver gets all the evidence and a full explanation. Disputes happen outside the app. |
| A9 | Selfies and face recognition are in scope. |
| A10 | Location trails 90 days; attendance, fuel, expense and reward records 2 years; long-term goal 2-3 years on the server; records small and local on the phones. (Changed by UR-8, UR-9.) |
| A11 | The architects choose the app technology; the core is Rust. |
| A12 | Google Play, declared as a monitoring app; direct download only as a fallback. |
| X1 | Machinery only: screens are named, never designed. |
| X2 | Optimise for efficiency, speed, smoothness and low operating cost. |
| X3 | Improvements go in as proposals for the user; none changes a requirement unless the user accepts it. |

### 1.2 The user's later rulings (binding; they outrank A1-A12 where they differ)

UR-1 to UR-8: the user's words of 2026-12-05 ~17:00, quoted in `docs\product\work\P08\decisions.md:3`. UR-9 to UR-12: the user's rulings relayed by the orchestrator to this session, 2026-12-05.

| Id | Ruling | Applied |
|---|---|---|
| UR-1 | The phone's own location services (fused provider, geofencing, activity recognition) are allowed; every Google Maps cloud API (tiles, geocoding, directions, Roads, Places) is not. | MOV-006/007/008/019 R1; RL-15. |
| UR-2 | Without a licensed custodian, R1 only records payouts made through an outside rail; holding money comes later. | PAY-016/018/022 later; PAY-009, PAY-011, PAY-015, RWD-08 record-only; RL-20. |
| UR-3 | There is no legal deduction floor; the employer sets the floor. | PAY-010. |
| UR-4 | Face-check evidence photos are deleted 30 days after the flag closes. | FACE-12; applied to selfies too (FACE-01); RL-17. |
| UR-5 | A failed face check goes to the employer as a flag for investigation. | FACE-08/09/10. |
| UR-6 | The league is not in R1; architecture and design keep room for it. | RWD-11 to RWD-17, PRV-013 later; the league relay seam, league identity entity and score inputs (RWD-01/02) are kept so the league adds no data migration. |
| UR-7 | The driver may not pause location on duty in the employer's car. | No pause (RL-02). |
| UR-8 | Location stays readable: long-term storage goes on a separate, own, cheap-storage server. | The household archive (PRV-027, PAY-025, MOV-036, FUEL-017, D-13); RL-13. |
| UR-9 | No privacy limits: the product is fully transparent and everyone consents. Exception: face-check photos deleted 30 days after the flag closes. | PRIVACY limits dropped (PRINCIPLES §3); old OR-2 and OR-3 gone: raw signed fixes kept, high accuracy and background location allowed; no retention-driven deletion. |
| UR-10 | Every flag goes to the employer; pay is cut only when the employer confirms; nothing is deducted automatically. | WF-33, PAY-012, FACE-10, FUEL-011, INT-12/33 R1; P-INT-1 rejected; RL-04, RL-05. |
| UR-11 | P08 decides every minor proposal and every "needs a decision" row itself, with a one-line reason each. | §1.3, §1.4. |
| UR-12 | No review of this deliverable; it is final quality. Commit nothing. | This set. |

### 1.3 Decisions taken by P08

D-01 to D-21 are recorded with their basis in `docs\product\work\P08\decisions.md:20-42`; the final form of each:

| Id | Item | Final decision (one-line reason) |
|---|---|---|
| D-01 | PAY-016, PAY-018, PAY-022 (custodian wallet book) | later: UR-2; R1 records outside-rail payouts. |
| D-02 | PAY-010 deduction floor | an employer setting (zero allowed) that must be set before the first deduction posts: UR-3, and the paper's "no deduction ships with an unbounded amount" (`docs\product\design\PAY-LEDGER.md:170`). |
| D-03 | PAY-029 chain anchor | R1: period-close and daily heads go to the non-posting party's phone and the relay with a consistency proof (INT-07); it reuses a mechanism already in R1 and needs no third party. |
| D-04 | PAY-030 daily-wage accrual | later: R1 pays daily-wage drivers through the period run with the base pro-rated by attendance (`PAY-LEDGER.md:243`). |
| D-05 | FUEL-030/031/032/035 | later: job-leg estimates and a tank model have no counterpart in odometer-to-odometer intervals (`FUEL-MILEAGE.md:401-406`). |
| D-06 | FUEL-033/036/037 | out: per-km auto fuel conflicts with the paper's D3/D5; FUEL-036's paisa rule is already PAY-004. |
| D-07 | FUEL-034 media pipeline | later: R1 keeps photos on the phones and the household archive. |
| D-08 | `no selfie` flag and selfie-gap report | R1 as FACE-21, computed on the phone; the "upload later" selfie pipeline (LT-1 to LT-3, G-38) later, because selfies are fetched on demand (FACE-01). |
| D-09 | Selfie-evidence mode (Q-5) | decided under UR-11: the selfie stays on the driver's phone and the employer may fetch any selfie on demand through the relay; deleted 30 days after capture, or 30 days after a citing flag closes. Reason: the mode gives the employer the evidence it exists for (UR-9) without an upload pipeline (A7 data on phones), and UR-4's 30-day rule is the user's one deletion. |
| D-10 | Non-biometric fallback wording | one rule: the employer-confirmed manual presence check (FACE-09). |
| D-11 | RWD-23, RWD-24 | later: R1 goals are per period and the notification set is fixed. |
| D-12 | REWARDS AD-07 | decided in §1.4. |
| D-13 | Retention | phones hold data for their periods (trails 90 days, records 2 years), then it moves to the household archive on the product's own cheap-storage server and stays readable; nothing deletes it automatically (UR-8, UR-9); the old Q-6 (2 or 3 years) is moot. |
| D-14 | PRV-030 | out: no deletion, so no anonymise-on-delete (UR-9). |
| D-15 | PRV-031 | out: no limit on what a delegate sees beyond the record types the employer names (UR-9). |
| D-16 | Family-member consent | out: UR-9. |
| D-17 | Locate on demand | no "locate now"; the on-duty live view (MOV-035) is the only on-demand position. |
| D-18 | Place radius floor | MOV-047 (R1): default 150 m, under 100 m refused. |
| D-19 | INT-12 "attestation failure at shift start" | the paper's reading: a failing check is hard; a device that was L-none or L-software since enrolment is not. |
| D-20 | League minimum group size | later, with the league (UR-6). |
| D-21 | LOCATION AS-5 "present, not at place" | the paper's reading: late until arrival; flagged if never reached (open risk for the build). |
| D-22 | PAY-031 (new, ledger G-24) | R1: a pay run snapshots its rates; the ledger row is R1 and no paper requirement held it. |
| D-23 | PRIVACY rows under UR-9 | PRV-003, 009, 015, 016, 020, 022, 023 out; PRV-006 changed (withdrawal flags the employer and takes effect at the next duty end); PRV-001, 002, 004, 005, 007, 008, 010, 011, 012, 014, 017, 018, 019, 021, 024, 025, 029 kept, each for a reason other than a privacy limit (§3 "Changed by"). |
| D-24 | RWD-06 "confirmed flag" | the flag reached status confirmed (the employer confirmed it, WF-33) inside the window. |
| D-25 | Conflicts between papers | settled in §7. |
| D-26 | The 38 ledger rows the trace left without an id | each mapped in §6.2. |

### 1.4 Proposals (X3), decided by P08 under UR-11

| Id | From | Proposal | Decision (one-line reason) |
|---|---|---|---|
| P-1 | `PAY-LEDGER.md:150` | Record-only wallet book if no custodian | accepted by the user (UR-2). |
| P-2 | `PAY-LEDGER.md:151` | Legal default deduction floor | rejected by the user (UR-3). |
| P1 | `FACE-CHECKS.md:218` | Evidence photos kept until flag close + 30 days | accepted by the user (UR-4). |
| PR-1 | `REWARDS.md:163` | League in R1 if the relay is cheap | settled: league later (UR-6). |
| X3-1 | `PRIVACY.md:246` | Driver pause for a private stop | rejected by the user (UR-7). |
| GS-Prop-1 | `EMS-GAP-SCAN.md:249` | Money-chain head sent to the other party's phone | applied through D-03. |
| P-a | `LOCATION-PRESENCE.md:182` | Real time-in-zone dwell rule (MOV-044) | later: the R1 stop and waiting states (MOV-009, MOV-011) already measure waiting. |
| P-b | `LOCATION-PRESENCE.md:183` | Optional BLE beacon in the car | later: A4, no car hardware now. |
| P-c | `LOCATION-PRESENCE.md:184` | Family trip share on school runs | later: not in the product statement; needs family accounts. |
| P-INT-1 | `INTEGRITY.md:174` | A soft flag alone never prompts a deduction | rejected: UR-10, every flag reaches the employer with the confirm option. |
| P-INT-2 | `INTEGRITY.md:175` | Show the employer the driver's integrity level at hiring | accepted (INT-04): the level is already stored; showing it costs nothing and fits UR-9. |
| P2 | `FACE-CHECKS.md:219` | Terms state the face check is evidence, never an automatic decision | accepted (PRV-024): it restates UR-10 in the contract the driver signs. |
| P3 | `FACE-CHECKS.md:220` | One check per shift by default, random re-checks off | accepted as the default of FACE-01: battery and data (X2); the employer can change it. |
| X3-2 | `PRIVACY.md:247` | Driver "seen" receipt on deduction notices | accepted (R1, part of PAY-012's notice): proves the driver received the evidence A8 promises, with no driver input. |
| X3-3 | `PRIVACY.md:248` | Drop CNIC from every workflow unless named | decided: no CNIC field in R1 because no R1 workflow needs one; not a rule (UR-9). |
| WF-P1 | `WORKFLOW.md:101` | Operational `note` step | rejected: a driver free-text field conflicts with A8 and WF-29. |
| WF-P2 | `WORKFLOW.md:102` | Rest-compliance nudges to the employer | later: R1's `short_rest` and `no_rest_day` flags already reach the employer (WF-13). |
| WF-P3 | `WORKFLOW.md:103` | SOP-completion streaks as a reward input | later: R1 score inputs are fixed (RWD-01); add with the league work. |
| WF-P4 | `WORKFLOW.md:104` | Employer waiver excluded from flags | already WF-38 (R1). |
| AD-07 | `REWARDS.md:236` | Streak-at-risk and promotion-zone notices | later: promotion zones need the league (UR-6); streak-at-risk is loss framing the fixed notification set (RWD-09) leaves out. |
| P08-1 | P08, from `FUEL-MILEAGE.md:267` | Employer marks fuel stations as named places | accepted as FUEL-038 (R1): gives FUEL-009's station check a source with no third-party API. |

## 2. The product in one page

**Who it is for.** Ordinary households in Pakistan that employ a private driver (the employer, on Android or iPhone) and that driver (on their own Android phone). English first, Urdu available.

**The problem.** The employer cannot see whether the driver came, where the car went, whether the daily routines were done, or whether fuel and mileage claims are true; the driver has no clear record of hours, pay, advances and deductions, and no reason to want the app.

**The product.** Two apps over one shared Rust core, with data on the phones and one small server of the product's own (relay, time anchor, household archive). The driver taps duty on; while on duty the phone records location with high accuracy, presence at the employer's named places, trips and waiting, the daily checklists (SOPs) and errands, fuel fills and odometer photos, and optional face checks. Every record is signed, hash-chained and witnessed so it cannot be quietly changed or faked; mock locations, phone tampering, odometer and fuel gaps become flags with evidence. Every flag goes to the employer, who alone may confirm a pay deduction; the driver then receives all the evidence and a plain explanation. The pay book is a double-entry ledger shared by both phones: hours become a pay run, advances and expenses are booked, and payouts made through the employer's own bank or wallet are recorded (the app holds no money in R1). Drivers see what they earned each day, progress against their own past weeks, accepted goals and streaks, and rewards the employer funds. Nothing blocks the driver in the field; nothing is decided by the app.

**What R1 does not do** is in §5.

## 3. Scope and acceptance criteria

Every requirement id of the eight papers (and the EMS gap scan's R1 rows) with its final release. "Changed by" names the ruling or decision that moved it; the acceptance criterion is the test for every R1 row (later and out rows have none). Release counts per domain are under "Counts".

### 1. LOCATION-PRESENCE

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| MOV-001 | Duty starts and stops only by the driver's tap, and each start or stop records a fix, its accuracy, isMock, the connected BSSID and the time. | R1 | — | A duty start or stop made by a tap stores one record with fix, accuracy, isMock, BSSID and time; no duty record exists without a tap. | LOCATION-PRESENCE.md:190 |
| MOV-002 | No location is collected while off duty, and no "locate now" function exists. | R1 | — (UR-7 consistent: no pause while on duty) | With duty off, zero fixes are stored over a test day, and no code path or API requests a position on demand. | LOCATION-PRESENCE.md:191 |
| MOV-003 | A duty still open at the employer's configurable shift cap is never auto-closed; its sampler_state becomes expired and a flag is raised. | R1 | — | A duty left open past the shift cap (default 14 h) stays open, sampler_state = expired, and one flag is raised. | LOCATION-PRESENCE.md:192 |
| MOV-004 | While on duty a persistent notification shows the on-duty state. | R1 | — | While duty is on, the notification is present; when duty stops it is removed. | LOCATION-PRESENCE.md:193 |
| MOV-005 | Duty sampling runs in a location-type foreground service started from the driver's tap while the app is visible. | R1 | — | The sampler runs as a location-type foreground service started in the tap's own call; it does not start without a visible app. | LOCATION-PRESENCE.md:194 |
| MOV-006 | In the moving state the sampler requests HIGH priority at about 5 s, with batching allowed when no employer is watching live. | R1 | UR-9 (HIGH accuracy stands) | In the moving state the sampler requests HIGH priority at about 5 s; batching is on only while no employer live view is open. | LOCATION-PRESENCE.md:195 |
| MOV-007 | In the stopped and waiting states the sampler requests BALANCED priority every 5 minutes. | R1 | UR-9 | In the stopped and waiting states the sampler requests BALANCED priority every 5 minutes. | LOCATION-PRESENCE.md:196 |
| MOV-008 | Moving/stopped transitions use the Activity Recognition Transition API, a 5-minute stop timer and a ~200 m exit check. | R1 | — | A test route stopping 5 minutes changes the state to stopped; moving 200 m from the stop point returns it to moving. | LOCATION-PRESENCE.md:197 |
| MOV-009 | A stop is recorded when the driver stays within ~100 m for 5 minutes or more, or STILL lasts past the stop timer. | R1 | — | Staying within 100 m for 5 minutes writes one stop record; leaving at 4 minutes writes none. | LOCATION-PRESENCE.md:198 |
| MOV-010 | A trip record holds start, stop, waypoints, purpose, passengers and waiting time. | R1 | — | A finished trip's record contains all six fields. | LOCATION-PRESENCE.md:199 |
| MOV-011 | A stop away from the employer's home while on duty puts the driver in the "waiting" state. | R1 | — | A stop outside the home place on duty sets waiting; a stop inside home does not. | LOCATION-PRESENCE.md:200 |
| MOV-012 | Trip distance is a path-sum that drops mock fixes, fixes over 50 m accuracy, segments under 10 m and segments over 35 m/s, and needs 5 samples or more. | R1 | — | On a fixture trip with mock, 60 m-accuracy, 5 m and 40 m/s segments, those are excluded; a trip under 5 samples gives no distance. | LOCATION-PRESENCE.md:201 |
| MOV-013 | A trip with a sampling gap over 2x cadence has its distance marked partial and the gap flagged. | R1 | — | A fixture with a gap above 2x cadence gets partial = true and one gap flag. | LOCATION-PRESENCE.md:202 |
| MOV-014 | One trip-state authority on the phone ensures a trip cannot be started twice, online or offline. | R1 | — | Two start commands in a row (online and offline) yield one trip. | LOCATION-PRESENCE.md:203 |
| MOV-015 | A trip's arrival time is the fix time of the first confirmed inside verdict at its destination place, or the start of the ending stop for an unnamed destination, and is never moved by a later event. | R1 | — | Arrival equals the first confirmed inside fix time and does not change after a later event on the fixture. | LOCATION-PRESENCE.md:204 |
| MOV-016 | Leaving a place on duty prompts a trip start and entering home prompts a return, debounced 1 h and 10 min, by local notification. | R1 | — | A departure on duty fires one local notification; a second within 1 h does not; a home entry within 10 min of a prior one does not. | LOCATION-PRESENCE.md:205 |
| MOV-017 | An employer can define many named circular places (home, parking spot, office, school, frequent destinations). | R1 | — | An employer creates at least 5 named places of different kinds and each is stored and returned. | LOCATION-PRESENCE.md:206 |
| MOV-018 | Places can be polygons. | later | — | — | LOCATION-PRESENCE.md:207 |
| MOV-019 | Places are registered with the OS (GeofencingClient) only while on duty, and re-registered at every duty start, after reboot, after data clear and on GEOFENCE_NOT_AVAILABLE. | R1 | UR-1 (already applied in paper: GeofencingClient allowed) | No place is registered while off duty; each of the four re-registration events triggers registration in a test. | LOCATION-PRESENCE.md:208 |
| MOV-020 | Every OS geofence event is confirmed with a fresh HIGH fix and judged unknown / inside (d+a <= r) / outside (d-a > r), unknown when accuracy is missing, <=0, >100 m or mock. | R1 | — | Fixture fixes give inside, outside and unknown exactly by the formula; accuracy missing, 0, >100 m or mock gives unknown. | LOCATION-PRESENCE.md:209 |
| MOV-021 | A BSSID match from the place's list promotes an unknown verdict to inside on crossings only. | R1 | — | Unknown plus a listed BSSID gives inside on a crossing, not on an ordinary fix. | LOCATION-PRESENCE.md:210 |
| MOV-022 | Departure needs the fix beyond max(1.5 r, r + 40 m); repeat events of one kind are debounced 3 min; one 20 s re-check precedes a contradiction; contradicted crossings are stored with confirmed=false. | R1 | — | Fixtures: departure below the threshold is not a departure; repeats within 3 min collapse; a contradicted crossing is stored confirmed=false. | LOCATION-PRESENCE.md:211 |
| MOV-023 | A presence event's time is the confirming fix's time, not the OS alert's time. | R1 | — | The stored event time equals the confirming fix time on a delayed-alert fixture. | LOCATION-PRESENCE.md:212 |
| MOV-024 | A place's radius defaults to 150 m. | R1 | — | A new place without a radius is stored with 150 m. | LOCATION-PRESENCE.md:213 |
| MOV-025 | The phone-side arrival check warns and never blocks the driver. | R1 | — | A failed arrival check shows a warning and the driver's action completes. | LOCATION-PRESENCE.md:214 |
| MOV-026 | The employer app lets the employer place and edit places on a map (screen named only). | R1 | — | The machinery exposes create and edit of a place with a map point and radius; the UI is not designed (X1). | LOCATION-PRESENCE.md:215 |
| MOV-027 | A shift holds start, end, a weekday mask and a grace (default 10 min), and may be overnight or split. | R1 | — | A shift saved with an overnight window, a split and a default grace returns all fields. | LOCATION-PRESENCE.md:216 |
| MOV-028 | Each shift day is classified present (first place reached within grace), late (reached after grace) or no-show (no duty start in the shift window). | R1 | — | Fixture days give present, late and no-show exactly as defined. | LOCATION-PRESENCE.md:217 |
| MOV-029 | Nothing is tracked on a rest day unless the driver starts duty. | R1 | — | On a rest day with no duty tap, zero fixes are stored. | LOCATION-PRESENCE.md:218 |
| MOV-030 | Corrections to a day are new events with a reason and never overwrite. | R1 | — | A correction creates a new event with a reason; the earlier record is unchanged. | LOCATION-PRESENCE.md:219 |
| MOV-031 | duty_intervals and sampler_state port with EMS's logic and tests. | R1 | — | The ported EMS test cases for duty_intervals and sampler_state pass. | LOCATION-PRESENCE.md:220 |
| MOV-032 | Time outside the home place is reconciled against trips and is not flagged as away. | R1 | — | Time outside home that is covered by a trip raises no away flag. | LOCATION-PRESENCE.md:221 |
| MOV-033 | Coverage gaps, a silent or stale sampler, permission or location-setting changes, contradicted crossings, a passed shift cap and mock fixes are raised as evidence flags to the employer with no driver explanation field. | R1 | — | Each listed condition raises one flag to the employer; the flag has no driver explanation field. | LOCATION-PRESENCE.md:222 |
| MOV-034 | The duty badge shows neutral, not a guessed state, when offline or loading. | R1 | — | The badge state is neutral when offline or loading. | LOCATION-PRESENCE.md:223 |
| MOV-035 | The employer sees the driver's live position through the product's own relay only while the driver is on duty. | R1 | — | The relay forwards a position only while duty is on; none after duty stops. | LOCATION-PRESENCE.md:224 |
| MOV-036 | The location trail stays on the driver's phone 90 days, then moves to the household's archive on the product's own server and stays readable; the phone drops a day only after the archive confirms its hash. | R1 | UR-8, D-13 | A 91-day-old trail day leaves the phone only after the archive acknowledges its hash, and an employer fetch returns it from the archive byte-identical. | LOCATION-PRESENCE.md:225 |
| MOV-037 | Each ping stores captured_at and received_at and is ordered by monotonic elapsed time. | R1 | — | Pings delivered out of order are read back ordered by elapsed time; both timestamps exist. | LOCATION-PRESENCE.md:226 |
| MOV-038 | Map tiles come from a self-hosted or bundled offline source. | R1 | — | No tile request goes to a third-party host in a network capture. | LOCATION-PRESENCE.md:227 |
| MOV-039 | Onboarding asks notifications, then foreground location (with activity recognition), then the battery exemption last, and never blocks. | R1 | UR-9 | Onboarding asks notifications, then foreground location with activity recognition, then the battery exemption last; refusing any of them never blocks onboarding; background location is requested only if the architecture uses it to restart the sampler. | LOCATION-PRESENCE.md:228 |
| MOV-040 | The battery-exemption request is re-offered while on duty, with per-vendor guidance. | R1 | — | While on duty without exemption the request is re-offered; vendor guidance exists for each listed vendor. | LOCATION-PRESENCE.md:229 |
| MOV-041 | A local notification at shift start reminds the driver to start duty; arrival prompts fire only on duty. | R1 | — | A notification fires at shift start; no arrival prompt fires with duty off. | LOCATION-PRESENCE.md:230 |
| MOV-042 | The employer app offers today, a monthly grid, a day detail and a trip detail with provenance captions (screens named only). | R1 | — | The machinery returns data for today, month, day and trip views with a provenance field; no screen is designed (X1). | LOCATION-PRESENCE.md:231 |
| MOV-043 | Presence events are stored as arrive/depart with confirmed. | R1 | — | A stored presence event has kind arrive or depart and a confirmed boolean. | LOCATION-PRESENCE.md:232 |
| MOV-044 | A real time-in-zone dwell rule marks waiting at a place (proposal P-a). | later | UR-11 (P-a decided: the R1 stop and waiting states of MOV-009/MOV-011 already measure waiting) | — | LOCATION-PRESENCE.md:233 |
| MOV-045 | Data that syncs late marks the pay windows it touches. | R1 | — | Data arriving after a pay window closes sets a marker on that window. | LOCATION-PRESENCE.md:234 |
| MOV-046 | No Google Maps cloud API (map tiles, geocoding, directions, Roads, Places) is called by the driver app or the employer app. | R1 | UR-1 (already applied in paper) | A network capture of both apps shows no call to a Google Maps cloud host. | LOCATION-PRESENCE.md:235 |
| MOV-047 | The place editor defaults a radius to 150 m and refuses a radius under 100 m. | R1 | D-18 (LOCATION OBJ-6) | Saving a 99 m radius is refused and 100 m is accepted. | LOCATION-PRESENCE.md:316 |

### 2. INTEGRITY

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| INT-01 | Enrolment produces a hardware-attested EC P-256 signing key bound to a verifier-issued single-use challenge of at least 16 random bytes, in StrongBox if present, else the TEE. | R1 | — | Enrolment yields an attestation chain whose challenge is a single-use value of 16 bytes or more; a reused challenge is rejected. | INTEGRITY.md:181 |
| INT-02 | An off-phone attestation verifier in the Rust core, run on the relay and in the employer app, applies every check of section 2.1 and records osPatchLevel. | R1 | — | A valid fixture chain passes and each defective fixture (bad chain, challenge, app id, revoked key) fails; osPatchLevel is stored. | INTEGRITY.md:182 |
| INT-03 | The Google attestation roots are pinned in each release; the relay (never the phones) fetches Google's public revocation list per its Cache-Control and shares it; if the user says no, the verifier uses only the list pinned at release. | R1 | UR-11 interim rule (user question U-2 in DEFINITION §1) | A revoked-key fixture fails against the cached list; with the fetch disabled the verifier uses the pinned list and records the list's age. | INTEGRITY.md:183 |
| INT-04 | Each key stores one of L-hardware, L-unlocked, L-software, L-none, and every flag shows the level current when its records were made; the employer sees the driver's integrity level at enrolment. | R1 | UR-11 (P-INT-2 accepted) | Each fixture key gets exactly one level; a flag displays the level at the time of its records; the enrolment result shown to the employer carries the level. | INTEGRITY.md:184 |
| INT-05 | At each shift start a new SIGN-only attested key is generated against a fresh challenge and the previous key signs the hand-over. | R1 | — | A shift start yields a new key whose hand-over signature verifies with the previous key. | INTEGRITY.md:185 |
| INT-06 | Every record is signed by the current key and holds the previous record's hash, and a signed Merkle head is produced at least once per shift and once per day. | R1 | UR-9 (every fix signed and chained, raw fixes kept, no compaction) | Every stored record verifies its signature and previous-record hash; a signed Merkle head exists for every shift and every day; changing any fix breaks verification. | INTEGRITY.md:186 |
| INT-07 | Each head is pushed to the employer app and the relay, a witness accepts it only with a valid consistency proof, and a failed proof raises a hard flag. | R1 | — | A head with a valid proof is accepted; a head with an invalid proof is refused and a hard flag is raised. | INTEGRITY.md:187 |
| INT-08 | Every record carries elapsedRealtime with a boot id, wall time as data, GNSS time when available, and its last-anchor reference. | R1 | — | A stored record contains all four time fields; GNSS time is present when the chipset supplies it. | INTEGRITY.md:188 |
| INT-09 | The relay signs time anchors over the chain-head hash as nonce with server time and radius, at shift start and end and whenever the device is online. | R1 | — | The relay returns a signed anchor whose nonce equals the submitted head hash, at shift start, end and when online. | INTEGRITY.md:189 |
| INT-10 | Reboots and GNSS clock discontinuities are recorded as time-gap events, and time in an unanchored segment is marked device-claimed. | R1 | — | A simulated reboot writes a time-gap event; records in an unanchored segment are marked device-claimed. | INTEGRITY.md:190 |
| INT-11 | Each fix captures the raw signals of section 2.7, with GNSS measurements where the chipset supports them, and no on-phone verdict. | R1 | UR-9: raw signals kept (old OR-2 gone) | A fix carries all section 2.7 signals and no verdict field. | INTEGRITY.md:191 |
| INT-12 | One flag engine in the Rust core, run in the employer app and on the relay, grades flags hard or soft as D7 lists them, plus the mock flag of INT-33. | R1 | UR-10: every grade, hard or soft, reaches the employer with the confirm option; P-INT-1 rejected | The same fixture records give identical flags and grades in the employer app and the relay. | INTEGRITY.md:192 |
| INT-13 | The evidence package of section 2.11 is produced for every flag, verifiable offline by either app or a third party, and sent to the driver on deduction. | R1 | — | A package for a fixture flag verifies offline; it is delivered to the driver when a deduction is confirmed. | INTEGRITY.md:193 |
| INT-14 | Releases use v2 and v3 APK signing, and the verifier pins the signing-certificate SHA-256. | R1 | — | The release APK verifies under v2 and v3; a different certificate digest fails the verifier. | INTEGRITY.md:194 |
| INT-15 | Scattered root, hook and emulator checks in the Java, native and Rust layers are reported only as soft signals. | R1 | — | A fixture with a root, hook or emulator signal produces a soft signal and no hard flag. | INTEGRITY.md:195 |
| INT-16 | Re-enrolment after reinstall, new phone or reset creates a new chain linked to the old chain's last witnessed head and shown to the employer as a new-device-chain event. | R1 | — | Re-enrolment emits a new-device-chain event referencing the old chain's last witnessed head. | INTEGRITY.md:196 |
| INT-17 | No ID attestation, no uniqueId and no fingerprinting beyond INT-11; integrity data is kept no longer than its record. | R1 | — | No code path requests ID attestation or uniqueId; integrity data is deleted with its record. | INTEGRITY.md:197 |
| INT-18 | Hardware in the car is admitted as an additional attested signer and witness. | later | — | — | INTEGRITY.md:198 |
| INT-19 | A second, independent time-anchor operator lets chained anchors prove a lying anchor. | later | — | — | INTEGRITY.md:199 |
| INT-20 | Galileo OSNMA status, where a phone exposes it, is added as a signal. | later | — | — | INTEGRITY.md:200 |
| INT-21 | The three-state geofence verdict rule (inside if d+a <= r, outside if d-a > r, else unknown) runs from one Rust implementation with cross-runtime test vectors. | R1 | — | The shared test vectors give the same verdict in every runtime. | INTEGRITY.md:201 |
| INT-22 | Wi-Fi BSSID corroboration promotes unknown to inside on punches and crossings only, never demotes, never for a mock fix, with BSSID normalisation. | R1 | — | Unknown plus BSSID gives inside on a crossing; inside is never demoted; a mock fix is never promoted. | INTEGRITY.md:202 |
| INT-23 | A fix over 100 m accuracy, with accuracy 0, or straddling the fence edge cannot claim inside. | R1 | — | Fixtures with accuracy above 100 m, 0, or straddling the edge never return inside. | INTEGRITY.md:203 |
| INT-24 | No integrity or geofence check blocks an action taken in the field; each yields a flag. | R1 | — | A failing check lets the action complete and yields a flag. | INTEGRITY.md:204 |
| INT-25 | Passive geofence crossings are logged without a punch and lined up against punches in a variance result. | R1 | — | A crossing with no punch is logged and appears in the variance result. | INTEGRITY.md:205 |
| INT-26 | EMS's clock-trust windows and the >=120 s drift flag are applied with the relay anchor or witness receipt time in place of server_time. | R1 | — | A record 120 s or more off the anchor time raises the drift flag; one within the windows does not. | INTEGRITY.md:206 |
| INT-27 | A mock fix makes the verdict unknown and is excluded from fuel path-sums. | R1 | — | A mock fix yields unknown and is absent from the fuel path-sum. | INTEGRITY.md:207 |
| INT-28 | Gaps become no_data, unjudged fixes unknown, and a silent or stale sampler is visible as such. | R1 | — | A gap fixture reads no_data; an unjudged fix reads unknown; a stale sampler is reported stale. | INTEGRITY.md:208 |
| INT-29 | Records are never edited; a correction is a new signed event with the author and reason. | R1 | — | An edit attempt is refused; a correction is stored as a new signed event with author and reason. | INTEGRITY.md:209 |
| INT-30 | An on-phone motion (accelerometer) cross-check strengthens "the car moved" evidence. | later | — | — | INTEGRITY.md:210 |
| INT-31 | A per-day evidence query returns the day's records, verdicts, mock flags, crossings and corrections for the employer and driver views (screens named, not designed). | R1 | — | The query for a fixture day returns all five lists. | INTEGRITY.md:211 |
| INT-32 | Every consumer (pay, board, evidence package) takes its flags from the one engine of INT-12. | R1 | — | Pay, board and evidence package show identical flags for the same input; no second flag implementation exists. | INTEGRITY.md:212 |
| INT-33 | Every fix with isMock=true, at every integrity level, raises a mock-location flag with its evidence and never blocks; hard on L-hardware, soft on the other levels. | R1 | UR-10 (P-INT-1 rejected) | A mock fix raises the flag, hard on L-hardware and soft otherwise, the flag reaches the employer with the confirm option, the action completes, and no deduction posts without confirmation. | INTEGRITY.md:213 |

### 3. FUEL-MILEAGE

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| FUEL-001 | The core records each fuel event with litres, amount, fuel type, full flag, odometer photo, pump-display photo (receipt photo when issued), in-app camera only, hashed at capture. | R1 | — | A saved fuel event holds all listed fields and photo hashes; a gallery import is refused. | FUEL-MILEAGE.md:285 |
| FUEL-002 | Each fuel event carries an elapsed-realtime stamp, a location, its accuracy radius and the mock-location flag. | R1 | UR-1 (fused provider allowed; no release change) | A fuel event record contains stamp, location, accuracy radius and mock flag. | FUEL-MILEAGE.md:286 |
| FUEL-003 | The core records an odometer photo reading at each shift start, shift end and fuel event, and refuses a reading lower than the previous one. | R1 | — | A reading below the previous one is refused; readings are stored at shift start, shift end and fuel events. | FUEL-MILEAGE.md:287 |
| FUEL-004 | The vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard reference photos. | R1 | — | A vehicle profile saves and returns all four items. | FUEL-MILEAGE.md:288 |
| FUEL-005 | The core computes phone trip distance from fixes passing an accuracy gate, a Doppler stationary gate and elapsed-realtime ordering, with an uncertainty band and a coverage share. | R1 | UR-1 (fused provider allowed) | A fixture trace returns distance, a band and a coverage share; fixes failing the gates are excluded. | FUEL-MILEAGE.md:289 |
| FUEL-006 | For each interval the core compares odometer distance with GPS distance and flags a mismatch outside the band as "phone not with car" or "odometer low". | R1 | — | A fixture with odometer and GPS distance outside the band raises the flag; inside the band raises none. | FUEL-MILEAGE.md:290 |
| FUEL-007 | The core keeps a per-vehicle consumption baseline from full-to-full intervals (median, MAD), stratified by urban share and season, with the rated figure and a wide band as the prior. | R1 | — | Full-to-full fixtures produce a median and MAD per stratum; with no intervals the rated figure and a wide band are used. | FUEL-MILEAGE.md:291 |
| FUEL-008 | The core computes a fuel gap only between full fills, as the litres beyond the upper tolerance bound, in litres and PKR at the litres' purchase price. | R1 | — | A fixture with a partial fill gives no gap; a full-to-full fixture gives litres and PKR at purchase price. | FUEL-MILEAGE.md:292 |
| FUEL-009 | The core raises the D6 rule flags: tank capacity, double fill, odometer not increasing, odometer-vs-GPS band, location not at a station or poor/mocked fix, fuel type, price above notified price, off-shift fill. | R1 | UR-11 (P08-1 accepted): the station check uses employer-marked station places (FUEL-038) | Each of the eight conditions has a fixture that raises exactly its flag; with no station place in the household the location-not-at-station check is skipped and the bundle says "no station source". | FUEL-MILEAGE.md:293 |
| FUEL-010 | The core raises statistical flags with a modified z-score per interval (label above 3.5) and a tabular CUSUM on residuals, with configurable parameters. | R1 | — | A fixture interval with modified z above 3.5 is flagged; a CUSUM drift fixture is flagged; parameters are configurable. | FUEL-MILEAGE.md:294 |
| FUEL-011 | Statistical flags reach the employer with the confirm option from the first interval; until a vehicle has about 5 full-to-full intervals in the stratum each such flag is labelled "baseline provisional" with its interval count. | R1 | UR-10 | With fewer than 5 intervals a statistical flag reaches the employer labelled provisional with the count and offers confirm; no deduction posts without confirmation. | FUEL-MILEAGE.md:295 |
| FUEL-012 | Each flag produces an immutable evidence bundle with readings, photos and hashes, trace summary and coverage, baseline/band/stratum, arithmetic and rule text, in English and Urdu. | R1 | — | A flag yields a bundle with all listed parts in English and Urdu; editing it is refused. | FUEL-MILEAGE.md:296 |
| FUEL-013 | The employer receives a confirm-to-deduct prompt for a bundle, and a confirmation writes a deduction entry to the pay ledger. | R1 | UR-10 (every flag type) | A confirmation writes one deduction entry referencing the bundle; no entry is written without a confirmation. | FUEL-MILEAGE.md:297 |
| FUEL-014 | After confirmation the driver is notified with the full bundle, and the app offers the driver no input path on it. | R1 | — | After confirmation the driver receives the bundle; no reply or explanation field exists. | FUEL-MILEAGE.md:298 |
| FUEL-015 | The employer app (Android and iOS) can take an odometer spot-check photo at any time, recorded as an independent reading. | R1 | — | An employer spot-check photo is stored with kind = employer spot check. | FUEL-MILEAGE.md:299 |
| FUEL-016 | The fuel log is hash-chained and append-only and is replicated to the employer's phone. | R1 | UR-9 (every fix chained; chain scope unchanged) | Changing any past entry breaks the chain check; the employer replica equals the driver log. | FUEL-MILEAGE.md:300 |
| FUEL-017 | Nothing is purged: fuel events and interval results stay on the phones 2 years, raw traces 90 days, then move to the archive; photos are downscaled, kept on the employer's phone and in the archive, and dropped from the driver's phone only after the employer's phone or the archive confirms the hash. | R1 | UR-8, UR-9 | No job deletes a fuel record or trace; a driver-phone photo is dropped only after a confirmed hash elsewhere; a 2-year-old fuel event is fetched from the archive intact. | FUEL-MILEAGE.md:301 |
| FUEL-018 | The price check uses an official notified fuel-price list that the employer or an operator updates, with no third-party API. | R1 | — | The price check reads the stored list; a network capture shows no price-API call. | FUEL-MILEAGE.md:302 |
| FUEL-019 | The core map-matches traces on the phone (HMM/Viterbi) over offline road data. | later | — | — | FUEL-MILEAGE.md:303 |
| FUEL-020 | The core reads the pump display, receipt and odometer by on-device OCR. | later | — | — | FUEL-MILEAGE.md:304 |
| FUEL-021 | An OBD-II source adapter plugs in behind the distance and fuel source interfaces. | later | — | — | FUEL-MILEAGE.md:305 |
| FUEL-022 | The location check takes station locations learned on the phone or from offline map data. | later | — | — | FUEL-MILEAGE.md:306 |
| FUEL-023 | The core computes trace distance in-house from haversine segments, with no routing or snap-to-road API. | R1 | — | A fixture trace's distance equals the haversine sum; no routing call appears in a capture. | FUEL-MILEAGE.md:307 |
| FUEL-024 | The path-sum needs 5 trusted samples and excludes mock fixes, fixes over 50 m accuracy, segments under 10 m and segments over 35 m/s (all still recorded as evidence). | R1 | — | A fixture with those four cases excludes them from distance but keeps them in the evidence; fewer than 5 samples gives no distance. | FUEL-MILEAGE.md:308 |
| FUEL-025 | The trace sampler runs for the whole shift (no 4-hour cap), and its distance feeds the odometer cross-check and the km/L logic. | R1 | — | A 10-hour test shift is sampled throughout and its distance reaches the cross-check. | FUEL-MILEAGE.md:309 |
| FUEL-026 | The core holds several vehicles per household, the driver-to-vehicle assignment, and per-vehicle fences (parking spot); maintenance reminders and documents are later. | R1 | — | Two vehicles with different drivers and parking fences are stored and returned independently. | FUEL-MILEAGE.md:310 |
| FUEL-027 | The vehicle entity keeps its own odometer history, service history and fuel baseline. | R1 | — | Two vehicles' odometer histories, service histories and baselines do not mix. | FUEL-MILEAGE.md:311 |
| FUEL-028 | A photo counts as evidence only after its stored bytes are checked: missing refused, oversized purged, "store unavailable" never taken as present. | R1 | — | A missing photo is refused, an oversized one is purged, and a store-unavailable response is not counted as present. | FUEL-MILEAGE.md:312 |
| FUEL-029 | A fuel entry logged offline is held as pending and counted in the balance until it syncs, and an identical pending entry raises a duplicate warning. | R1 | — | An offline entry counts in the balance while pending; an identical second entry raises a duplicate warning. | FUEL-MILEAGE.md:313 |
| FUEL-030 | Leg ladder: breadcrumb sum if at least straight line, else straight line x 1.35, basis labelled. | later | D-05 | — | FUEL-MILEAGE.md:314 |
| FUEL-031 | Origin fallbacks and origin sanity: fence centre for a missing or far depart punch; samples clipped to depart -120 s / arrive +120 s. | later | D-05 | — | FUEL-MILEAGE.md:315 |
| FUEL-032 | Round trip: outbound + measured return, else outbound x 2; rounded once on the sum. | later | D-05 | — | FUEL-MILEAGE.md:316 |
| FUEL-033 | Route fuel at a per-km rate, with the rate snapshotted onto each document. | out | D-06 | — | FUEL-MILEAGE.md:317 |
| FUEL-034 | The media pipeline for receipt and odometer photos (EMS: any S3 store). | later | D-07 | — | FUEL-MILEAGE.md:318 |
| FUEL-035 | A fuel-tank model derived from fills and distance, flagging a negative tank and a stale count. | later | D-05 | — | FUEL-MILEAGE.md:319 |
| FUEL-036 | Completion-form rules: rupees to integer paisa at the boundary, rows need a name and price > 0, qty >= 1, empty fuel = auto, pre-fill from the record. | out | D-06 | — | FUEL-MILEAGE.md:320 |
| FUEL-037 | Auto fuel resolving under 1 km prompts manual entry. | out | D-06 | — | FUEL-MILEAGE.md:321 |
| FUEL-038 | The employer can mark a named place (MOV-017) as a fuel station, and FUEL-009's station check uses those places. | R1 | UR-11 (proposal P08-1 accepted) | A fill inside a station place raises no location flag, a fill outside every station place raises it, and with no station place the check is skipped and recorded in the bundle. | FUEL-MILEAGE.md:267 (P08 proposal) |

### 4. FACE-CHECKS

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| FACE-01 | The employer sets, per driver, the face-check mode (off / selfie evidence only / on-device match), when it runs and whether evidence photos are kept. | R1 | UR-11 (Q-5 decided by P08): in selfie-evidence mode the selfie stays on the driver's phone and the employer may fetch any selfie on demand through the relay; a selfie is deleted 30 days after capture unless a flag cites it, then 30 days after that flag closes (UR-4 applied to selfies) | A per-driver setting saves and returns mode, schedule and evidence-photo flag; mode off runs no check; in selfie mode an employer fetch of a day's selfie returns it and an uncited selfie is gone 30 days after capture. | FACE-CHECKS.md:226 |
| FACE-02 | Before enrolment the driver gives separate, explicit, recorded consent; withdrawal is as easy, deletes the template and moves the driver to employer-confirmed manual check-in at no cost or penalty. | R1 | — | Enrolment cannot start without a consent record; withdrawal deletes the template and switches the driver to manual check-in. | FACE-CHECKS.md:227 |
| FACE-03 | Enrolment starts only after the employer confirms with a one-time code shown in person, passes the quality gates, averages 3-5 captures, and declares failure after 3 failed enrolment transactions. | R1 | — | Enrolment without the code is refused; a frame failing a gate is rejected; 3 failed transactions give "failure to enrol". | FACE-CHECKS.md:228 |
| FACE-04 | Face detection and landmarks run on the phone with BlazeFace short-range and Face Landmarker on LiteRT CPU, single-threaded by default, no GPU delegate and no ML Kit. | R1 | — | A network capture during a check shows no outgoing face data; the build has no ML Kit and no GPU delegate. | FACE-CHECKS.md:229 |
| FACE-05 | Matching is 1:1 on the phone with one quantised MobileFaceNet-class embedding (<= 5 MB), cosine similarity and one threshold per model version, aiming at FMR <= 1:10,000 and FRR <= 5% per transaction. | R1 | — | On the labelled pair set the chosen threshold gives FMR <= 1:10,000 and FRR <= 5% per transaction; model size <= 5 MB. | FACE-CHECKS.md:230 |
| FACE-06 | A check passes liveness only if both a random 2-3 landmark-action sequence timed against a per-check nonce and a passive presentation-attack model pass. | R1 | — | A check with only one of the two liveness parts passing fails. | FACE-CHECKS.md:231 |
| FACE-07 | The enrolment template is encrypted with an Android Keystore key, stays on the driver's phone, never reaches the employer, server or backup; raw frames are deleted once the template exists; withdrawal or uninstall deletes it. | R1 | — | A backup export and network capture contain no template; raw enrolment frames are gone after enrolment; uninstall removes the template. | FACE-CHECKS.md:232 |
| FACE-08 | A transaction is at most 3 attempts within 30 s; a window allows at most 5 attempts; then the biometric path locks for that window and the employer receives "face check could not verify" with the attempt log. | R1 | UR-5 (failed check goes to employer as flag) | A 6th attempt in a window is refused and the employer receives the flag with the attempt log. | FACE-CHECKS.md:233 |
| FACE-09 | The employer resolves a flagged check with a manual presence confirmation, recorded as "verified by employer". | R1 | — | A flagged check resolved by the employer is stored as "verified by employer". | FACE-CHECKS.md:234 |
| FACE-10 | A failed face check is a flag sent to the employer for investigation (UR-5); like every flag it carries the confirm-deduction option; nothing is deducted automatically. | R1 | UR-5, UR-10 | A failed check raises a flag that reaches the employer with the confirm option, and no deduction posts without the employer's confirmation. | FACE-CHECKS.md:235 |
| FACE-11 | Each check writes a local record (time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome), kept with attendance on the phone 2 years, then moved to the archive (not purged), holding no template or raw frame. | R1 | UR-8 | The record has the eight fields and no template or frame; at 2 years it leaves the phone only after the archive confirms it. | FACE-CHECKS.md:236 |
| FACE-12 | An evidence photo (one low-resolution probe frame) is kept only for a flagged check, only where the employer enabled it and the driver consented, and is deleted on the retention in force (AS-3). | R1 | UR-4, UR-9: kept for every flagged check where the employer enabled evidence photos (the driver's consent is given up front in the contract record, PRV-024); deleted 30 days after the flag closes | A photo exists only for a flagged check with evidence photos enabled, and it is deleted 30 days after the flag closes. | FACE-CHECKS.md:237 |
| FACE-13 | Frames come only from the app's camera pipeline, the nonce is bound to frames and timing, and root, emulator and virtual-camera heuristics are recorded as flags, never blocks. | R1 | — | A virtual-camera or rooted test device raises a flag and the check still runs. | FACE-CHECKS.md:238 |
| FACE-14 | The model bundle is no more than about 15 MB and the decision latency target is under 1 s on the reference low-cost phone (a target, to be measured). | R1 | — | The model bundle is <= 15 MB; decision latency on the reference phone is measured and reported against 1 s. | FACE-CHECKS.md:239 |
| FACE-15 | Before launch, threshold and presentation-attack model are calibrated on a launch-population crew, with FRR under 6% per group at the one threshold, FMR and FNMR reported per group, low light and harsh sun separate. | R1 | — (before launch) | The calibration report shows FRR < 6% in every group at the one threshold and per-group FMR/FNMR, with low-light and harsh-sun conditions separate. | FACE-CHECKS.md:240 |
| FACE-16 | Every template and check record carries the model version, and a model change requires re-enrolment with the employer present. | R1 | — | Records carry a model version; after a model change, matching refuses the old template until re-enrolment. | FACE-CHECKS.md:241 |
| FACE-17 | Play Integrity or other attestation is added if P09's A7 trade-off adds it. | later | — | — | FACE-CHECKS.md:242 |
| FACE-18 | A screen-light challenge is added as an extra indoor liveness signal. | later | — | — | FACE-CHECKS.md:243 |
| FACE-19 | Presentation-attack detection is tested for certification (ISO/IEC 30107-3 at an accredited lab). | later | — | — | FACE-CHECKS.md:244 |
| FACE-20 | When the employer enables selfies for a driver, missing selfies are listed for the employer (the selfie-gap list). | R1 | AS-2 closed by the Q-5 decision (FACE-01) | With selfies enabled, a day without a selfie appears in the gap list; with selfies off it does not. | FACE-CHECKS.md:245 |
| FACE-21 | The phone computes a `no selfie` flag and a 14-day selfie-gap report from the local check records of FACE-11; no image leaves the phone for it. | R1 | D-08 | With selfies required, a duty day without a selfie raises one `no selfie` flag and appears in the 14-day report. | FACE-CHECKS.md:287; EMS-GAP-SCAN.md:42 |
| LT-1 | Selfie per punch "uploaded later" (ledger S6-05); the flag_no_selfie and 14-day selfie-gaps report parts moved to FACE-21 (R1); the "uploaded later" selfie pipeline stays later. Conflicts with D2 (images never leave the phone). | later | D-08 (split: flag and report are FACE-21) | — | FACE-CHECKS.md:287 |
| LT-2 | Selfie storage path, 5 MiB cap, verified on complete, 24 h grace (ledger B5.7). Upload pipeline against D2; EMS dropped face recognition. | later | D-08 (selfies are fetched on demand instead, FACE-01) | — | FACE-CHECKS.md:288 |
| LT-3 | Selfie pending/uploaded pointer, oversize purged, retry re-mints URL, 24 h grace over 14 days (ledger G-38). Upload pipeline against D2. | later | D-08 (selfies are fetched on demand instead, FACE-01) | — | FACE-CHECKS.md:289 |

### 5. WORKFLOW

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| WF-01 | Every workflow fact is stored as an append-only event; no event is updated or deleted after it is written. | R1 | — | An update or delete of a stored event is refused; only new events can be added. | WORKFLOW.md:110 |
| WF-02 | Each event carries a device-made unique id, and re-applying an event with a known id changes nothing. | R1 | — | Applying the same event twice leaves the stored state identical. | WORKFLOW.md:111 |
| WF-03 | Each event records device time, monotonic elapsed offset, author, rule/template version, and (where the type requires place) a location fix with its accuracy. | R1 | — | A stored event has all fields; a place-requiring type without a fix is rejected or flagged. | WORKFLOW.md:112 |
| WF-04 | A correction is a new event with a required reason that references the event it supersedes and can shorten or lengthen a day. | R1 | — | A correction without a reason is refused; with one it references the superseded event and changes the day's hours. | WORKFLOW.md:113 |
| WF-05 | Duty rule sets are versioned with valid_from, and an edit never changes the computed hours of a day before valid_from. | R1 | — | After a rule edit, hours for days before valid_from compute identically to before the edit. | WORKFLOW.md:114 |
| WF-06 | A rule set supports a 7-day working mask, one or more segments per day, overnight segments, grace minutes, time zone id and a fixed workweek start. | R1 | — | A rule set with each feature saves and returns it; an overnight segment computes across midnight. | WORKFLOW.md:115 |
| WF-07 | Hours of a session are attributed to the duty day on which the planned segment starts. | R1 | — | A session crossing midnight is counted on the day its planned segment starts. | WORKFLOW.md:116 |
| WF-08 | A forgotten duty end is never auto-punched; the session is computed to the planned end and flagged open_duty until the employer corrects it. | R1 | — | An unclosed duty gets no automatic end event, computes to planned end and shows an open_duty flag. | WORKFLOW.md:117 |
| WF-09 | classify_day returns rest, holiday, leave, absent, half or present plus late and order_violation as a pure function of events and rule version. | R1 | — | The same events and rule version always give the same class; each class has a fixture. | WORKFLOW.md:118 |
| WF-10 | Waiting time is counted as working time unless the employer's rule set says otherwise; on-call counts only interruptions. | R1 | — | A fixture with 1 h waiting adds 1 h to worked minutes by default and 0 h when the rule set turns it off. | WORKFLOW.md:119 |
| WF-11 | Overtime and rest checks come from a data preset; R1 ships the Punjab domestic worker preset (8 h/day, 48 h/week, max 56 h, weekly rest day). | R1 | — | The preset holds 8 h/day, 48 h/week, max 56 h and a weekly rest day and raises over_daily and over_weekly on fixtures. | WORKFLOW.md:120 |
| WF-12 | Hours computation carries minutes and never rounds; rounding happens once in pay. | R1 | — | Computed hours are whole minutes with no rounding step. | WORKFLOW.md:121 |
| WF-13 | Hours computation raises flags (over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty) and never blocks a punch. | R1 | — | Each of the eight conditions raises its flag on a fixture and the punch is accepted. | WORKFLOW.md:122 |
| WF-14 | The employer approves hours per pay period; a later correction produces a new numbered revision of the hours record. | R1 | — | A correction after approval creates revision n+1 and leaves revision n unchanged. | WORKFLOW.md:123 |
| WF-15 | The driver requests leave and the employer approves; approved leave and rest days suppress duty-bound checklist instances. | R1 | — | An approved leave day creates no duty-bound instance. | WORKFLOW.md:124 |
| WF-16 | Employers define checklist templates with ordered steps of type check, choice, number, photo, place and time, each required or optional. | R1 | — | A template with one step of each type, in order, saves and returns with required flags. | WORKFLOW.md:125 |
| WF-17 | A published template version is immutable, and each instance records the version it was made from. | R1 | — | Editing a published version is refused; an instance shows its template version. | WORKFLOW.md:126 |
| WF-18 | Starter templates for morning vehicle check, school run, office drop, wait, evening return, and park and lock with odometer photo are provided. | R1 | — | The six named starter templates exist on a new household. | WORKFLOW.md:127 |
| WF-19 | A template is bound to a pause point (duty start, before trip, on arrival, park and lock, duty end) or to a schedule. | R1 | — | A template bound to each of the five pause points or a schedule creates instances at that point. | WORKFLOW.md:128 |
| WF-20 | Schedules support DAILY, WEEKLY with weekdays, MONTHLY by day (incl. last day) or ordinal weekday, INTERVAL, COUNT or UNTIL, exception dates and extra dates, in local time with a zone id. | R1 | — | Each recurrence form expands to the expected dates on fixtures, honouring exception and extra dates. | WORKFLOW.md:129 |
| WF-21 | Scheduled instances are created a configurable horizon ahead (default 7 days) and reach the driver's phone before their window opens. | R1 | — | With the default horizon, instances for the next 7 days exist on the driver's phone before each window opens. | WORKFLOW.md:130 |
| WF-22 | Instance and errand transitions follow a transition table; a forbidden transition is refused on the device and on merge. | R1 | — | A forbidden transition is refused locally and on merge. | WORKFLOW.md:131 |
| WF-23 | A driver can always finish an instance; unanswered required steps make it done_with_gaps and raise a flag instead of blocking. | R1 | — | Finishing with a required step blank gives done_with_gaps and a flag, and is accepted. | WORKFLOW.md:132 |
| WF-24 | The checklist wizard resumes after process death, moves forward only, and never lets a replayed step overwrite a later answer. | R1 | — | After a forced process kill the wizard resumes at the same step; a replayed earlier step does not change a later answer. | WORKFLOW.md:133 |
| WF-25 | A photo step is satisfied only when the photo bytes are in the local store and their hash is in the event; a pending capture never satisfies it. | R1 | — | A step with missing bytes or no hash is not satisfied. | WORKFLOW.md:134 |
| WF-26 | Photo steps can require a minimum count and camera-only capture. | R1 | — | A step requiring 2 photos stays unsatisfied with 1; a gallery photo is refused. | WORKFLOW.md:135 |
| WF-27 | Distance and accuracy thresholds used on the device and in the record come from one shared constants table. | R1 | — | A single constants table is read by the device and the record logic; changing a value changes both. | WORKFLOW.md:136 |
| WF-28 | Errands follow requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled, and wait and abandon take a reason from a fixed list. | R1 | — | Wait or abandon without a reason from the list is refused. | WORKFLOW.md:137 |
| WF-29 | No step, errand or flag accepts free text or voice from the driver as an explanation. | R1 | — (A8 consistent) | No driver-side field of type free text or voice exists on steps, errands or flags. | WORKFLOW.md:138 |
| WF-30 | A duty day can be closed offline, and the close event lists evidence still pending on the device. | R1 | — | A day closed offline stores a close event listing the pending evidence. | WORKFLOW.md:139 |
| WF-31 | The evidence-gap report lists every closed day, instance or errand whose required evidence is still pending more than N days (default 2) after close, to both parties. | R1 | — | An item pending 3 days after close appears for both parties; one pending 1 day does not. | WORKFLOW.md:140 |
| WF-32 | Evidence cited by a flag cannot be deleted by either party. | R1 | UR-4: face-check evidence photos and selfies are the one exception (deleted 30 days after the flag closes) | A delete of evidence cited by an open flag is refused for both parties; a face-check photo is deleted 30 days after its flag closes. | WORKFLOW.md:141 |
| WF-33 | Each flag reaches the employer with its evidence and a confirm-deduction prompt; on confirmation the driver gets the evidence and a generated plain explanation. | R1 | UR-10 | For each flag type a fixture flag reaches the employer with its evidence and the confirm-deduction option; no deduction entry exists until the employer confirms; after confirmation the driver receives the evidence and a generated plain explanation in English or Urdu. | WORKFLOW.md:142 |
| WF-34 | A per-day "needs attention" digest groups open flags for the employer. | R1 | — | The digest for a day lists exactly the open flags of that day. | WORKFLOW.md:143 |
| WF-35 | WF hands P26 approved hours records, day classifications and evidence flags per day for the employer's pay period. | R1 | — | For a pay period P26 receives the approved hours, classifications and flags per day. | WORKFLOW.md:144 |
| WF-36 | Additional hours presets (UAE, Saudi) and averaged-cap rules over a reference period. | later | — | — | WORKFLOW.md:145 |
| WF-37 | Scan step type (barcode/QR) and signature step. | later | — | — | WORKFLOW.md:146 |
| WF-38 | Employer can waive an instance or step with a reason, excluding it from flags. | R1 | — | A waived step with a reason raises no flag. | WORKFLOW.md:147 |
| WF-39 | Items a driver adds are stored as pending_review until the employer approves them, and duplicates are resolved by a merge-pointer event (merged_into), never by deleting a record. | R1 | — | A driver-added item is pending_review until approval; a duplicate is merged by an event and no record is deleted. | WORKFLOW.md:148 |

### 6. PAY-LEDGER

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| PAY-001 | Each household has a double-entry pay book whose accounts are typed (asset, liability, equity, income, expense) and whose transactions are atomic and sum to zero. | R1 | — | A transaction whose entries do not sum to zero is rejected; a failed transaction leaves no partial entry. | PAY-LEDGER.md:161 |
| PAY-002 | Every balance is derived from entries; no writable balance exists. | R1 | — | No API writes a balance; balances recomputed from entries equal the shown ones. | PAY-LEDGER.md:162 |
| PAY-003 | Posted entries are never edited or deleted; a correction is a reversal referencing the original and keeping its date. | R1 | — | An edit or delete of a posted entry is refused; a reversal references the original and keeps its date. | PAY-LEDGER.md:163 |
| PAY-004 | Amounts are unsigned 64-bit integers in paisa with a currency code, and every split gives its remainder to the last part. | R1 | — | A split of 100 paisa into 3 gives 33, 33, 34; negative amounts are not representable. | PAY-LEDGER.md:164 |
| PAY-005 | Transactions carry client-made 128-bit time-based ids; a replay returns exists and counts as success; the same id with other fields is a fault; an id is never reused after a transient failure. | R1 | — | A replay returns exists; the same id with different fields returns a fault; a retried failed transaction uses a new id. | PAY-LEDGER.md:165 |
| PAY-006 | The pay book is replicated on the employer's devices and the driver's phone and replicas merge by union of ids. | R1 | — | Two replicas with different transactions converge to the union of ids after sync. | PAY-LEDGER.md:166 |
| PAY-007 | One designated posting device per household enforces no-overdraft, resolve-once and the period close; other devices only propose. | R1 | — | A non-posting device cannot post; the posting device refuses an overdraft and a second resolution. | PAY-LEDGER.md:167 |
| PAY-008 | A pay run per period produces payslip lines from the ledger, is idempotent per household and period, and re-runs as a numbered revision. | R1 | — | Running a period twice yields one run; a re-run after changes yields revision n+1. | PAY-LEDGER.md:168 |
| PAY-009 | Release reserves the net as a pending payable record that is then recorded paid (an outside-rail payout with its reference), partly paid (the rest back to payable), voided, or held with a reason and a maximum age. | R1 | UR-2 (record-only) | Each of the four outcomes posts its stated entries; a hold past its maximum age raises a flag. | PAY-LEDGER.md:169 |
| PAY-010 | Gross-to-net follows the D9 order, applies a configurable deduction floor to advance recovery and A8 deductions, carries the excess forward, and stores each deduction's legal basis. | R1 | UR-3, D-02: the floor is an employer setting (zero allowed) that must be set before the first deduction posts | With no floor set, a confirmed deduction does not post until the employer sets one; with floor F a deduction takes net pay down to F at most and carries the excess forward. | PAY-LEDGER.md:170 |
| PAY-011 | Advances follow D10 (limits and recovery terms) and are booked as a linked wallet transfer plus Advances receivable. | R1 | UR-2: the payout is recorded as an outside-rail payout | An advance beyond the limit formula is refused; a granted advance books a linked transfer and an Advances receivable entry. | PAY-LEDGER.md:171 |
| PAY-012 | A flag creates a proposed deduction with evidence; only the employer's confirmation posts it, with an id derived from the flag id; the driver is notified with entry id, amount, evidence and explanation. | R1 | UR-10 | For any flag type the employer can confirm a deduction of the amount the flag proposes or an amount the employer enters; the posted id is derived from the flag id, so a second confirmation posts nothing; the driver is notified with entry id, amount, evidence and explanation; no entry exists without a confirmation. | PAY-LEDGER.md:172 |
| PAY-013 | Withdrawing a confirmed deduction posts a reversal and notifies the driver. | R1 | — | A withdrawal posts a reversal referencing the deduction and a notification is delivered at the driver's next sync. | PAY-LEDGER.md:173 |
| PAY-014 | The employer funds an expense float; expenses are recorded with evidence and approved; an approved expense clears the float; out-of-pocket expenses are reimbursed in the next run; unexplained float ages as a clearing item. | R1 | — | A float funding, an approved expense and an out-of-pocket expense each post the stated entries; unexplained float shows age. | PAY-LEDGER.md:174 |
| PAY-015 | Rewards are booked as employer Rewards expense and paid in the run or released at once; the product never funds a reward. | R1 | UR-2: the payout is recorded as an outside-rail payout | A reward books to Rewards expense on the employer's account; no entry draws on a product-owned account. | PAY-LEDGER.md:175 |
| PAY-016 | A wallet book of employer and driver wallets is backed by a licensed custodian's segregated pool. | later | D-01 (UR-2) | — | PAY-LEDGER.md:176 |
| PAY-017 | Payouts go through a rail-neutral payout interface (the PaymentRail port) that forwards the idempotency key and leaves no money row on failure. | R1 | — | A failed payout leaves no money row; a retry with the same key does not pay twice. | PAY-LEDGER.md:177 |
| PAY-018 | The wallet book is reconciled daily: wallets + suspense + in-flight = custodian balance; unknown inflows to suspense; returns linked; fees posted when charged; expected payments recorded first. | later | D-01 (UR-2) | — | PAY-LEDGER.md:178 |
| PAY-019 | Each household's pay book is checked for balance, for the age of clearing items and for completeness (every flag and pay run has its transaction). | R1 | — | The check reports an unbalanced book, an aged clearing item and a flag or pay run without a transaction on fixtures. | PAY-LEDGER.md:179 |
| PAY-020 | Every transaction records actor, device, source event id, reason code, evidence references, the legal basis of a deduction and a signature by the originating device's key. | R1 | — | A stored transaction has all fields and a signature that verifies with the device key. | PAY-LEDGER.md:180 |
| PAY-021 | Each period close posts a carried-forward balance; pay records are kept 2 years; closed periods move to the archive and are fetched on demand. | R1 | UR-8 | A closed period removed from the phone is fetched back from the archive intact. | PAY-LEDGER.md:181 |
| PAY-022 | No wallet goes below zero counting pending items, and a payout never exceeds the available balance. | later | D-01 (UR-2) | — | PAY-LEDGER.md:182 |
| PAY-023 | Statutory deductions (tax, social security) are a pluggable rule set. | later | — | — | PAY-LEDGER.md:183 |
| PAY-024 | Ledgers support more than one currency. | later | — | — | PAY-LEDGER.md:184 |
| PAY-025 | The pay records' server copy lives on the household archive with no automatic deletion. | R1 | D-13 (UR-8, UR-9) | Every closed period is in the archive and fetchable, and no job deletes archive records. | PAY-LEDGER.md:185 |
| PAY-026 | Posted pay-book transactions are hash-chained per household in EMS's pinned form, with a gapless per-household sequence and a version tag. | R1 | — | Recomputing SHA-256(version, payload, prev) over a fixture book reproduces every stored hash; a changed row breaks the chain. | PAY-LEDGER.md:186 |
| PAY-027 | A chain verify recomputes the chain and reconciles it with the pay book, reports EMS's issue kinds, reports orphans loudly when the subject is empty, runs under the single writer, and runs daily. | R1 | — | Verify reports each seeded issue kind and a seeded orphan; it runs under the posting device only. | PAY-LEDGER.md:187 |
| PAY-028 | Verification compares the current chain with an earlier kept head hash, weekly and monthly, and the records state the honest limit that a cut tail otherwise still verifies. | R1 | — | A chain cut after the kept head is reported; the limit statement is present in the records. | PAY-LEDGER.md:188 |
| PAY-029 | The chain head is anchored outside the posting device through a channel with no third-party API (EMS mailed it daily). | R1 | D-03 | Each period-close head and at least one head a day reach the non-posting party's phone and the relay, which accept a head only with a valid consistency proof; a cut chain is detected against a witnessed head. | PAY-LEDGER.md:189 |
| PAY-030 | Daily-wage (dehari) drivers earn through either EMS's per-day accrual or the pay run's per-period computation. | later | D-04 | — | PAY-LEDGER.md:190 |
| PAY-031 | A pay run snapshots the rates it used onto its lines; a later rate change never changes a computed line. | R1 | Ledger row G-24 | After a rate change, re-reading an earlier run returns the old rate and amounts. | EMS-GAP-SCAN.md:64; PAY-LEDGER.md:199 |

### 7. REWARDS

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| RWD-01 | The weekly score is computed only from recorded, checked events (on-time attendance, trips with a trail, reconciled fuel and expense entries, flag-free days), each as a rate per scheduled work day, quality duties weighted equal to volume. | R1 | — | A fixture week gives the score from exactly those four inputs per scheduled day; an unrecorded event adds nothing. | REWARDS.md:169 |
| RWD-02 | Each driver's baseline equals the mean of the best 8 of the last 20 weekly scores and is marked provisional while fewer than 20 weeks exist. | R1 | — | With 20 fixture weeks the baseline is the mean of the best 8; with 19 it is marked provisional. | REWARDS.md:170 |
| RWD-03 | A goal exists only when the employer has proposed a specific number and the driver has accepted it in the app, and the acceptance is stored with its time. | R1 | — | A goal without driver acceptance does not exist; an accepted goal stores the acceptance time. | REWARDS.md:171 |
| RWD-04 | The driver's progress data gives this week's gap to the baseline, progress toward each accepted goal and the current streak, from the first day. | R1 | — | On day 1 the progress data returns the gap, goal progress and streak. | REWARDS.md:172 |
| RWD-05 | A streak counts consecutive scheduled work days meeting the day's minimum; off days, approved leave and holidays neither count nor break it, and a monthly freeze allowance is applied automatically. | R1 | — | A fixture with an off day, approved leave and a missed day gives the stated streak; a freeze is applied once per month automatically. | REWARDS.md:173 |
| RWD-06 | Every earned goal, recognition or milestone reward is one pending ledger entry, becomes payable only after week close plus the flag-review window, and is cancelled (that goal only) by a flag confirmed in that window on its underlying events. | R1 | P08: "confirmed" means the flag reached status confirmed (the employer confirmed it, WF-33) inside the window | A reward entry is pending until week close plus the window; a confirmed flag in the window cancels that goal's entry only. | REWARDS.md:174 |
| RWD-07 | The employer's reward budget, per-period cap and every reward rule are stored before the period starts and readable by the driver from that moment. | R1 | — | A rule created after the period start is not applied to it; the driver can read stored rules from creation. | REWARDS.md:175 |
| RWD-08 | Rewards are paid in the pay run or released at once as recorded outside-rail payouts funded only from the employer's budget; a payout or a change of payout details needs a risk-based step-up. | R1 | UR-2 (record-only) | A reward payout is recorded against the employer's budget only; a payout-detail change without step-up is refused. | REWARDS.md:176 |
| RWD-09 | The notification set is the fixed list of section 2.9, generated on the device from synced data as template keys with parameters, and no template shames or names another driver. | R1 | — | Only listed templates are generated, locally; no template contains another driver's name or handle. | REWARDS.md:177 |
| RWD-10 | An employer's queries return only their own driver's progress and rewards, and the league tier only while the driver's share consent is on. | R1 | UR-6 (league is later: the league-tier clause waits with the league) | An employer query returns only that employer's own driver's progress and rewards; no other household's data. | REWARDS.md:178 |
| RWD-11 | The league is opt-in per driver, off by default, leavable at any time; per-season generated handle, weekly matched cohorts of about 20-30 with tiers, one-step promotion, a demotion zone and a base-tier floor. | later | UR-6 (room kept in design) | — | REWARDS.md:179 |
| RWD-12 | The league value is improvement over own baseline plus reliability, shrunk toward neutral by weeks of data and ranked by mean - k x spread; a driver below the minimum scheduled days is unranked that week. | later | UR-6 | — | REWARDS.md:180 |
| RWD-13 | The league display data holds the driver's percentile band, tier, the five handles above and below with positions and the gap to the next place, and never handle scores or the bottom of the cohort. | later | UR-6 | — | REWARDS.md:181 |
| RWD-14 | A week-to-week rise above the soft step counts at half, no rise exceeds the hard step, and an exceptional jump is held "under review" instead of ranked. | later | UR-6 | — | REWARDS.md:182 |
| RWD-15 | Event-stream screening removes the week from the league but not from the record, tells the driver why with the evidence, and repeated hits withdraw league participation for a period. | later | UR-6 | — | REWARDS.md:183 |
| RWD-16 | Each quarter the visible tiers reset softly while the hidden rating continues. | later | UR-6 | — | REWARDS.md:184 |
| RWD-17 | Once a week a phone sends the relay only its handle, league value and eligibility flag; the relay returns the cohort's handle-value list and stores no personal data. | later | UR-6 | — | REWARDS.md:185 |
| RWD-18 | Reward records stay 2 years on the phone, then move to the archive (not purged). | R1 | UR-8 | At 2 years a record leaves the phone only after the archive confirms it. | REWARDS.md:186 |
| RWD-19 | Every rule that affects the driver's score, rewards and eligibility is readable by the driver. | R1 | — | Each scoring, reward and eligibility rule is returned by the driver's rules query. | REWARDS.md:187 |
| RWD-20 | The driver sees what they did, earned and are owed each day without asking: gross accrued and net balance shown apart, daily figures stored, day boundary following the shift in local time, silence on zero-activity days. | R1 | — | The daily figure shows gross and net apart from a stored value; a zero-activity day produces no notice. | REWARDS.md:188 |
| RWD-21 | A goal reward counts clean scheduled days; its progress is derived from recorded events; a pure module with an injected clock emits a reward proposal and only the employer's approval writes the money; a flag is never a debit of paid money. | R1 | — | The module emits a proposal and writes no money; money is written only after employer approval; a flag creates no debit of paid money. | REWARDS.md:189 |
| RWD-22 | Goal and bonus thresholds are set so they are reachable in about 3-5 weeks, sanity-checked against the driver's recorded data. | R1 | — | A threshold is accepted only when the driver's recorded data reaches it in 3-5 weeks at the recent rate. | REWARDS.md:190 |
| RWD-23 | A threshold reward's window is rolling and resets on award, not monthly. | later | D-11 | — | REWARDS.md:191 |
| RWD-24 | The driver gets a push only on an increase of the day's gross figure. | later | D-11 | — | REWARDS.md:192 |

### 8. PRIVACY

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| PRV-001 | Each household is an isolated data domain with its own encryption keys, and no read crosses households. | R1 | Kept: household isolation is security between customers, not a collection limit | A read by household A's key of household B's data fails; each household has distinct keys. | PRIVACY.md:256 |
| PRV-002 | Access has three roles: employer (all household records), delegate (only the record types the employer names), and driver (all of their own data). | R1 | — | A delegate query returns only the named record types; a driver query returns only that driver's data. | PRIVACY.md:257 |
| PRV-003 | Each data stream has a legitimate-interest balancing record held with the household. | out | UR-9 (a balancing record exists only to limit collection; consent is given up front) | — | PRIVACY.md:258 |
| PRV-004 | Notice text is versioned and hashed, English primary with Urdu, and shown before each runtime permission. | R1 | — | Each runtime permission request is preceded by the notice, whose version and hash match the stored text, in English and Urdu. | PRIVACY.md:259 |
| PRV-005 | The consent log is granular, append-only and hash-chained, and kept on both phones. | R1 | UR-9: the log is kept; no deletion | A consent entry cannot be edited; the chain verifies; both phones hold the log. | PRIVACY.md:260 |
| PRV-006 | Consent to on-duty monitoring is a condition of on-duty work, given up front (PRV-024); a withdrawal is recorded in the consent log, sent to the employer as a flag, and takes effect at the next duty end, after which duty cannot start until consent is given again. Face-check consent keeps FACE-02. | R1 | UR-9, UR-7 | A withdrawal writes a log entry and an employer flag, capture continues until that duty ends, and the next duty start is refused until consent is given again. | PRIVACY.md:261 |
| PRV-007 | Location is captured only between shift start and shift end. | R1 | UR-7 (driver may not pause while on duty; consistent) | A fix is stored only between duty start and duty end; none outside it; no pause control exists on duty. | PRIVACY.md:262 |
| PRV-008 | A persistent notification is shown while any capture runs, and there is no hidden mode. | R1 | — | A notification is present whenever a capture runs; no setting hides it or the app icon. | PRIVACY.md:263 |
| PRV-009 | The app has no access to the microphone, screen, messages, contacts or other apps. | out | UR-9 (out as a rule; no R1 feature requests those permissions, DEFINITION §5) | — | PRIVACY.md:264 |
| PRV-010 | The app has no third-party analytics or advertising SDK and never shares or sells data. | R1 | Kept under A7 (no third-party services), not as a privacy limit | The dependency list has no analytics or advertising SDK; a network capture shows no third-party analytics host. | PRIVACY.md:265 |
| PRV-011 | Pay is deducted only on the employer's explicit confirmation of one flag, and the driver is then notified with the full evidence. | R1 | UR-10 | A deduction without the employer's confirmation of that flag cannot be posted; after confirmation the driver gets the evidence. | PRIVACY.md:266 |
| PRV-012 | Flags carry evidence and never act by themselves. | R1 | UR-5, UR-10 | A raised flag changes no pay, score or status without a human step. | PRIVACY.md:267 |
| PRV-013 | The anonymous league is opt-in, carries no identifier and enforces a minimum group size. | later | UR-6 (design keeps room) | — | PRIVACY.md:268 |
| PRV-014 | Face matching runs on the device only, under separate explicit consent, with a non-biometric fallback. | R1 | Kept under A7 and FACE D2 (on-device, no cloud face service) | A network capture shows no face data leaving the phone; a check without consent cannot start; the fallback path works. | PRIVACY.md:269 |
| PRV-015 | Deletion is automatic and tested: trails at 90 days, records at 2 years, the consent log 2 years after processing ends. | out | UR-9 (no retention-driven deletion; phone-to-archive moves are MOV-036, FUEL-017, PAY-021; face-check photos and selfies keep their 30-day rule, FACE-01, FACE-12) | — | PRIVACY.md:270 |
| PRV-016 | At shift close the trail is compacted, and full resolution is kept only around open flags. | out | UR-9 | — | PRIVACY.md:271 |
| PRV-017 | The driver can self-export as JSON and CSV plus a summary, with no approval needed. | R1 | — | A driver export request produces JSON, CSV and a summary without any employer action. | PRIVACY.md:272 |
| PRV-018 | The employer can export its household's data. | R1 | — | An employer export contains that household's records and no other household's. | PRIVACY.md:273 |
| PRV-019 | A breach procedure notifies within 72 hours and keeps a breach record. | R1 | — | A simulated breach produces notices within 72 hours and a stored breach record. | PRIVACY.md:274 |
| PRV-020 | No CNIC is stored unless a named workflow needs it, and if one does it is treated as sensitive. | out | UR-9 (proposal X3-3 decided: no CNIC field in R1 because no R1 workflow needs one; not a rule) | — | PRIVACY.md:275 |
| PRV-021 | The Play monitoring-app package is complete: flag, listing, disclosure, declaration with video, and Data safety. | R1 | Kept under A12 (Google Play policy), including the location declarations Play requires | The release checklist shows all five items present. | PRIVACY.md:276 |
| PRV-022 | Location is requested coarse first, and a fine-location justification is ready for Android 17. | out | UR-9 | — | PRIVACY.md:277 |
| PRV-023 | Any relay or server is hosted in Pakistan. | out | UR-9 (hosting is chosen by the architecture for cost and latency, ledger G-48; the data-location legal risk is in OPEN-RISKS) | — | PRIVACY.md:278 |
| PRV-024 | The written driver contract record carries the monitoring clause, which also states that flags and face checks are evidence, never an automatic decision. | R1 | UR-11 (proposal P2 accepted) | The contract record has the clause with version and acceptance time before duty start, and the clause text states that flags and face checks are evidence, never an automatic decision. | PRIVACY.md:279 |
| PRV-025 | A driver under 18 is refused or limited. | R1 | — | A driver with a date of birth under 18 is refused or limited. | PRIVACY.md:280 |
| PRV-026 | An EU/UK launch has a DPIA document, a private-use pause and no driver scoring. | later | UR-7 (forbids a driver pause on duty; this EU/UK private-use pause is a later market item) | — | PRIVACY.md:281 |
| PRV-027 | The household archive on the product's own cheap-storage server exists in R1, keeps every record with no automatic deletion, and is readable by the household's roles. | R1 | D-13 (UR-8, UR-9) | Each record type that leaves a phone is fetchable from the archive by the household's roles and by no other household. | PRIVACY.md:282 |
| PRV-028 | US state notice laws are complied with. | later | — | — | PRIVACY.md:283 |
| PRV-029 | Consent events carry an ordering guard: an out-of-order or replayed old "given" never re-grants consent. | R1 | — | A replayed old "given" after a withdrawal leaves consent withdrawn. | PRIVACY.md:284 |
| PRV-030 | Deletion anonymises PII rows while operational rows survive. | out | UR-9 (no deletion, so no anonymise-on-delete) | — | PRIVACY.md:285 |
| PRV-031 | A delegate's reads return a minimised view that strips name, phone, address, coordinates, timeline, payments and route. | out | UR-9 (no limit on what a delegate sees beyond the record types the employer names, PRV-002) | — | PRIVACY.md:286 |

### 9. EMS-GAP-SCAN (R1 rows)

Changed by holds the mapped paper requirement ids and any ruling effect.

| Id | Requirement | Release | Changed by | Acceptance criterion | Source |
|---|---|---|---|---|---|
| G-01 | Pay week Mon..Sun ending the latest Sunday; export cut Sunday 23:00 shop time; 1 h misfire grace (scan note: the period must be the employer's choice, keep the local-zone rule and an explicit cut time). | R1 | Maps to PAY-008 | A pay period set by the employer with an explicit cut time in the household's local zone closes at that time. | EMS-GAP-SCAN.md:41 |
| G-02 | Pay document carries the evidence flags (mock GPS, outside fence, clock drift, no location, no selfie, order) so a pay decision sees them. | R1 | Maps to WF-35 (also MOV-033, INT-32) | The pay data for a day lists that day's flags of those kinds. | EMS-GAP-SCAN.md:42 |
| G-03 | `hours` = worked_minutes/60 to one decimal (6-minute steps); scan verdict "do not port" (carry minutes, round once in pay). | not ported (replaced by WF-12) | Maps to WF-12 | — | EMS-GAP-SCAN.md:43 |
| G-04 | One pay file per (household, from, to); a re-run returns the old file; scan adds numbered revisions, never overwrite. | R1 | Maps to PAY-008 | A re-run of the same period returns one file; a late correction produces revision n+1 and the old file is unchanged. | EMS-GAP-SCAN.md:44 |
| G-05 | Late-sync audit: rows that landed more than 24 h after device time; pay exports whose window overlaps a back-filled day are stale. | R1 | Maps to MOV-045 | A pay window touched by data arriving after close is marked stale. | EMS-GAP-SCAN.md:45 |
| G-06 | Five ledger kinds, kind decides sign, unsigned integer minor units, amount > 0, client_id unique; A8 deduction = adjustment_debit with employer confirmation. | R1 | Maps to PAY-001, PAY-004, PAY-012 (PAY-012 is now R1, UR-10); UR-3 for the deduction floor | A deduction is recorded as the adjustment_debit kind only after employer confirmation; a zero or negative amount is rejected. | EMS-GAP-SCAN.md:46 |
| G-07 | occurred_on (event date) vs created_at; periods read occurred_on. | R1 | Maps to PAY-003 | A back-entered advance lands in the period of its event date, not its creation date. | EMS-GAP-SCAN.md:47 |
| G-08 | Mandatory human note on every row, shown to the worker. | R1 | Maps to PAY-020 | A ledger row without a reason or note is rejected; the driver sees it. | EMS-GAP-SCAN.md:48 |
| G-09 | Void + re-log; reason up to 512 characters, voided_by, voided_at; void of a voided row is a no-op keeping the first reason. | R1 | Maps to PAY-003 | A second void of a voided row changes nothing and keeps the first reason. | EMS-GAP-SCAN.md:49 |
| G-10 | Balance = signed sum of non-voided rows computed from the same sign map in one place. | R1 | Maps to PAY-002 | Only one function computes balances, and it equals the signed sum of non-voided rows. | EMS-GAP-SCAN.md:50 |
| G-11 | Advance available = max(0, min(balance, accrued x bps / 10000, absolute cap)); cooldown from last disbursement; all policy ships OFF; accrual windowed to the pay period. | R1 | Maps to PAY-011 | An advance above the formula is refused; a request inside the cooldown is refused; the policy is off by default. | EMS-GAP-SCAN.md:51 |
| G-12 | One open request (pending or failed); fixed order of checks; available_snapshot frozen on the request. | R1 | Maps to PAY-011 | A second request while one is open is refused; the snapshot on a request does not change. | EMS-GAP-SCAN.md:52 |
| G-13 | Approval re-checks only "never more than the balance owed"; caps, cooldown, switch deliberately not re-applied. | R1 | Maps to PAY-011, PAY-012 | An approval above the balance owed is refused; an approval within it passes even if the cooldown has changed. | EMS-GAP-SCAN.md:53 |
| G-14 | Exactly-once disbursement: rail failure leaves the request failed with no money row; success writes one row keyed by a pre-minted client id; the rail forwards the idempotency key. | R1 | Maps to PAY-017; UR-2 (rail seam is the outside connection; payouts recorded only) | A rail failure leaves no money row; a retry with the same key writes at most one row. | EMS-GAP-SCAN.md:54 |
| G-16 | One writer per household ledger serialises every money decision (a per-household lock is needed on phones too). | R1 | Maps to PAY-007 | Two concurrent money decisions on one household are applied one after the other, never interleaved. | EMS-GAP-SCAN.md:56 |
| G-17 | Hash chain: SHA-256(version, payload, prev), genesis 64 zeros, positional JSON array, no ASCII escaping, UTC 6-digit micros, gapless sequence, one create and at most one void per row. | R1 | Maps to PAY-026 | A fixture chain reproduces stored hashes; a changed row breaks verification. | EMS-GAP-SCAN.md:57 |
| G-18 | Verify = recompute + reconcile against live tables; 12 issue kinds; an empty subject reports orphans loudly; runs under the same lock. | R1 | Maps to PAY-027 | Verify reports each seeded issue kind and orphan, and runs under the household writer. | EMS-GAP-SCAN.md:58 |
| G-20 | Honest limit: a cut tail still verifies; the only check is comparing an old kept head hash, weekly and monthly. | R1 | Maps to PAY-028 | A chain cut after the kept head is reported by the comparison. | EMS-GAP-SCAN.md:60 |
| G-21 | Backfill and runtime share one module; rule: never rebuild the chain from current rows; migrations append. | R1 | Architecture-owned: traced to P09 (no product requirement) | A migration test shows the chain is never recomputed from current rows after a downgrade and upgrade. | EMS-GAP-SCAN.md:61 |
| G-23 | Payment void stamps (voided_at/by), captured_at kept only inside a trust window, reason required for a manager entry on a closed record. | R1 | Maps to INT-26 (capture-time trust window) and PAY-003 / WF-04 (reason on a correction) | A capture time outside the trust window is not kept as given; a manager entry on a closed record needs a reason. | EMS-GAP-SCAN.md:63 |
| G-24 | Rates snapshotted onto the document; an earning row is a frozen amount. | R1 | Maps to PAY-031 (new) | A pay run keeps the rate it was computed with after the rate changes. | EMS-GAP-SCAN.md:64 |
| G-25 | Rounding is inconsistent in EMS; one integer rounding rule in the shared Rust core, used by app and server. | R1 | Maps to PAY-004 (WF-12) | The same input gives the same paisa result in app and server code; one rounding function exists. | EMS-GAP-SCAN.md:65 |
| G-36 | Constant-time compare on bytes (a str compare raises for non-ASCII input and turns auth into a 500). | R1 | Architecture-owned: traced to P09 (no product requirement) | A credential compare with non-ASCII input returns failure, not an error, and is constant time. | EMS-GAP-SCAN.md:76 |
| G-38 | Selfie is a pointer pending to uploaded; the punch stays valid; oversize purged; 24 h grace over 14 days; only mobile punches owe evidence. | later | Maps to LT-3 (D-08) | — | EMS-GAP-SCAN.md:78 |
| G-39 | Evidence flags computed in one function so board, grid and pay agree. | R1 | Maps to INT-32 | Board, grid and pay show identical flags for the same input. | EMS-GAP-SCAN.md:79 |
| G-40 | Phone arrival gate: a confident fix over 250 m is refused with distance, radius widened to the fence, tap-time only, an offline-queued punch replays ungated; navigation via a free map deep link. | R1 | Maps to MOV-025 (paper: warns, never blocks); navigation hand-off is a generic map intent to whatever map app is installed; the product calls no map API (UR-1) | The arrival check warns with a distance and does not block the punch. | EMS-GAP-SCAN.md:80 |
| G-41 | Client pre-check mirrors the server close guard so no doomed capture or orphan upload happens; outbox ids are stable per action so a repeated tap is last-write-wins. | R1 | Maps to WF-25 (WF-02 for the stable ids) | A repeated tap on one action yields one event; a close that the guard would refuse is refused before capture. | EMS-GAP-SCAN.md:81 |
| G-42 | Form rules: rupees to integer paisa at the boundary; rows need a name and price > 0; qty >= 1; empty fuel = auto; pre-fill from the existing record. | out | Maps to FUEL-036 (D-06); the paisa rule is PAY-004 | — | EMS-GAP-SCAN.md:82 |
| G-43 | Auto fuel resolving under 1 km on a visit prompts manual entry. | out | Maps to FUEL-037 (D-06) | — | EMS-GAP-SCAN.md:83 |
| G-44 | A payment record is never created before its discount/negotiation is saved; default payment = negotiated - received; duplicate pending amount warns. | out | A customer-billing rule; My Driver has no customer billing (a household pays its own driver) | — | EMS-GAP-SCAN.md:84 |
| G-45 | Sequencing: new client outbox before server money guards; accept late payments and flag, never reject. | R1 | Architecture-owned: traced to P09 (no product requirement) | A late payment is accepted and flagged, never rejected. | EMS-GAP-SCAN.md:85 |
| G-48 | Measured: serial round trips per request add latency; place the small server near users and keep requests few. | R1 | Architecture-owned: traced to P09 (no product requirement) | The deployment record places the server in the users' region; no screen request needs more round trips than the stated budget. | EMS-GAP-SCAN.md:88 |
| G-49 | Jobs run single-replica and are idempotent; every trigger carries the household zone; one failing job never kills the scheduler. | R1 | Architecture-owned: traced to P09 (no product requirement) | A job run twice has the same effect; a failing job does not stop the others. | EMS-GAP-SCAN.md:89 |
| G-52 | EMS has no payroll engine, rate table, settlement run, payment rail or custody rule; My Driver designs pay periods, rates, release, the employer-confirmed deduction and custody on top of G-06..G-25. | R1 | Maps to PAY-008, PAY-009, PAY-010, PAY-012 (R1) and PAY-016 (later, D-01) | The acceptance criteria of PAY-008, PAY-009, PAY-010 and PAY-012 pass. | EMS-GAP-SCAN.md:40 |

### Counts

| Section | Rows | R1 | later | out | other |
|---|---|---|---|---|---|
| 1. LOCATION-PRESENCE | 47 | 45 | 2 | 0 | 0 |
| 2. INTEGRITY | 33 | 29 | 4 | 0 | 0 |
| 3. FUEL-MILEAGE | 38 | 26 | 9 | 3 | 0 |
| 4. FACE-CHECKS | 24 | 18 | 6 | 0 | 0 |
| 5. WORKFLOW | 39 | 37 | 2 | 0 | 0 |
| 6. PAY-LEDGER | 31 | 25 | 6 | 0 | 0 |
| 7. REWARDS | 24 | 15 | 9 | 0 | 0 |
| 8. PRIVACY | 31 | 19 | 3 | 9 | 0 |
| 9. EMS-GAP-SCAN | 34 | 29 | 1 | 3 | 1 |
| Total | 301 | 243 | 42 | 15 | 1 |

The one "other" row is G-03 (not ported, replaced by WF-12).

### Unsettled

none

## 4. Feature specification per domain (R1)

Each feature below is the set of R1 rows named; its acceptance criteria are those rows' criteria in §3.

- **Duty and location** (MOV-001 to MOV-005, MOV-029, MOV-034, MOV-039 to MOV-041): duty starts and stops only by the driver's tap; a foreground location service with a persistent notification samples at high accuracy while moving and balanced while stopped (MOV-006 to MOV-009); no off-duty capture, no pause, no locate-now.
- **Places, presence and attendance** (MOV-011, MOV-015 to MOV-028, MOV-030 to MOV-032, MOV-043, MOV-047, INT-21 to INT-23, INT-25): named circular places, geofence events confirmed by a fresh fix into inside/outside/unknown, BSSID promotion on crossings only, shifts with grace, present/late/no-show per day.
- **Trips, live view and trail** (MOV-010, MOV-012 to MOV-014, MOV-035 to MOV-038, MOV-042, MOV-045, MOV-046): trips with path-sum distance and coverage, the on-duty live view through the product's relay, the trail on the phone 90 days then the archive, map tiles self-hosted or bundled.
- **Integrity** (INT-01 to INT-17, INT-24, INT-26 to INT-29, INT-31 to INT-33): hardware-attested keys rotated per shift, every record signed and chained, heads witnessed by the employer app and the relay, relay time anchors, raw signals per fix, one flag engine, evidence packages verifiable offline.
- **Fuel and mileage** (FUEL-001 to FUEL-018, FUEL-023 to FUEL-029, FUEL-038): fuel events with in-app photos, odometer readings at shift start, end and each fill, odometer-vs-GPS check, per-vehicle baselines, rule and statistical flags with evidence bundles in English and Urdu, the employer's confirm-to-deduct, several vehicles per household.
- **Face checks** (FACE-01 to FACE-16, FACE-20, FACE-21): employer-set mode per driver, separate face consent, on-device detection, liveness and 1:1 matching, template never leaves the phone, failed checks as flags, evidence photos and selfies deleted after 30 days.
- **Workflow and SOPs** (WF-01 to WF-35, WF-38, WF-39): append-only events, versioned duty rules, hours without rounding, the Punjab preset, checklists bound to pause points or schedules, errands, the evidence-gap report, every flag to the employer with the confirm option, the daily digest, hand-over to pay.
- **Pay** (PAY-001 to PAY-015, PAY-017, PAY-019 to PAY-021, PAY-025 to PAY-029, PAY-031): the double-entry pay book on both phones with one posting device, pay runs with revisions, record-only release, the employer's floor, advances, employer-confirmed deductions, expenses, the outside-rail payout port, chain, verify, witnessed heads, the archive copy.
- **Rewards** (RWD-01 to RWD-10, RWD-18 to RWD-22): the weekly score and own-past baseline, accepted goals, streaks, pending rewards with a flag window, rules readable by the driver, daily earnings, employer-funded record-only payouts.
- **Consent, roles and release** (PRV-001, PRV-002, PRV-004 to PRV-008, PRV-010 to PRV-012, PRV-014, PRV-017 to PRV-019, PRV-021, PRV-024, PRV-025, PRV-027, PRV-029): household isolation, three roles, notices and the up-front consent log, exports, breach notices, the Play monitoring-app package, the contract record, the household archive.
- **Architecture-owned R1 items** (no product requirement; P09 and its ADRs carry them): EMS gap rows G-21, G-36, G-45, G-48, G-49 and the 115 architecture-owned ledger rows of §6.

## 5. Non-goals (R1)

- No UI or UX design (X1); screens are named only. The "three things per page" rule stays parked.
- No device in the car (A4): no OBD, beacon or car hardware (INT-18, FUEL-021, P-b later).
- The product holds no money (UR-2): no wallet book, custody or reconciliation (PAY-016, PAY-018, PAY-022 later).
- No league (UR-6): RWD-11 to RWD-17, PRV-013 later; the design keeps its seams.
- No driver explanation, reply, note or voice input on flags, steps, errands or deductions (A8).
- No automatic deduction, decision or status change from a flag (UR-10).
- No third-party cloud API: no Google Maps cloud services, routing, cloud face, analytics or advertising (A7, UR-1).
- No location pause on duty (UR-7) and no off-duty tracking or locate-now (MOV-002).
- No microphone, screen, messages, contacts or other-app access: no R1 feature needs them (PRINCIPLES §3).
- No on-device OCR, map matching, polygons, accelerometer cross-check, OSNMA, second time anchor, face-model certification or screen-light challenge (FUEL-019, FUEL-020, MOV-018, INT-30, INT-20, INT-19, FACE-19, FACE-18: later).
- No per-km auto fuel, completion-form fuel rules or tank model (FUEL-033, FUEL-035 to FUEL-037).
- No statutory deductions, multi-currency, other countries' hours presets, EU/UK or US market items (PAY-023, PAY-024, WF-36, PRV-026, PRV-028: later).
- No customer billing (G-44 out).

## 6. EMS trace

### 6.1 Every R1 row of the port ledger (PL) and the gap scan (GS)

#### Counts

- traced: 224
- architecture-owned: 115
- out: 1
- rows in total: 340; rows mapped by P08 in §6.2: 38; GAP rows left: 0

#### Trace

| Row | Owner | Requirement ids (final release) | Status |
|---|---|---|---|
| PL RK-01 | P26 pay-ledger | PAY-026 (R1), PAY-003 (R1), PAY-007 (R1), PAY-029 (R1), PAY-028 (R1), PAY-030 (later) | traced |
| PL RK-02 | P27 rewards | RWD-20 (R1), RWD-24 (later), RWD-22 (R1), RWD-23 (later) | traced |
| PL RK-03 | P27 rewards | RWD-21 (R1), RWD-22 (R1), RWD-23 (later) | traced |
| PL RK-04 | P27 rewards | RWD-04, RWD-20, PAY-011 (R1); principle PR-9; the additive-only half is replaced by A8/UR-10 (PAY-012) | traced (P08 mapping, §6.2) |
| PL RK-05 | P26 pay-ledger | PAY-005, PAY-003, PAY-008, WF-14 (R1) | traced (P08 mapping, §6.2) |
| PL RK-06 | architecture | - | architecture-owned (traced to P09) |
| PL RK-07 | P25 workflow | WF-24 (R1), WF-02 (R1) | traced |
| PL RK-08 | P28 privacy | PRV-005 (R1); PRV-013 (later, UR-6); PII zones out (UR-9) | traced (P08 mapping, §6.2) |
| PL RK-09 | P25 workflow | WF-04 (R1), WF-01 (R1), WF-05 (R1) | traced |
| PL RK-10 | architecture | - | architecture-owned (traced to P09) |
| PL RK-12 | architecture | - | architecture-owned (traced to P09) |
| PL MV-1 | P22 integrity | INT-21 (R1) | traced |
| PL MV-2 | P21 location-presence | MOV-031 (R1), MOV-007 (R1) | traced |
| PL MV-3 | P23 fuel-mileage | FUEL-023 (R1), FUEL-024 (R1), FUEL-025 (R1) | traced |
| PL MV-4 | P22 integrity | INT-22, INT-24, INT-26, INT-33, FACE-21 (R1) | traced (P08 mapping, §6.2) |
| PL MV-5 | P26 pay-ledger | PAY-026 (R1), PAY-003 (R1), PAY-007 (R1), PAY-028 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| PL MV-6 | architecture | - | architecture-owned (traced to P09) |
| PL S1-01 | architecture | - | architecture-owned (traced to P09) |
| PL S1-03 | architecture | - | architecture-owned (traced to P09) |
| PL S1-08 | architecture | - | architecture-owned (traced to P09) |
| PL S1-09 | architecture | - | architecture-owned (traced to P09) |
| PL S1-10 | architecture | - | architecture-owned (traced to P09) |
| PL S1-11 | architecture | - | architecture-owned (traced to P09) |
| PL S1-19 | architecture | - | architecture-owned (traced to P09) |
| PL S1-20 | architecture | - | architecture-owned (traced to P09) |
| PL S1-21 | P23 fuel-mileage | FUEL-023 (R1), FUEL-005 (R1) | traced |
| PL S1-22 | architecture | - | architecture-owned (traced to P09) |
| PL S1-23 | architecture | - | architecture-owned (traced to P09) |
| PL S2-01 | P21 location-presence | MOV-021 (R1), MOV-020 (R1), MOV-024 (R1), MOV-017 (R1) | traced |
| PL S2-02 | P21 location-presence | MOV-022 (R1), MOV-020 (R1) | traced |
| PL S2-03 | P21 location-presence | MOV-020 (R1), MOV-019 (R1) | traced |
| PL S2-04 | P21 location-presence | MOV-022 (R1) | traced (P08 mapping, §6.2) |
| PL S2-05 | P21 location-presence | MOV-022 (R1), MOV-020 (R1) | traced |
| PL S2-06 | P22 integrity | INT-21 (R1) | traced |
| PL S2-07 | P22 integrity | INT-22 (R1), INT-21 (R1) | traced |
| PL S2-08 | architecture | - | architecture-owned (traced to P09) |
| PL S2-09 | P21 location-presence | MOV-044 (later), MOV-011 (R1) | traced |
| PL S2-10 | P22 integrity | INT-23 (R1), INT-21 (R1) | traced |
| PL S2-11 | P21 location-presence | MOV-040 (R1), MOV-039 (R1) | traced |
| PL S2-12 | P21 location-presence | MOV-007 (R1), MOV-005 (R1) | traced |
| PL S2-13 | P21 location-presence | MOV-026 (R1) | traced |
| PL S2-14 | architecture | - | architecture-owned (traced to P09) |
| PL S2-15 | architecture | - | architecture-owned (traced to P09) |
| PL S2-17 | P21 location-presence | MOV-017 (R1) | traced |
| PL S2-18 | P21 location-presence | MOV-017 (R1) | traced |
| PL S2-20 | P21 location-presence | MOV-028 (R1), MOV-027 (R1), MOV-020 (R1) | traced |
| PL S2-21 | P22 integrity | INT-24 (R1) | traced |
| PL S2-24 | architecture | - | architecture-owned (traced to P09) |
| PL S3-01 | P21 location-presence | MOV-001 (R1) | traced |
| PL S3-02 | P21 location-presence | MOV-042 (R1) | traced |
| PL S3-03 | P22 integrity | INT-25 (R1), INT-21 (R1) | traced |
| PL S3-04 | P24 face-checks | FACE-20 (R1), FACE-01 (R1) | traced |
| PL S3-05 | P25 workflow | WF-01 (R1), WF-04 (R1) | traced |
| PL S3-06 | P25 workflow | MOV-027, WF-05, WF-06 (R1) | traced (P08 mapping, §6.2) |
| PL S3-07 | P26 pay-ledger | PAY-008 (R1), WF-35 (R1) | traced |
| PL S3-08 | architecture | - | architecture-owned (traced to P09) |
| PL S3-09 | P21 location-presence | MOV-043 (R1), MOV-022 (R1) | traced |
| PL S3-10 | P21 location-presence | MOV-036 (R1), MOV-037 (R1) | traced |
| PL S3-11 | P25 workflow | WF-06 (R1) | traced |
| PL S3-12 | P25 workflow | WF-04 (R1), WF-01 (R1) | traced |
| PL S3-13 | P26 pay-ledger | PAY-008 (R1) | traced |
| PL S3-14 | P25 workflow | WF-09 (R1), WF-05 (R1) | traced |
| PL S3-15 | P25 workflow | WF-09 (R1), WF-05 (R1) | traced |
| PL S3-16 | P21 location-presence | MOV-013 (R1), MOV-012 (R1), MOV-033 (R1), MOV-031 (R1), MOV-007 (R1) | traced |
| PL S3-17 | P21 location-presence | MOV-032 (R1), MOV-010 (R1), MOV-031 (R1) | traced |
| PL S3-18 | P21 location-presence | MOV-003 (R1), MOV-030 (R1), MOV-031 (R1), MOV-007 (R1) | traced |
| PL S3-19 | P22 integrity | INT-25 (R1), INT-21 (R1) | traced |
| PL S3-20 | P28 privacy | MOV-001, MOV-003, MOV-004, PRV-007 (R1) | traced (P08 mapping, §6.2) |
| PL S3-21 | P28 privacy | MOV-002 (R1) | traced (P08 mapping, §6.2) |
| PL S3-22 | P25 workflow | WF-08 (R1), WF-04 (R1) | traced |
| PL S3-23 | architecture | - | architecture-owned (traced to P09) |
| PL S3-27 | P25 workflow | WF-15 (R1) | traced |
| PL S3-28 | P25 workflow | WF-06 (R1) | traced |
| PL S3-29 | P21 location-presence | MOV-032 (R1), MOV-010 (R1), MOV-031 (R1) | traced |
| PL S3-30 | P21 location-presence | MOV-032 (R1), MOV-010 (R1), MOV-031 (R1) | traced |
| PL S3-31 | P24 face-checks | FACE-01 (R1) | traced |
| PL S3-32 | P21 location-presence | MOV-011 (R1), MOV-009 (R1), MOV-017 (R1) | traced |
| PL S3-33 | P22 integrity | INT-26 (R1), INT-09 (R1) | traced |
| PL S4-01 | P21 location-presence | MOV-007 (R1), MOV-005 (R1) | traced |
| PL S4-02 | architecture | - | architecture-owned (traced to P09) |
| PL S4-03 | P22 integrity | INT-26 (R1), INT-09 (R1) | traced |
| PL S4-04 | P21 location-presence | MOV-010 (R1), MOV-009 (R1) | traced |
| PL S4-05 | P22 integrity | INT-24 (R1) | traced |
| PL S4-06 | P21 location-presence | MOV-006 (R1), MOV-005 (R1) | traced |
| PL S4-07 | P21 location-presence | MOV-016 (R1), MOV-019 (R1) | traced |
| PL S4-08 | P22 integrity | INT-27 (R1), INT-11 (R1) | traced |
| PL S4-09 | P23 fuel-mileage | FUEL-024 (R1), FUEL-005 (R1) | traced |
| PL S4-10 | P23 fuel-mileage | FUEL-030 (later) | traced, requirement later/out: FUEL-030 later |
| PL S4-11 | P23 fuel-mileage | FUEL-031 (later) | traced, requirement later/out: FUEL-031 later |
| PL S4-12 | P23 fuel-mileage | FUEL-032 (later) | traced, requirement later/out: FUEL-032 later |
| PL S4-13 | P23 fuel-mileage | FUEL-033 (out), FUEL-012 (R1) | traced |
| PL S4-14 | P22 integrity | INT-26 (R1), INT-09 (R1) | traced |
| PL S4-15 | architecture | - | architecture-owned (traced to P09) |
| PL S4-17 | architecture | - | architecture-owned (traced to P09) |
| PL S4-19 | architecture | - | architecture-owned (traced to P09) |
| PL S4-23 | P21 location-presence | MOV-010 (R1), MOV-009 (R1) | traced |
| PL S4-24 | P21 location-presence | MOV-001 (R1), MOV-003 (R1), MOV-030 (R1) | traced |
| PL S4-25 | P23 fuel-mileage | FUEL-003 (R1), FUEL-006 (R1), FUEL-007 (R1) | traced |
| PL S5-01 | P25 workflow | WF-02 (R1), WF-01 (R1), WF-22 (R1) | traced |
| PL S5-02 | architecture | - | architecture-owned (traced to P09) |
| PL S5-03 | architecture | - | architecture-owned (traced to P09) |
| PL S5-04 | architecture | - | architecture-owned (traced to P09) |
| PL S5-05 | P25 workflow | WF-28 (R1) | traced |
| PL S5-06 | P25 workflow | WF-25 (R1) | traced |
| PL S5-07 | P25 workflow | WF-19, FUEL-003 (R1); closing never blocks (WF-23) | traced (P08 mapping, §6.2) |
| PL S5-09 | P26 pay-ledger | PAY-003 (R1), PAY-008 (R1) | traced |
| PL S5-10 | P25 workflow | WF-31 (R1), WF-30 (R1) | traced |
| PL S5-11 | P21 location-presence | MOV-025 (R1) | traced |
| PL S5-12 | P25 workflow | WF-26 (R1) | traced |
| PL S5-13 | P25 workflow | WF-24 (R1), WF-02 (R1) | traced |
| PL S5-17 | architecture | - | architecture-owned (traced to P09) |
| PL S5-24 | P25 workflow | WF-16 (R1), WF-18 (R1) | traced |
| PL S5-25 | P25 workflow | WF-16 (R1) | traced |
| PL S5-27 | architecture | - | architecture-owned (traced to P09) |
| PL S5-28 | P25 workflow | WF-28 (R1) | traced |
| PL S6-01 | P22 integrity | INT-33 (R1), INT-27 (R1), INT-11 (R1), INT-12 (R1), INT-24 (R1), INT-03 (R1) | traced |
| PL S6-02 | P22 integrity | INT-22 (R1), INT-21 (R1) | traced |
| PL S6-03 | P22 integrity | INT-26 (R1), INT-09 (R1) | traced |
| PL S6-04 | P22 integrity | INT-23 (R1), INT-21 (R1) | traced |
| PL S6-05 | P24 face-checks | FACE-01 (R1), FACE-20 (R1) | traced |
| PL S6-06 | P22 integrity | INT-25 (R1), INT-21 (R1) | traced |
| PL S6-07 | P22 integrity | INT-28 (R1), INT-10 (R1) | traced |
| PL S6-08 | P23 fuel-mileage | FUEL-024 (R1), FUEL-005 (R1) | traced |
| PL S6-09 | P23 fuel-mileage | FUEL-031 (later) | traced, requirement later/out: FUEL-031 later |
| PL S6-10 | P22 integrity | INT-29 (R1), INT-06 (R1) | traced |
| PL S6-11 | P26 pay-ledger | PAY-026 (R1), PAY-027 (R1), PAY-028 (R1), PAY-029 (R1) | traced |
| PL S6-12 | architecture | - | architecture-owned (traced to P09) |
| PL S6-13 | architecture | - | architecture-owned (traced to P09) |
| PL NP-01 | P22 integrity | INT-01 (R1) | traced |
| PL NP-03 | P23 fuel-mileage | FUEL-001 (R1), FUEL-003 (R1) | traced |
| PL NP-04 | P22 integrity | INT-06 (R1), INT-05 (R1) | traced |
| PL NP-05 | architecture | - | architecture-owned (traced to P09) |
| PL S7-06 | architecture | - | architecture-owned (traced to P09) |
| PL S7-09 | P22 integrity | INT-24 (R1) | traced |
| PL S7-10 | P27 rewards | RWD-09 (R1) | traced (P08 mapping, §6.2) |
| PL S7-13 | architecture | - | architecture-owned (traced to P09) |
| PL S7-14 | P25 workflow | WF-13 (R1), WF-23 (R1) | traced |
| PL S7-23 | P27 rewards | RWD-04 (R1); RWD-11 (later, UR-6) | traced (P08 mapping, §6.2) |
| PL S8-01 | architecture | - | architecture-owned (traced to P09) |
| PL S8-02 | architecture | - | architecture-owned (traced to P09) |
| PL S8-03 | architecture | - | architecture-owned (traced to P09) |
| PL S8-04 | architecture | - | architecture-owned (traced to P09) |
| PL S8-05 | architecture | - | architecture-owned (traced to P09) |
| PL S8-06 | architecture | - | architecture-owned (traced to P09) |
| PL S8-07 | architecture | - | architecture-owned (traced to P09) |
| PL S8-08 | P26 pay-ledger | PAY-005 (R1) | traced |
| PL S8-09 | architecture | - | architecture-owned (traced to P09) |
| PL S8-10 | architecture | - | architecture-owned (traced to P09) |
| PL S8-11 | architecture | - | architecture-owned (traced to P09) |
| PL S8-12 | architecture | - | architecture-owned (traced to P09) |
| PL S8-13 | architecture | - | architecture-owned (traced to P09) |
| PL S8-14 | architecture | - | architecture-owned (traced to P09) |
| PL S9-01 | architecture | - | architecture-owned (traced to P09) |
| PL S9-04 | architecture | - | architecture-owned (traced to P09) |
| PL S9-05 | P26 pay-ledger | PAY-011, PAY-031 (R1); FUEL-033 per-km rate (out, D-06) | traced (P08 mapping, §6.2) |
| PL S9-06 | architecture | - | architecture-owned (traced to P09) |
| PL S10-04 | P21 location-presence | MOV-041 (R1), MOV-027 (R1), MOV-015 (R1) | traced |
| PL S10-05 | P21 location-presence | MOV-016 (R1), MOV-019 (R1) | traced |
| PL S10-06 | architecture | - | architecture-owned (traced to P09) |
| PL S10-07 | architecture | - | architecture-owned (traced to P09) |
| PL S10-10 | P26 pay-ledger | PAY-008 (R1), WF-35 (R1) | traced |
| PL S10-11 | P21 location-presence | MOV-042 (R1) | traced |
| PL S10-12 | P25 workflow | WF-31 (R1), WF-30 (R1) | traced |
| PL S10-15 | P26 pay-ledger | PAY-008 (R1), WF-35 (R1) | traced |
| PL S10-16 | architecture | - | architecture-owned (traced to P09) |
| PL S10-17 | architecture | - | architecture-owned (traced to P09) |
| PL S10-19 | P26 pay-ledger | PAY-027 (R1), PAY-026 (R1), PAY-007 (R1), PAY-028 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| PL S10-21 | architecture | - | architecture-owned (traced to P09) |
| PL S10-22 | P27 rewards | RWD-01 (R1) | traced (P08 mapping, §6.2) |
| PL S10-23 | P27 rewards | RWD-01 to RWD-08 (R1) | traced (P08 mapping, §6.2) |
| PL S10-24 | P26 pay-ledger | PAY-001, PAY-003, PAY-004 (R1) | traced (P08 mapping, §6.2) |
| PL S10-25 | P26 pay-ledger | PAY-011 (R1), PAY-010 (R1) | traced |
| PL S10-26 | P26 pay-ledger | PAY-017 (R1) | traced |
| PL S10-27 | P26 pay-ledger | PAY-026 (R1), PAY-003 (R1), PAY-007 (R1), PAY-028 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| PL S10-29 | architecture | - | architecture-owned (traced to P09) |
| PL S10-30 | architecture | - | architecture-owned (traced to P09) |
| PL S10-31 | P25 workflow | WF-32 (R1) | traced |
| PL S10-32 | architecture | - | architecture-owned (traced to P09) |
| PL S10-33 | P23 fuel-mileage | FUEL-034 (later) | traced, requirement later/out: FUEL-034 later |
| PL S10-34 | architecture | - | architecture-owned (traced to P09) |
| PL S10-35 | P27 rewards | RWD-01 (R1) | traced (P08 mapping, §6.2) |
| PL S10-36 | P26 pay-ledger | PAY-008 (R1), WF-35 (R1) | traced |
| PL S11-01 | P23 fuel-mileage | FUEL-001 (R1), FUEL-008 (R1), FUEL-009 (R1), PAY-014 (R1) | traced |
| PL S11-02 | P23 fuel-mileage | FUEL-003, FUEL-006 (R1) | traced (P08 mapping, §6.2) |
| PL S11-03 | P23 fuel-mileage | FUEL-004, FUEL-007, FUEL-010 (R1) | traced (P08 mapping, §6.2) |
| PL S11-04 | P21 location-presence | MOV-010 (R1), MOV-009 (R1) | traced |
| PL S11-05 | P23 fuel-mileage | FUEL-026 (R1), FUEL-004 (R1) | traced |
| PL S11-06 | P21 location-presence | MOV-017 (R1) | traced |
| PL S11-07 | architecture | - | architecture-owned (traced to P09) |
| PL S11-08 | architecture | - | architecture-owned (traced to P09) |
| PL S11-09 | P25 workflow | WF-16 (R1) | traced |
| PL S11-10 | P27 rewards | RWD-03, RWD-06, RWD-21, PAY-015 (R1) | traced (P08 mapping, §6.2) |
| PL S11-11 | P27 rewards | RWD-05, RWD-06 (R1); league RWD-11 (later, UR-6) | traced (P08 mapping, §6.2) |
| PL S11-13 | P22 integrity | INT-01 (R1) | traced |
| PL S11-15 | architecture | - | architecture-owned (traced to P09) |
| PL S11-16 | architecture | - | architecture-owned (traced to P09) |
| PL S11-17 | P25 workflow | WF-06 (R1) | traced |
| PL S11-18 | P26 pay-ledger | RWD-04, RWD-20, PAY-006 (R1) | traced (P08 mapping, §6.2) |
| PL S11-19 | P26 pay-ledger | PAY-014 (R1) | traced |
| PL S11-20 | architecture | - | architecture-owned (traced to P09) |
| PL S12-01 | P22 integrity | INT-21 (R1) | traced |
| PL S12-02 | P21 location-presence | MOV-020 (R1), MOV-019 (R1) | traced |
| PL S12-03 | P25 workflow | MOV-027, MOV-028, WF-04, WF-09 (R1) | traced (P08 mapping, §6.2) |
| PL S12-04 | P21 location-presence | MOV-031 (R1), MOV-007 (R1) | traced |
| PL S12-05 | P28 privacy | MOV-002, MOV-003, PRV-007 (R1) | traced (P08 mapping, §6.2) |
| PL S12-06 | P23 fuel-mileage | FUEL-025 (R1), FUEL-006 (R1), FUEL-007 (R1) | traced |
| PL S12-07 | P22 integrity | INT-26 (R1), INT-09 (R1) | traced |
| PL S12-08 | P26 pay-ledger | PAY-029 (R1), PAY-026 (R1), PAY-028 (R1), PAY-030 (later) | traced |
| PL S12-09 | P26 pay-ledger | PAY-017 (R1) | traced |
| PL S12-10 | architecture | - | architecture-owned (traced to P09) |
| PL S12-11 | P25 workflow | WF-22 (R1) | traced |
| PL S12-12 | architecture | - | architecture-owned (traced to P09) |
| PL S12-13 | architecture | - | architecture-owned (traced to P09) |
| PL S12-14 | architecture | - | architecture-owned (traced to P09) |
| PL S12-15 | P26 pay-ledger | PAY-008 (R1), WF-35 (R1) | traced |
| PL S12-17 | architecture | - | architecture-owned (traced to P09) |
| PL S12-18 | P27 rewards | RWD-01 (R1) | traced (P08 mapping, §6.2) |
| PL S12-21 | architecture | - | architecture-owned (traced to P09) |
| PL B1.1 | P27 rewards | RWD-21 (R1), RWD-22 (R1), RWD-23 (later), RWD-03 (R1), RWD-06 (R1), RWD-20 (R1), RWD-24 (later) | traced |
| PL B1.2 | P27 rewards | RWD-21 (R1), RWD-22 (R1), RWD-23 (later) | traced |
| PL B1.3 | P27 rewards | RWD-20 (R1), RWD-24 (later), RWD-22 (R1), RWD-23 (later) | traced |
| PL B1.4 | P26 pay-ledger | PAY-005 (R1), PAY-030 (later), PAY-008 (R1), PAY-026 (R1), PAY-028 (R1), PAY-029 (R1) | traced |
| PL B1.5 | P27 rewards | RWD-09 (R1); send-after-commit is architecture-owned | traced (P08 mapping, §6.2) |
| PL B1.6 | P26 pay-ledger | PAY-011 (R1) | traced |
| PL B1.7 | P26 pay-ledger | PAY-006, PRV-002 (R1) | traced (P08 mapping, §6.2) |
| PL B1.8 | P27 rewards | RWD-21 (R1), RWD-22 (R1), RWD-23 (later), RWD-02 (R1), RWD-03 (R1), RWD-20 (R1), RWD-24 (later) | traced |
| PL B1.9 | P27 rewards | RWD-19 (R1) | traced |
| PL B1.11 | P26 pay-ledger | changed by A8/UR-10: PAY-012, PAY-010 (R1) | traced (P08 mapping, §6.2) |
| PL B1.12 | P27 rewards | RWD-20, PAY-011 (R1); principle PR-9 | traced (P08 mapping, §6.2) |
| PL B1.13 | P26 pay-ledger | PAY-007, PAY-020 (R1) | traced (P08 mapping, §6.2) |
| PL B1.14 | P28 privacy | PRINCIPLES RL-08, RL-14; RWD-10 (R1); "no ranking" and "no penalty kind" changed by A6 and A8 | traced (P08 mapping, §6.2) |
| PL B1.15 | P26 pay-ledger | PAY-009 (R1), PAY-008 (R1), PAY-016 (later) | traced |
| PL B2.1 | P26 pay-ledger | PAY-014 (R1) | traced |
| PL B2.2 | P26 pay-ledger | PAY-014 (R1) | traced |
| PL B2.3 | P23 fuel-mileage | FUEL-009, PAY-014 (R1) | traced (P08 mapping, §6.2) |
| PL B2.4 | P26 pay-ledger | PAY-005 (R1) | traced |
| PL B2.5 | P26 pay-ledger | PAY-005 (R1) | traced |
| PL B2.6 | P26 pay-ledger | PAY-003 (R1), WF-04 (R1) | traced |
| PL B2.7 | P23 fuel-mileage | FUEL-029 (R1), FUEL-001 (R1) | traced |
| PL B2.8 | P26 pay-ledger | PAY-017 (R1), PAY-005 (R1) | traced |
| PL B2.9 | architecture | - | architecture-owned (traced to P09) |
| PL B3.1 | architecture | - | architecture-owned (traced to P09) |
| PL B3.2 | P23 fuel-mileage | PAY-031, FUEL-012 (R1) | traced (P08 mapping, §6.2) |
| PL B3.3 | P26 pay-ledger | PAY-004 (R1) | traced |
| PL B3.4 | P26 pay-ledger | PAY-003, INT-08 (R1) | traced (P08 mapping, §6.2) |
| PL B3.5 | P28 privacy | PRV-029 (R1), PRV-005 (R1) | traced |
| PL B3.6 | architecture | - | architecture-owned (traced to P09) |
| PL B3.7 | architecture | - | architecture-owned (traced to P09) |
| PL B3.8 | architecture | - | architecture-owned (traced to P09) |
| PL B3.9 | P25 workflow | WF-39 (R1), WF-01 (R1) | traced |
| PL B3.10 | P23 fuel-mileage | FUEL-027 (R1), FUEL-003 (R1), FUEL-007 (R1) | traced |
| PL B3.11 | P28 privacy | PRV-030 (out), PRV-031 (out) | traced, requirement later/out: PRV-030 out, PRV-031 out |
| PL B3.12 | architecture | - | architecture-owned (traced to P09) |
| PL B3.13 | architecture | - | architecture-owned (traced to P09) |
| PL B3.14 | P25 workflow | WF-05 (R1) | traced (P08 mapping, §6.2) |
| PL B3.15 | P25 workflow | WF-04 (R1) | traced (P08 mapping, §6.2) |
| PL B3.17 | architecture | - | architecture-owned (traced to P09) |
| PL B3.18 | architecture | - | architecture-owned (traced to P09) |
| PL B4.2 | P28 privacy | PRV-002 (R1), PRV-031 (out), PRV-030 (out) | traced |
| PL B4.3 | architecture | - | architecture-owned (traced to P09) |
| PL B4.4 | architecture | - | architecture-owned (traced to P09) |
| PL B4.6 | architecture | - | architecture-owned (traced to P09) |
| PL B4.7 | architecture | - | architecture-owned (traced to P09) |
| PL B5.1 | P23 fuel-mileage | FUEL-028 (R1), FUEL-001 (R1), FUEL-012 (R1) | traced |
| PL B5.2 | architecture | - | architecture-owned (traced to P09) |
| PL B5.3 | architecture | - | architecture-owned (traced to P09) |
| PL B5.4 | P25 workflow | WF-25 (R1), WF-30 (R1), WF-31 (R1), FUEL-003 (R1) | traced |
| PL B5.5 | P25 workflow | WF-24 (R1) | traced |
| PL B5.7 | P24 face-checks | FACE-20 (R1) | traced |
| PL B5.8 | P25 workflow | WF-32 (R1) | traced (partial: the worker's own-media delete is not carried) |
| PL B6.1 | P21 location-presence | MOV-005 (R1) | traced |
| PL B6.2 | P21 location-presence | MOV-039 (R1) | traced |
| PL B6.3 | architecture | - | architecture-owned (traced to P09) |
| PL B6.4 | P21 location-presence | MOV-033 (R1), MOV-031 (R1), MOV-034 (R1) | traced |
| PL B6.5 | architecture | - | architecture-owned (traced to P09) |
| PL B6.6 | architecture | - | architecture-owned (traced to P09) |
| PL B6.9 | P27 rewards | RWD-04, RWD-20 (R1); screen named only (X1) | traced (P08 mapping, §6.2) |
| PL B7.1 | architecture | - | architecture-owned (traced to P09) |
| PL B7.2 | architecture | - | architecture-owned (traced to P09) |
| PL B7.3 | architecture | - | architecture-owned (traced to P09) |
| PL B7.5 | P25 workflow | WF-34, WF-31, FACE-21 (R1) | traced (P08 mapping, §6.2) |
| PL B7.6 | P25 workflow | MOV-042 (R1) | traced |
| PL B7.7 | P22 integrity | INT-31 (R1), INT-13 (R1) | traced |
| PL B7.8 | P21 location-presence | MOV-026 (R1), MOV-027 (R1) | traced |
| PL B7.9 | P21 location-presence | MOV-042 (R1) | traced |
| PL B7.10 | P26 pay-ledger | PAY-011 (R1), PAY-012 (R1) | traced |
| PL B7.12 | architecture | - | architecture-owned (traced to P09) |
| PL B8.1 | architecture | - | architecture-owned (traced to P09) |
| PL B8.2 | architecture | - | architecture-owned (traced to P09) |
| PL B8.3 | architecture | - | architecture-owned (traced to P09) |
| PL B8.4 | architecture | - | architecture-owned (traced to P09) |
| PL B8.5 | architecture | - | architecture-owned (traced to P09) |
| PL B8.6 | architecture | - | architecture-owned (traced to P09) |
| PL B8.7 | architecture | - | architecture-owned (traced to P09) |
| PL B8.8 | architecture | - | architecture-owned (traced to P09) |
| PL B8.9 | architecture | - | architecture-owned (traced to P09) |
| PL B8.10 | architecture | - | architecture-owned (traced to P09) |
| PL B8.11 | architecture | - | architecture-owned (traced to P09) |
| PL B8.12 | architecture | - | architecture-owned (traced to P09) |
| PL B8.13 | architecture | - | architecture-owned (traced to P09) |
| PL B8.15 | architecture | - | architecture-owned (traced to P09) |
| PL B8.16 | architecture | - | architecture-owned (traced to P09) |
| PL B8.17 | architecture | - | architecture-owned (traced to P09) |
| PL B8.18 | architecture | - | architecture-owned (traced to P09) |
| PL B8.19 | architecture | - | architecture-owned (traced to P09) |
| PL B9.8a | P23 fuel-mileage | FUEL-035 (later) | traced, requirement later/out: FUEL-035 later |
| GS G-52 | P26 pay-ledger | PAY-008 (R1), PAY-009 (R1), PAY-010 (R1), PAY-012 (R1), PAY-016 (later) | traced |
| GS G-01 | P26 pay-ledger | WF-35 (R1), PAY-008 (R1) | traced |
| GS G-02 | P26 pay-ledger | MOV-033 (R1), MOV-031 (R1), WF-35 (R1) | traced |
| GS G-03 | P26 pay-ledger | WF-12 (R1) | traced |
| GS G-04 | P26 pay-ledger | WF-14 (R1), PAY-008 (R1) | traced |
| GS G-05 | P26 pay-ledger | MOV-045 (R1), PAY-030 (later) | traced |
| GS G-06 | P26 pay-ledger | PAY-012 (R1), PAY-005 (R1) | traced |
| GS G-07 | P26 pay-ledger | PAY-003 (R1), PAY-001 (R1) | traced |
| GS G-08 | P26 pay-ledger | PAY-012 (R1), PAY-005 (R1), PAY-020 (R1) | traced |
| GS G-09 | P26 pay-ledger | PAY-003 (R1), PAY-001 (R1) | traced |
| GS G-10 | P26 pay-ledger | PAY-002 (R1), PAY-001 (R1) | traced |
| GS G-11 | P26 pay-ledger | PAY-011 (R1), PAY-010 (R1) | traced |
| GS G-12 | P26 pay-ledger | PAY-011 (R1) | traced (P08 mapping, §6.2) |
| GS G-13 | P26 pay-ledger | PAY-011 (R1), PAY-010 (R1), PAY-012 (R1), PAY-005 (R1) | traced |
| GS G-14 | P26 pay-ledger | PAY-017 (R1), PAY-005 (R1) | traced |
| GS G-16 | architecture | PAY-007 (R1), PAY-006 (R1), PAY-027 (R1), PAY-026 (R1) | traced |
| GS G-17 | P26 pay-ledger | PAY-026 (R1), PAY-003 (R1), PAY-007 (R1), PAY-028 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| GS G-18 | P26 pay-ledger | PAY-027 (R1), PAY-026 (R1), PAY-007 (R1), PAY-028 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| GS G-20 | P26 pay-ledger | PAY-028 (R1), PAY-026 (R1), PAY-029 (R1), PAY-030 (later) | traced |
| GS G-21 | architecture | - | architecture-owned (traced to P09) |
| GS G-23 | P26 pay-ledger | INT-26 (R1), PAY-003 (R1), WF-04 (R1) | traced |
| GS G-24 | P26 pay-ledger | PAY-031 (R1) | traced |
| GS G-25 | P26 pay-ledger | PAY-004 (R1) | traced |
| GS G-36 | architecture | - | architecture-owned (traced to P09) |
| GS G-38 | P24 face-checks | LT-3 (later) | traced, requirement later/out: LT-3 later |
| GS G-39 | P22 integrity | INT-32 (R1), INT-12 (R1), INT-33 (R1), INT-11 (R1) | traced |
| GS G-40 | P21 location-presence | MOV-025 (R1) | traced |
| GS G-41 | P25 workflow | WF-25 (R1) | traced |
| GS G-42 | P23 fuel-mileage | FUEL-036 (out), FUEL-037 (out), PAY-004 (R1) | traced |
| GS G-43 | P23 fuel-mileage | FUEL-036 (out), FUEL-037 (out) | traced, requirement later/out: FUEL-036 out, FUEL-037 out |
| GS G-44 | P26 pay-ledger | - | out (customer billing; no My Driver counterpart) |
| GS G-45 | architecture | - | architecture-owned (traced to P09) |
| GS G-48 | architecture | - | architecture-owned (traced to P09) |
| GS G-49 | architecture | - | architecture-owned (traced to P09) |

### 6.2 P08's mapping of the rows the raw trace left without an id

| Row | Mapped to |
|---|---|
| PL RK-04 | RWD-04, RWD-20, PAY-011 (R1); principle PR-9; the additive-only half is replaced by A8/UR-10 (PAY-012) |
| PL RK-05 | PAY-005, PAY-003, PAY-008, WF-14 (R1) |
| PL RK-08 | PRV-005 (R1); PRV-013 (later, UR-6); PII zones out (UR-9) |
| PL MV-4 | INT-22, INT-24, INT-26, INT-33, FACE-21 (R1) |
| PL S2-04 | MOV-022 (R1) |
| PL S3-06 | MOV-027, WF-05, WF-06 (R1) |
| PL S3-20 | MOV-001, MOV-003, MOV-004, PRV-007 (R1) |
| PL S3-21 | MOV-002 (R1) |
| PL S5-07 | WF-19, FUEL-003 (R1); closing never blocks (WF-23) |
| PL S7-10 | RWD-09 (R1) |
| PL S7-23 | RWD-04 (R1); RWD-11 (later, UR-6) |
| PL S9-05 | PAY-011, PAY-031 (R1); FUEL-033 per-km rate (out, D-06) |
| PL S10-22 | RWD-01 (R1) |
| PL S10-23 | RWD-01 to RWD-08 (R1) |
| PL S10-24 | PAY-001, PAY-003, PAY-004 (R1) |
| PL S10-35 | RWD-01 (R1) |
| PL S11-02 | FUEL-003, FUEL-006 (R1) |
| PL S11-03 | FUEL-004, FUEL-007, FUEL-010 (R1) |
| PL S11-10 | RWD-03, RWD-06, RWD-21, PAY-015 (R1) |
| PL S11-11 | RWD-05, RWD-06 (R1); league RWD-11 (later, UR-6) |
| PL S11-18 | RWD-04, RWD-20, PAY-006 (R1) |
| PL S12-03 | MOV-027, MOV-028, WF-04, WF-09 (R1) |
| PL S12-05 | MOV-002, MOV-003, PRV-007 (R1) |
| PL S12-18 | RWD-01 (R1) |
| PL B1.5 | RWD-09 (R1); send-after-commit is architecture-owned |
| PL B1.7 | PAY-006, PRV-002 (R1) |
| PL B1.11 | changed by A8/UR-10: PAY-012, PAY-010 (R1) |
| PL B1.12 | RWD-20, PAY-011 (R1); principle PR-9 |
| PL B1.13 | PAY-007, PAY-020 (R1) |
| PL B1.14 | PRINCIPLES RL-08, RL-14; RWD-10 (R1); "no ranking" and "no penalty kind" changed by A6 and A8 |
| PL B2.3 | FUEL-009, PAY-014 (R1) |
| PL B3.2 | PAY-031, FUEL-012 (R1) |
| PL B3.4 | PAY-003, INT-08 (R1) |
| PL B3.14 | WF-05 (R1) |
| PL B3.15 | WF-04 (R1) |
| PL B6.9 | RWD-04, RWD-20 (R1); screen named only (X1) |
| PL B7.5 | WF-34, WF-31, FACE-21 (R1) |
| GS G-12 | PAY-011 (R1) |

## 7. Conflicts between papers, settled

| # | Conflict (`docs\product\work\P08\sections.md:414-425`) | Settled by |
|---|---|---|
| 1 | WF-33 confirm prompt on every flag vs FACE-10, FUEL-011 and P-INT-1 | UR-10: every flag reaches the employer with the confirm option; nothing automatic. |
| 2 | INT-06 hash-chains every fix vs PRV-016 compaction | UR-9: compaction out; raw signed fixes kept. |
| 3 | PRV-022 coarse first vs MOV-006/020/039 high accuracy | UR-9: PRV-022 out. |
| 4 | RL10/PRV-015 90-day deletion vs 2-year evidence and O-9 | UR-8, UR-9: archive, nothing unreadable (RL-13). |
| 5 | WF-32 evidence never deleted vs FACE-12 30-day photos | UR-4: face-check photos and selfies are the one exception. |
| 6 | PRIVACY RL8 "employer reviews the selfie" vs FACE-09 | D-10: the fallback is FACE-09's manual presence check; selfies per D-09. |
| 7 | PRV-013 league R1 vs RWD-11 later | UR-6: later. |
| 8 | 90-day raw trace vs 2-year fuel bundle | UR-8, UR-9: nothing deleted; traces move to the archive. |
| 9 | FUEL-017 drops driver-phone photos vs WF-25 "bytes in the local store" | P08: WF-25 is judged at capture on the driver's phone; afterwards a photo counts as present when its bytes are verified in any household store (driver phone, employer phone or archive), and the driver phone drops it only after another store confirms the hash (FUEL-017, FUEL-028). |
| 10 | Wallet book and in-app reward payouts vs UR-2 | UR-2: record-only in R1. |
| 11 | MOV-035 live view vs "no locate now" | D-17: live view on duty only; no locate-now. |
| 12 | RWD-06 "confirmed" vs WF-33 statuses | D-24: status confirmed in WF-33. |

## 8. Questions for the user (at most three; the orchestrator asks them)

Each has an interim rule in force, so no work waits on it.

1. Will you have a licensed payments partner, such as a bank or an e-money company, signed up before the first release so the app itself can hold money? Recommended: no; the first release records payments the employer makes by bank or mobile wallet, and holding money comes later. (Gates PAY-016, PAY-018, PAY-022; interim: record-only, UR-2.)
2. May our own server download Google's free public list of revoked phone security keys once a day, sending no user data, so the app can catch tampered phones? Recommended: yes. (Gates INT-03; interim: yes, with the list pinned in each release as the fallback.)

No third question: every other open item is decided in §1.3-§1.4 under UR-11 or is an open risk with a settling phase in `docs\product\OPEN-RISKS.md`.

DONE 2026-12-05 17:18


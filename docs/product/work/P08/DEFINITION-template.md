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

<<SCOPE>>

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

<<TRACE>>

### 6.2 P08's mapping of the rows the raw trace left without an id

<<GAPMAP>>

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

<<DONE>>

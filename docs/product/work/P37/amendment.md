# P37: amendment of the R1 product definition with the stakeholder's clarifications

Owner: P37 (analyse: definition amendment, Opus high). Started 2026-12-05 20:09 (clock). Not reviewed (UR-12); no commits (C2). The words in §1 outrank everything in this file and in the brief.

## 1. The words (verbatim)

A chat between the stakeholder and the user, 2026-12-05 19:44-19:57, relayed by the user to the orchestrator and by the orchestrator to this session. Glosses (the orchestrator's): "filhaal" = for now; "woh bhi option ho" = that should also be an option; "gari uska asset hai" = the car is his asset; "self" = selfie.

> Stakeholder: "Payment gateway can be integrated but delay for later filhaal it should be like if bank transfer to receipt could be sent to this App and it records payment, notify driver, notification can also include handshake that money is received. In case of cash employer can punch in directly salary paid and driver can acknowledge"
> Stakeholder: "Similarly since drivers take loan or advance that ledger has to be there too so that final payment can be automatically calculated"
> Stakeholder: "You can go as far as if loan against installment to woh bhi option ho to configure repayment"
> User: "Okie"
> Stakeholder: "Since drivers to setup should ask pictures, nic, license and self"
> User: "Yes I've added that"
> Stakeholder: "Rest is all that employee tracking stuff"
> User: "yeah alright"
> Stakeholder: "1. News about traffic alerts 2. If creating driver profiles then it can be LinkedIn for drivers too 3. Notifications to owner are necessary, that should be thought like an AI watchdog"
> Stakeholder: "Have to stay obsessed with what an owner wants from driver, gari uska asset hai"
> User: "Ill add traffic alerts right now it's straightforward enough"
> Stakeholder: "Not from driver perspective"
> User: "I'll make sure of that"
> Stakeholder: "Like performance metrics about driving, speed limits, speed variations that can be captured with acceleration"
> Stakeholder: "One thought not sure about it yet, should embed chat and call within App or not, because calling driver is often"
> Stakeholder: "One case scenario is driver drops you somewhere and you are looking for him in parking so App can guide towards where is he"
> Stakeholder: "Again, features should be very simple specific and unavailable convenience"
> User to the orchestrator: "requirement clarification from big boss deciede next move and go for it"

The orchestrator's rulings from these words (UR-18 to UR-27, binding) are quoted in DEFINITION §1.2 as amended by this session.

## 2. Outcome

R1 now holds UR-18 to UR-25 as 32 new R1 requirements with testable acceptance criteria, and UR-26 (in-app part), UR-27 and the payment gateway as 5 later rows with room kept. UR-26's R1 part (one-tap call and WhatsApp) is R1 (PROF-004). UR-20 was **not** in the definition despite "Yes I've added that" (the user may have meant their own notes): X3-3 and PRV-020 had decided "no CNIC field"; all four items are now in (PROF-001). No existing id was renumbered; P08's 301 rows stay; the set now has 338 rows (275 R1, 47 later, 15 out, 1 other). No question for the user blocks anything; two items are carried as risks for the user (P37-13 off-duty car use, P37-16 the "AI" expectation). No file of P29-P35 or P38 was touched. No helper was started: the reading was the four files this session amends (read by the session itself, ~1,550 lines), and the rows are the decisions themselves, so a writing helper would only have copied them.

## 3. Change list

| File | Section | Ids added or changed |
|---|---|---|
| `docs\product\DEFINITION.md` | header | amendment note; P08's `work\P08\assemble.mjs` must not be re-run |
| | §0 index | PRINCIPLES row (PR-13, RL-27); new row for this file |
| | §1.2 rulings | intro extended; UR-13 to UR-27 added |
| | §1.3 decisions | D-27 to D-40 added |
| | §1.4 proposals | X3-3 changed (superseded by UR-20) |
| | §2 product in one page | "Owner first" paragraph added |
| | §3.1 LOCATION-PRESENCE | MOV-007 changed (Changed by and acceptance: exception while find-my-driver is open) |
| | §3.6 PAY-LEDGER | PAY-032 to PAY-039 added (R1), PAY-040 added (later) |
| | §3.8 PRIVACY | PRV-020 changed (Changed by: UR-20; stays out as a rule) |
| | §3.10 DRIVER-PROFILE (new) | PROF-001 to PROF-004 (R1), PROF-005, PROF-006 (later) |
| | §3.11 DRIVING (new) | DRIVE-001 to DRIVE-005 (R1), DRIVE-006 (later) |
| | §3.12 WATCHDOG (new) | WATCH-001 to WATCH-006 (R1), WATCH-007 (later) |
| | §3.13 TRAFFIC (new) | TRAF-001 to TRAF-004 (R1) |
| | §3.14 FIND-MY-DRIVER (new) | FIND-001 to FIND-005 (R1) |
| | §3 Counts | PAY row and five new rows; total 338 / 275 / 47 / 15 / 1 |
| | §4 features | six feature bullets added |
| | §5 non-goals | accelerometer bullet clarified; gateway, in-app call/chat, driver network, learned watchdog, NIC/licence authority check, off-duty car tracking added |
| | §7 conflicts | rows 13 to 18 added |
| | §8 questions | both marked answered (UR-14/UR-18, UR-15) |
| | last line | `DONE ... (P08); amended by P37 2026-12-05 20:15` |
| `docs\product\PRINCIPLES.md` | header, precedence | amendment note; UR-21 quoted |
| | §1 principles | PR-13 added (owner first); PR-5 extended (own server may fetch public lists and feeds: UR-15, UR-24) |
| | §2 red lines | RL-20 changed (method; reference and receipt for bank or wallet); RL-27 added (only the driver's signed tap answers a payout) |
| | §3 removed rules | PRV-020 row "Now" changed (UR-20) |
| `docs\product\OPEN-RISKS.md` | header | amendment note; P38 named as a settling phase |
| | §1 | OR-4 closed (UR-15), OR-5 closed (UR-14, UR-18); P37-1 to P37-16 added; §1 row count after the §2 counts |

## 4. Decisions taken by P37 (UR-11), one line each

Recorded also in DEFINITION §1.3 (D-27 to D-40).

| Id | Decision | Reason |
|---|---|---|
| D-27 | UR-20 items added in full as PROF-001; every image camera-only | none of the four was in the file; a camera capture is a signed record like other evidence, at no extra cost |
| D-28 | an expired licence is not refused; shown and alerted 30 days before and on the day | evidence, not verdicts (PR-1); the owner decides |
| D-29 | payout answer = two taps, no free text; "not received" is an urgent watchdog notice, not a flag; payout posts when recorded, nothing auto-reversed; receipt required for bank/wallet; a reused receipt refused | A8 and WF-29; confirm-deduction has no meaning on the employer's own payment; the stakeholder's flow; cheapest check of the commonest error |
| D-30 | driving defaults: tolerance 10 km/h for 10 s; no-limit maximum 100 km/h; flag margin 20 km/h; detection targets recall and precision ≥ 80 %; battery target 5 points per 8-hour day | testable criteria need numbers; all are employer settings or targets P38 may revise with device evidence |
| D-31 | loans carry no interest in R1 | the stakeholder named instalments only; simplest form, no interest rules |
| D-32 | R1 watchdog = deterministic rules + own baselines in the Rust core; three tiers; 30-minute grouping; default urgent list the employer can change; learned ranking later | A7 (no cloud AI), the small-server cost line, PR-8; room kept by storing kind, tier and action |
| D-33 | find-my-driver raises sampling only while open, at most 15 minutes; not offered off duty | battery (X2); keeps D-17 and RL-01 |
| D-34 | traffic relevance 2 km; default expiry 3 h; duplicates within 300 m / 30 min shown once; city-only items at record tier; owner alert names the owner's affected trip | owner first ("not from driver perspective"); not flooded (UR-23) |
| D-35 | one-tap call and WhatsApp both ways in R1 | the driver reaching the owner costs nothing more and serves the owner |
| D-36 | driving metrics are not a reward input in R1 (DRIVE-006 later) | RWD-01's inputs are fixed |
| D-37 | payments and loans appended to PAY; five new sections with prefixes PROF, DRIVE, WATCH, TRAF, FIND | ids appended, none renumbered; one prefix per test-unit area |
| D-38 | "final payment" = each period's net (PAY-038) and the settlement at employment end (PAY-039) | both readings serve the owner; the second is where loans must be netted |
| D-39 | cash is an outside-rail payout with no receipt; RL-20 amended | UR-18 names cash |
| D-40 | off-duty car tracking not added; carried as P37-13 for the user | it would reverse MOV-002/RL-01 or need car hardware (A4): not a minor decision |
| — | DEFINITION.md edited in place; `work\P08\assemble.mjs` must not be re-run | re-running it would drop the amendment |
| — | §8 questions marked answered; OR-4, OR-5 closed | UR-14, UR-15, UR-18 answer them |

## 5. Routing: which pending decision each ruling bears on

P29 client technology, P30 local-first data, P31 offline maps, P32 small server, P33 notifications, P34 money movement, P35 identity keys, P38 driving telematics. First named = the main one.

| Ruling | Bears on | What the ADR must provide (definition rows) |
|---|---|---|
| UR-18 payments, receipt, handshake | P34; P30; P35; P33 | payout record with method, reference, receipt file and hash, and the gateway seam (PAY-032, PAY-040 via PAY-017); receipt files on phones and archive (P30); the driver's signed answer (P35, RL-27); the driver's notice and the "not received" alert (P33) |
| UR-19 advances and loans ledger | P34; P30 | loan entity, plan versions, instalment derivation, net-pay and final-settlement computation in the pay book (PAY-035 to PAY-039) |
| UR-20 onboarding documents | P35; P30; P29 | driver identity and the signed, versioned profile (PROF-001, PROF-002); image storage on phones and archive (P30); in-app camera capture on Android (P29) |
| UR-21 owner first | none (a principle, PR-13, for every ADR) | — |
| UR-22 driving performance | P38; P31; P29; P30 | detection method, severe levels, speed-variation measure (DRIVE-001, DRIVE-003, DRIVE-004); speed-limit source from map data (P31, DRIVE-002); sensor access while on duty in the foreground service (P29); event storage (P30) |
| UR-23 watchdog | P33; P32; P30 | urgent delivery within 2 minutes (WATCH-006, P33); where rules run and how pushes leave (P32); item storage with kind, tier, action (P30, WATCH-005) |
| UR-24 traffic alerts | P32; P31; P33 | server fetch of public sources (TRAF-001, P32, with risk P37-1); geographic matching against places (P31); delivery (P33) |
| UR-25 find my driver | P29; P32; P31 | employer-phone location and compass on Android and iPhone (P29); the live-position relay at about 5 s (P32, MOV-035); tiles (P31, MOV-038) |
| UR-26 one-tap call / WhatsApp; in-app later | P29 | dialler and WhatsApp intents on both platforms, no contacts permission (PROF-004); one contact entry point for later in-app calling (PROF-005) |
| UR-27 driver network (later) | P35; P30 | driver identity independent of the household, so the later network needs no data migration (PROF-006) |

## 6. Pass 2: the ADR rulings and the sign-in ruling

Started by P37 at 20:16; P37 reached its window line at about 20:21 and its successor (analyse, Opus high) finished it from `.harness\P37-STATE.md`. Inputs: the orchestrator's rulings OA-1 to OA-9 on the proposals and conflicts of P29-P31 and ADR-002, ADR-003, ADR-006 (DEFINITION §1.5); ADR-001 to ADR-007 with their conflict rulings; the user's ruling of 2026-12-05 about 20:20 on sign-in, in their words: "keep room for the paid sms sign in but not buiolding right now" (recorded as UR-28). Not reviewed (UR-12); no commits (C2). No helper was started: every edit is a row the session decided, in files it had to read itself to edit them (about 1,500 lines of the three files and the decision sections of ADR-002, -003, -005, -006, -007), so a helper would only have copied the decisions.

### 6.1 UR numbering

DEFINITION §1.2's numbers are canonical; cite UR-1 to UR-8 by them. The orchestrator's list (`.harness\ORCHESTRATOR-STATE.md:18`) packs the first rulings into one line and leaves out the definition's UR-2, which it states again as UR-14. The ADRs use the orchestrator's numbers, counted differently per ADR:

| Where | Their number | Definition's number |
|---|---|---|
| ADR-001 | UR-8 (no pause) | UR-7 |
| ADR-002 | UR-2 (floor), UR-3 (face photos), UR-8 (long-term storage) | UR-3, UR-4, UR-8 |
| ADR-003 | UR-7 (long-term storage) | UR-8 |
| ADR-004 | UR-3 (face photos), UR-8 (long-term storage) | UR-4, UR-8 |
| ADR-005 | UR-5 (failed face check to the employer) | UR-5 (same) |
| ADR-006 | UR-3 (floor), UR-14 (record-only payouts) | UR-3, UR-2 (ADR-006 says so) |
| ADR-007 | UR-3 (face photos deleted after 30 days) | UR-4 |
| The orchestrator's messages | "UR-7, UR-8 and UR-9"; "UR-2" (floor) | UR-8, UR-9; UR-3 |
| Everywhere | UR-9 to UR-27 | the same numbers |

UR-28 is new (the sign-in ruling); no ADR uses that number.

### 6.2 ADR-006 ids to definition ids

| ADR-006 | Definition |
|---|---|
| MNY-01 (M2 payment record) | PAY-032 |
| MNY-02 (M3, M4 handshake, notice) | PAY-033 |
| MNY-03 (no answer, "Not received") | PAY-034 |
| MNY-04 (allocation) | PAY-041 |
| MNY-05 (loans, schedule versions, early repayment) | PAY-036, PAY-037 |
| MNY-06 (amount due, floor order) | PAY-038 |
| MNY-07 (one function, preview, final settlement) | PAY-038, PAY-039 |
| MNY-08 (expected items, daily check) | PAY-042 |
| MNY-09 (no interest or fees) | PAY-036 |
| MNY-10 (gateway server side, later) | PAY-040 |
| X3-1 (pay instructions), M9 | PAY-043 |
| X3-2 (period statement) | PAY-044 |
| X3-3 (receipt reading, later) | PAY-045 |
| X3-4 (push payout gateway, later) | PAY-040 |
| (P30 P-a, OA-3: offline QR confirmation, later) | PAY-046 |

ADR-003's MAP ids are served by FUEL-019 (D5), MOV-012 and FUEL-023 (D7), MOV-018 with INT-21 and MOV-020 (D10), MOV-048 (D11), TRAF-002 and TRAF-005 (D8), FIND-001 to FIND-006 (D9), MOV-049 and MOV-050 (§9 P-1); ADR-007's IDK-01, IDK-02 and IDK-05 by PROF-008 to PROF-011.

### 6.3 Change list (pass 2)

| File | Section | Ids added or changed |
|---|---|---|
| `docs\product\DEFINITION.md` | header, §0 | pass-2 note; amendment row |
| | §1.2 | intro; numbering note; UR-28 added |
| | §1.5 (new) | OA-1 to OA-9 |
| | §1.3 | D-07, D-13, D-17, D-29, D-33 amended; D-41 to D-50 added |
| | §3.1 | MOV-002, MOV-012, MOV-020, MOV-035 changed; MOV-018 later to R1; MOV-048, MOV-049 (R1), MOV-050 (later) added |
| | §3.2 | INT-16, INT-21 changed |
| | §3.3 | FUEL-017, FUEL-023 changed; FUEL-019, FUEL-034 later to R1 |
| | §3.4, §3.7 | FACE-11, RWD-18 changed (90 days on the phone) |
| | §3.6 | PAY-011, PAY-021, PAY-025 changed; PAY-032 to PAY-040 rewritten to ADR-006; PAY-041 to PAY-044 (R1), PAY-045, PAY-046 (later) added |
| | §3.8 | PRV-007, PRV-016, PRV-027 changed |
| | §3.10 | PROF-007 to PROF-010 (R1), PROF-011 (later) added |
| | §3.12 | WATCH-002 changed; WATCH-008, WATCH-009 added |
| | §3.13 | TRAF-002 changed; TRAF-005 added |
| | §3.14 | FIND-001, FIND-002, FIND-003, FIND-005 rewritten; FIND-006 added |
| | Counts | recounted from the rows: 356 rows, 292 R1, 48 later, 15 out, 1 other |
| | §4, §5 | bullets for the new rows; map matching and polygons no longer "later"; QR confirmation, turn-by-turn and SMS sign-in added as later |
| | §7, §8 | row 13 marked superseded; rows 19 to 25 added; UR-28 noted as answering ADR-007 conflict 8 |
| `docs\product\PRINCIPLES.md` | header, §2 | RL-01 and RL-23 (find-session exception), RL-13 (90 days, server), RL-27 (rewritten to ADR-006 M3) |
| `docs\product\OPEN-RISKS.md` | header, §1 | P37-1 (no longer blocks TRAF), P37-13 (D-50), P37-14 (partly settled) changed; P37-17 to P37-20 added; §1 count |

### 6.4 Decisions taken in pass 2 (UR-11), one line each

Recorded also in DEFINITION §1.3 with their full text.

| Id | Decision | Reason |
|---|---|---|
| D-41 | a reused receipt is refused only while the earlier record is live; voiding it frees the receipt | catches the commonest error without blocking a correction |
| D-42 | period statement answer "Confirmed" / "Not confirmed", no text; "Not confirmed" is a daily item | A8, WF-29; a disagreement, not an emergency |
| D-43 | fleet jam: below 40 % of usual speed for the time bucket, at least 3 cars within 15 minutes; no identity on jam items | testable defaults, revisable with fleet data; RL-14 |
| D-44 | last-sync item after 24 hours without sync spanning a duty day, daily tier | a silent phone hides everything else; a day is the owner's review period |
| D-45 | phones keep balances and open items as projections | pay computes offline after the 90-day move |
| D-46 | find session: employer-started, at most 15 minutes, notified throughout, stored as a find record; parked fix = best of the last stop's first 3 minutes | battery, transparency (UR-9, RL-03), ADR-003 D9 |
| D-47 | polygons use the three-state verdict | one rule for every place (INT-21, PR-8) |
| D-48 | sign-in rows in §3.10 (PROF-008 to PROF-011); invite code single use, 10 minutes, at least 8 characters, 5 wrong tries | no paper had a sign-in requirement; in person means minutes; guessing made useless |
| D-49 | ADR-005's "driver emergency" added to R1 (WATCH-009, WATCH-002), on duty only | the owner's car in an accident or breakdown is what the owner most wants to know (UR-21); one signed event over R1 machinery; no new off-duty exception |
| D-50 | ADR-005's "car moving outside duty" not added | see 6.5 |

### 6.5 The UR-11 decision on ADR-005's urgent list (brief item 4)

ADR-005 D5 lists as urgent "the car moving outside duty or without a check-in" and "an emergency the driver raises"; WATCH-002 has neither, and ADR-005 itself names WATCH-002 as the default list.

- **Driver emergency: added** (D-49, WATCH-009). It serves the owner first (an accident or breakdown of the owner's car, possibly with the family in it), needs no text (A8 holds) and is not a flag (no confirm-deduction meaning, as for D-29). On duty only, so it needs no exception to MOV-002.
- **Car moving outside duty: not added** (D-50). Weighed against the three points of the brief:
  - *No privacy limits (UR-9)* removes privacy as an objection to off-duty collection, and OA-8 already allows one off-duty position (the find session).
  - *No driver location pause (UR-7)* concerns duty only; it neither requires nor forbids off-duty collection.
  - *Risk P37-13* is exactly this gap, and the decisive point is truth, not privacy: with no device in the car (A4), the only sensor is the driver's own phone, and off duty that phone shows where the driver is, not the car. Any "car moving" alert from it (the driver on a bus, the owner's family driving the car) would be a guess, which PR-1 forbids. A real detection needs a car beacon (P-b, later) or car hardware (INT-18, later), and bringing either forward reverses a user answer (A4), so it stays with the user as P37-13 (narrowed in OPEN-RISKS).
  - In R1 the owner has two answers already: the off-duty find session (FIND-003) shows where the driver's phone is on demand, and the parked fix (FIND-006) shows where the car was left. "Without a check-in" needs nothing: duty starts only by the driver's tap (MOV-001).
- ADR-005's third difference, "a flag that needs the employer's confirmation" as urgent, is left as WATCH-002 has it (daily unless the kind is listed, D-32), since every flag has that option (UR-10) and making all of them urgent would flood the owner (UR-23); the employer can move any kind to urgent. Recorded as DEFINITION §7 row 21.

### 6.6 Notes for the orchestrator and the ADR owners

- Ids are stable; no row was renumbered. DEFINITION line numbers cited by the ADRs (`DEF:nnn`) have shifted (the file grew from 1,114 to 1,152 lines); cite by id.
- ADR-002 D7 still says "Records: 2 years on the phones"; OA-9 (90 days) governs (§7 row 20). ADR-005 D5's urgent list should point at WATCH-002 and WATCH-009 (§7 row 21). Both ADRs are their owners' to amend; this session did not touch them.
- No question for the user blocks anything. P37-13 (off-duty car detection) and P37-16 (the "AI" expectation) remain the user's.
- Phase close: the goal was to fold the ADR rulings and the sign-in ruling into the R1 definition; it feeds P09 and the build planners. Before: 338 rows (275 R1); after: 356 rows (292 R1, 48 later, 15 out, 1 other). Evidence run: the counts were recomputed from the rows by a script, and every edit asserted that its target row or text occurred exactly once. Nothing remains open for this phase.

### 6.7 Later rulings folded in, and where each went

Sent by the orchestrator after the first DONE line of this section (no reply asked beyond the closing message). Recorded as DEFINITION §1.5 OA-10 to OA-12 and §7 rows 26 to 29.

| Ruling | Time (clock) | Applied |
|---|---|---|
| OA-10: selfies, face-check photos and onboarding documents on our server, seen by the employer; face-check evidence photos deleted 30 days after the flag closes (UR-9, UR-4, UR-20) | 2026-12-05 20:30 | D-08, D-09 (superseded), FACE-01, FACE-21, LT-2, LT-3, WF-32, PRV-015, UR-4's Applied note, §4, §7 row 5; RL-10, RL-17; OPEN-RISKS AR-4 |
| OA-11 (ADR-008): 1 s fixes while moving, trail at about 5 s | 2026-12-05 20:32 | MOV-006 |
| OA-11: inferred limits count; events labelled posted, inferred or employer maximum | 20:32 | DRIVE-002 |
| OA-11: weekly driving score 0-100, not a pay or reward input | 20:32 | DRIVE-007 (R1), §4 |
| OA-11: speeding flags on inferred limits daily by default | 20:32 | WATCH-002 |
| OA-11: phone-handling detection later, room kept | 20:32 | DRIVE-008 (later) |
| OA-12 (ADR-010): one key per device | 20:32 | INT-05 out; §4 "rotated per shift" fixed |
| OA-12: no "if the user says no" fallback (UR-15) | 20:32 | INT-03 |
| OA-12: the driver's phone produces evidence, never verdicts | 20:32 | INT-12; FACE-21 and D-08 (no longer "computed on the phone"); PAY-038 (a mismatch is a signed event, the flag is raised on the employer's phone). Checked: no other row has the driver's phone deciding a flag; FACE-05's on-phone match result is evidence the flag engine grades (INT-12) |
| OA-12: no Play Integrity | 20:32 | FACE-17, PR-5. A7's row in §1.1 is the user's answer and is left as quoted ("skipped if possible" agrees) |

Reading of OA-10, noted for the orchestrator: the ruling names only face-check evidence photos for deletion, so selfies (selfie-evidence mode and onboarding) are now kept like other records (UR-9); D-09's 30-day selfie deletion is gone. Architecture numbering for routing: ADR-008 driving telematics (this file's "P38"), ADR-009 module structure, ADR-010 device integrity. Counts after these rulings are in DEFINITION §3 Counts.

DONE 2026-12-05 20:35

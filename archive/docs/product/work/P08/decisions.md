## 1.3 The user's rulings of 2026-12-05 ~17:00 (binding; they outrank A1-A12 where they differ)

Source: the orchestrator's start message to P08, 2026-12-05, quoting the user verbatim: "yes anything related to google maps counts as a third party cloud api not the location services inside the phone though, yes for 2, no deduction floor will be set by employer, yes delete face check photos, failed face check will be sent to employer for investigation, iognore the league we need to ghet this done ion the tokens we have but keep room in the architecture and design for it, no the driver may not pause location on the employers car, y tf does location become unreadable we'll store stuff in a seperate server with good storage cheap".

| Id | Ruling (the orchestrator's reading) | Applied in this set |
|---|---|---|
| UR-1 | A7: the phone's own location services (fused provider, `GeofencingClient`, Activity Recognition) are allowed; every Google Maps cloud API (tiles, geocoding, directions, Roads, Places) is not. | MOV-006/007/008/019 stay R1; MOV-046 is a red line (RL-A7). Closes P12 B-LOC-1 and LOCATION OBJ-2. |
| UR-2 | If there is no custodian partner, R1 only **records** payouts made through an outside rail; holding money comes later. (PAY proposal P-1 accepted.) | PAY-016, PAY-018, PAY-022 → later (back to R1 only if a custodian is contracted before release); PAY-017 stays R1 as the record of outside-rail payouts. The wallet-server part of OR-4 leaves R1 with them. |
| UR-3 | There is no legal deduction floor; the employer sets the floor. (PAY proposal P-2 rejected.) | PAY-010's floor is an employer setting; the labour-law risk stays carried (OPEN-RISKS LR-1). |
| UR-4 | Face-check evidence photos are deleted 30 days after the flag closes. (FACE proposal P1 accepted.) | FACE-12 retention fixed; AS-3 and L-2 closed. |
| UR-5 | A failed face check goes to the employer as a flag for investigation. | FACE-08/09/10 as written: a flag, resolved by the employer; by itself never a deduction prompt. Part of OR-1 settled. |
| UR-6 | The league is not in R1; architecture and design keep room for it. | RWD-11 to RWD-17 and PRV-013 → later; PR-1 settled. P09 keeps the league relay seam, the league identity entity and the score inputs (RWD-01/02) so the league can be added without a data migration. |
| UR-7 | The driver may not pause location (on duty, in the employer's car). | PRIVACY proposal X3-1 rejected; no pause function in R1 (RL-NOPAUSE). PRV-026's EU "private-use pause" is later and now conflicts with this ruling (OPEN-RISKS). |
| UR-8 | Location stays readable: long-term storage goes on a separate, own, cheap-storage server; nothing becomes unreadable after 90 days. | PRIVACY RL10 replaced; PRV-015, PRV-027, MOV-036, PAY-021/025 changed (see §1.4 D-13). Closes P12 PRIVACY O-9. |

## 1.4 Decisions taken by P08 (the queue "needs a decision: P08 or the user")

Each is taken under the brief's rule "apply the change appendix D states; where a paper is silent, write the gap into OPEN-RISKS" and PL L5 (three outcomes: R1 requirement, later with reason, rejected with reason). Marked `source` where a paper or ruling states the outcome, `inferred` where P08 chose between the options a paper names.

| Id | Item | Decision | Basis |
|---|---|---|---|
| D-01 | PAY-016, PAY-018, PAY-022 (custodian wallet book) | later; R1 is the record-only wallet book of P-1 | UR-2; `docs\product\design\PAY-LEDGER.md:226` — "if not: proposal P-1 ... PAY-016, PAY-018, PAY-022 move to later" (source) |
| D-02 | PAY-010 deduction floor | floor = an employer setting per household; no product default; P-2 rejected | UR-3 (source) |
| D-03 | PAY-029 chain anchor (S12-08) | **R1.** The pay-book chain head (PAY-026) is anchored by INTEGRITY's witness mechanism: each period-close head (and at least a daily head) goes to the non-posting party's phone and to the relay, which accept it only with a consistency proof (INT-07); no third-party channel | `INTEGRITY.md:84` — "Witnesses hold the heads"; `EMS-GAP-SCAN.md:249` (Proposal 1, the other party's phone); `PAY-LEDGER.md:242` names both candidates (inferred: P08 picks the candidate already built in R1) |
| D-04 | PAY-030 daily-wage accrual (B1.4) | later confirmed; R1 pays daily-wage drivers through the period pay run with the base pro-rated by attendance (D9) | `PAY-LEDGER.md:243` (source) |
| D-05 | FUEL-030, FUEL-031, FUEL-032, FUEL-035 | later confirmed, for the paper's reasons (job-leg estimates and a tank model have no counterpart in odometer-to-odometer intervals; missing coverage is evidence, D1/D9) | `FUEL-MILEAGE.md:401-406` (source) |
| D-06 | FUEL-033 (per-km route fuel), FUEL-036 (completion-form rules), FUEL-037 (auto fuel < 1 km) | **out** (rejected): per-km auto fuel conflicts with D5 (gap priced at the litres' purchase price) and D3 (rated × distance rejected); FUEL-036's paisa rule is already PAY-004 | `FUEL-MILEAGE.md:404, 407-408` (source for the conflict; the rejection is P08's) |
| D-07 | FUEL-034 (media pipeline, S10-33) | later: R1 keeps photos on the phones (D10); a media store, if any, belongs on the own archive server of UR-8, P09 decides | `FUEL-MILEAGE.md:405`; UR-8 (inferred) |
| D-08 | S6-05 `flag_no_selfie` and the 14-day selfie-gaps report; the `no selfie` flag the pay document carries (G-02) | **split.** The flag and the report → R1 as new requirement **FACE-21** (computed on the phone from the local check records of FACE-11; no image leaves the phone). The selfie upload of S6-05, B5.7 and G-38 → later (LT-1 to LT-3), reason D2 "Images and templates never leave the phone" | `FACE-CHECKS.md:287` — "who produces the `no selfie` flag"; `EMS-GAP-SCAN.md:42` G-02 (source); the split is P08's (inferred). Closes the re-reader's note FACE-CHECKS.md:287 |
| D-09 | FACE AS-2 (how "selfie evidence only" mode captures, stores and shows a selfie) | not decidable from the papers: carried as **Q-5** for the user. Interim R1 rule: a selfie image leaves the driver's phone only as an evidence photo of a flagged check (FACE-12) | `FACE-CHECKS.md:282` (source) |
| D-10 | PRIVACY RL8 fallback wording vs FACE-09 | one rule: the non-biometric fallback is the employer-confirmed manual presence check (FACE-09); the employer sees a selfie only as a FACE-12 evidence photo | `PRIVACY.md:100`; `FACE-CHECKS.md:234`; P12 review listed item (inferred) |
| D-11 | RWD-23 (rolling goal window), RWD-24 (daily gain push) | later confirmed: R1 goals are per period (D6); D9's fixed notification set holds | `REWARDS.md:234, 239` (source) |
| D-12 | REWARDS AD-07 (streak-at-risk, promotion-zone notices) | stay out of R1; listed as a user proposal (§1.5) | `REWARDS.md:236` (source: "needs the user's word") |
| D-13 | UR-8 applied to retention | Location older than 90 days leaves the driver's phone for the household's archive on the product's **own** cheap-storage server (not a third-party cloud API, A7) and stays readable by the household for at least as long as the records it supports (2 years, A10). PRV-015: the phone deletes trails at 90 days **after** the archive holds them. PRV-027 → R1 (the archive exists in R1). MOV-036 adds the archive. PAY-021/PAY-025: closed pay periods go to the same archive (PAY-025 → R1). RL10 is replaced by RL-ARCH. Retention past 2 years (the user's 2-3-year goal) is **Q-6** | UR-8 (source); PAY-025 joining is inferred from "we'll store stuff" |
| D-14 | PRV-030 (anonymise on delete, B3.11) | later confirmed: conflicts with RL9's deletion-enforced limits | `PRIVACY.md:343` (source) |
| D-15 | PRV-031 (delegate minimised view, B4.2) | later confirmed: R1 scopes a delegate by record type (PRV-002) | `PRIVACY.md:336-339` (source) |
| D-16 | B3.5 "plus family-member consent" (PRIVACY O-1) | **later**, reason: no R1 data stream records a family member's personal data (D1 names no family-member data subject); it returns with field-level delegate views (PRV-031) or a family trip share (LOCATION P-c). Closes the re-reader's note PRIVACY.md:334 | `PRIVACY.md:334` (inferred) |
| D-17 | PRIVACY O-4 (locate on demand during a shift) | no "locate now" on or off duty; the on-duty live view (MOV-035) is the only on-demand position | `LOCATION-PRESENCE.md:191` MOV-002 (source) |
| D-18 | LOCATION OBJ-6 (place radius floor) | adopted as **MOV-047** (R1): the place editor defaults to 150 m and refuses a radius under 100 m | `LOCATION-PRESENCE.md:316` — "P08/P09 adopt the floor" (source) |
| D-19 | INTEGRITY D-6 (meaning of "attestation failure at shift start") | the paper's reading is adopted into INT-12's acceptance: a failing check (bad chain, challenge, app id, revoked key, or a level below the enrolled level) is hard; a device that has been L-none or L-software since enrolment is not | `INTEGRITY.md:252` (source) |
| D-20 | PRIVACY O-2 (league minimum group size) | deferred with the league (UR-6) | UR-6 |
| D-21 | LOCATION AS-5 ("present, not at place") | carried as an open risk to the build: the paper's reading stands (late until arrival; flagged if never reached) | `LOCATION-PRESENCE.md:281` (source) |

## 1.5 Proposals (X3), none applied unless the user accepted it

| Id | From | Proposal | Status |
|---|---|---|---|
| P-1 | PAY-LEDGER.md:150 | Record-only wallet book at R1 if no custodian | **accepted** (UR-2) |
| P-2 | PAY-LEDGER.md:151 | Legal default for the deduction floor | **rejected** (UR-3) |
| P1 | FACE-CHECKS.md:218 | Evidence photos kept until flag close + 30 days | **accepted** (UR-4) |
| PR-1 | REWARDS.md:163 | League in R1 only if the relay is cheap | **settled**: league later (UR-6) |
| X3-1 | PRIVACY.md:246 | Driver "pause" for a private stop | **rejected** (UR-7) |
| GS-Prop-1 | EMS-GAP-SCAN.md:249 | Money-chain head sent to the other party's phone | applied through D-03 (it implements PAY-029, a ledger R1 row, not a requirement change) |
| P-a | LOCATION-PRESENCE.md:182 | Real time-in-zone dwell rule (MOV-044) | open, for the user |
| P-b | LOCATION-PRESENCE.md:183 | Optional BLE beacon in the car, later | open |
| P-c | LOCATION-PRESENCE.md:184 | Family trip share on school runs, later | open |
| P-INT-1 | INTEGRITY.md:174 | A soft flag alone never prompts a deduction | open; part of Q-1 (OR-1) |
| P-INT-2 | INTEGRITY.md:175 | Show the employer the driver's integrity level at hiring | open |
| P2 | FACE-CHECKS.md:219 | State in the terms that the face check is evidence, never an automatic decision | open |
| P3 | FACE-CHECKS.md:220 | One check per shift by default, random re-checks off | open |
| X3-2 | PRIVACY.md:247 | Driver "seen" receipt on deduction notices | open |
| X3-3 | PRIVACY.md:248 | Drop CNIC from every workflow unless named | open |
| WF-P1 | WORKFLOW.md:101 | Operational `note` step, never attachable to a flag | open |
| WF-P2 | WORKFLOW.md:102 | Rest-compliance nudges to the employer | open |
| WF-P3 | WORKFLOW.md:103 | SOP-completion streaks as a reward input | open |
| WF-P4 | WORKFLOW.md:104 | Employer waiver excluded from flags (already WF-38, R1) | already a requirement |
| AD-07 | REWARDS.md:236 | Bring back "streak at risk" / "promotion-zone" notices | open (needs the user's word against S7-10) |
| P08-1 | P08, from FUEL-MILEAGE.md:267 (ML L131) | Let the employer add fuel stations as named places, so the R1 "not at a station" rule (FUEL-009) has a station source | open (the R1 station source is OPEN-RISKS OR-FUEL-STN) |

## 1.6 Questions for the user (one list; the orchestrator puts them on one form)

| Id | Question | What it gates | Interim rule in force |
|---|---|---|---|
| Q-1 (OR-1) | Which flags may carry A8's "confirm to deduct" prompt? Today: WORKFLOW WF-33 gives it to every flag, including flags about the employer's own demands (`short_rest`, `no_rest_day`); FUEL gives it to rule flags and, after ~5 intervals, statistical flags; FACE-10 never (UR-5: investigation only); INTEGRITY proposes soft flags never alone (P-INT-1). | §4 acceptance of WF-33, FUEL-013, INT-13, PAY-012 | each paper's own rule as written; face flags never (UR-5); no prompt on statistical fuel flags before the baseline (FUEL-011) |
| Q-2 (OR-2) | PRIVACY compacts raw fixes at shift close (PRV-016) while INTEGRITY signs and hash-chains every fix (INT-06): may the raw fixes be dropped once a signed Merkle head covers them (evidence kept as compacted form + proofs), or must the signed raw leaves be kept (now possible on the archive server, UR-8)? | PRV-016, INT-06, INT-13, MOV-036 | raw signed fixes are kept (phone 90 days, then the archive, UR-8); compaction produces an additional summary, it does not replace the leaves |
| Q-3 (OR-3) | PRIVACY asks coarse location first and declares background location (PRV-021/022); LOCATION needs precise location and requests no background location (MOV-005, OBJ-3). Which holds? | PRV-021, PRV-022, MOV-005, MOV-039 | LOCATION's rule (precise, foreground service only, no background permission); PRV-022's coarse-first request is suspended |
| Q-4 (OR-4 rest) | Does fetching Google's public attestation root and revocation files (INTEGRITY D-1) count as a third-party cloud API? (The wallet server is no longer in R1, UR-2.) | INT-03 | fetch and cache as INTEGRITY D-1 assumes; fallback roots pinned per release |
| Q-5 | In "selfie evidence only" mode, should the employer see each selfie (an image leaves the phone) or only the photo of a flagged check? | FACE-01 selfie mode, LT-1 to LT-3 | flagged checks only (D-09) |
| Q-6 | How long does the own archive server keep records: 2 years (A10) or 2-3 years (the long-term goal)? May the archive be readable by the product's operators, or only by the household (end-to-end encrypted)? | PRV-027, PAY-025, RL-ARCH | 2 years; household-only encryption (PRV-001, RL4) |
| Q-7 | Will a licensed custodian be contracted before R1? | PAY-016, PAY-018, PAY-022 | no: record-only (UR-2) |
| Q-8 | The open proposals of §1.5 (P-a, P-b, P-c, P-INT-1, P-INT-2, P2, P3, X3-2, X3-3, WF-P1 to WF-P3, AD-07, P08-1). | later scope | none applied |

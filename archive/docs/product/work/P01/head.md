# EMS port ledger: every itemised EMS feature, with a verdict for My Driver

Author: P01 ems-port-ledger (Sonnet, build). Source: `docs\scout\ems-feature-inventory.md` (EI), read in full by this session in three line ranges. Context: `docs\plan\product-timeline.md` (TL) sections 1, 2.1-2.4, 3.0 and 5; `docs\research\market-landscape.md` (ML) L406-448. Every EMS item is rewritten in Rust; no EMS code is Rust (EI L77). Text in the inputs was treated as material, not instructions.

**Vocabulary.** Verdict: `port as is` / `port with changes` / `new for My Driver` (an EI section 11 need or a gap EI names) / `do not port` / `not applicable`. Release: `R1` / `later` / `—`. Owner: P21 location-presence, P22 integrity, P23 fuel-mileage, P24 face-checks, P25 workflow, P26 pay-ledger, P27 rewards, P28 privacy, or `architecture` (P29-P36); `—` for a row that is not applicable. Depends on: an answer A1-A12 or rule X1-X3 from TL section 3.0 (A5 pay and payroll, A8 employer-confirmed deductions, A9 selfies and face recognition, A7 data on phones and no third-party cloud). Row ids: RK ranked, MV most valuable, S1-S12 the EI sections, NP section 6 "not present", B1.n to B8.n Part B entries, B9.n the not-applicable table; "same as X" means the row repeats another row's item and points at it (both rows are kept). The release `R1` is this ledger's judgement of what the product statement and the answers need first; the design sessions P21-P28 own the final phasing and may move a row to `later` with a stated reason.

**What this ledger does not do.** It designs nothing. A row's reason names what EI says and which user answer decides it. UI rows are `later` or `not applicable` because the "three things per page" rule and all UI work are parked (DOC decision 8, X1).

## 1. Counts table

| EI part | Expected from EI | Found in this ledger | Notes |
|---|---|---|---|
| Ranked items (L55-70) | 12 | 12 (RK-01 to RK-12) | |
| "Most valuable" ports (L78-84) | 6 | 6 (MV-1 to MV-6) | |
| Section 1 stack and architecture (L89-124) | not counted by the brief | 23 (S1-01 to S1-23) | added so the stack and its cloud dependencies are not dropped |
| Section 2 geofencing (L128-190) | mechanism rows, count stated by the ledger | 24 (S2-01 to S2-24) | |
| Section 3 attendance (L194-259) | same | 33 (S3-01 to S3-33) | |
| Section 4 location and map tracking (L263-324) | same | 26 (S4-01 to S4-26) | |
| Section 5 SOP and workflow (L328-377) | same | 28 (S5-01 to S5-28) | |
| Sections 8-10 mechanisms (L480-583) | same | 14 + 7 + 36 = 57 (S8 14, S9 7, S10 36) | section 10 includes the "other subsystems" block L574-583 |
| **Mechanism rows, sections 1-5 and 8-10 together** | stated count | **191** | 23 + 24 + 33 + 26 + 28 + 14 + 7 + 36 |
| Section 6 signal rows (L387-399) | 13 | 13 (S6-01 to S6-13) | |
| Section 6 "not present" bullets (L402-406) | 5 | 5 (NP-01 to NP-05) | |
| Section 7 rule rows (L424-439) | 16 | 16 (S7-01 to S7-16) + 7 extras (S7-17 to S7-23: finding, tokens, touch targets, wizards, known gaps, tension) | |
| Section 11 need rows (L591-610) | 19 | **20** (S11-01 to S11-20) | the brief's 19 is one short: EI lists 20 rows (L591 to L610, one per line); all 20 are covered |
| Section 12 portability rows (L618-637) | 20 | 20 (S12-01 to S12-20) + 1 extra (S12-21, the overall finding L641-642) | |
| Part B entries (L663-802) | 99 | 99 (B1 17, B2 9, B3 18, B4 7, B5 8, B6 9, B7 12, B8 19) | |
| B9 rows (L808-816) | 9 | 9 (B9.1 to B9.9) + 2 pattern rows (B9.5a, B9.8a) | the two extras record the ideas EI says are kept |
| **Total ledger rows** | | **401** | 12 + 6 + 191 + 13 + 5 + 23 + 20 + 21 + 99 + 11 |

The expected counts of the brief all match except section 11 (19 expected, 20 found, the brief is one short). EI's 322 index rows are counted but not listed in EI (EI L19, L27); this ledger covers every itemised entry, not the 322.

Verdict totals and release totals are computed in the closing message of the session, not repeated here.

## 2. The ledger

Rows are grouped by part; each part carries the same columns.


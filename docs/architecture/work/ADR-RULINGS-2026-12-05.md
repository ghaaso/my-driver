# Orchestrator rulings applied to the architecture documents

Rulings made by the orchestrator 2026-12-05 20:30-20:32 (clock corrected by the orchestrator). Applied by `build: apply rulings`, Sonnet. Files edited (paths under `docs\architecture\`): `adr\ADR-001`, `ADR-004`, `ADR-007`, `ADR-008`, `ADR-009`, `ADR-010`, `ARCHITECTURE.md`, and this file. Each file got one journal line (dated 20:35 by the clock); each conflict entry that a ruling settles is marked "ruled OR-n" in place.

## OR-1 Verdicts (evidence, not verdicts)
- ADR-009 AD-8 conflict 7: "runs on the phones where the evidence originates ... (Per accepted X3, the employer's phone runs it too)" replaced by: the driver's phone produces signed evidence only; `md-flags` and pay effects run on the employer's phone and the server; the server's engine covers what phones cannot see and checks signed evidence.
- ADR-009 AD-3 `md-sensing` row: "raises flags or scores through md-flags and md-rewards" replaced by evidence-only wording.
- ADR-009 section 11 entry 3 marked ruled.
- ADR-008 D1: added a bullet "Evidence, not verdicts" (events and summaries carry no flag and no pay effect).
- ADR-004 SRV-29: "runs on the server as well as in the employer app" now adds "never as verdicts from the driver's phone" and the AD-8 limit. ADR-004 O-1 ruling line: ruled OR-1/OR-7.
- ADR-010 conflict 7 marked ruled. ARCHITECTURE section 10 items 2 and 18 marked ruled.

## OR-2 Final pay
- ADR-007 D3: "computed by the server ... a signed server record" replaced by: the employer's device computes and signs; the server verifies (AD-8); either party can recompute.
- ADR-007 IDK-10: "server-signed computation record" replaced by "signed by the employer's device and verified by the server".
- ADR-007 section 3.4: "the server must compute final pay" changed to "verify final pay".
- ADR-009 section 11 entry 2 and ARCHITECTURE section 10 item 1 marked ruled.

## OR-3 Play Integrity
- ADR-007 D2: "Play Integrity is not used for identity" now "not used anywhere in the product (ruled OR-3)". The ruling line "app identity is checked through attestation (Play Integrity on Android, App Attest on iOS)" replaced by: Android app identity = hardware key attestation against Google's revoked-keys list (UR-15) plus our signing-certificate digest (INT-14); iOS = App Attest.
- ADR-007 conflict 11 ruling: appended the OR-3 correction, stating the "Play Integrity" words of the earlier ruling are superseded.
- ADR-010 conflict 4 and ARCHITECTURE item 19 marked ruled.

## OR-4 One key per device
- ADR-007 conflict 2 marked "Ruled OR-4" (the body already said INT-05 superseded). ADR-010 D3 note (line 92) and conflict 1 marked ruled OR-4. The definition's INT-05 is amended by another session; not touched.

## OR-5 No gyroscope or magnetometer
- ADR-001 D6: "UR-22 accelerometer and gyroscope" replaced by accelerometer only at 50 Hz, ADR-008 D2 wins.
- ADR-008 section 10 conflict 3 marked ruled. ARCHITECTURE item 16 (gyroscope part) marked ruled. ADR-008 D2 text was already right and is unchanged.

## OR-6 Naming
- ADR-001 D3 trait list and D8 ("Bytes go into the core through ..."), and its conflicts 1 and 3 text: `MediaStore` -> `MediaCapture` (the ST:38 quotation keeps the old name with a "(now MediaCapture)" note).
- ADR-009 AD-3 note: `MediaStore` named as the storage port of AD-8 and `MediaCapture` as ADR-001's shell trait.
- ARCHITECTURE shell-trait list (twelve inputs): `MediaStore` -> `MediaCapture`; item 4 marked ruled. ARCHITECTURE line 111 (`MediaStore` storage) already used the storage meaning; unchanged.

## OR-7 ADR-004 upload form
- ADR-004 D3: prefixed with the amendment: wire unit is the sealed chunk (about 5 min or 300 samples), one batch every 30-60 s while on duty; rows or blob is a storage choice inside `md-store-pg`.
- ADR-004 D9: "upload location and sensor data in batches" -> sealed chunks several per batch every 30-60 s; sensor data is the signed events and summaries.
- ADR-004 D14: added that the request-rate figure counts batches and is unchanged.
- ADR-004 C2 ruling and O-1 ruling: added "ruled OR-7". R-16 was left as written, which still says "P09 task" (see "Not applied").
- ADR-004 A4's server flag engine (SRV-29) narrowed as AD-8 says, within OR-1. ARCHITECTURE item 3 marked ruled.

## OR-8 Envelope tree-head field and open log form
- ADR-009 AD-7: envelope gains ADR-007 D4's tree-head field (latest tree head the author has seen); log form stays open for P09. Section 11 entry 5 marked ruled.
- ADR-007 D4: added an "Open (OR-8)" bullet; section 9 record-and-log-form risk and conflict 3 ruling: added the open statement. ADR-010 D4 note (line 98) and conflict 3: same statement. ARCHITECTURE item 8 marked ruled.

## OR-9 md-sensing ownership
- ADR-009 AD-3 `md-sensing` row: owns `DrivingEvent` and `TripDrivingSummary`; the weekly driving score is a pure function on the employer's phone and the server; MODULE-MAP names its crate.
- ADR-008 D1 bullet says the same. ARCHITECTURE `md-sensing` row and item 15 updated and marked ruled.

## OR-10 Numbering
- Checked all seven files: ADR-008 telematics, ADR-009 module structure, ADR-010 device integrity are used correctly everywhere. ADR-009 section 11 entry 8 marked ruled OR-10. No stale number found, so no text changed.

## OR-11 UR numbers (DEFINITION section 1.2)
- Section 1.2 maps: UR-3 = deduction floor; UR-4 = 30-day face-photo deletion; UR-7 = no pause of location.
- ADR-004: 22 occurrences of "UR-3" for face photos changed to "UR-4" (D4, D6, SRV-06, SRV-15, SRV-32, R-13, R-14, A9 note, C5, C7 and O-5 rulings, P-1 and the rest). The "UR numbering note" (line 208) rewritten with the correction.
- ADR-007: "UR-3: face-check photos" (section 2), D7 and conflict 9 changed to UR-4; conflict 1 ruling "UR-7, UR-8 and UR-9" changed to "UR-8 and UR-9" (UR-7 is the no-pause rule).
- ADR-010 conflict 2: same "UR-7" removed. ARCHITECTURE line 97: UR-3 -> UR-4.
- ADR-001, ADR-008, ADR-009 UR numbers checked against section 1.2: no error. ADR-009 section 11 entry 1 marked ruled.

## OR-12 Selfies and documents on our server
- ADR-007 D5: added "These files belong to server storage (ADR-004 D4), not to the integrity crate"; conflict 5 ruling marked. ADR-004 O-1 ruling line states it. ADR-009 section 11 entry 4 marked. ADR-010 conflict 6 marked (the table row at line 152 already said so).

## Left open for P09, recorded and not decided
- LiteRT as a second native library and its place in the install-size budget: ADR-001 OR-14 line and conflict 5 text say "left open for P09"; ARCHITECTURE item 6 marked; ADR-009 and ADR-008 journals name it.
- arc42 quality scenarios: ARCHITECTURE item 12 marked open (ADR-009 AD-12 unchanged).
- The log form (P22 per-device chain vs ADR-007 per-household log): open in ADR-007 and ADR-010 (OR-8).

## Not applied or not possible
- ADR-002 (not in my list) still cites "UR-3" for face photos (lines 16, 94, 97), and ADR-006:138 cites "UR-3 / D-02" for the floor (which is correct under section 1.2). ADR-002 needs the OR-11 correction by whoever may edit it.
- ADR-004 R-16 and its "P09 task" wording were kept as history; they now say the form is ruled by OR-7 only through the C2 ruling line, so a reader may want R-16 retitled.
- ADR-004 D8, A9 and other texts mention batch cadence only in the places listed; no other mention found.
- The journal times written in the files are 20:35 by the clock (one clock reading for all).
- DEFINITION.md was not touched (another session amends INT-05 and D-09).
- No review, no skill loaded, no other file edited. Helper scripts live in the scratchpad only.

Files read: ORCHESTRATION.md (whole); ADR-007 (whole); ADR-009 (whole); ADR-008 lines 68-84 and 203-227; ADR-001, ADR-004, ADR-010, ARCHITECTURE.md by search and ranges; DEFINITION.md section 1.2 lines 55-88.

DONE 2026-12-05 20:35:30

# P08 overrides to apply to sections.md (written by P08, 2026-12-05; final)

Ruling ids used in the final documents:
- UR-1 to UR-8: as in decisions.md §1.3.
- UR-9 (the user, 2026-12-05): no privacy limits. The product is fully transparent and everyone consents up front. PRIVACY.md's limits on what is collected, kept or shown are dropped and never reintroduced. One exception: face-check photos are deleted 30 days after the flag closes (UR-4).
- UR-10 (the user, 2026-12-05): every flag of every type goes to the employer; pay is cut only when the employer confirms; nothing is deducted automatically. (Settles the old OR-1.)
- UR-11 (the user, 2026-12-05): P08 decides every minor proposal and every "needs a decision" row itself, one-line reason each.
- D-xx: P08 decisions in decisions.md §1.4.
Consequences of UR-9: the old OR-2 and OR-3 are gone (raw signed fixes are kept; high accuracy and background location allowed). No deletion driven by retention: data older than its phone-storage period moves from the phone to the household's archive on the product's own cheap-storage server (UR-8, D-13) and stays readable; nothing deletes it automatically. Exception: face-check photos and selfies (see FACE rows).

Every row of sections.md §1-§9 is kept, in order. A row not listed below keeps its sections.md release, text and acceptance criterion unchanged; in the "Changed by" column replace "R1".."R8" ruling names with "UR-1".."UR-8" and replace "OR-1/OR-2/OR-3 open" notes with the settlement below. Rows listed below take the release, changed-by and acceptance given here (write the acceptance criterion as one testable sentence; never invent a number that is not here or in the row).

## LOCATION
- MOV-006 → R1; UR-9 (old OR-3 gone: HIGH accuracy stands). Acceptance: in the moving state the sampler requests HIGH priority at about 5 s; batching is on only while no employer live view is open.
- MOV-007 → R1; UR-9. Acceptance: in the stopped and waiting states the sampler requests BALANCED priority every 5 minutes.
- MOV-036 → R1, text changed by UR-8/D-13: the trail stays on the driver's phone 90 days, then moves to the household's archive on the product's own server and stays readable; the phone drops a day only after the archive confirms its hash. Acceptance: a 91-day-old trail day leaves the phone only after the archive acknowledges its hash, and an employer fetch returns it from the archive byte-identical.
- MOV-039 → R1; UR-9 (old OR-3 gone). Acceptance: onboarding asks notifications, then foreground location with activity recognition, then the battery exemption last; refusing any of them never blocks onboarding; background location is requested only if the architecture uses it to restart the sampler.
- MOV-044 → later; UR-11 (proposal P-a decided: later, the R1 stop and waiting states of MOV-009/MOV-011 already measure waiting).
- NEW MOV-047 → R1; D-18 (LOCATION OBJ-6). Requirement: the place editor defaults a radius to 150 m and refuses a radius under 100 m. Acceptance: saving a 99 m radius is refused and 100 m is accepted. Source: LOCATION-PRESENCE.md:316.

## INTEGRITY
- INT-03 → R1 with an interim rule (user question U-2 in DEFINITION §1): the Google attestation roots are pinned in each release; the relay (never the phones) fetches Google's public revocation list per its Cache-Control and shares it; if the user says no, the verifier uses only the list pinned at release. Acceptance: a revoked-key fixture fails against the cached list; with the fetch disabled the verifier uses the pinned list and records the list's age.
- INT-04: add (proposal P-INT-2 accepted, UR-11): the employer sees the driver's integrity level at enrolment. Acceptance adds: the enrolment result shown to the employer carries the level.
- INT-06 → R1; UR-9 (old OR-2 gone: every fix signed and chained, raw fixes kept, no compaction). Acceptance: every stored record verifies its signature and previous-record hash; a signed Merkle head exists for every shift and every day; changing any fix breaks verification.
- INT-11: changed-by note "UR-9: raw signals kept (old OR-2 gone)".
- INT-12: changed-by "UR-10: every grade, hard or soft, reaches the employer with the confirm option; P-INT-1 rejected".
- INT-33: changed-by "UR-10 (P-INT-1 rejected)". Acceptance: a mock fix raises the flag, hard on L-hardware and soft otherwise, the flag reaches the employer with the confirm option, the action completes, and no deduction posts without confirmation.

## FUEL
- FUEL-009: changed-by "UR-11 (P08-1 accepted): the station check uses employer-marked station places (FUEL-038)". Acceptance adds: with no station place in the household the location-not-at-station check is skipped and the bundle says "no station source".
- FUEL-011 → R1, text changed by UR-10: statistical flags reach the employer with the confirm option from the first interval; until a vehicle has about 5 full-to-full intervals in the stratum each such flag is labelled "baseline provisional" with its interval count. Acceptance: with fewer than 5 intervals a statistical flag reaches the employer labelled provisional with the count and offers confirm; no deduction posts without confirmation.
- FUEL-013: changed-by "UR-10 (every flag type)".
- FUEL-017 → R1, text changed by UR-8/UR-9: nothing is purged. Fuel events and interval results stay on the phones 2 years, raw traces 90 days, then move to the archive; photos are downscaled, kept on the employer's phone and in the archive, and dropped from the driver's phone only after the employer's phone or the archive confirms the hash. Acceptance: no job deletes a fuel record or trace; a driver-phone photo is dropped only after a confirmed hash elsewhere; a 2-year-old fuel event is fetched from the archive intact.
- FUEL-030, FUEL-031, FUEL-032, FUEL-035 → later; D-05.
- FUEL-033, FUEL-036, FUEL-037 → out; D-06.
- FUEL-034 → later; D-07.
- NEW FUEL-038 → R1; UR-11 (proposal P08-1 accepted). Requirement: the employer can mark a named place (MOV-017) as a fuel station, and FUEL-009's station check uses those places. Acceptance: a fill inside a station place raises no location flag, a fill outside every station place raises it, and with no station place the check is skipped and recorded in the bundle. Source: FUEL-MILEAGE.md:267 (P08 proposal).

## FACE
- FACE-01: changed-by "UR-11 (Q-5 decided by P08): in selfie-evidence mode the selfie stays on the driver's phone and the employer may fetch any selfie on demand through the relay; a selfie is deleted 30 days after capture unless a flag cites it, then 30 days after that flag closes (UR-4 applied to selfies)". Acceptance adds: in selfie mode an employer fetch of a day's selfie returns it; an uncited selfie is gone 30 days after capture.
- FACE-10 → R1, text changed by UR-10: a failed face check is a flag sent to the employer for investigation (UR-5); like every flag it carries the confirm-deduction option; nothing is deducted automatically. Acceptance: a failed check raises a flag that reaches the employer with the confirm option, and no deduction posts without the employer's confirmation.
- FACE-11: text changed by UR-8: the check record stays on the phone 2 years, then moves to the archive (not purged). Acceptance: the record has the eight fields and no template or frame; at 2 years it leaves the phone only after the archive confirms it.
- FACE-12: changed-by "UR-4, UR-9: kept for every flagged check where the employer enabled evidence photos (the driver's consent is given up front in the contract record, PRV-024); deleted 30 days after the flag closes". Acceptance: a photo exists only for a flagged check with evidence photos enabled, and it is deleted 30 days after the flag closes.
- FACE-20: changed-by "AS-2 closed by the Q-5 decision (FACE-01)".
- NEW FACE-21 → R1; D-08. Requirement: the phone computes a `no selfie` flag and a 14-day selfie-gap report from the local check records of FACE-11; no image leaves the phone for it. Acceptance: with selfies required, a duty day without a selfie raises one `no selfie` flag and appears in the 14-day report. Source: FACE-CHECKS.md:287; EMS-GAP-SCAN.md:42.
- LT-1 → split: flag and report are FACE-21 (R1); the "uploaded later" selfie pipeline is later; D-08.
- LT-2, LT-3 → later; D-08 (the selfie upload pipeline; selfies are fetched on demand instead, FACE-01).

## WORKFLOW
- WF-32: changed-by "UR-4: face-check evidence photos and selfies are the one exception (deleted 30 days after the flag closes)". Acceptance: a delete of evidence cited by an open flag is refused for both parties; a face-check photo is deleted 30 days after its flag closes.
- WF-33 → R1; UR-10. Acceptance: for each flag type a fixture flag reaches the employer with its evidence and the confirm-deduction option; no deduction entry exists until the employer confirms; after confirmation the driver receives the evidence and a generated plain explanation in English or Urdu.

## PAY
- PAY-009 → R1, record-only (UR-2): release reserves the net as a pending payable record that is then recorded paid (an outside-rail payout with its reference), partly paid (the rest back to payable), voided, or held with a reason and a maximum age. Acceptance: each of the four outcomes posts its stated entries; a hold past its maximum age raises a flag.
- PAY-010: changed-by "UR-3, D-02: the floor is an employer setting (zero allowed) that must be set before the first deduction posts". Acceptance: with no floor set, a confirmed deduction does not post until the employer sets one; with floor F a deduction takes net pay down to F at most and carries the excess forward.
- PAY-011, PAY-015: changed-by "UR-2: the payout is recorded as an outside-rail payout".
- PAY-012 → R1; UR-10. Acceptance: for any flag type the employer can confirm a deduction of the amount the flag proposes or an amount the employer enters; the posted id is derived from the flag id, so a second confirmation posts nothing; the driver is notified with entry id, amount, evidence and explanation; no entry exists without a confirmation.
- PAY-016, PAY-018, PAY-022 → later; D-01 (UR-2).
- PAY-021: text changed by UR-8: closed periods move to the archive and are fetched on demand. Acceptance: a closed period removed from the phone is fetched back from the archive intact.
- PAY-025 → R1; D-13 (UR-8, UR-9): the pay records' server copy lives on the household archive with no automatic deletion. Acceptance: every closed period is in the archive and fetchable, and no job deletes archive records.
- PAY-029 → R1; D-03. Acceptance: each period-close head and at least one head a day reach the non-posting party's phone and the relay, which accept a head only with a valid consistency proof; a cut chain is detected against a witnessed head.
- PAY-030 → later; D-04.
- NEW PAY-031 → R1; ledger row G-24. Requirement: a pay run snapshots the rates it used onto its lines; a later rate change never changes a computed line. Acceptance: after a rate change, re-reading an earlier run returns the old rate and amounts. Source: EMS-GAP-SCAN.md:64; PAY-LEDGER.md:199.

## REWARDS
- RWD-06: changed-by "P08: 'confirmed' means the flag reached status confirmed (the employer confirmed it, WF-33) inside the window".
- RWD-08 → R1, record-only (UR-2): rewards are paid in the pay run or released at once as recorded outside-rail payouts funded only from the employer's budget; a payout or a change of payout details needs a risk-based step-up. Acceptance: a reward payout is recorded against the employer's budget only; a payout-detail change without step-up is refused.
- RWD-18: text changed by UR-8: reward records stay 2 years on the phone, then move to the archive (not purged). Acceptance: at 2 years a record leaves the phone only after the archive confirms it.
- RWD-23, RWD-24 → later; D-11.

## PRIVACY (UR-9 applied)
- PRV-001: keep R1; changed-by "kept: household isolation is security between customers, not a collection limit".
- PRV-003 → out; UR-9 (a legitimate-interest balancing record exists only to limit collection; consent is given up front).
- PRV-005: changed-by "UR-9: the log is kept; no deletion".
- PRV-006 → R1, text changed by UR-9/UR-7: consent to on-duty monitoring is a condition of on-duty work, given up front (PRV-024); a withdrawal is recorded in the consent log, sent to the employer as a flag, and takes effect at the next duty end, after which duty cannot start until consent is given again. Face-check consent keeps FACE-02. Acceptance: a withdrawal writes a log entry and an employer flag, capture continues until that duty ends, and the next duty start is refused until consent is given again.
- PRV-009 → out as a rule; UR-9. No R1 feature requests those permissions (DEFINITION §5).
- PRV-010: changed-by "kept under A7 (no third-party services), not as a privacy limit".
- PRV-011: changed-by "UR-10".
- PRV-012: changed-by "UR-10".
- PRV-014: changed-by "kept under A7 and FACE D2 (on-device, no cloud face service)".
- PRV-015 → out; UR-9 (no retention-driven deletion; phone-to-archive moves are MOV-036, FUEL-017, PAY-021; face-check photos and selfies keep their 30-day rule, FACE-01, FACE-12).
- PRV-016 → out; UR-9.
- PRV-020 → out; UR-9 (proposal X3-3 decided: no CNIC field in R1 because no R1 workflow needs one; not a rule).
- PRV-021: changed-by "kept under A12 (Google Play policy), including the location declarations Play requires".
- PRV-022 → out; UR-9.
- PRV-023 → out; UR-9 (hosting is chosen by the architecture for cost and latency, ledger G-48; the data-location legal risk is in OPEN-RISKS).
- PRV-024: changed-by "UR-11 (proposal P2 accepted): the contract record also states that flags and face checks are evidence, never an automatic decision". Acceptance adds: the clause text contains that statement.
- PRV-027 → R1; D-13 (UR-8, UR-9): the household archive on the product's own cheap-storage server exists in R1, keeps every record with no automatic deletion, and is readable by the household's roles. Acceptance: each record type that leaves a phone is fetchable from the archive by the household's roles and by no other household.
- PRV-030 → out; UR-9 (no deletion, so no anonymise-on-delete).
- PRV-031 → out; UR-9 (no limit on what a delegate sees beyond the record types the employer names, PRV-002).

## EMS-GAP-SCAN rows
- G-03: release "not ported (replaced by WF-12, R1)".
- G-06: PAY-012 is now R1 (UR-10). Acceptance stays.
- G-21, G-36, G-45, G-48, G-49: "R1, architecture-owned: traced to P09 (no product requirement)". Keep the acceptance criteria.
- G-23: maps to INT-26 (capture-time trust window) and PAY-003 / WF-04 (reason on a correction). R1.
- G-24: maps to PAY-031 (new). R1.
- G-38: → later; maps to LT-3 (D-08).
- G-40: changed-by "navigation hand-off is a generic map intent to whatever map app is installed; the product calls no map API (UR-1)".
- G-42, G-43: → out; map to FUEL-036, FUEL-037 (D-06); G-42's paisa rule is PAY-004.
- G-44: → out; reason: a customer-billing rule; My Driver has no customer billing (a household pays its own driver).
- G-52: maps to PAY-008, PAY-009, PAY-010, PAY-012 (R1) and PAY-016 (later, D-01).

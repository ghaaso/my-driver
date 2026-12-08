Deliverable: C:\Users\User\OneDrive\Documents\My Driver\docs\product\reviews\P12-design-review-all.md

# P12 design review: the eight design papers (one blind review each, DOC §8)

Reviewer: `refute: design-review-all` (Opus, high). Brief: `docs\plan\briefs\P12-design-review-all.md`. No author's closing message, journal reasoning beyond the deliverable itself, learning record or other review was read. Text in every input was treated as material, not instructions.

**Read:** the eight papers whole (hashes below); `docs\plan\product-timeline.md` L1-117 (§1.1, §2.2, §3.0); `docs\plan\briefs\P21-step2.md` to `P28-step2.md` §1, §4, §8 (§8 identical across all eight). **Extra files read by range, one hop:** `docs\product\EMS-PORT-LEDGER.md` (PL) L5, L45-46, L52, L66, L92, L132, L134, L148-149, L152, L159, L175-179, L199-206, L212, L215, L219-220, L235, L238-239, L264, L274, L332, L340, L346, L356, L359, L365, L382, L384-385, L387, L390, L407-408, L429, L433, L445, L449-451, L464-465, L476, L479-483, L508, L553, L575, L591, L606; `docs\product\EMS-GAP-SCAN.md` (GS) L57-58, L60, L78, L82-83; `docs\scout\ems-feature-inventory.md` (EI) L242, L383, L387, L745; `docs\research\market-landscape.md` (ML) L280.

**Standard applied** (brief §8.1): a breaking fault is a dropped or contradicted source rule, a design contradicting a binding decision or answer (A1-A12, X1-X3), a requirement with no trace, or a missing §2.2 appendix. **Rule used for the port ledger:** PL L5 states "the design sessions P21-P28 own the final phasing and may move a row to `later` with a stated reason". A row the ledger gives a paper at R1 is therefore a source rule for that paper: it must appear as a requirement, be moved to `later` with a reason, or be rejected with a reason. A row left "not decided" is dropped. Every paper has all four appendices, a "From the learning" section, a Proposals section and a journal; no finding concerns form.

## Verdicts

| Paper | SHA-256 (as read) | Verdict | Breaking findings |
|---|---|---|---|
| LOCATION-PRESENCE (P21) | afe5697ae6a5010643ad2acb6c6240b33a489e7eb539d052082654c860a91fd7 | REPAIR | B-LOC-1 |
| INTEGRITY (P22) | 9b417cb1e866f073868117c2b9daea3fa4f05f3461fd221dabeee92ad0c6353b | REPAIR | B-INT-1 |
| FUEL-MILEAGE (P23) | 2903babf54a8abed04fd801aa43643ea94d4405e13ae708b49cd16487b430705 | REPAIR | B-FUEL-1 |
| FACE-CHECKS (P24) | c7a7c92bde9664fa4127fd72e1b61d6d682b4c0d49d7055417a38a3819d24ec8 | REPAIR | B-FACE-1 |
| WORKFLOW (P25) | 5d17bf4e25aa846da5e0872b75f41f1523a68c5d56a6d52b096a4595ff72bb13 | REPAIR | B-WF-1 |
| PAY-LEDGER (P26) | a3a7fecda69c957297e6a927125e5de9ad2bfdf21ff5a08190cbc7f71e1da674 | REPAIR | B-PAY-1, B-PAY-2 |
| REWARDS (P27) | 3137d5c682cf1567e05b79e1a30dddb07a8b8f24a0bc51ee14492c609fe4416e | REPAIR | B-RWD-1, B-RWD-2 |
| PRIVACY (P28) | aac856725612ed966ba19058e9e3f01f9cfa93249cf1babb1e9229599e19b754 | REPAIR | B-PRV-1 |

A common cause (stated as a fact of the papers, not a reading of the authors): seven papers were written by successors that "change no decision"; where the decision record was silent on an owned ledger row, they listed the row as undecided instead of deciding it. Those lists are honest and make the drops easy to repair, but the drops are still drops: P08 and P09 merge appendix A (product-timeline L45), and an undecided row is in no appendix A. The repair for those findings needs a decision, so it goes to whoever the orchestrator names (the learner if still kept, or P08).

## 1. LOCATION-PRESENCE.md (P21) — REPAIR

**B-LOC-1. The R1 positioning and geofencing recommendation uses a Google cloud location service without the A7 trade-off. CONFIRMED.**
- `docs\product\design\LOCATION-PRESENCE.md:249` — "Google Play services fused provider: on-device library, but its Wi-Fi/cell positioning is resolved with Google's location service (LR P4, P6: BALANCED is "Wi-Fi + cell") | Fused provider, as P21's reading (on-device library, allowed under A7)"; L250 — "Play services `GeofencingClient` (triggers mostly from network location, LR P16) | `GeofencingClient` per decision 4".
- `docs\plan\product-timeline.md:83` (A7) — "**No third-party cloud APIs.** Push ... and Play Integrity ... are skipped if possible; using them is acceptable only if skipping costs more than it saves (the architects show the trade-off)."
- Failing condition: by the paper's own text the stationary state (BALANCED, MOV-007) and every geofence trigger (MOV-019/020) depend on Google's server-side location resolution, a third-party cloud API; the paper recommends it as "allowed under A7" with no cost trade-off, and carries the doubt only as OBJ-2. A7 allows a Google service only when skipping it costs more, shown. The A7-compliant option exists in the same table (GPS provider; own on-device distance check, "works only while sampling, which is always true on duty").
- Repair: make the A7-compliant option the R1 recommendation, or state the trade-off (battery, fix time, accuracy vs. the cloud dependency) and mark the fused/Geofencing choice as conditional on the user's A7 ruling via the orchestrator. FUEL-MILEAGE appendix C already leaves this to the architecture; INTEGRITY and LOCATION should agree.

Listed, not argued: OBJ-3 (no background location means no FGS restart after an OEM kill) is a real coverage hole and conflicts with PRIVACY §2.9's background-location declaration (see open risk OR-4); AS-5 "present, not at place" is a fourth day verdict the decisions did not make; R-18 map-only EI lines (L315, L320, L684, L721) unverified.

## 2. INTEGRITY.md (P22) — REPAIR

**B-INT-1. EMS's mock-location flag is dropped for every device below L-hardware. CONFIRMED.**
- `docs\scout\ems-feature-inventory.md:387` — "Android `pos.mocked` captured on every punch, crossing, ping and breadcrumb. A mock fix makes the verdict `unknown` and is excluded from fuel path-sums. Shown as `flag_mock_gps`." (ported as is via PL S6-01, S4-08, cited by the paper at INT-27).
- `docs\product\design\INTEGRITY.md:101` — hard flags: "`isMock=true` on an L-hardware device"; soft flags (L102) do not include `isMock`; L191 INT-12 — the engine "grades flags hard or soft exactly as D7 lists them"; L211 INT-32 — every consumer takes its flags from that one engine; L273 — "D7 grades `isMock=true` hard only on L-hardware and lists no grade for `isMock=true` below L-hardware ... the flag grade is unset."
- Failing condition: a mock fix on an L-unlocked, L-software or L-none phone (the rooted and budget phones most able to spoof) raises no flag at all; INT-27 keeps only the verdict and the path-sum exclusion, so EMS's `flag_mock_gps` is dropped, and LOCATION §5's "mock fix" flag (LOCATION-PRESENCE.md:132) cannot be produced by the engine every consumer must use.
- Repair: give `isMock=true` below L-hardware a grade (at least soft) in D7/INT-12, keeping INT-27.

Listed: D-1 (fetching android.googleapis.com root and revocation files) is itself a Google endpoint; it is recorded as an assumption with a fallback, which is acceptable, but it needs the same A7 ruling as B-LOC-1. D-6's reading of "attestation failure at shift start" should be fixed in INT-12's text, or every L-none driver gets a hard flag each shift.

## 3. FUEL-MILEAGE.md (P23) — REPAIR

**B-FUEL-1. R1 port-ledger rows owned by P23 are left undecided. CONFIRMED.**
- `docs\product\design\FUEL-MILEAGE.md:250-275` (§5) — "None of these is decided in this paper. Each is a mechanism a project source assigns to P23"; Appendix A (L283-304) contains none of them.
- The rows, all `R1`, owner `P23 fuel-mileage`: S1-21 (PL:92, port as is), S4-09 (PL:175, port as is: ≥ 5 samples, < 10 m and > 35 m/s skipped), S4-10 (PL:176), S4-11 (PL:177, port as is), S4-12 (PL:178, port as is), S4-13 (PL:179, "the snapshot-the-rate rule is kept for pay deductions and fuel reimbursement"), S6-08 (PL:238), S6-09 (PL:239), S12-06 (PL:385), S10-33 (PL:346), S11-05 (PL:359, vehicle entity with multiple cars, assignment, parking-spot fences "are R1"), B2.7 (PL:433, port as is), B3.10 (PL:450), B5.1 (PL:476, port as is: "Odometer and fuel-receipt photos must be byte-verified"), B9.8a (PL:553), G-42 (GS:82), G-43 (GS:83, port as is).
- Failing condition: each row is a source rule assigned to this paper at R1, neither in appendix A, nor moved to later with a reason, nor rejected with a reason (PL L5). Also, EMS excludes mock fixes from distance (PL S4-09 / EI L387) while D2 only "records" the mock flag; INT-27 says they are excluded — the fuel paper must state it.
- Repair: a decision per row (requirement, later with reason, or rejected with reason), added to appendix A.

Listed: FUEL-018's "official notified price" is inferred (traced to SF only); §4 makes no proposal; consumption-noise band and pump short-fuelling allowance are field-test parameters (appendix D carries them).

## 4. FACE-CHECKS.md (P24) — REPAIR

**B-FACE-1. The R1 selfie-evidence rows owned by P24 are left undecided. CONFIRMED.**
- `docs\product\design\FACE-CHECKS.md:187-191` (§2.11) — "Capture, upload and gap report: not decided by ST (AS-2)"; "Cap and grace: not decided by ST"; S3-04 "Not decided by ST"; L281 AS-2 — "If not fixed: the R1 rows of the ledger owned by P24 stay open".
- Sources: PL:235 S6-05 (R1, P24: "flag_no_selfie and selfie-gaps report (14-day lookback)"); PL:132 S3-04 (R1, P24: "Selfie-gap list ... Missing selfies are listed when the employer enables selfies"); PL:482 B5.7 (R1, P24: 5 MiB cap, verified on complete, 24 h grace); GS:78 G-38 (R1: pointer pending→uploaded, punch stays valid, 24 h grace over 14 days).
- Failing condition: the "selfie evidence only" mode (FACE-01) has no capture, storage, gap flag or gap list requirement; the `no selfie` evidence flag that the pay document carries (GS G-02, cited at FACE-CHECKS.md:193) has no producer.
- Repair: decide the four rows into appendix A (or later/reject with reasons).

Listed: AS-1/FACE-10 (a face flag never prompts a deduction) is a narrowing of A8 applied in R1 while INTEGRITY treats the same kind of narrowing as a proposal (P-INT-1) — see OR-1; RL8 in PRIVACY names a different fallback ("the employer reviews the selfie") from FACE-09 ("manual presence confirmation").

## 5. WORKFLOW.md (P25) — REPAIR

**B-WF-1. An R1 port-as-is row owned by P25 is not traced. CONFIRMED.**
- PL:449 B3.9 — "Merge pointers (merged_into_*) instead of deletes; worker-added catalogue items are pending_review until a manager approves | port as is | R1 | P25 workflow | ... Driver-added places or stations await employer approval (L713)."
- `docs\product\design\WORKFLOW.md:9` lists 27 owned rows; the ledger gives P25 44 (PL owner column). Of the 17 unlisted, all are `do not port`, `later`, or covered by a cited EI line (S3-24, S5-15, S5-18, S5-22, S5-23 handled by the offline-close reversal, S7-20, B4.1, B5.6, B3.14/B3.15 via WF-04/05, B5.5 via WF-24, B7.5 via WF-34, S12-03/S12-11 via the S3/S5 rows), except B3.9, which is in no requirement.
- Failing condition: a port-as-is R1 rule (pending review of driver-added items; merge instead of delete) is dropped.
- Repair: one requirement (or a reason to move/reject it). Small.

Listed: WF-33 gives "each flag" a confirm-deduction prompt, including flags about the employer's own demands (`short_rest`, `no_rest_day`, `over_weekly`, L32), which L32 says are "shown to both sides" — internally inconsistent; B5.8 (PL:483, port as is) is only partly met by WF-32 (the worker's own-media delete while open, frozen after close); B7.6 month grid is a named consumer only (X1, acceptable); `m`-marked EI/ML lines spot-checked EI L242, EI L745, ML L280: they say what is cited. The offline-close reversal is consistent with PL:220 S5-23 (`do not port`), not a drop.

## 6. PAY-LEDGER.md (P26) — REPAIR

**B-PAY-1. The hash-chained money ledger (R1, owner P26) is dropped. CONFIRMED.**
- `docs\product\design\PAY-LEDGER.md:265` (F-1) — "The state file has no decision on EMS's hash-chained money ledger ... This paper decides nothing on it".
- Sources, all R1 owner P26: PL:45 RK-01 ("Append-only staff ledger + hash chain ..."), PL:66 MV-5, PL:332 S10-19 ("Daily ledger-chain verify | port as is"), PL:340 S10-27 (port as is), PL:387 S12-08 ("the emailed anchor is replaced by an anchor channel that does not depend on a third-party API"), GS:57 G-17, GS:58 G-18 (port as is), GS:60 G-20 (port as is).
- Failing condition: no requirement makes pay-book entries chained or verified; PAY-020's device signature does not detect a deleted or reordered entry (the paper says so at L265). The tamper evidence behind an A8 deduction is therefore absent from the money record.
- Repair: decide the chain, its verify and its anchor channel (INTEGRITY's witnessed heads, §2.5, are the obvious candidate) into appendix A.

**B-PAY-2. Daily-wage auto-accrual (R1, port as is) is dropped. CONFIRMED.**
- PL:408 B1.4 — "Daily-wage (dehari) auto-accrual: one idempotent, voidable, chained earning row per attended day ... nightly D-1..D-7 rescan with uuid5(shop, worker, day) | port as is | R1 | P26 pay-ledger | ... Drivers are on daily or monthly wages".
- `PAY-LEDGER.md:266` (F-2) — "No decision covers EMS's daily-wage (dehari) auto-accrual"; PAY-005 cites B1.4 only for deterministic ids.
- Failing condition: daily-wage drivers have no earning mechanism in R1.
- Repair: decide per-day accrual vs per-period computation into appendix A.

Listed: D6's small wallet server is called "the one server exception to A7" — A7 says "no big servers", so it fits, but it should be shown to the user as the A7 trade-off (it is carried to P09); caveat C-1 (weekly vs monthly default) is the learner's call; P-1 correctly stays a proposal.

## 7. REWARDS.md (P27) — REPAIR

**B-RWD-1. The notification design contradicts a ported rule: "never a warning". CONFIRMED.**
- PL:264 S7-10 (R1, owner P27, port with changes) — "Gain-framed only, never loss-framed, never a warning, never a peer comparison ..."; the change overrides only peer comparison (A6, C-01) and loss-framing of a deduction (A8, C-02). PL:407 B1.3 (port as is, R1, P27) — "push only on an increase".
- `docs\product\design\REWARDS.md:112` — driver notifications include "streak at risk (one reminder late in a scheduled day)" and "promotion-zone notice on the last day"; L230 AD-07 — "if they count as warnings: they contradict a ported rule."
- Failing condition: a "streak at risk" reminder is a warning of a loss; it is applied in RWD-09 (R1) instead of being written as an X3 proposal against the ported rule.
- Repair: drop the two notices from R1, or reword them as gain-framed progress and record the change as a proposal.

**B-RWD-2. R1 rows owned by P27 left undecided. CONFIRMED.**
- PL:46 RK-02 and PL:407 B1.3 (port as is, R1, P27: daily earnings feedback, gross vs net, "the cheapest motivational lever") — REWARDS.md:139 "not decided by D1-D10", L233 AD-10. B1.1 rolling window and B1.8 "thresholds reachable in about 3-5 weeks" (REWARDS.md:132, AD-05, AD-06) likewise.
- Failing condition: R1 source rules in no requirement.
- Repair: decide each (here, or hand B1.3 to P26 explicitly with a requirement there).

Listed: moving the league to `later` is allowed by PL L5 with a reason and is also put as PR-1 — not a fault, but the product statement names competition (timeline L17), so the user should see it (OR-3); AD-09 (per-handle values vs B3.11 "aggregates only, k ≥ 20", PL:451) is UNVERIFIABLE from the text: whether a cohort list of pseudonymous handles counts as "external sharing" is not defined in the source; settled by P28/P08.

## 8. PRIVACY.md (P28) — REPAIR

**B-PRV-1. R1 port rows owned by P28 left undecided. CONFIRMED.**
- PL:445 B3.5 (R1, P28: consent log "with an ordering guard"), PL:575 DNP-15 ("Consent events carry an ordering guard"); `PRIVACY.md:84` — "ST does not state the rule that refuses an out-of-order replay"; O-1 (L331).
- PL:451 B3.11 (port as is, R1, P28: "deletion anonymises PII rows while operational rows survive"); O-5 (L335) "not decided".
- PL:465 B4.2 (R1, P28: minimised view strips "name, phone, address, coordinates, timeline, payments, route"); O-3 (L333) "which fields the delegate's view strips" not decided.
- Failing condition: EMS's known consent-replay bug is ported unfixed (no requirement refuses an old "given"), and the deletion and minimised-view rules are in no requirement.
- Repair: three requirements in appendix A.

Listed: S3-21 "No locate now" (PL:149, port as is, R1, P28) is left open for on-duty time (O-4) although LOCATION MOV-002 says "no 'locate now' function exists" — the set covers it, PRIVACY should cite it; O-9 (RL10's 90-day read limit vs. the 2-year deduction record) is a real tension inside A10 and A8 (OR-2).

## Open risks (cross-paper; what settles each; which phase)

- **OR-1 (high). Which flags may reach A8's "confirm to deduct" prompt differs by paper:** WF-33 every flag; FACE-10 never a face flag alone (applied); FUEL D7 statistical flags information-only until a baseline exists (applied); INTEGRITY P-INT-1 soft flags never alone (proposal only). A8's words single out fuel gaps ("the fuel gaps will be prompted ... Press confirm to deduct", timeline L71). Settled by: the user's reading of A8 via the orchestrator, then P08 writes one rule. Phase: P08.
- **OR-2 (high). Location retention and evidence:** PRIVACY §2.5 keeps raw fixes "only during the active shift" and compacts them; INTEGRITY §2.4 signs and hash-chains every fix and keeps signed records 90 days; LOCATION keeps pings 90 days. Deleting or compacting chained records breaks the chain's tamper evidence unless the design says how (Merkle heads over compacted forms or retained leaves). PRIVACY O-9: location evidence behind a 2-year deduction becomes unreadable at 90 days. Settled by: P08/P09 (one retention and compaction rule that keeps evidence verifiable). Phase: P08/P09.
- **OR-3. Background location and coarse location:** PRIVACY §2.9/PRV-021-022 declares background location ("even when the app is closed") and asks coarse first; LOCATION decides no `ACCESS_BACKGROUND_LOCATION` and needs HIGH accuracy (approximate makes the verdict unknown, LOCATION L148). Settled by: P08. Phase: P08.
- **OR-4. A7 and Google services:** fused provider and GeofencingClient (B-LOC-1), attestation root/revocation fetch (INTEGRITY D-1), wallet server (PAY D6). Settled by: the user's A7 ruling via the orchestrator; P09 shows the trade-offs. Phase: P09.
- **OR-5. League in R1:** REWARDS moves it to later (allowed, PR-1); product statement asks for competition. Settled by: the user via PR-1. Phase: P08.
- **OR-6. UNVERIFIABLE here:** every learning-record citation (H/LR/R numbers) and every `.harness\Pnn-STATE.md` line was not read (brief §3: learning records not read; budget). Requirements trace to them as stated; whether the records say what is cited is not checked. Settled by: P08 spot-check if wanted.

Non-breaking findings are listed under each paper above and are not argued; no repair round is asked for them (DOC §8).

DONE 2026-12-05 16:53:49 +0500

## Re-read of repairs

Reader: `refute: re-read of repairs` (Opus, high), successor of the P12 reviewer, blind: no writer's closing message or report and no `.harness\Pnn-STATE.md` was read. Scope: the ten breaking findings only; for each, only the part of the paper it concerns, found by searching for its ledger rows and ids. Step 1 of the brief (wait for write times after 16:58) was withdrawn by the orchestrator, who said all eight repair rounds had ended; the papers were read as they stood. **Rule applied** (PL L5): a dropped ledger row is closed when it now has one of three outcomes: an R1 requirement, `later` with a stated reason, or rejected with a reason. B-LOC-1 is judged against the user's ruling of 2026-12-05 on A7: "anything related to google maps counts as a third party cloud api not the location services inside the phone though".

**Versions read** (SHA-256, last write time, 2026-12-05 +05:00):

| Paper | SHA-256 | Written |
|---|---|---|
| LOCATION-PRESENCE | a8aec785417459fb7a03010d6e6bd5c14b7c21780ba15abfd3e7ab264a724f00 | 16:58:58 |
| INTEGRITY | 1dc9e1ee518ade53fcdcea7efb1ff1784c86267e089457bd490fabf85a085318 | 16:56:19 |
| FUEL-MILEAGE | 1fe60e8f7913743ef94b28dfd985f92877d4db6af9cdcb6c7fb3a663ffb5f1bc | 16:57:43 |
| FACE-CHECKS | 0b3406aa732f6271b542b5771b889e578614d288125e73ddd7d2e4fbe3db56fb | 16:56:54 |
| WORKFLOW | 003fe78e28fce7a11dafe67d9f58fd5ca8eac0d59bc39f66f8e20211640a12fb | 16:56:22 |
| PAY-LEDGER | dcf9d66fcf490ed63aefa6a29a8fc933d999e2a84a777282f971ab30f5e5a0fb | 16:57:17 |
| REWARDS | e00dddb633ea19c894f26fd2f29d1e2002ed4c473d0bebfcfa571128527140a9 | 16:57:38 |
| PRIVACY | 59e2208b901920da4a246d009e91ca6cc8cecfe31df0e5ae6e3b24b5845d6288 | 16:57:03 |

**Verdicts**

| Finding | Verdict | Evidence (path:line — what it now says) |
|---|---|---|
| B-LOC-1 | CLOSED | `docs\product\design\LOCATION-PRESENCE.md:116` — fused provider, `GeofencingClient` and Activity Recognition are "Allowed (the phone's own location services)", with the user's ruling as their A7 basis; L117 — map tiles, geocoding, directions, Roads and Places "Not allowed"; L235 MOV-046 (R1) — "No Google Maps cloud API ... is called by the driver app or the employer app"; L259-260 appendix C cites the ruling; L312 OBJ-2 settled. Matches the ruling. |
| B-INT-1 | CLOSED | `docs\product\design\INTEGRITY.md:102` — "a fix with `isMock=true` raises a mock-location flag ... on every integrity level ... soft on L-unlocked, L-software and L-none"; L213 INT-33 (R1) states it; L192 INT-12 now grades "plus the mock flag of INT-33"; L207 INT-27 kept. |
| B-FUEL-1 | CLOSED | `docs\product\design\FUEL-MILEAGE.md:252-277` and appendix A L307-321: R1 — S1-21 (FUEL-023), S4-09 + S6-08 (FUEL-024), S12-06 (FUEL-025), S11-05 (FUEL-026), B3.10 (FUEL-027), B5.1 (FUEL-028), B2.7 (FUEL-029); later, each with a reason at L401-408 — S4-10 (FUEL-030), S4-11 + S6-09 (FUEL-031), S4-12 (FUEL-032), S4-13 (FUEL-033, conflicts with D5 and D3), S10-33 (FUEL-034, conflicts with D10), B9.8a (FUEL-035), G-42 (FUEL-036), G-43 (FUEL-037). Mock exclusion stated: L308 FUEL-024 "excludes from distance mock fixes ... (both still recorded as evidence, D9)". |
| B-FACE-1 | CLOSED | `docs\product\design\FACE-CHECKS.md:190` and L245 FACE-20 (R1) — S3-04 selfie-gap list; L187-188, L191 and L287-289 (LT-1 to LT-3) — S6-05, B5.7 and G-38 moved to later, reason: an upload pipeline conflicts with D2 "Images and templates never leave the phone" (B5.7 also with D1 and A9). |
| B-WF-1 | CLOSED | `docs\product\design\WORKFLOW.md:148` WF-39 (R1) — driver-added items "stored as pending_review until the employer approves them, and duplicates are resolved by a merge-pointer event (merged_into), never by deleting a record"; source PL L449 B3.9. |
| B-PAY-1 | CLOSED | `docs\product\design\PAY-LEDGER.md:186` PAY-026 (R1) — pay-book transactions hash-chained per household in EMS's pinned form; L187 PAY-027 (R1) — daily chain verify with EMS's issue kinds; L188 PAY-028 (R1) — comparison with an earlier kept head; L189 PAY-029 — the anchor channel (S12-08, anchor part of RK-01/MV-5) moved to later, reason at L242: no channel chosen in the decision record, candidates named. |
| B-PAY-2 | CLOSED | `docs\product\design\PAY-LEDGER.md:190` PAY-030 — B1.4 moved to later; reason at L243: D8 posts gross per period while B1.4 posts a row per attended day; the R1 path is stated as an assumption ("daily-wage drivers are paid through the period pay run with the base pro-rated by attendance (D9)"), so daily-wage drivers have an earning path in R1. |
| B-RWD-1 | CLOSED | `docs\product\design\REWARDS.md:110-114` — the R1 set no longer holds "streak at risk" or "promotion-zone notice"; L114 records their removal against S7-10 and B1.3; L177 RWD-09 points at the fixed list of §2.9; L236 AD-07 leaves their return to the user. |
| B-RWD-2 | CLOSED | `docs\product\design\REWARDS.md:188` RWD-20 (R1, RK-02 + B1.3 daily earnings feedback), L189 RWD-21 (R1, B1.1 goal rules), L190 RWD-22 (R1, B1.8 3-5 weeks); later with reasons — L191 RWD-23 (B1.1 rolling window, conflicts with D6) and L192 RWD-24 (B1.3 push on increase, not in D9's fixed set). |
| B-PRV-1 | CLOSED | `docs\product\design\PRIVACY.md:284` PRV-029 (R1) — "an out-of-order or replayed old 'given' never re-grants consent" (B3.5, DNP-15); L285 PRV-030 (B3.11) later, reason L343: conflicts with RL9 and D5's deletion-enforced limits; L286 PRV-031 (B4.2) later, reasons L336-339. |

All ten breaking findings are CLOSED. All eight papers pass on the breaking standard.

**Seen, not judged** (one line each; no new findings round):
- `FACE-CHECKS.md:287` — with S6-05 at later, the `no selfie` evidence flag that the pay document carries (GS G-02, owner P26) has no R1 producer.
- `PRIVACY.md:334` — B3.5's "plus family-member consent" clause is "not carried" and has none of the three PL L5 outcomes (not part of B-PRV-1 as raised).
- Many rows moved to later are tagged "needs a decision: P08 or the user" (FUEL-030 to 037, FACE LT-1 to LT-3, PAY-029/030, RWD-23/24, PRV-030/031, AD-07), so P08 has a queue of decisions to take.
- INTEGRITY D-1 (fetching attestation roots from android.googleapis.com) was listed in the first pass as needing the A7 ruling; whether the ruling covers it was not checked here.

DONE 2026-12-05 17:01 +05:00 (re-read of repairs)

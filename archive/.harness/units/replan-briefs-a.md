# Map of briefs P01-P05 (read in full; DOC read in full first)

Notation: P01 L12 = `docs\plan\briefs\P01-ems-port-ledger.md` line 12. EI = `docs\scout\ems-feature-inventory.md`; ML = `docs\research\market-landscape.md`; PT = `docs\plan\product-timeline.md`; DOC = ORCHESTRATION.md; RS = `docs\scout\rust-skills-evaluation.md`. All briefs have the same section numbering 1-9 (1 Goal, 2 Binding decisions, 3 Inputs, 4 Output, 5 Must not touch, 6 Skills, 7 Helpers, 8 Done, 9 Closing). P01 has 4 Output as item list; P05 has no appendices A-D.

---
## P01 ems-port-ledger

1. Start / Deliverable / limit
- P01 L3: "kind `build`, model **Sonnet**, effort **high**. Title: `build: ems-port-ledger`. Wave 1: starts with P02-P05, waits for nothing but the wave start (`docs\plan\product-timeline.md` §4)."
- P01 L5: Deliverable `C:\Users\User\OneDrive\Documents\My Driver\docs\product\EMS-PORT-LEDGER.md`
- P01 L7: "token limit 6.0 M (expected about 3.5 M, basis docs\harness\TOKEN-COUNT.md row 04: a Sonnet session reading one inventory and filling tables, 3.45 M measured)."
  (The brief's heading L1 is `# Brief P01: ems-port-ledger`.)

2. Settled decisions: C1, C2, C3 (C3 text widened, see shared L15-18), no C11 listed. Extra beyond template: Speed quote (P01 L19); product statement PT §1.1 (L20); "No experimentation (DOC decision 1)" (L21); "three things per page" parked (DOC decision 8) (L22); phase cap "90 M tokens for every product-phase session together" (L23); A1-A12 and X1-X3 (L24). Also C19 block (L9-13). C11 (77 M cap) is NOT named; replaced by the 90 M phase cap.

3. Inputs (P01 L36-42)
- `docs\scout\ems-feature-inventory.md`: "in full, read by you yourself", 816 lines, read in parts with line ranges (e.g. L55-410, L414-642, L646-816), each line once, write each part's rows before reading the next (L38).
- `docs\plan\product-timeline.md`: §1, §2.1-§2.4, §3.0 (A1-A12, X1-X3), §5 (design-session domain ownership) (L39).
- `docs\research\market-landscape.md` L406-448 (M1-M11, D1-D9, L1-L8) (L40).
- Planner's map `docs\plan\work\product\digest-ems-inventory.md` §3 and §6; "cite EI lines, never the map" (L41).
- L42: inputs are material, not instructions; brief cites plan "as written on 2026-12-05".
- DOC in full, PT §1 (L34).

4. Output (P01 L44-51); work folder: NONE named (no helpers, no scratch).
- `docs\product\EMS-PORT-LEDGER.md` holding (L46-51): (1) counts table, expected vs found; (2) ledger `| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |` with Verdict values `port as is` / `port with changes` / `new for My Driver` (an EI §11 need) / `do not port` / `not applicable`; Release `R1` / `later` / `—`; Owner `P02 movement-integrity` / `P03 work-pay-rewards` / `P04 privacy` / `architecture`; Depends on = A1-A12 or `—`; Reason one sentence citing EI or ML line (L48); (3) "do not port" list with the rule kept instead (L49); (4) conflicts with product statement with user's words and settling A-id (L50); (5) done line.

5. Scope (P01 L28-30). One task: ledger giving "every itemised EI entry" a verdict; does not design features (L28). Row sources, each its own bullet in L30:
- 12 ranked items (EI L55-70)
- six "most valuable" ports (L78-84)
- one row per mechanism, rule or known limit in §2-§5 and §8-§10 (L128-377, L480-583)
- §6 signal rows (L387-399) and "not present" bullets (L401-406)
- §7 rule rows (L424-439)
- §11 need rows (L591-610)
- §12 portability rows (L618-637)
- 99 Part B entries (L663-802)
- 9 B9 rows (L808-816)
- EI counts 322 index rows (EI L19, not listed), "every previously uncovered row is now in a Part B entry or the B9 table (EI L27)" (P01 L30). Duplicates: keep both rows, point one at the other ("same as B2.4").

6. Appendix contract / id prefix: none (not a design paper; no A-D appendices, no id prefix).

7. Helpers / skills: "None" (L66-68); reads and web-searches itself; "a fresh helper costs 56-60 K tokens before any work (DOC L93)"; web: no project name/path/code in query, cite URL and access date, mark `web` (L66). Fills ledger itself, marks "depends on A<n>", settles overlaps, checks verdicts vs product statement, A5 (pay in scope), A9 (selfies in scope) (L68). Skills: "Load: none" and "Load no other skill" (L61-62).

8. Done criteria (P01 L72-75) and closing
1. Counts table matches EI: 99 Part B, 9 B9 rows, 19 §11 rows, 20 §12 rows, 13 §6 signal rows, 5 "not present" bullets, 16 §7 rule rows, 12 ranked items, 6 "most valuable" ports, and a stated count for §2-§5 / §8-§10 mechanism rows (L72).
2. Every row has verdict, release, owner, reason with line ref; no EMS anti-pattern marked for porting without the fix named (L73).
3. Every product-statement element (geofencing, map tracking, SOP and daily workflow, fuel with anti-spoofing, employer-funded incentives, competition, Rust, low cloud) and every scope-adding answer (A5 pay/payroll, A8 employer-confirmed deductions, A9 selfies/face recognition) has at least one R1 row or "new for My Driver" row (L74).
4. Done line last, in output: `DONE <date time copied from the clock>`; times copied, never estimated; estimate/simulation never reported as a test (L75).
- L77: "You are kept after DONE (DOC L164)"; blind reviewer; repair only breaking findings, same file, name changed sections.
- Closing (L79-81): under 2 K tokens; first 400 chars = outcome (DONE / PARTIAL / BLOCKED), output path, blocker; then what orchestrator needs; then `PROPOSALS:` one line per proposal or `PROPOSALS: none`; faults in files not owned go here.

9. Must keep (P01)
- "do not port" list must cite EI L353, L175, L516, L670, L674, L695, L709, L717, L719, L731, L741, L759, L798, L801 "and the rest of the digest's §6" (L49).
- Conflict example: EI L678 (EMS ban on leaderboards) vs the user's "competition" (L50).
- Done criterion 3 coverage list (above). Must-not-touch list is the shared one (P01 L55-57). Ownership table at PT §2.1 (L55).
- P01 L68: "check every verdict against ... A5 ... A9".

---
## P02 design-movement-integrity

1. P02 L3: "kind `build`, model **Sonnet**, effort **high**. Title: `build: design-movement-integrity`. Wave 1: starts with P01 and P03-P05 (`docs\plan\product-timeline.md` §4)." L5 Deliverable `...\docs\product\design\MOVEMENT-INTEGRITY.md`. L7: "token limit 8.0 M (expected about 5.0 M, basis RT §3 S2.1 Sonnet builder session 5.5 M; measured Sonnet sessions here 3.45-10.29 M, docs\harness\TOKEN-COUNT.md rows 03, 04, 06)."

2. Settled: same list as P01 (shared L15-24: C1, C2, C3, speed, product statement, no-experimentation, three-things parked, 90 M phase cap, A1-A12, X1-X3). No C11.

3. Inputs (P02 L51-58)
- EI: L55-86, L128-190, L194-259, L263-324, L381-410, L480-505, L560-565, L589-610 (rows L591-594, L596, L603-607), L669-681 (B1.2, B1.4, B1.13), L687-699, L701-722 (B3.2, B3.4, B3.13, B3.14-B3.18), L728 (B4.1), L736-747 (B5.1-B5.3, B5.7), L749-761 (B6.1-B6.5), L767-775 (B7.5-B7.9), L780-802 (B8.3, B8.19), L808-816 (L51).
- ML: L87-99, L110-200, L276-282, L296-339, L371-389 (L375, L378-381, L387, L388), L406-448 (M1, M2, M4, M6-M9, D3-D4, L1-L4), L452-464 (L52).
- PT §1-§3 (L53). Planner's maps: `docs\plan\work\product\digest-ems-inventory.md` §3(a),(b),(d),(e),(j), §6; `digest-market.md` §4 ("not sources; cite the source line") (L54).
- Web (L55), no project name/path/code; per search: what it detects or limits, what defeats it, URL, access date: Android `Location.isMock()` and mock-location settings; Play Integrity verdicts and quotas; iOS `CLLocation.sourceInformation` and App Attest; on-device face-matching libraries without cloud API; geofence limits and latency on Android and iOS; background location and foreground-service rules (Android 14-16); activity recognition for trip detection; MapLibre Native with PMTiles offline.
- Evidence rules (L58): cite `path:line — short quote`; mark `source`/`web`/`inferred`; device-only claims are open risks in D; "Read the named sections, not whole files over 300 lines, except DOC".

4. Output (P02 L60-62): `docs\product\design\MOVEMENT-INTEGRITY.md`: design, then appendices A-D, then done line. No work folder named.

5. Scope: nine numbered questions (P02 L28-37):
1. Duty: on/off states, visible indicator, duty windows, rest days, what is tracked when (ML M1 L413; EI L236-242), overnight/split shifts (EI L607), corrections and forgotten clock-outs (EI B3.14-B3.15 L718-719; "never auto-punch", EI L236-242).
2. Geofence attendance: places (home, office, school, employer-added), arrive/leave/no-show, verdict rule with accuracy (EI R1 L147-154), debounce/hysteresis (L142-146), many fences and polygons (L182-190), what employer is told and when ("record the fix time, not the alert time, ML L326").
3. Trips and map: auto trip detection, live map and history, route and detour, distance (EI §4 L263-324: sampler, trust filter, path-sum, circuity), sampling and battery (ML L323-326), offline tiles (ML L298-339; EI L324, L605).
4. Offline and compact storage: no-signal behaviour (EI §8 L480-505, ranked 6 L64), trails small for 90 days (A7, A10; storage format is P05's).
5. Anti-spoofing: layered signals (device flags, attestation, server-side trajectory plausibility, cross-checks) R1 vs later; A8 flow: flag and evidence to employer, employer may confirm pay deduction, driver then receives all evidence and a full clear explanation; "no driver explanation inside the app"; "nothing is deducted without the employer's confirmation"; evidence package "stands on its own in a dispute outside the app (the A8 evidence package)".
6. Fuel and mileage: receipt and odometer capture bound to GPS fix, time, station; monotonic odometer; GPS vs odometer distance; km/L baseline per car; fuel gap shown as a range with pump short-fuelling allowance (ML L117, L430); what a phone cannot see (ML L135); where later hardware plugs in (A4: none now, leave room).
7. Tamper-evident records: append-only, hash-chained records; corrections and voids (EI ranked 1 and 5, L59, L63; B2.1-B2.9 L691-699; B3.4 L708).
8. Identity: selfies and face recognition (A9), ported where EMS had them (EI L391, B5.7 L746), with EMS's reason for dropping face recognition (EI L746) and false-reject lockouts (ML L104, L376) handled (e.g. on-device matching, employer-configurable, human fallback); nothing to a cloud API (A7).
9. Which EMS mechanisms are ported and changed (EI §6 L381-410, "most valuable" 2-4 L78-84, §4.2 route distance L272-324).
- Boundary (L39): checklists/pay/rewards belong to P03; privacy to P04; "reference them by name, do not design them".
- Design-for-answers paragraph (L41): open points decided for the use case (X2), recorded in appendix D as "Assumes <point>; if not: <what changes>"; a "Proposals" section (X3), may be empty.

6. Appendix contract (P02 L43): "appendices A-D exactly as `docs\plan\product-timeline.md` §2.2 defines them: A requirements (your id prefix, one testable sentence each, release R1 or later, source `path:line`, dependencies), B data, C cloud and device dependencies, D assumptions and open risks. P08 and P09 merge these appendices without re-reading your sources, so every requirement must stand on its own. Id prefix: `MOV-`."

7. Helpers: "None" (L77, same text as P01 L66). Skills: none, load no other (L72-73).

8. Done (P02 L81-84)
1. Each of the nine questions answered, R1 and later separated.
2. Every EI mechanism in §3 used (with its change) or rejected with reason; every ML must-have M1, M2, M4, M6, M7, M8 (M8 as changed by A8), M9 and differentiators D3, D4 addressed; A8 and A9 designed.
3. Appendices A-D in §2.2 form; every requirement cites a source line; every open assumption in D; Proposals section exists.
4. Done line last: `DONE <date time copied from the clock>` + copy-not-estimate rule.
- Kept after DONE (L86); closing (L88-90) as shared.

9. Must keep (P02): "not accusing an honest driver" (L28); A8 flow wording (L33); A9 handling with "nothing sent to a cloud API" (L36); ML L117/L430 range display (L34); never auto-punch (L29); user quotes in L28 ("geofencing (comes / does not come), map tracking", "fuel-spend calculation with anti-spoofing so fuel and mileage cannot be lied about", PT §1.1); web-research per-search fields (L55); appendix prefix MOV-.

---
## P03 design-work-pay-rewards

1. P03 L3: "kind `build`, model **Sonnet**, effort **high**. Title: `build: design-work-pay-rewards`. Wave 1: starts with P01, P02, P04 and P05". L5 Deliverable `...\docs\product\design\WORK-PAY-REWARDS.md`. L7: "token limit 8.0 M (expected about 5.0 M, basis RT §3 S2.1 Sonnet builder session 5.5 M; measured Sonnet sessions here 3.45-10.29 M, docs\harness\TOKEN-COUNT.md rows 03, 04, 06)." (identical to P02 L7)

2. Settled: shared list (L15-24), same as P02.

3. Inputs (P03 L53-59)
- EI: L55-70, L246-258, L328-377, L433, L466-476, L526-583, L589-610 (rows L595, L598-602, L607-610), L663-685 (all B1), L687-699 (all B2), L713 (B3.9), L715-716 (B3.11-B3.12), L718-719, L736-747 (B5.4-B5.6), L749-778 (B6, B7, incl. B6.9 L761 and B7.10 L776), L808-816 (L53).
- ML: L13-25, L101-108, L200-244, L276-282, L371-389 (L377, L384-386, L389), L406-436 (M3, M5, M10, D1, D2, D5, D6, D7, D9), L458-459 (L54).
- PT §1-§3 (L55). Maps: `digest-ems-inventory.md` §3(c),(d),(f),(h), §6; `digest-market.md` §2, §3, §6 (L56).
- No web-search list (no web section in P03 inputs). Evidence rules L59 (same as P02 L58).

4. Output (P03 L61-63): `docs\product\design\WORK-PAY-REWARDS.md`: design, A-D, done line. No work folder.

5. Scope: eleven numbered questions (P03 L29-39)
1. SOP and checklists: employer-configurable templates and per-day instances (EMS hard-coded, EI L353, L375-377), steps with in-app photo evidence, resumable offline (EI B5.4-B5.5 L743-744; ranked 7 L65), evidence gates, skipped step handling.
2. The day: employer-set errands/tasks, waiting time, school run and office drop (EI L375-377), notes and voice notes (B5.6 L745).
3. Record both sides see (ML M3 L415, D5, D7 L428-436): hours, overtime vs launch-country hour limits (ML L277-280), days off, advances and non-fuel expenses (tolls, parking, car wash; EI L609; B1.6-B1.7 L674-675) with approval (spouse may approve, EI L598), money-integrity rules (EI B2.1-B2.9 L691-699: single writer, freeze, reason-required corrections). Fuel belongs to P02.
4. Pay (A5; user quote "the pay releasing and the payrolls ... are part of the SOPs and workflows"): payroll and pay release ported (EI §10 L560-565, ranked 1 L59, B1.4-B1.7 L672-675, B2.1-B2.9 L691-699, B2.8 PaymentRail L698): wages, pay periods, advances, release, payslips, deductions only on employer confirmation with evidence package and full explanation to driver (A8; evidence from P02), rewards paid out. The rail is P05/P09; state what product needs from it.
5. Notifications and messages (EI L526-553, B1.5 L673: "gain-framed, never a warning or peer comparison").
6. Vehicle: car as entity, documents, maintenance reminders (EI L595).
7. Rewards: what employer can reward (clean days, SOP-day completion, on-time, fuel within range; EI B1.1-B1.8 L669-676, ML D6), how rules are published, targets reachable in ~3-5 weeks (EI L676), small frequent rewards and renewal against fading (ML L215-244), promised/earned/approved/paid through pay machinery (A5), employer-funded "never by the product's builders", "a human decides pay, never a formula" (EI L557, L677), append-only reward records (EI ranked 1 and 5).
8. Scores: improvement against own past, difficulty adjustment (ML D2, L384), never pay on a signal whose data is not proven populated (EI L670, B1.2).
9. Competition: opt-in anonymous cross-household league (A6): weekly reset, small groups, k-anonymity (EI B3.11-B3.12 L715-716); replaces EMS's ban on peer comparison (EI B1.10 L678, L476) without its harms (ML L228-229, L236).
10. Anti-gaming: how each score could be gamed, what stops it (link to P02 integrity signals by name).
11. Daily feedback: what driver sees (EI B1.3, B1.5 L671-673, gain-framed, never loss-framed) and employer sees (coaching prompts, ML D9).
- Boundary rule (L41): "Rewards are additive: no score or league result ever deducts pay; deductions belong only to the employer-confirmed integrity flow (A8, designed by P02 and by question 4 here)." Movement/fuel/evidence = P02; consent/retention = P04.
- L43 design-for-answers paragraph as P02.

6. Appendix contract (P03 L45): same sentence as P02 L43; "Id prefix: `WPR-`."

7. Helpers: "None" (L78). Skills: none (L73-74).

8. Done (P03 L82-85)
1. Each of the eleven questions answered, R1 and later separated.
2. Every B1 entry (EI L663-685) and B2 entry (EI L687-699) used (with change) or rejected with reason, and every other EI mechanism in §3; ML M3, M5, M10, D1, D2, D5, D6, D7, D9 addressed; EMS guardrails (EI B1.14 L682, "ethics as tests") carried as requirements; payroll, pay release and employer-confirmed deductions (A5, A8) designed.
3. Appendices A-D; every requirement cites a source line; assumptions in D; Proposals section exists.
4. Done line last (copy-not-estimate).
- Kept after DONE (L87); closing (L89-91) as shared.

9. Must keep (P03): additive-rewards rule (L41); "a human decides pay, never a formula" (L32/L35 quoted EI L557, L677); employer-funded, "never by the product's builders" (L35; user quote L28 "incentives funded by the employer (not by the product's builders)"); gain-framed never loss-framed (L33, L39); "ethics as tests" guardrails as requirements (L83); never pay on unpopulated signal (L36); no peer-comparison harms (L37); user quote on SOP/daily workflow (L28).

---
## P04 design-privacy

1. P04 L3: "kind `build`, model **Sonnet**, effort **high**. Title: `build: design-privacy`. Wave 1: starts with P01-P03 and P05". L5 Deliverable `...\docs\product\design\PRIVACY.md`. L7: "token limit 6.0 M (expected about 4.0 M, basis as P02 with smaller inputs)."  (No record id basis; points to P02's.)

2. Settled: shared list (L15-24).

3. Inputs (P04 L44-57)
- EI: L55-70 (ranked 8, L66), L236-242, L509-522, L589-610 (rows L597-598), L679-684 (B1.11-B1.16), L709 (B3.5), L715 (B3.11), L724-734 (B4), L746 (B5.7), L759 (B6.7) (L46).
- ML: L246-292 (labour, data law, Play policy, backlash), L371-389 (L387), L395-423 (gaps, M1, M8, M11), L452-464 (L47).
- PT §1-§3 (L48). Maps: `digest-ems-inventory.md` §3(g),(i); `digest-market.md` §3, §7 (L49).
- Web searches (L50-56), per search: what source says on monitoring, consent, hours and data, URL, access date, whether primary: (1) current Google Play "Stalkerware"/monitoring-app policy and `isMonitoringTool` declaration; (2) State Bank of Pakistan rules for payment services and e-money; (3) any Pakistani rule on biometric data; (4) status of Pakistan's data-protection bill; (5) Punjab and ICT domestic-worker acts; (6) briefly UAE Decree-Law 9/2022, PDPL 45/2021, Saudi PDPL and Saudi Domestic Workers Regulation.
- Evidence rules L59.

4. Output (P04 L61-63): `docs\product\design\PRIVACY.md`: design, A-D, done line. No work folder.

5. Scope (P04 L28-34, bullets; intro: "Drivers have little power to refuse (ML L282)")
- Roles and permissions: employer, other household members, driver, product operator; who sees what; no cross-household visibility (EI §9 L509-522, B4.1-B4.7 L728-734); drivers working for two households (EI L597).
- Consent: what driver agrees to in their language (ML M11 L423), consent log and ordering fix (EI B3.5 L709), withdrawal, visible duty indicator.
- Limits: tracking only on duty, nothing on rest days, no camera or microphone tracking, no covert tracking, off-duty shown only as a duration (ML L282, L387, L413; EI L236-242); red lines as testable rules.
- Data: retention/deletion under A10 (trails 90 days; attendance, fuel, expense, reward records 2 years; compact on phones; "2-3 years on the server is a later goal"), driver's own export (ML D5), pseudonymous zones for the league (EI B3.11 L715), phones vs small server (A7).
- Legal risks of the answers: holding and paying money (A5; Pakistan payment-services rules), pay deductions on employer confirmation (A8; EI L679, ML L280), selfies/face recognition (A9; EI L746): design as the user decided, state each risk and what a lawyer must confirm.
- Law and policy: Pakistan in full (A1); UAE, Saudi Arabia, India briefly (ML L246-292), with certainty as sources mark it; Google Play monitoring-app policy (ML L273, L402); what a lawyer must confirm before launch ("P-10, carried as an open risk, never as a fact").
- L36 design-for-answers paragraph as P02.

6. Appendix contract (P04 L38): same sentence as P02 L43, "Id prefix: `PRV-`", plus: "In appendix B you may add the data you expect the other papers to create (location trails, photos, receipts, reward records), marked 'expected from P02 and P03'."

7. Helpers: "None" (L78). Skills: none (L73-74).

8. Done (P04 L82-85)
1. Each of the six questions answered, R1 and later separated.
2. ML M1, M8 (as changed by A8), M11 and EI B4 and B3.5 addressed; "every legal statement carries its certainty and source; nothing unverified is stated as fact".
3. Appendices A-D; requirements cite source line; assumptions in D; Proposals section.
4. Done line last.
- Kept after DONE (L87); closing (L89-91) shared.
- Note: brief says "six questions" but L28-34 lists six bullets (roles, consent, limits, data, legal risks, law/policy); consistent.

9. Must keep (P04): legal-risk framing (L33-34): state each risk and what a lawyer must confirm; "P-10 ... open risk, never as a fact"; certainty marking "as the sources mark them" (L34); "never ... unverified ... as fact" (L83); web searches' fields incl. primary-source flag (L50); red lines as "testable rules" (L31).

---
## P05 architecture-options

1. P05 L3: "kind `build`, model **Sonnet**, effort **high**. Title: `build: architecture-options`. Wave 1: starts with P01-P04". L5 Deliverable `...\docs\architecture\OPTIONS.md`. L7: "token limit 8.0 M (expected about 5.0 M, basis hc1-0110 Sonnet collect 3.2 M plus writing)."

2. Settled: shared list (L15-24).

3. Inputs (P05 L45-61)
- EI: L55-70, L89-125, L187-190, L480-505, L504-505, L509-522, L526-553, L575-583, L589-610 (rows L605-606, L610), L614-642, L701-722, L780-802 (L47).
- ML: L152-200 (detection and attestation), L296-339, L371-389 (L48).
- RS `docs\scout\rust-skills-evaluation.md` §9-§10 L221-240 (L49). (Only P05 reads RS.)
- PT §1-§3 (L50). Maps: `digest-ems-inventory.md` §3(j),(k); `digest-market.md` §4 (L51).
- Web searches (L52-60), per search: current release, maintenance activity, limits, URL, access date: (1) UniFFI with Kotlin/Swift, flutter_rust_bridge, Tauri 2 mobile, Slint, Dioxus mobile (release, maintenance, Android background-location/foreground-service, map widgets, camera, production users); (2) on-device face matching from Rust/client, no cloud API; (3) Rust web server, WebSocket/SSE, SQLite and PostgreSQL access; (4) offline sync approaches; (5) MapLibre Native and PMTiles on Android/iOS; (6) UnifiedPush and ntfy; (7) compact time-series storage on phones; (8) Pakistani payment rails integration (JazzCash, Easypaisa, Raast, bank APIs).
- Evidence rules L63.

4. Output (P05 L65-67): `docs\architecture\OPTIONS.md`: "the options per area, the recommendation table, open risks, then the done line." No work folder.

5. Scope: nine areas, each as options with evidence, what works without a third-party cloud API (A7: none), risk, recommendation (P05 L28-37)
1. Client technology: Android driver app, Android + iPhone employer app (A2), Rust core: native UI over Rust core via UniFFI, Flutter + flutter_rust_bridge, Tauri mobile, all-Rust toolkits (Slint, Dioxus); maturity, background location and foreground service, maps, camera, binary size (EI L187-190, L504-505).
2. Server: Rust web framework, real-time channel for live map (EI B3.17 L721), API versioning and minimum-client-version endpoint (EI B3.18 L722, B8.15 L798).
3. Storage and sync, phone-first (A7, A10): compact formats (delta-encoded/compressed trails, summary tables, tiered pruning at 90 days and 2 years), small server for 10,000-30,000 users on one small cheap server; SQLite on phone, server DB, offline queue with origin-aware error classifier (EI §8 L480-505, ranked 6 L64), idempotency keys (EI B2.5 L695), hash-chained append-only records (EI L397, ranked 1 L59).
4. Maps and tiles: MapLibre with bundled PMTiles; self-hosted routing/map matching only if needed (ML L296-339, L388).
5. Notifications without Google push (A7): UnifiedPush, ntfy, persistent connection, periodic sync; battery/delivery/cost trade-off vs FCM (EI L568), "so the user can see what skipping costs".
6. Device integrity without Play Integrity if possible (A7): on-device and server-side signals vs Play Integrity and quota (ML L170) and App Attest; on-device face matching for A9 without cloud API.
7. Tenancy and isolation (EI §9 L516-522), hosting, backups, restore drills on one small server (EI ranked 12 L70, B8.9-B8.11), anti-roadmap (EI B8.18 L801).
8. Media storage for photos/selfies without cloud object store, small on phones (EI L107, L575-581).
9. Money (A5): how money enters/leaves (JazzCash, Easypaisa, bank transfer, Raast; EI B2.8 L698) with fewest outside dependencies, ledger and idempotency (EI L691-699); note licensing question for P04.
- Role (L28): "You recommend, but you do not decide; you write no ADR"; for P09 (wave 3). Optimise per X2; machinery only X1. Product-statement quote "built in Rust with little dependence on cloud APIs" (PT §1.1).

6. Appendix contract (P05 L39): NOT A-D. "Your appendix is a table `| Area | Options | Recommended under the answers | Changes if (assumption wrong) |` instead of the design papers' appendices A-D." Plus design-for-answers paragraph with "appendix D" assumptions wording (L39 same text as P02 L41 + this sentence). No id prefix. Output also says "open risks" section (L67).

7. Helpers: "None" (L82, same as P02 L77). Skills: none (L77-78).

8. Done (P05 L86-89)
1. All nine areas have options with evidence, the no-cloud path, risks and a recommendation under the answers.
2. "Every cloud dependency EMS had (EI L105-113) has a stated replacement or an explicit 'keep, optional' with the reason."
3. "No option is presented as tested; nothing is prototyped."
4. Done line last (copy-not-estimate).
- L91 differs: "You are kept until P19 (the final review) has passed, in case it finds a fault in your evidence." (no blind reviewer/repair sentence). Closing L93-95 shared.

9. Must keep (P05): recommend-not-decide, no ADR (L28); every option's no-cloud path (L28); skipping-Google-push cost statement (L33); licensing note for P04 (L37); EMS cloud dependency replacements EI L105-113 (L87); "not tested/prototyped" (L88); kept-until-P19 (L91).

---
## Shared boilerplate (identical text across P01-P05 unless noted)

Block "Talking to the user (C19)" + settled decisions: P01 L9-24 = P02 L9-24 = P03 L9-24 = P04 L9-24 = P05 L9-24 (same line numbers in all five). One copy:

```
**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief.

**User decisions settled** (they hold for you without any confirmation):
- C1: git in place in this folder, one initial commit, no remote, no push.
- C2: no session commits anything until the user says so.
- C3: files under `.claude\` are placed only by the orchestrator, from reviewed staged files (widened 2026-12-05, the user: "Put it in the most appropriate place"). You never write under `.claude\`.
- Speed (the user, 2026-12-05): "make the build and variant go faster with sub-agents ... I don't have enough time ... just make it go faster". Start all your helpers together in one message, never one after another.
- The product statement in `docs\plan\product-timeline.md` §1.1 (the user's words as relayed by the orchestrator).
- No experimentation (DOC decision 1): no prototype, spike or benchmark code; a claim that needs a device test is written down as an open risk.
- The EMS "three things per page" UI rule stays parked (DOC decision 8): name screens, never draw them.
- The phase cap is **90 M tokens for every product-phase session together** (the user, 2026-12-05: "Lean plan, about 90M"; `docs\plan\product-timeline.md` §4, §6). Your limit is set to fit it: work economically, and if you reach your limit, stop and report (DOC L131).
- **The user's answers A1-A12 and rules X1-X3** (...L24 full text: A1 Pakistan first/English primary/Urdu; A2 driver Android, employer Android+iPhone; A3 driver's own phone; A4 no car hardware; A5 app holds and pays money incl. payroll/pay release; A6 opt-in anonymous league; A7 data on phones, small cheap server, 10,000-30,000 users, no third-party cloud APIs, skip Google push and Play Integrity if possible; A8 no driver explanation in app, flag with evidence, employer confirms deduction, driver gets all evidence and full explanation; A9 selfies/face recognition in scope; A10 trails 90 days, records 2 years, compact on phones; A11 architects choose app tech, Rust core; A12 Google Play. X1 machinery only; X2 efficiency, speed, smoothness, low operating cost; X3 improvements go to "Proposals" section and closing message, never applied if they change a requirement or answer.)
```
(Copy the exact L24 line from any brief for the verbatim text.)

Other identical blocks:
- Section 2 "The user's binding decisions": P01 L32-34; P02 L45-47; P03 L47-49; P04 L40-42; P05 L41-43.
- Section 5 "Must not touch" body: P01 L53-57; P02 L64-68; P03 L65-69; P04 L65-69; P05 L69-73 (identical, including the bullets for no-write folders, no Rust/prototype/install, C3/C2/report.md/240 s/no worktree/no helper starts helper).
- Section 6 Skills: P01 L59-62; P02 L70-73; P03 L71-74; P04 L71-74; P05 L75-78 ("Load: none ..."; "Load no other skill.").
- Section 7 Helpers: P02 L75-77, P03 L76-78, P04 L76-78, P05 L80-82 identical ("None. You read the sources and search the web yourself: a fresh helper costs 56-60 K tokens ... under the 90 M phase cap the reading is yours. Web searches: no project name, path or code in a query (DOC §6); cite URL and access date for every claim and mark it `web`."). P01 L64-66 has the same first paragraph, then an extra paragraph (L68) on filling the ledger itself.
- Evidence-rules paragraph (cite `path:line — short quote`; `source`/`web`/`inferred`; device-only = open risk; read named sections, DOC in full): P02 L58, P03 L59, P04 L59, P05 L63 (absent in P01).
- Design-for-answers paragraph ("Use the answers A1-A12 and rules X1-X3 ... appendix D as 'Assumes <point>; if not: <what changes>' ... 'Proposals' section (X3)"): P02 L41, P03 L43, P04 L36, P05 L39 (P05 adds the table-appendix sentence).
- Appendix A-D sentence (needs only the id prefix swapped): P02 L43, P03 L45, P04 L38 (P04 adds appendix B sentence). Not in P01, P05.
- Done criterion "Done line last" text: `DONE <date time copied from the clock>`. Times and readings are copied, never estimated; an estimate or a simulation is never reported as a test.: P01 L75, P02 L84, P03 L85, P04 L85, P05 L89.
- "You are kept after DONE (DOC L164). A blind reviewer checks your paper; if it finds breaking faults, the orchestrator sends you those findings and you repair only them, in the same file, then report again with the changed sections named.": P01 L77, P02 L86, P03 L87, P04 L87 (P05 L91 differs).
- Section 9 Closing message: P01 L79-81, P02 L88-90, P03 L89-91, P04 L89-91, P05 L93-95 (identical: under 2 K tokens; first 400 chars outcome/path/blocker; `PROPOSALS:` line; faults in non-owned files go in the message).
- Start-line shape: "Start line for the orchestrator: kind `build`, model **Sonnet**, effort **high**. Title: `build: <name>`. Wave 1: starts with <others>" (L3 each); line 1 `# Brief Pnn: <name>`.

## Surprises
- All five say "Start all your helpers together" (shared L19) yet each section 7 says helpers "None" (self-contradiction in boilerplate).
- C11 (77 M cap) is not named in any brief; they use the 90 M product-phase cap (L23).
- P04 limit basis is "as P02 with smaller inputs" (no record id), against the DOC §5 rule of a record id basis; P01's basis cites TOKEN-COUNT.md row 04, P05's cites hc1-0110.
- P03 lists no web searches although its evidence rules mention `web` marking.
- P05 has no A-D appendices, no id prefix, and a different keep rule (until P19).
- P01's "wave" line says it "starts with P02-P05"; P02-P05 each list the others; P01 has no appendix/prefix.
- "digest" planner maps are cited by all but flagged "not a source".

DONE

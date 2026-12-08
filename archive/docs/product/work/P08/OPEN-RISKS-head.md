# My Driver: open risks

Owner: P08 (product definition). Part of the set indexed in `docs\product\DEFINITION.md` §0. Final, 2026-12-05.

How to read this. §1 holds the risks P08 adds or carries from its own decisions, and what became of the questions earlier drafts carried. §2 holds every open risk and assumption of the eight papers' appendices D and of the two reviews, one row each, none dropped; "Status" says whether a user ruling (UR-n) or a P08 decision (D-nn) closed it; "Settling phase" says which phase must settle an open one. Rule (DOC §8, `docs\orchestration\ORCHESTRATION.md:188`): an open risk is carried, never deleted by "I could not tell"; a top-severity open risk blocks the phase that touches its area until settled. A claim about behaviour on drivers' phones is settled only by evidence from those devices ("code yields candidates; device evidence yields conclusions", `ORCHESTRATION.md:157`); no prototype or benchmark is run in this phase (DOC decision 1).

Settling phases: **P09 architecture** (and its ADRs, P29-P36); **build** (Phase 4: build planners and builders, with device tests on the reference low-cost phones); **field test** (households and drivers before launch); **legal review** (before launch; its result goes to the user through the orchestrator); **the user** (through the orchestrator).

## 1. Risks P08 adds or carries

| Id | Risk | Source | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| OR-1 | Which flags carry the confirm-to-deduct prompt. | old Q-1 | assumption on an answer | closed by UR-10 (every flag; nothing automatic) | — | — (closed) |
| OR-2 | Compaction of raw fixes vs hash-chaining every fix. | old Q-2 | data/design gap | closed by UR-9 (raw signed fixes kept) | — | — (closed) |
| OR-3 | Coarse-first location vs high accuracy. | old Q-3 | data/design gap | closed by UR-9 | — | — (closed) |
| OR-4 | Whether the relay's daily download of Google's public attestation revocation list counts as a third-party cloud API under A7. | old Q-4; `docs\product\design\INTEGRITY.md:183` (INT-03) | third-party dependency | open (DEFINITION §8 question 2; interim: download, with the list pinned per release as fallback) | the user's answer | the user |
| OR-5 | Whether a licensed custodian is contracted before R1 (decides whether the app may hold money). | old Q-7; UR-2 | assumption on an answer | open (DEFINITION §8 question 1; interim: record-only) | the user's answer | the user |
| LR-1 | Labour-law exposure of deductions: there is no legal floor (UR-3) and the employer sets it; Pakistani provincial rules on wage deductions may limit what an employer may deduct. | UR-3; `docs\product\design\PAY-LEDGER.md:170` | legal | open (carried; not a block, A8) | a legal opinion on wage-deduction limits for domestic drivers in Punjab and Sindh | legal review |
| LR-2 | Monitoring with no privacy limits (UR-9) and face biometrics may conflict with Pakistani law in force or enacted later (data protection bill, PECA) and with Google Play's monitoring-app, location and biometric policies. | UR-9; PRV-021 | legal | open | a legal opinion; Play review of the declaration package (PRV-021) | legal review; Play submission in the build |
| LR-3 | Servers may be hosted outside Pakistan (PRV-023 out under UR-9); a data-location rule may later require local hosting. | PRV-023; UR-9 | legal | open | the legal review of LR-2; the hosting choice in P09 keeps a move possible | P09 architecture; legal review |
| LR-4 | The employer may confirm a deduction on a flag caused by its own scheduling (`short_rest`, `no_rest_day`), because UR-10 sends every flag with the confirm option. | UR-10; WF-13, WF-33 | legal | open (carried under A8: disputes happen outside the app) | the legal review of LR-1 | legal review |
| AR-1 | The household archive (UR-8) keeps everything with no deletion; storage, bandwidth and backup cost at 10,000-30,000 users must stay "cheap" (A7, X2). | D-13; PRV-027 | cost/scale | open | P09's storage sizing from the record volumes in the papers' appendices B | P09 architecture |
| AR-2 | Archive access and keys: readable by the household's roles and no other household (RL-14); how keys are held and recovered when a phone is lost is not designed. | D-13; PRV-001 | data/design gap | open | an ADR on archive encryption and key recovery | P09 ADRs |
| AR-3 | Phones drop data only after the archive confirms its hash; a driver phone that is long offline fills up. | D-13; MOV-036; FUEL-017 | device evidence | open | storage measurements on the reference phone over 90 days of duty | build, field test |
| AR-4 | Selfies fetched on demand (D-09) and trails within 90 days live on the driver's phone; a fetch fails while that phone is off or offline. | D-09; MOV-036 | device evidence | open | P09's sync design; field measurement of phone reachability | P09 architecture; field test |
| FS-1 | Fuel-station source: FUEL-009's "not at a station" check works only where the employer has marked station places (FUEL-038); without them the check is skipped. | P08-1; `docs\product\design\FUEL-MILEAGE.md:267` | data/design gap | open (accepted gap) | field data on how many households mark stations | field test |
| SC-1 | Statistical fuel flags now reach the employer from the first interval, labelled "baseline provisional" (FUEL-011 under UR-10); early flags may be noisy and prompt unfair deductions. | UR-10; FUEL-011 | device evidence | open | false-flag rate per interval count in the field test | field test |
| CF-1 | "Present, not at place" is read as late until arrival, flagged if never reached (D-21). | `docs\product\design\LOCATION-PRESENCE.md:281` (AS-5) | assumption on an answer | open | employer feedback in the field test | field test |
| CF-2 | Background location is allowed (UR-9) but MOV-005 starts sampling only from a visible app; whether the sampler restart needs background location is the architecture's call (MOV-039). | UR-9; MOV-005; MOV-039 | device evidence | open | restart tests on the reference phones and Play's background-location review | P09 ADRs; build |

## 2. Risks and assumptions of the papers and the reviews

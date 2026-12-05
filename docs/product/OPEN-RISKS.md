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

Deliverable: docs\product\work\P08\risks.md. Extracted by a `build:` helper for the product-definition author; nothing is resolved here.

Source paths are relative to `docs\product\` (design papers: `design\`; reviews: `reviews\`). Rulings used only for the Status column: UR-1..UR-8 and D-01..D-21 (`work\P08\decisions.md` lines 1-43), UR-9, UR-10, UR-11 (`work\P08\overrides.md` lines 1-9; UR-11 is quoted there as "P08 decides every minor proposal and every needs-a-decision row"). Status is `open` unless a ruling plainly settles the item. A status `closed (repair re-read)` or `closed (paper)` means the source itself records the item as closed without a user ruling; the Counts section keeps these apart.

Kinds: device evidence, legal, cost/scale, assumption on an answer, data/design gap, third-party dependency, other.

### 1. LOCATION-PRESENCE.md (P21)

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| AS-1 | Assumes duty is always started by the driver; if the employer wants automatic duty, background location and the Play and legal risks rise. | design\LOCATION-PRESENCE.md:277 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-2 | Assumes the first place of the day is the employer's home; if not, the employer picks the attendance place per shift. | design\LOCATION-PRESENCE.md:278 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-3 | Assumes one driver per phone; if not, per-driver sessions on one phone are needed. | design\LOCATION-PRESENCE.md:279 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-4 | Assumes the live map is wanted only on duty; if not, decision 1 breaks. | design\LOCATION-PRESENCE.md:280 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-5 | Assumes a duty that never reaches the first place is "late" until arrival, then "present, not at place" with a flag (the decisions do not define it). | design\LOCATION-PRESENCE.md:281 | data/design gap | open | not stated (D-21 carries it as an open risk to the build) | P09 / build planner |
| AS-6 | Assumes the shift cap defaults to EMS's 14 h; only the default changes if not. | design\LOCATION-PRESENCE.md:282 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| R-1 | Battery cost of a duty-long location foreground service at HIGH while moving on budget phones is unmeasured. | design\LOCATION-PRESENCE.md:288 | device evidence | open | field measurement on P-29 phones (build/field-test phase) | build (Phase 4) device tests, then field test |
| R-2 | OEMs (Xiaomi, Oppo, Vivo, Tecno, Samsung) kill the foreground service; several OEM pages were not studied. | design\LOCATION-PRESENCE.md:289 | device evidence | open | P-29 device test; vendor page study | build (Phase 4) device tests, then field test |
| R-3 | Geofence alert latency (2-6 min) and missed alerts with Wi-Fi off or no data link. | design\LOCATION-PRESENCE.md:290 | device evidence | open | device test | build (Phase 4) device tests, then field test |
| R-4 | GNSS error in dense Pakistani streets has no metre-level error budget or A-GNSS/TTFF figures. | design\LOCATION-PRESENCE.md:291 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| R-5 | Activity Recognition latency on budget phones has no published figure. | design\LOCATION-PRESENCE.md:292 | device evidence | open | device test | build (Phase 4) device tests, then field test |
| R-6 | Low-RAM (Go) phones kill processes; no location-specific low-cost data. | design\LOCATION-PRESENCE.md:293 | device evidence | open | device test | build (Phase 4) device tests, then field test |
| R-7 | Play policy risk: background location, monitoring-app declaration, battery exemption. | design\LOCATION-PRESENCE.md:294 | third-party dependency | open | Play review at release | P09 ADRs |
| R-8 | Legal: tracking an employee on a personal phone in Pakistan (certainty unknown; Punjab Domestic Workers Act coverage of drivers unverified). | design\LOCATION-PRESENCE.md:295 | legal | open | P28 (privacy/legal review) | legal review before launch (orchestrator to the user) |
| R-9 | A phone left behind or carried in another car cannot be seen. | design\LOCATION-PRESENCE.md:296 | other | open | P-4 hardware decision (TD L21) | P09 / build planner |
| R-10 | Spoofing is out of this paper; it only consumes `isMock` and accuracy gates. | design\LOCATION-PRESENCE.md:297 | other | open | P22 (integrity paper) | P09 / build planner |
| R-11 | Late sync: offline phones land data days late; touched pay windows must be flagged. | design\LOCATION-PRESENCE.md:298 | data/design gap | open | P26 | P09 / build planner |
| R-12 | Transistor options outside GeoConfig and the activity-interval defaults were not read. | design\LOCATION-PRESENCE.md:299 | data/design gap | open | read the pages | P09 / build planner |
| R-13 | Android 12 approximate-location dialog details and Android 16 target-16 changes were not read. | design\LOCATION-PRESENCE.md:300 | data/design gap | open | read the pages | P09 / build planner |
| R-14 | Apple's capabilities page could not be read; iOS figures are unsourced (iOS matters only for the employer app). | design\LOCATION-PRESENCE.md:301 | data/design gap | open | read the page | P09 / build planner |
| R-15 | No Battery Historian or Power Profiler method was read. | design\LOCATION-PRESENCE.md:302 | data/design gap | open | read the docs before the field test | P09 / build planner |
| R-16 | Kalman filter: only the overview was read; no outlier method beyond one source's thresholds. | design\LOCATION-PRESENCE.md:303 | data/design gap | open | study before any smoothing is built | P09 / build planner |
| R-17 | Low-cost phones' GNSS chip quality was not covered in depth. | design\LOCATION-PRESENCE.md:304 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| R-18 | EMS inventory lines cited only from the planner's map (L315, L320, L684, L721 here) are unverified. | design\LOCATION-PRESENCE.md:305 | data/design gap | open | read by range | P09 / build planner |
| OBJ-1 | The 5 s HIGH interval rests on map matching, which R1 does not do; an elastic distance filter may give the same distance at lower battery cost. | design\LOCATION-PRESENCE.md:311 | device evidence | open | device comparison of path-sum distance and battery at 5 s vs an elastic filter | build (Phase 4) device tests, then field test |
| OBJ-2 | Whether the fused provider and `GeofencingClient` are third-party cloud APIs under A7. | design\LOCATION-PRESENCE.md:312 | third-party dependency | closed by UR-1 | (settled by the user's ruling) | — (closed) |
| OBJ-3 | Restart after an OEM kill needs background location, else a coverage gap until the driver reopens the app. | design\LOCATION-PRESENCE.md:313 | device evidence | open | P-29 device test; if gaps are frequent, a proposal to request background location (Play risk R-7) | build (Phase 4) device tests, then field test |
| OBJ-4 | An ENTER transition may not fire for a place the phone is already inside at duty start; presence must be judged from the duty-start fix. | design\LOCATION-PRESENCE.md:314 | device evidence | open | build test | build (Phase 4) device tests, then field test |
| OBJ-5 | The only copy of the trail is on the monitored party's phone; uninstalling or clearing data destroys up to 90 days of evidence before the employer fetches it. | design\LOCATION-PRESENCE.md:315 | data/design gap | open | P09 (sync and copies), P22 (integrity); UR-8 archive covers data older than 90 days only | P09 / build planner |
| OBJ-6 | EMS's place editor defaulted to 80 m, below the 100 m minimum; default should be 150 m and refuse under 100 m. | design\LOCATION-PRESENCE.md:316 | other | closed by D-18 | (adopted as MOV-047) | — (closed) |
| OBJ-7 | The rest-day rule relies on the weekday mask alone; holidays and swapped rest days have no representation. | design\LOCATION-PRESENCE.md:317 | data/design gap | open | the workflow paper (P25) | P09 / build planner |
| OBJ-8 | Source discrepancy on the minimum radius (100 m vs 100-150 m); no design effect at 150 m. | design\LOCATION-PRESENCE.md:318 | other | closed by D-18 | none needed (D-18 fixes 150 m default, 100 m floor) | — (closed) |
| OBJ-9 | The 20 s re-check was tied to Android's ~30 s headless budget; under a duty-long foreground service the constant needs re-validation. | design\LOCATION-PRESENCE.md:319 | device evidence | open | device test | build (Phase 4) device tests, then field test |

### 2. INTEGRITY.md (P22)

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| D-1 | Assumes fetching Google's public attestation root and revocation files is acceptable under A7 (static public download); if not, roots are pinned per release (weaker against leaked keys). | design\INTEGRITY.md:247 | third-party dependency | open | not stated (overrides INT-03 interim rule: user question U-2) | P09 ADRs |
| D-2 | Assumes a small product-operated relay exists; if not, the employer app is the only verifier and time anchor. | design\INTEGRITY.md:248 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-3 | Assumes most drivers' phones launched with Android 8 or later (attestation); if not, more drivers sit at L-none and evidence weakens. | design\INTEGRITY.md:249 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-4 | Assumes the Rust core's attestation verifier runs on the iPhone employer app; if not, the iPhone app relies on the relay's result alone. | design\INTEGRITY.md:250 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-5 | Assumes EMS trust windows and the 120 s drift flag are measured against the nearest relay anchor or witness receipt time; if not, five port-as-is rows have no time authority and need re-ruling. | design\INTEGRITY.md:251 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-6 | Assumes "attestation failure at shift start" means a failing check, not a device that has been L-none or L-software since enrolment; if not, every such driver raises a hard flag each shift. | design\INTEGRITY.md:252 | assumption on an answer | closed by D-19 | (settled by the ruling) | — (closed) |
| R-1 | Plausibility thresholds for soft flags were not learned from a non-paper source; scoring is unvalidated (severity high, A8 deductions). | design\INTEGRITY.md:256 | data/design gap | open | field test (TL Phase 5); the no-deduction-alone part is now UR-10 but the threshold validation is not settled | P09 / build planner |
| R-2 | GNSS RF spoofing and Wi-Fi beacon spoofing are invisible to software and can produce fake tracks with no hard flag. | design\INTEGRITY.md:257 | device evidence | open | in-car hardware later (INT-18) | build (Phase 4) device tests, then field test |
| R-3 | No formal threat model (OWASP/STRIDE not read). | design\INTEGRITY.md:258 | data/design gap | open | a threat model in the architecture or build phase | P09 / build planner |
| R-4 | Only MASTG v1.5.0 was read; Magisk DenyList, Zygisk and leaked-keybox attacks are not covered. | design\INTEGRITY.md:259 | data/design gap | open | not stated | P09 / build planner |
| R-5 | Play Integrity details and Galileo OSNMA are known only from search summaries. | design\INTEGRITY.md:260 | data/design gap | open | not stated | P09 / build planner |
| R-6 | Leaked attestation keys let a rooted device forge L-hardware until revocation, which takes several days or longer. | design\INTEGRITY.md:261 | third-party dependency | open | revocation refresh cadence (INT-03) and field evidence | P09 ADRs |
| R-7 | Behaviour on drivers' real phones is unknown (TEE/StrongBox share, GNSS-measurement support, raw-GNSS battery, OEM time quirks); a candidate signal is UNVERIFIED. | design\INTEGRITY.md:262 | device evidence | open | the field-test fleet (timeline-partD P-29) | build (Phase 4) device tests, then field test |
| R-8 | False positives leading to pay deductions harm drivers: open labour-law risk on deductions (certainty unknown). | design\INTEGRITY.md:263 | legal | open | Pakistani legal advice (UR-10 requires employer confirm but does not settle the law) | legal review before launch (orchestrator to the user) |
| R-9 | A single time-anchor operator cannot be proven to lie. | design\INTEGRITY.md:264 | other | open | INT-19 | P09 / build planner |
| R-10 | Rebooting or going offline creates unanchored stretches a driver could exploit. | design\INTEGRITY.md:265 | device evidence | open | field data on gap frequency | build (Phase 4) device tests, then field test |
| R-11 | Play Store policy for background location and a declared monitoring app is not studied here. | design\INTEGRITY.md:266 | third-party dependency | open | not stated | P09 ADRs |
| R-12 | The state file's author did not read the EMS inventory, market landscape, maps, ledger or gap scan; no decision was re-examined against them. | design\INTEGRITY.md:267 | data/design gap | open | not stated | P09 / build planner |
| R-13 | The relay's and employer app's verification cost and per-shift key generation time on budget phones are unmeasured. | design\INTEGRITY.md:268 | device evidence | open | build-phase measurement | build (Phase 4) device tests, then field test |

### 3. FUEL-MILEAGE.md (P23)

The paper keeps no ids; refs are `FUEL-<name>-n` and `FUEL-030..037` (the paper's own requirement ids for the rows moved to later).

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| FUEL-AS-1 | Assumes the employer funds fuel (cash advance or reimbursement through the ledger); if not, gaps become reimbursement disputes. | design\FUEL-MILEAGE.md:358 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| FUEL-AS-2 | Assumes one primary driver per car per shift; if not, intervals need per-driver attribution. | design\FUEL-MILEAGE.md:359 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| FUEL-AS-3 | Assumes the driver's own phone travels in the car; if not, GPS coverage is low and "phone not with car" is flagged (intended). | design\FUEL-MILEAGE.md:360 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| FUEL-LG-1 | GPS error figures (sources, accuracy, drift, jitter, filters) not read; gates and bands stay unparameterised until the field test; the 1-3% market figure is UNVERIFIED for dense South Asian cities. | design\FUEL-MILEAGE.md:363 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| FUEL-LG-2 | Odometer tolerances (UNECE R39) and rollback fraud not read; D1's tolerance rests only on cross-checks. | design\FUEL-MILEAGE.md:364 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-3 | Rated-economy gaps: D3's degradation factor for the prior is not sourced for Pakistan's fleet. | design\FUEL-MILEAGE.md:365 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-4 | Vendor and OBD pages (WEX, SparkFun OBD, Element) not read. | design\FUEL-MILEAGE.md:366 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-5 | Tank-level sensor accuracy and telematics theft detection not read; matters for FUEL-021. | design\FUEL-MILEAGE.md:367 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-6 | Receipts as evidence not read; whether Pakistani pumps issue receipts is unknown. | design\FUEL-MILEAGE.md:368 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-7 | Statistics methods (generalized ESD, box-plot fences, seasonal/regression baselines, multivariate) not read. | design\FUEL-MILEAGE.md:369 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-8 | The MAF-to-fuel formula is unsourced; formulas from two sources were reconstructed, not verbatim. | design\FUEL-MILEAGE.md:370 | data/design gap | open | not stated | P09 / build planner |
| FUEL-LG-9 | Every fraud threshold and percentage from four vendor sources is self-reported. | design\FUEL-MILEAGE.md:371 | data/design gap | open | not stated | P09 / build planner |
| FUEL-PH-1 | Android OEM battery managers kill background location. | design\FUEL-MILEAGE.md:374 | device evidence | open | device evidence (DOC §6 L157) | build (Phase 4) device tests, then field test |
| FUEL-PH-2 | Sampling every 1-10 s costs battery on the driver's own phone. | design\FUEL-MILEAGE.md:375 | device evidence | open | device evidence | build (Phase 4) device tests, then field test |
| FUEL-PH-3 | The mock-location flag can be bypassed. | design\FUEL-MILEAGE.md:376 | device evidence | open | device evidence | build (Phase 4) device tests, then field test |
| FUEL-PH-4 | The accuracy radius is a 68% figure, not a bound. | design\FUEL-MILEAGE.md:377 | device evidence | open | device evidence | build (Phase 4) device tests, then field test |
| FUEL-PH-5 | Phone GPS distance accuracy in Pakistani city driving is unknown. | design\FUEL-MILEAGE.md:378 | device evidence | open | device evidence | build (Phase 4) device tests, then field test |
| FUEL-DET-1 | False-positive deductions from thin baselines, a wrong stratum, or partial fills mislabelled full; mitigated by D5 and D7, not proven. | design\FUEL-MILEAGE.md:381 | data/design gap | open | not stated | P09 / build planner |
| FUEL-DET-2 | Pump short-fuelling (about 5%, figures UNVERIFIED) can make an honest driver look like a gap. | design\FUEL-MILEAGE.md:382 | data/design gap | open | not stated (mitigated by D5's upper band) | P09 / build planner |
| FUEL-DET-3 | Odometer photo binding is weak until image checks exist (another car's odometer, a screen); the market rates a fake photo as the likelier risk. | design\FUEL-MILEAGE.md:383 | data/design gap | open | not stated | P09 / build planner |
| FUEL-DET-4 | Blind spots: a genuine receipt from a colluding pump passes; siphoning while parked is invisible; jerrycan filling is caught only above tank capacity. | design\FUEL-MILEAGE.md:384 | data/design gap | open | a sensor or OBD 0x2F is the reliable detector (later) | P09 / build planner |
| FUEL-DET-5 | Consumption noise is +-20-40% (official) against +-15-25% (market, UNVERIFIED); the band width is a field-test parameter. | design\FUEL-MILEAGE.md:390 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| FUEL-LEG-1 | Pay deduction on the employer's confirmation needs a check against Pakistani labour law (certainty unknown). | design\FUEL-MILEAGE.md:393 | legal | open | legal check (UR-3 leaves the labour-law risk carried) | legal review before launch (orchestrator to the user) |
| FUEL-LEG-2 | Photos and location of the driver are personal data (privacy risk, certainty unknown). | design\FUEL-MILEAGE.md:394 | legal | open | P28's domain (UR-9 sets up-front consent but does not settle the law) | legal review before launch (orchestrator to the user) |
| FUEL-OTH-1 | The official fuel price list's source and update cadence are unknown. | design\FUEL-MILEAGE.md:397 | data/design gap | open | not stated | P09 / build planner |
| FUEL-OTH-2 | Device integrity depends on the integrity domain (P22) and A7's Play Integrity trade-off. | design\FUEL-MILEAGE.md:398 | third-party dependency | open | not stated | P09 ADRs |
| FUEL-030 | Leg ladder (straight line x 1.35) would stand in for missing GPS distance, against D1/D9's coverage-as-evidence; moved to later, needs a decision. | design\FUEL-MILEAGE.md:401 | data/design gap | closed by D-05 | (later confirmed) | — (closed) |
| FUEL-031 | Origin fallbacks and sanity (EMS depart punch, fence) have no counterpart in odometer-to-odometer intervals; moved to later. | design\FUEL-MILEAGE.md:402 | data/design gap | closed by D-05 | (later confirmed) | — (closed) |
| FUEL-032 | Round trip (outbound x 2) is an estimate tied to job legs; moved to later. | design\FUEL-MILEAGE.md:403 | data/design gap | closed by D-05 | (later confirmed) | — (closed) |
| FUEL-033 | Per-km route fuel conflicts with D5 and D3; moved to later. | design\FUEL-MILEAGE.md:404 | data/design gap | closed by D-06 | (rejected/out) | — (closed) |
| FUEL-034 | The media pipeline (S3 store) conflicts with D10 (photos stay on phones, A7); moved to later. | design\FUEL-MILEAGE.md:405 | third-party dependency | closed by D-07 | (later; archive server per UR-8) | — (closed) |
| FUEL-035 | A derived tank model needs a starting level and consumption rule SF does not give; moved to later. | design\FUEL-MILEAGE.md:406 | data/design gap | closed by D-05 | (later confirmed) | — (closed) |
| FUEL-036 | "Empty fuel = auto" form rules mean per-km auto fuel (conflicts with D5); moved to later. | design\FUEL-MILEAGE.md:407 | data/design gap | closed by D-06 | (rejected/out) | — (closed) |
| FUEL-037 | Auto-fuel under 1 km check depends on FUEL-033, which is moved to later. | design\FUEL-MILEAGE.md:408 | data/design gap | closed by D-06 | (rejected/out) | — (closed) |

### 4. FACE-CHECKS.md (P24)

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| AS-1 | Assumes A8's "confirm to deduct" prompt is for evidence such as fuel gaps and need not be raised by an unverified face check alone; if not, FACE-10 becomes a proposal. | design\FACE-CHECKS.md:281 | assumption on an answer | closed by UR-5 | (a failed check is a flag to the employer; UR-10: confirm only, no automatic deduction) | — (closed) |
| AS-2 | Assumes P08 or the user fixes how "selfie evidence only" mode captures, stores and shows the selfie, its retention and whether D9's consent covers it. | design\FACE-CHECKS.md:282 | assumption on an answer | closed by UR-11 | (overrides.md FACE-01/FACE-20: Q-5 decided by P08; D-09 had carried it as Q-5) | — (closed) |
| LT-1 | S6-05 selfie "uploaded later", `flag_no_selfie` and 14-day gap report conflict with D2 (images never leave the phone); moved to later, needs a decision. | design\FACE-CHECKS.md:287 | data/design gap | closed by D-08 | (split: flag and report are FACE-21 R1; upload later) | — (closed) |
| LT-2 | B5.7 selfie storage path and upload pipeline conflicts with D2 and with D1/A9; moved to later. | design\FACE-CHECKS.md:288 | data/design gap | closed by D-08 | (later) | — (closed) |
| LT-3 | G-38 selfie pending-to-uploaded pointer conflicts with D2; moved to later. | design\FACE-CHECKS.md:289 | data/design gap | closed by D-08 | (later) | — (closed) |
| AS-3 | Assumes the user rules on evidence-photo retention (P1); until then A10's 2 years apply. | design\FACE-CHECKS.md:290 | assumption on an answer | closed by UR-4 | (30 days after the flag closes) | — (closed) |
| AS-4 | Assumes no face processing runs on the employer's phone (all on the driver's phone); if not, an iOS model runtime is needed. | design\FACE-CHECKS.md:291 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-5 | Assumes a calibration crew can be drawn from Pakistan's launch population; if not, per-group figures do not transfer and FACE-15 cannot pass before launch. | design\FACE-CHECKS.md:292 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AS-6 | Assumes the Rust core reaches LiteRT through its C API; if not, P09 chooses the binding (ONNX Runtime fallback). | design\FACE-CHECKS.md:293 | third-party dependency | open | P09 | P09 ADRs |
| R-1 | Insider attacker: the driver controls the phone; with no attestation a rooted phone can inject frames; the check is a deterrent and evidence, not proof. | design\FACE-CHECKS.md:297 | device evidence | open | P09's A7 trade-off and a field test | build (Phase 4) device tests, then field test |
| R-2 | Speed and accuracy of face matching on low-cost phones have no measured figure; FACE-14 is a target only. | design\FACE-CHECKS.md:298 | device evidence | open | build benchmark on a reference phone | build (Phase 4) device tests, then field test |
| R-3 | Outdoor light, harsh sun and low light in cars make liveness and matching fail. | design\FACE-CHECKS.md:299 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| R-4 | Demographic differentials for the launch population. | design\FACE-CHECKS.md:300 | device evidence | open | FACE-15 | build (Phase 4) device tests, then field test |
| R-5 | Quality gates and action challenge are unvalidated (vendor guidance only; passive model unvalidated). | design\FACE-CHECKS.md:301 | device evidence | open | field test and FACE-15 | build (Phase 4) device tests, then field test |
| L-1 | Pakistan's law on biometric data, consent and employee monitoring was not studied (certainty unknown; GDPR/EDPB used as reference). | design\FACE-CHECKS.md:305 | legal | open | a legal review before launch; P28 shares it | legal review before launch (orchestrator to the user) |
| L-2 | Evidence-photo retention against A10's 2 years (P1). | design\FACE-CHECKS.md:306 | legal | closed by UR-4 | (the user's ruling on P1) | — (closed) |
| L-3 | Consent from an employed driver may not count as freely given under a power imbalance unless the alternative stays real. | design\FACE-CHECKS.md:307 | legal | open | not stated (UR-9 up-front consent does not settle whether it counts as free) | legal review before launch (orchestrator to the user) |
| FACE-CL-1 | Unverified EMS selfie/face lines (EI L391, B5.7 L746; ML L104, L376) cited from product-timeline L85. | design\FACE-CHECKS.md:311 | data/design gap | closed (paper) | read in the same run and confirmed | — (closed) |
| FACE-LG-1 | ISO/IEC 30107-1 and -3 text not read; held via FIDO and Android only. | design\FACE-CHECKS.md:315 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-2 | NIST FATE PAD (NISTIR 8491) results not read. | design\FACE-CHECKS.md:316 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-3 | Presentation-attack internals not studied; D5's passive model is unvalidated. | design\FACE-CHECKS.md:317 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-4 | Loss functions and mobile backbones not studied; D4's model class is inferred. | design\FACE-CHECKS.md:318 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-5 | No measured face-model latency on low-cost Android phones. | design\FACE-CHECKS.md:319 | device evidence | open | not stated | build (Phase 4) device tests, then field test |
| FACE-LG-6 | Face image quality standard (ISO/IEC 29794-5, OFIQ) not read; D7's gates come from vendor guidance only. | design\FACE-CHECKS.md:320 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-7 | Camera exposure and skin tone (Monk scale, Real Tone, DHS Rally) not read. | design\FACE-CHECKS.md:321 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-8 | Apple Face ID security guide not read. | design\FACE-CHECKS.md:322 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-9 | Other legal regimes (UK ICO, Illinois BIPA, India DPDP, Pakistan) not read. | design\FACE-CHECKS.md:323 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| FACE-LG-10 | EDPB Guidelines 05/2022 technical annex not read. | design\FACE-CHECKS.md:324 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| FACE-LG-11 | Android CDD 7.3.10 held only as a paraphrase; exact lockout figures unconfirmed. | design\FACE-CHECKS.md:325 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-12 | No course or textbook read. | design\FACE-CHECKS.md:326 | data/design gap | open | not stated | P09 / build planner |
| FACE-LG-13 | Rows 1-8 of the learning record were read through helper notes, not the pages themselves. | design\FACE-CHECKS.md:327 | data/design gap | open | not stated | P09 / build planner |

### 5. WORKFLOW.md (P25)

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| D-A1 | Assumes one driver per household in R1; if not, errands need assignment between drivers and hours records per driver. | design\WORKFLOW.md:185 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A2 | Assumes the employer's phone is the authority for templates, schedules and approvals; if not (two employers), approvals need a role rule. | design\WORKFLOW.md:186 | assumption on an answer | open | not stated (P15's rule) | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A3 | Assumes waiting counts as working time by default; if not, the default flips and Punjab preset weekly totals drop. | design\WORKFLOW.md:187 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A4 | Assumes pay periods are the employer's choice (G-01); if not, approval periods are fixed weekly. | design\WORKFLOW.md:188 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A5 | Assumes Pakistan time (no DST) for R1 but stores zone ids; a DST zone needs RFC 5545 gap/overlap handling. | design\WORKFLOW.md:189 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A6 | Assumes a 7-day horizon of materialised instances is enough offline cover. | design\WORKFLOW.md:190 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-A7 | Assumes "no explanation inside the app" (A8) also excludes free-text answers on checklist steps that could carry one; if not, Proposal 1 opens. | design\WORKFLOW.md:191 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-L1 | Whether the Punjab Domestic Workers Act 2019 covers private drivers and its hours apply as encoded (coverage UNVERIFIED; certainty low). | design\WORKFLOW.md:194 | legal | open | P28 or a lawyer | legal review before launch (orchestrator to the user) |
| D-L2 | Deductions for flags (A8) under Pakistani labour law; certainty low; carried, not a block. | design\WORKFLOW.md:195 | legal | open | not stated (UR-3 and UR-10 leave the labour-law risk carried) | legal review before launch (orchestrator to the user) |
| D-L3 | Rounding, waiting-time and sleep-time rules for live-in or long-duty drivers in Pakistan are unknown; only US and UK rules were studied. | design\WORKFLOW.md:196 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| D-D1 | Instances and windows must fire on time on drivers' Android phones without Google push when backgrounded (Doze, OEM killers). | design\WORKFLOW.md:199 | device evidence | open | build or field test | build (Phase 4) device tests, then field test |
| D-D2 | Monotonic elapsed time must survive app restarts well enough to bound a step's time (it resets on reboot). | design\WORKFLOW.md:200 | device evidence | open | build or field test | build (Phase 4) device tests, then field test |
| D-D3 | The resumable wizard must keep drafts across process death on low-end phones (not verified on drivers' phones). | design\WORKFLOW.md:201 | device evidence | open | build or field test | build (Phase 4) device tests, then field test |
| D-D4 | Location accuracy at a step must meet the accept threshold in garages and basements. | design\WORKFLOW.md:202 | device evidence | open | build or field test | build (Phase 4) device tests, then field test |
| D-R1 | Residual of R-1: Proposal 1's line between a note and an explanation is the user's call; the P11 row's own text was not read. | design\WORKFLOW.md:205 | assumption on an answer | open | the user's call | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| D-R3 | Residual of R-3: evidence lost on the device before sync (reset, uninstall) leaves a permanent gap the report shows but cannot recover. | design\WORKFLOW.md:206 | data/design gap | open | P30's backup design | P09 / build planner |
| D-G1 | Checklist design discipline read only through the WHO case; starter templates (WF-18) may be too long or badly ordered. | design\WORKFLOW.md:209 | data/design gap | open | field test with drivers | P09 / build planner |
| D-G2 | Workflow-pattern catalogue and resource patterns not read; errand assignment (WF-28) may miss known allocation patterns. | design\WORKFLOW.md:210 | data/design gap | open | not stated | P09 / build planner |
| D-G3 | BPMN gateway, task and data-flow detail not read; no effect expected on R1. | design\WORKFLOW.md:211 | data/design gap | open | not stated | P09 / build planner |
| D-G4 | Statechart benefits and drawbacks not read. | design\WORKFLOW.md:212 | data/design gap | open | not stated | P09 / build planner |
| D-G5 | Only one field-service product studied in depth; status models rest on one vendor plus EMS. | design\WORKFLOW.md:213 | data/design gap | open | not stated | P09 / build planner |
| D-G6 | SafetyCulture and proof-of-delivery apps not read; evidence step types rest on Dynamics 365 and ODK. | design\WORKFLOW.md:214 | data/design gap | open | not stated | P09 / build planner |
| D-G7 | Next-occurrence rule for recurring tasks done late or early is documented in no source read; WF-20 uses fixed calendar recurrence only. | design\WORKFLOW.md:215 | data/design gap | open | not stated | P09 / build planner |
| D-G8 | EU Working Time Directive not read; Pakistan's working-time law not studied at all. | design\WORKFLOW.md:216 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| D-G9 | US regulation sections 785.23, 778.301-302 and 516 not read; not needed for R1. | design\WORKFLOW.md:217 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| D-G10 | Product-side rounding and tolerance configuration not documented in sources; WF-12 avoids rounding in hours. | design\WORKFLOW.md:218 | data/design gap | open | not stated | P09 / build planner |
| D-G11 | Scheduling and dispatch optimisation not studied; errands are assigned by hand in R1. | design\WORKFLOW.md:219 | data/design gap | open | not stated | P09 / build planner |

### 6. PAY-LEDGER.md (P26)

The paper's assumptions have no ids; refs are `PAY-AS-n` in order. `PAY-C-1` and `PAY-C-2` are the caveats of section 5 (an assumption and an application note the paper leaves for the orchestrator).

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| PAY-AS-1 | Assumes a licensed custodian partner can be contracted for R1; if not, proposal P-1 (record-only wallet book) needs the user's word and PAY-016/018/022 move to later. | design\PAY-LEDGER.md:226 | assumption on an answer | closed by UR-2 | (record-only wallet book; D-01) | — (closed) |
| PAY-AS-2 | Assumes the employer's primary device is always the posting device; if not, a hand-off rule for the posting role is needed. | design\PAY-LEDGER.md:227 | assumption on an answer | open | P09 | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PAY-AS-3 | Assumes one driver per household pay book and one employer approver; a driver for two households needs two pay books or wallets. | design\PAY-LEDGER.md:228 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PAY-AS-4 | Assumes PKR only at R1 (A1); if not, PAY-024 moves to R1. | design\PAY-LEDGER.md:229 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PAY-AS-5 | Assumes the driver has a mobile-money or bank account the rail can pay; if not, manual cash through the PaymentRail port. | design\PAY-LEDGER.md:230 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PAY-AS-6 | Assumes the D9 floor's default is set by the legal review (P-2); if not set before R1, no A8 deduction ships with an unbounded amount. | design\PAY-LEDGER.md:231 | assumption on an answer | closed by UR-3 | (the employer sets the floor; D-02) | — (closed) |
| PAY-AS-7 | Assumes reversal-only corrections are acceptable to employers for honest typos (D2). | design\PAY-LEDGER.md:232 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| R-4 | The EMS money and payroll sources were unread (P11, high); the paper records its reading pass in section 5. | design\PAY-LEDGER.md:235 | data/design gap | open | the paper says none is closed here; reading pass result is in its section 5 | P09 / build planner |
| PAY-LEG-1 | Pakistani labour law (open, certainty unknown): validity of A8 deductions, domestic-worker wage and deduction rules, minimum wage, statutory deductions, payslip duties, record retention; only UK law studied. | design\PAY-LEDGER.md:236 | legal | open | legal review (UR-3 keeps it carried as OPEN-RISKS LR-1) | legal review before launch (orchestrator to the user) |
| PAY-LEG-2 | Payments regulation in Pakistan (open, certainty unknown): licence to hold and pay money, custodian and rail options, safeguarding; only UK law studied. | design\PAY-LEDGER.md:237 | legal | open | not stated (UR-2 limits R1 to recording outside-rail payouts) | legal review before launch (orchestrator to the user) |
| PAY-LG | Learning gaps: payroll-software hold/release mechanics, bank reconciliation, FCA ch. 10 and CASS 15, allocation with remainders (D3 inferred), second jurisdiction and cumulative tax basis; pages read in part and second-hand. | design\PAY-LEDGER.md:238 | data/design gap | open | not stated | P09 / build planner |
| PAY-DEV | Device behaviour (not a conclusion): phones that sync late or never, a lost employer posting device, clock skew on time-based ids, storage for 2 years of entries, union merge correctness when a proposal and a period close cross in flight. | design\PAY-LEDGER.md:239 | device evidence | open | build or field test | build (Phase 4) device tests, then field test |
| PAY-SRV | D6 may need a small wallet server if the custodian has no sub-accounts (an A7 trade-off for P09). | design\PAY-LEDGER.md:240 | third-party dependency | closed by UR-2 | (the wallet-server part leaves R1 with PAY-016/018/022) | — (closed) |
| PAY-LATE | Late data and closed periods (G-05): offline phones are normal; a pay run touched by late data must be flagged. | design\PAY-LEDGER.md:241 | data/design gap | open | the build's late-sync tests | P09 / build planner |
| PAY-029 | The chain anchor channel (S12-08) needs a choice: the other party's phone head or the integrity paper's witnessed heads; until decided, a rewrite of every replica is not detected. | design\PAY-LEDGER.md:242 | data/design gap | closed by D-03 | (R1: anchored by INTEGRITY's witness mechanism) | — (closed) |
| PAY-030 | Daily-wage accrual (B1.4) conflicts with D8 period posting; the R1 path assumes daily-wage drivers are paid through the period run with the base pro-rated. | design\PAY-LEDGER.md:243 | data/design gap | closed by D-04 | (later confirmed) | — (closed) |
| PAY-C-1 | Caveat C-1 (D8): if "another period" includes EMS's weekly cycle the weekly branch would make weekly the default; the paper reads it as already allowed; the orchestrator may send it back. | design\PAY-LEDGER.md:259 | assumption on an answer | open | the orchestrator's call (the learner's reading) | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PAY-C-2 | Caveat C-2 (D10): assumes advances are earned-wage advances within EMS's limits; if salary loans are wanted, the caps lift and instalments carry across runs; not answered by A5. | design\PAY-LEDGER.md:260 | assumption on an answer | open | the user's word on salary loans | P09 (build to the stated assumption); the orchestrator if it proves wrong |

### 7. REWARDS.md (P27)

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| AD-01 | Assumes the "flag-review window" in the hold is the window P25/P26 set for confirming flags; if not, the hold length needs its own number. | design\REWARDS.md:230 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-02 | Assumes payable rewards are paid when the employer acts on the "reward due" notice; if not, rewards would pay automatically. | design\REWARDS.md:231 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-03 | Assumes checklist/SOP completion is not a D1 input; if not, a fifth rate is added. | design\REWARDS.md:232 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-04 | Assumes driving-behaviour scoring is outside this paper's decisions; if not, a later requirement with duty-bounded sampling and consent is needed. | design\REWARDS.md:233 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-05 | B1.1's rolling goal window conflicts with D6's periods (RWD-23, later; needs a decision). | design\REWARDS.md:234 | data/design gap | closed by D-11 | (period goals; rolling later) | — (closed) |
| AD-06 | Assumes D2's "stretching" goal and B1.8's "reachable in about 3-5 weeks" agree; if not, P08 or the user decides which wins. | design\REWARDS.md:235 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-07 | Warning notices "streak at risk" and "promotion-zone" are removed from R1 and need the user's word to return. | design\REWARDS.md:236 | assumption on an answer | closed by D-12 | (stay out of R1; the user proposal list is separate) | — (closed) |
| AD-08 | Assumes one acceptance tap per goal is not "an extra tap to earn a reward"; if it is, acceptance must ride an existing step. | design\REWARDS.md:237 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| AD-09 | Assumes the cohort's handle-value list satisfies the k-anonymity rule (k >= 20, aggregates only); if the rule binds, the relay returns positions only or cohorts carry k >= 20. | design\REWARDS.md:238 | legal | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| AD-10 | Daily earnings feedback is R1 (RWD-20) but its daily "push only on an increase" is RWD-24 (later) and needs a decision, since D9's set has no such notice. | design\REWARDS.md:239 | data/design gap | closed by D-11 | (RWD-24 later confirmed) | — (closed) |
| AD-11 | Assumes the relay drops each submission after the cohort week; if not, retention of handle-value pairs needs a number and P28's review. | design\REWARDS.md:240 | data/design gap | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| AD-12 | Assumes the hidden rating lives on the phone with the rest of D10; if on the relay it holds a per-handle history against "keeps no personal data". | design\REWARDS.md:241 | data/design gap | open | not stated | P09 / build planner |
| AD-13 | Assumes step-up uses an on-device credential; if not, an outside service conflicts with A7. | design\REWARDS.md:242 | third-party dependency | open | not stated | P09 ADRs |
| AD-14 | Assumes enough drivers opt in for cohorts of 20-30; if not, OR-11's merge rule decides. | design\REWARDS.md:243 | assumption on an answer | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| AD-15 | Assumes rewards in PKR within the employer's budget; parameters (k, freeze days, milestone lengths, steps, minimum ranked days, cohort size) are set at build time; a user-fixed value replaces the build default. | design\REWARDS.md:244 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| OR-1 | Anonymity theory unread: re-identification by small cohorts, rare activity patterns or screenshots unassessed. | design\REWARDS.md:248 | legal | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| OR-2 | Glicko-2 unread: the uncertainty ranking rests on TrueSkill only; k and the spread update open. | design\REWARDS.md:249 | data/design gap | open | not stated (league ranking; UR-6 defers it) | P09 / build planner |
| OR-3 | Reward-fraud depth unread (collusion, holds, velocity limits, separation of duties); hold length and caps are design guesses. | design\REWARDS.md:250 | data/design gap | open | not stated | P09 / build planner |
| OR-4 | Behavioural economics beyond CORE unread; D6's lottery rejection rests on three sources and legal caution. | design\REWARDS.md:251 | data/design gap | open | not stated | P09 / build planner |
| OR-5 | Reward-contingency taxonomy and competition's effect on intrinsic motivation unread; the league's effect on opted-in drivers is unknown. | design\REWARDS.md:252 | data/design gap | open | not stated | P09 / build planner |
| OR-6 | WHS Rule 6, Appendix G, Baseball-Reference and Statcast unread; normalisation rests on two other sources. | design\REWARDS.md:253 | data/design gap | open | not stated | P09 / build planner |
| OR-7 | Duolingo, Strava and vendor figures are self-reported, not independent. | design\REWARDS.md:254 | data/design gap | open | not stated | P09 / build planner |
| OR-8 | Drivers' phones (device evidence): local notification delivery when the app is killed, battery cost, clock tampering, GPS quality. | design\REWARDS.md:255 | device evidence | open | field test | build (Phase 4) device tests, then field test |
| OR-9 | Legal (uncertain, unread): whether rewards are wages for tax and labour law in Pakistan, working-time effects of streaks and goals, gambling law if chance is added, interaction of A8 deductions with pending rewards; no Pakistani source read. | design\REWARDS.md:256 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| OR-10 | Employer behaviour: punitive or impossible goals; acceptance and caps mitigate, not prevent. | design\REWARDS.md:257 | other | open | not stated | P09 / build planner |
| OR-11 | Cohort supply: with few opted-in drivers early, cohorts may not fill; minimum size and merge rule open. | design\REWARDS.md:258 | cost/scale | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| OR-12 | Tracing: the learner read no EMS or market line; the successor traced the decisions and changed none. | design\REWARDS.md:259 | data/design gap | open | not stated | P09 / build planner |
| OR-13 | No cultural learning: Pakistan-specific attitudes to ranking, rewards and employer-driver relations not studied. | design\REWARDS.md:260 | data/design gap | open | not stated | P09 / build planner |
| OR-14 | EMS backlash to points and badges and fading engagement after novelty; the design's effect on drivers is unmeasured until the field test. | design\REWARDS.md:261 | other | open | field test | P09 / build planner |

### 8. PRIVACY.md (P28)

The paper's assumptions have no ids; refs are `PRV-AS-n` in order. UR-9 (no privacy limits, full transparency, up-front consent) removes limits on what is collected, kept or shown; it does not settle legal questions, so legal items stay open.

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| PRV-AS-1 | Assumes the household-use exemption does not cover a household employing a driver, so the employer is a controller; if not, obligations fall away but red lines stay as product rules. | design\PRIVACY.md:326 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-AS-2 | Assumes the draft PDP Bill 2023 is enacted close to its reported shape; if not, notices, lawful-basis records and breach timing are re-checked. | design\PRIVACY.md:327 | legal | open | not stated (L-1) | legal review before launch (orchestrator to the user) |
| PRV-AS-3 | Assumes Play accepts a household employer as `enterprise_management`; if not, direct download (A12) and the Play package (PRV-021) is not used. | design\PRIVACY.md:328 | third-party dependency | open | not stated (L-3) | P09 ADRs |
| PRV-AS-4 | Assumes drivers are adults, with an age check (PRV-025); if not, the stream is refused or limited. | design\PRIVACY.md:329 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PRV-AS-5 | Assumes a relay is needed for phone-to-phone mirroring; if not, PRV-023 applies only to the payment rails. | design\PRIVACY.md:330 | assumption on an answer | open | not stated | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| PRV-AS-6 | Assumes the anonymous league is computed without any identifier reaching a server (RL7); if not, the league needs its own lawful-basis record and review. | design\PRIVACY.md:331 | assumption on an answer | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| O-1 | B3.5's "plus family-member consent" clause is not carried (ST's D3 logs only the driver's consent); needs a decision. | design\PRIVACY.md:334 | data/design gap | closed by D-16 | (later) | — (closed) |
| O-2 | The league's minimum group size (k >= 20 vs up to 10 vs none given). | design\PRIVACY.md:335 | data/design gap | closed by D-20 | (deferred with the league, UR-6) | — (closed) |
| O-3 | B4.2's minimised delegate view (PRV-031, later) needs a decision: D1 scopes by record type, not field; "relief driver" is not a D1 role; stripping coordinates would empty "trips". | design\PRIVACY.md:336 | data/design gap | closed by D-15 | (later confirmed) | — (closed) |
| O-4 | Whether the employer may request location on demand during a shift (EMS had no "locate now"; RL1 covers only off-duty time). | design\PRIVACY.md:342 | data/design gap | closed by D-17 | (no "locate now"; the on-duty live view only) | — (closed) |
| O-5 | B3.11 anonymise-on-delete (PRV-030, later) conflicts with RL9 and D5's deletion-enforced limits. | design\PRIVACY.md:343 | data/design gap | closed by D-14 | (later confirmed; UR-9 also removes the deletion limits) | — (closed) |
| O-6 | First-party telemetry, crash reports and pseudonymised pay export are all later. | design\PRIVACY.md:344 | other | open | not stated | P09 / build planner |
| O-7 | Who receives a breach notice in Pakistan before a Commission exists, and how long breach records are kept (PRV-019). | design\PRIVACY.md:345 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| O-8 | Retention of selfies; ST gives none. | design\PRIVACY.md:346 | data/design gap | closed by UR-4 | (30 days after the flag closes; selfies per overrides FACE-01 under UR-11) | — (closed) |
| O-9 | RL10 (no location older than 90 days readable) against the 2-year deduction record (A10): location evidence becomes unreadable while the pay record stands. | design\PRIVACY.md:347 | data/design gap | closed by UR-8 | (own archive server keeps location readable) | — (closed) |
| L-1 | The PDP Bill may be enacted with different text (consent-only grounds, a different fine, stricter localisation); low certainty, secondary sources. | design\PRIVACY.md:350 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| L-2 | Whether pay deductions are lawful under the Punjab and ICT domestic-workers Acts and wage law (A8); unknown. | design\PRIVACY.md:351 | legal | open | not stated (UR-3 and UR-10 leave the law carried) | legal review before launch (orchestrator to the user) |
| L-3 | Whether Play accepts a household employer as "enterprise management" (medium). | design\PRIVACY.md:352 | third-party dependency | open | not stated | P09 ADRs |
| L-4 | Whether biometric face matching is accepted in Pakistan as drafted and in Apple and Play review (medium). | design\PRIVACY.md:353 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| L-5 | The elements of PECA s. 24 (monitoring limb) and s. 3 ("dishonest intention") were not read; residual risk unknown. | design\PRIVACY.md:354 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| L-6 | Money-holding regulation (A5) is outside this domain and goes to P07/P09. | design\PRIVACY.md:355 | legal | open | P07/P09 (UR-2 limits R1 to recording outside-rail payouts) | legal review before launch (orchestrator to the user) |
| PRV-LG-1 | Learning gap G-1: ICO monitoring guidance not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-2 | Learning gap G-2: PECA operative text not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-3 | Learning gap G-3: PDP Bill text not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-4 | Learning gap G-4: domestic-workers Acts text not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-5 | Learning gap G-5: Hoepman, NIST PF 1.0, NISTIR 8062 not read. | design\PRIVACY.md:357 | data/design gap | open | not stated | P09 / build planner |
| PRV-LG-6 | Learning gap G-6: EDPB 01/2022 on access not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-7 | Learning gap G-7: no privacy-law course read. | design\PRIVACY.md:357 | data/design gap | open | not stated | P09 / build planner |
| PRV-LG-8 | Learning gap G-8: US monitoring statutes not read. | design\PRIVACY.md:357 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| PRV-LG-9 | Learning gap G-9: Apple Core Location docs not read. | design\PRIVACY.md:357 | data/design gap | open | not stated | P09 / build planner |
| PRV-LG-10 | Learning gap G-10: Google's Jan 2027 preview and the Device and Network Abuse policy not read. | design\PRIVACY.md:357 | third-party dependency | open | not stated | P09 ADRs |
| F-1 | Whether foreground-service location in the shift window, and the compaction ratio, meet battery and storage targets on drivers' own Android phones. | design\PRIVACY.md:360 | device evidence | open | build and field test (UR-9 drops compaction; the battery and storage targets remain) | build (Phase 4) device tests, then field test |
| F-2 | False rejects of on-device face matching (lockouts reported by nearly half of 150 surveyed drivers). | design\PRIVACY.md:361 | device evidence | open | field test | build (Phase 4) device tests, then field test |

### 9. Review P11-ledger-gap-review.md (P01 port ledger and P06 gap scan)

Status `closed (repair re-read)` is the review's own record (section 4, lines 99-110); `closed (review: no defect)` marks a listed item the review calls consistent.

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| P11-B-1 | P01 restated A7 as "no third-party cloud API by default" and kept Sentry, Meta WhatsApp Cloud API, SMTP relay and Cloudflare Tunnel as optional seams (breaking, CONFIRMED). | reviews\P11-ledger-gap-review.md:24 | third-party dependency | closed (repair re-read) | repaired; re-read at lines 103-108 | — (closed) |
| P11-NB-1 | The ledger's do-not-port list omits EI L741 (B5.2) and L712, L721, L800, L802 items handled in rows but not in the list; nothing dropped. | reviews\P11-ledger-gap-review.md:32 | data/design gap | open | not stated | P09 / build planner |
| P11-NB-2 | S5-23/DNP-31/B5.4 drop EMS's online-only close rule with a reason that does not say the evidence-gaps report is the compensating control. | reviews\P11-ledger-gap-review.md:33 | data/design gap | open | P25 (see P11-R-3) | P09 / build planner |
| P11-NB-3 | S4-26 (replace OSM public tiles) is marked `do not port`; meaning right, verdict word odd. | reviews\P11-ledger-gap-review.md:34 | other | open | not stated | P09 / build planner |
| P11-NB-4 | B4.5 EI verdict CHANGES but ledger says `do not port` with the same device-pairing rule; same outcome. | reviews\P11-ledger-gap-review.md:35 | other | open | not stated | P09 / build planner |
| P11-NB-5 | RK-02 is `port as is` while its reason says the loss-framing rule is overridden by A8. | reviews\P11-ledger-gap-review.md:36 | other | open | not stated | P09 / build planner |
| P11-NB-6 | The "Depends on" and "Owner" columns use X1/X2 and `—` beyond the brief's vocabulary; harmless. | reviews\P11-ledger-gap-review.md:37 | other | open | not stated | P09 / build planner |
| P11-NB-7 | Counts: section 11 holds 20 rows, not the brief's 19; the ledger states this correctly. | reviews\P11-ledger-gap-review.md:38 | other | closed (review: no defect) | none needed | — (closed) |
| P11-NB-8 | B1.11 and C-02 rework EI's labour-law check into an open legal risk as A8 says; consistent. | reviews\P11-ledger-gap-review.md:39 | legal | closed (review: no defect) | none needed | — (closed) |
| P11-NB-9 | C-03 / B5.7 put face recognition in scope against EI L746 as A9 requires; consistent. | reviews\P11-ledger-gap-review.md:40 | other | closed (review: no defect) | none needed | — (closed) |
| P11-R-1 | B5.6 carries voice remarks like "stuck in traffic"; a voice note explaining a late arrival would be a driver explanation inside the app, which A8 rules out (moderate, UNVERIFIABLE). | reviews\P11-ledger-gap-review.md:44 | assumption on an answer | open | P25 stating voice notes are never attached to or shown as an answer to a flag | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| P11-R-2 | FCM is `do not port` while A7 leaves push to a shown trade-off; no contradiction now (moderate). | reviews\P11-ledger-gap-review.md:45 | third-party dependency | open | ADR-005 (architecture) showing the trade-off before the verdict is final | P09 ADRs |
| P11-R-3 | If offline close is kept, the evidence-gaps report must stay the backstop (low). | reviews\P11-ledger-gap-review.md:46 | data/design gap | open | P25 | P09 / build planner |
| P11-L7-1 | Ledger section 7 risk carried as written: deduction law. | reviews\P11-ledger-gap-review.md:47 | legal | open | not stated | legal review before launch (orchestrator to the user) |
| P11-L7-2 | Ledger section 7 risk carried as written: Play battery-exemption policy. | reviews\P11-ledger-gap-review.md:47 | third-party dependency | open | not stated | P09 ADRs |
| P11-L7-3 | Ledger section 7 risk carried as written: face false-rejects and consent law. | reviews\P11-ledger-gap-review.md:47 | device evidence | open | not stated | build (Phase 4) device tests, then field test |
| P11-L7-4 | Ledger section 7 risk carried as written: 12-hour sampler battery. | reviews\P11-ledger-gap-review.md:47 | device evidence | open | not stated | build (Phase 4) device tests, then field test |
| P11-L7-5 | Ledger section 7 risk carried as written: money licensing. | reviews\P11-ledger-gap-review.md:47 | legal | open | not stated (UR-2 limits R1 to recording) | legal review before launch (orchestrator to the user) |
| P06-NB-1 | "Already in EI?" mislabels: G-45 says "no" but EI B8.15 holds the rule; G-36 / core/security.py "no named match" but EI B8.7 names `compare_secret`; duplicates, not drops. | reviews\P11-ledger-gap-review.md:71 | data/design gap | open | not stated | P09 / build planner |
| P06-NB-2 | G-03 is `do not port` with release `R1` and owner P26 (vocabulary gives `—`). | reviews\P11-ledger-gap-review.md:72 | data/design gap | open | not stated | P09 / build planner |
| P06-NB-3 | G-26 to G-28 re-open the export that EI judged not applicable as `port with changes, later`; EI and P06 disagree and P08 should see it. | reviews\P11-ledger-gap-review.md:73 | data/design gap | open | P08 to note the disagreement | P09 / build planner |
| P06-NB-4 | G-46 marks push-token pruning `not applicable` while A7 leaves push to a trade-off; consistent. | reviews\P11-ledger-gap-review.md:74 | other | closed (review: no defect) | none needed | — (closed) |
| P06-NB-5 | G-06 records the EI B1.11 / A8 conflict and the legal risk; consistent. | reviews\P11-ledger-gap-review.md:75 | legal | closed (review: no defect) | none needed | — (closed) |
| P06-NB-6 | G-52 and section 3.8 state EMS has no payroll engine, settlement run, real rail or custody rule; the scan's most important finding for P26. | reviews\P11-ledger-gap-review.md:76 | other | closed (review: no defect) | none needed | — (closed) |
| P06-R-4 | The EMS money and payroll inputs were not read in full (attendance service, schemas, router, repository, jobs service 364-3011, migrations 0007 and 0008); no dropped rule shown, UNVERIFIABLE (high, P26 area). | reviews\P11-ledger-gap-review.md:80 | data/design gap | open | a reading pass over the unread money ranges before P26's design concludes (P26 appendix D section 5 records its own pass) | P09 / build planner |
| P06-R-5 | Inputs 2-4 of the gap scan are also partly unread (RUNBOOK sections, SOLUTION-ARCHITECT-GUIDE parts, large screens, test bodies, several repository/schema bodies) (moderate). | reviews\P11-ledger-gap-review.md:81 | data/design gap | open | the same kind of reading pass; owner P08 when it merges or the orchestrator's call | P09 / build planner |
| P06-R-6 | Coverage of the two clients' feature folders in the sweep was not verified (low). | reviews\P11-ledger-gap-review.md:82 | data/design gap | open | one directory listing of the two `features` folders compared with the sweep rows | P09 / build planner |
| P06-D-1..6 | The scan's own appendix D (D-1 to D-6) is carried as written; its text was not enumerated in the review. | reviews\P11-ledger-gap-review.md:83 | other | open | not stated | P09 / build planner |

### 10. Review P12-design-review-all.md (the eight design papers)

Status `closed (repair re-read)` is the review's own verdict at lines 150-163.

| Ref | Risk or assumption (one sentence) | Source (path:line) | Kind | Status | What would settle it | Settling phase |
|---|---|---|---|---|---|---|
| P12-COMMON | Seven papers listed owned ledger rows as undecided instead of deciding them; undecided rows are in no appendix A, so P08 must decide them. | reviews\P12-design-review-all.md:24 | data/design gap | closed by UR-11 | (P08 decides every needs-a-decision row; D-01..D-21) | — (closed) |
| B-LOC-1 | The R1 positioning and geofencing recommendation used a Google cloud location service without the A7 trade-off (breaking). | reviews\P12-design-review-all.md:28 | third-party dependency | closed by UR-1 | (re-read CLOSED, line 152) | — (closed) |
| P12-LOC-L1 | OBJ-3 (no background location, no restart after an OEM kill) conflicts with PRIVACY's background-location declaration. | reviews\P12-design-review-all.md:34 | device evidence | closed by UR-9 | (background and high-accuracy location allowed) | — (closed) |
| P12-LOC-L2 | AS-5 "present, not at place" is a fourth day verdict the decisions did not make. | reviews\P12-design-review-all.md:34 | data/design gap | open | D-21 carries it as an open risk to the build | P09 / build planner |
| P12-LOC-L3 | R-18: map-only EI lines (L315, L320, L684, L721) unverified. | reviews\P12-design-review-all.md:34 | data/design gap | open | read by range | P09 / build planner |
| B-INT-1 | EMS's mock-location flag was dropped for every device below L-hardware (breaking). | reviews\P12-design-review-all.md:38 | data/design gap | closed (repair re-read) | line 153: INT-33 grades it on every level | — (closed) |
| P12-INT-L1 | INTEGRITY D-1 (fetching the android.googleapis.com root and revocation files) is a Google endpoint and needs the same A7 ruling as B-LOC-1. | reviews\P12-design-review-all.md:44 | third-party dependency | open | the user's ruling on the fetch (overrides INT-03 interim rule: user question U-2); UR-1 covers Google Maps only | P09 ADRs |
| P12-INT-L2 | D-6's reading of "attestation failure at shift start" should be fixed in INT-12's text or every L-none driver gets a hard flag each shift. | reviews\P12-design-review-all.md:44 | data/design gap | closed by D-19 | (adopted into INT-12's acceptance) | — (closed) |
| B-FUEL-1 | R1 port-ledger rows owned by P23 were left undecided (breaking). | reviews\P12-design-review-all.md:48 | data/design gap | closed (repair re-read) | line 154: each row decided; D-05, D-06, D-07 | — (closed) |
| P12-FUEL-L1 | FUEL-018's "official notified price" is inferred (traced to SF only). | reviews\P12-design-review-all.md:54 | data/design gap | open | not stated | P09 / build planner |
| P12-FUEL-L2 | Section 4 of the fuel paper makes no proposal. | reviews\P12-design-review-all.md:54 | other | open | not stated | P09 / build planner |
| P12-FUEL-L3 | The consumption-noise band and the pump short-fuelling allowance are field-test parameters. | reviews\P12-design-review-all.md:54 | device evidence | open | field test (carried in the fuel appendix D) | build (Phase 4) device tests, then field test |
| B-FACE-1 | The R1 selfie-evidence rows owned by P24 were left undecided (breaking). | reviews\P12-design-review-all.md:58 | data/design gap | closed (repair re-read) | line 155: S3-04 is R1, others later; D-08 | — (closed) |
| P12-FACE-L1 | FACE-10 narrows A8 (a face flag never prompts a deduction) while INTEGRITY treats the same narrowing as a proposal (P-INT-1); the two papers disagree. | reviews\P12-design-review-all.md:64 | assumption on an answer | closed by UR-10 | (every flag reaches the employer with confirm; P-INT-1 rejected) | — (closed) |
| P12-FACE-L2 | PRIVACY RL8 names a different fallback ("the employer reviews the selfie") from FACE-09 ("manual presence confirmation"). | reviews\P12-design-review-all.md:64 | data/design gap | closed by D-10 | (one rule: FACE-09 manual presence check) | — (closed) |
| B-WF-1 | An R1 port-as-is row owned by P25 (B3.9 pending review and merge pointers) was not traced (breaking). | reviews\P12-design-review-all.md:68 | data/design gap | closed (repair re-read) | line 156: WF-39 added | — (closed) |
| P12-WF-L1 | WF-33 gives every flag a confirm-deduction prompt, including flags about the employer's own demands (`short_rest`, `no_rest_day`, `over_weekly`), which are "shown to both sides"; internally inconsistent. | reviews\P12-design-review-all.md:74 | data/design gap | open | not stated (UR-10 sends every flag to the employer but does not settle employer-demand flags) | P09 / build planner |
| P12-WF-L2 | B5.8 (port as is) is only partly met by WF-32 (the worker's own-media delete while open, frozen after close). | reviews\P12-design-review-all.md:74 | data/design gap | open | not stated | P09 / build planner |
| P12-WF-L3 | B7.6 month grid is a named consumer only (X1), judged acceptable. | reviews\P12-design-review-all.md:74 | other | open | not stated | P09 / build planner |
| P12-WF-L4 | Spot-checks of `m`-marked EI/ML lines and the offline-close reversal found them consistent with their sources. | reviews\P12-design-review-all.md:74 | other | closed (review: no defect) | none needed | — (closed) |
| B-PAY-1 | The hash-chained money ledger (R1, owner P26) was dropped (breaking). | reviews\P12-design-review-all.md:78 | data/design gap | closed (repair re-read) | line 157: PAY-026 to PAY-028 R1; anchor PAY-029 decided by D-03 | — (closed) |
| B-PAY-2 | Daily-wage auto-accrual (R1, port as is) was dropped (breaking). | reviews\P12-design-review-all.md:84 | data/design gap | closed (repair re-read) | line 158: PAY-030 later; D-04 | — (closed) |
| P12-PAY-L1 | D6's small wallet server is "the one server exception to A7" and should be shown to the user as the A7 trade-off (carried to P09). | reviews\P12-design-review-all.md:90 | third-party dependency | closed by UR-2 | (the wallet-server part leaves R1) | — (closed) |
| P12-PAY-L2 | Caveat C-1 (weekly vs monthly default) is the learner's call. | reviews\P12-design-review-all.md:90 | assumption on an answer | open | the orchestrator or learner's reading | P09 (build to the stated assumption); the orchestrator if it proves wrong |
| P12-PAY-L3 | P-1 (record-only wallet book) correctly stays a proposal. | reviews\P12-design-review-all.md:90 | assumption on an answer | closed by UR-2 | (P-1 accepted) | — (closed) |
| B-RWD-1 | The notification design contradicted a ported rule, "never a warning" (breaking). | reviews\P12-design-review-all.md:94 | data/design gap | closed (repair re-read) | line 159: the two notices removed; D-12 | — (closed) |
| B-RWD-2 | R1 rows owned by P27 (daily earnings feedback, B1.1 rolling window, B1.8) were left undecided (breaking). | reviews\P12-design-review-all.md:100 | data/design gap | closed (repair re-read) | line 160: RWD-20 to RWD-24; D-11 | — (closed) |
| P12-RWD-L1 | Moving the league to later is allowed but the product statement names competition, so the user should see it (PR-1). | reviews\P12-design-review-all.md:105 | assumption on an answer | closed by UR-6 | (league not in R1; room kept in the architecture) | — (closed) |
| P12-RWD-L2 | AD-09: whether a cohort list of pseudonymous handles counts as external sharing is not defined in the source (UNVERIFIABLE). | reviews\P12-design-review-all.md:105 | legal | closed by UR-6 | (league not in R1; deferred, not resolved) | — (closed) |
| B-PRV-1 | R1 port rows owned by P28 (B3.5 ordering guard, B3.11, B4.2) were left undecided (breaking). | reviews\P12-design-review-all.md:109 | data/design gap | closed (repair re-read) | line 161: PRV-029 R1, PRV-030/031 later; D-14, D-15 | — (closed) |
| P12-PRV-L1 | S3-21 "No locate now" is left open for on-duty time (O-4) although LOCATION MOV-002 says no such function exists. | reviews\P12-design-review-all.md:116 | data/design gap | closed by D-17 | (no "locate now") | — (closed) |
| P12-PRV-L2 | O-9: RL10's 90-day read limit against the 2-year deduction record is a real tension inside A10 and A8. | reviews\P12-design-review-all.md:116 | data/design gap | closed by UR-8 | (location stays readable on the archive server) | — (closed) |
| P12-OR-1 | High: which flags may reach A8's "confirm to deduct" prompt differs by paper (WF-33 every flag, FACE-10 never alone, FUEL information-only until a baseline, INTEGRITY P-INT-1 proposal). | reviews\P12-design-review-all.md:120 | assumption on an answer | closed by UR-10 | (every flag reaches the employer; pay cut only on confirm) | — (closed) |
| P12-OR-2 | High: location retention and compaction (PRIVACY compacts, INTEGRITY chains every fix for 90 days, LOCATION keeps pings 90 days) break chain tamper evidence; location evidence unreadable at 90 days vs the 2-year deduction record. | reviews\P12-design-review-all.md:121 | data/design gap | closed by UR-9 | (raw signed fixes kept, no compaction; UR-8 archive keeps them readable) | — (closed) |
| P12-OR-3 | Background location and coarse location: PRIVACY declares background location and asks coarse first; LOCATION needs HIGH accuracy and no background permission. | reviews\P12-design-review-all.md:122 | data/design gap | closed by UR-9 | (high accuracy and background location allowed) | — (closed) |
| P12-OR-4 | A7 and Google services: fused provider and GeofencingClient, attestation root/revocation fetch (INTEGRITY D-1), wallet server (PAY D6). | reviews\P12-design-review-all.md:123 | third-party dependency | open | the user's A7 ruling on the attestation fetch (UR-1 and UR-2 settle two of the three); P09 shows the trade-offs | P09 ADRs |
| P12-OR-5 | League in R1: REWARDS moves it to later; the product statement asks for competition. | reviews\P12-design-review-all.md:124 | assumption on an answer | closed by UR-6 | (league later, room kept) | — (closed) |
| P12-OR-6 | UNVERIFIABLE: every learning-record citation (H/LR/R numbers) and every `.harness\Pnn-STATE.md` line was not read. | reviews\P12-design-review-all.md:125 | data/design gap | open | a P08 spot-check if wanted | P09 / build planner |
| P12-RR-1 | Seen, not judged: with S6-05 at later, the `no selfie` evidence flag the pay document carries has no R1 producer. | reviews\P12-design-review-all.md:166 | data/design gap | closed by D-08 | (FACE-21 computes the flag on the phone) | — (closed) |
| P12-RR-2 | Seen, not judged: B3.5's "plus family-member consent" clause is not carried and has none of the three PL L5 outcomes. | reviews\P12-design-review-all.md:167 | data/design gap | closed by D-16 | (later, with a reason) | — (closed) |
| P12-RR-3 | Seen, not judged: many rows moved to later are tagged "needs a decision: P08 or the user", leaving P08 a queue of decisions. | reviews\P12-design-review-all.md:168 | data/design gap | closed by UR-11 | (P08 decides each row; D-01..D-21) | — (closed) |
| P12-RR-4 | Seen, not judged: INTEGRITY D-1 was listed as needing the A7 ruling; whether the ruling covers the attestation fetch was not checked. | reviews\P12-design-review-all.md:169 | third-party dependency | open | the user's ruling (see P12-INT-L1) | P09 ADRs |

### Counts

"Closed by ruling" counts rows whose Status names a UR or D ruling; "closed otherwise" counts rows the source itself records as closed (repair re-read, paper, or review: no defect). The `P06-D-1..6` row stands for six items the review did not enumerate.

| Source | Total | Open | Closed by ruling | Closed otherwise |
|---|---|---|---|---|---|
| 1. LOCATION-PRESENCE | 33 | 30 | 3 | 0 |
| 2. INTEGRITY | 19 | 18 | 1 | 0 |
| 3. FUEL-MILEAGE | 34 | 26 | 8 | 0 |
| 4. FACE-CHECKS | 31 | 23 | 7 | 1 |
| 5. WORKFLOW | 27 | 27 | 0 | 0 |
| 6. PAY-LEDGER | 18 | 13 | 5 | 0 |
| 7. REWARDS | 29 | 21 | 8 | 0 |
| 8. PRIVACY | 33 | 25 | 8 | 0 |
| 9. Review P11 | 28 | 21 | 0 | 7 |
| 10. Review P12 | 42 | 13 | 19 | 10 |
| All | 294 | 217 | 59 | 18 |

DONE 2026-12-05 17:18

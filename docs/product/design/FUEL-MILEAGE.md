# Fuel and mileage: design paper (phone only)

Deliverable of brief P23 step 2 (`archive\docs\plan\briefs\P23-step2.md`). Machinery only (X1): no screen is designed; screens are named only as consumers.

**Who wrote what.** The design decisions D1-D11, the requirements FUEL-001 to FUEL-022 and the learner's open risks are those of learner session P23 (session 8ef178d7, kind analyse), fixed in its decision record `archive\.harness\P23-STATE.md` (SF). This paper was written by a successor session that has no learned state of its own. It changes no decision and adds none. What the successor added is (a) the trace of every choice to the EMS feature inventory, the market landscape and the EMS port ledger (the learner left that for the successor: SF L149 "R-SRC"), and (b) the points where those sources go beyond, or differ from, the decision record. Those points are listed in §5 for the orchestrator. They are not decided here.

**Abbreviations and evidence marks.**
- SF = `archive\.harness\P23-STATE.md`; LR = `docs\learning\P23-learning-record.md`, where `H#` is an item of LR §3 "What I now hold" and `[#]` is a resource of LR §2.
- EI = `archive\docs\scout\ems-feature-inventory.md`; ML = `docs\research\market-landscape.md`; PL = `docs\product\EMS-PORT-LEDGER.md`; GS = `docs\product\EMS-GAP-SCAN.md`; TL = `docs\plan\product-timeline.md`.
- A1-A12 and X1-X3 are the user's answers and rules (TL L75-93). They outrank this paper.
- Marks: **web** = read from a public page in the learner's run (LR L7-15); **verified** = a source line this successor read in this run; **inferred** = reasoning, not a source statement; **vendor** = a vendor's self-reported figure.

## 1. The problem

The product statement asks for "fuel-spend calculation with anti-spoofing so fuel and mileage cannot be lied about" (TL L17, verified). The answers fix the constraints:
- the driver's own phone only (A3);
- no device in the car now, with room for one later (A4);
- the app holds and pays money (A5);
- no driver explanation inside the app: the app flags with the evidence, the employer confirms a deduction, and the driver is notified with all the evidence (A8);
- data on the phones, no third-party cloud APIs (A7);
- fuel records kept 2 years and location trails 90 days (A10).

EMS has no fuel accounting. It has only a running cost per kilometre: `route_fuel_paisa = round(distance_km × rate_paisa_per_km)` (EI L303, verified). EI itself says "Add an odometer cross-check and fuel-efficiency (km/L) logic. The EMS logic is a running-cost per km estimate, not fuel accounting" (EI L323, verified).

Household drivers in Pakistan mostly pay cash or use bank cards with no telematics feed. So the fleet method of matching a card to a vehicle's location has to be rebuilt on the phone (ML L123, L396, verified). The market landscape names this as an open gap: "Nobody documents gauge-photo-before/after, in-app receipt capture bound to a station geofence, or tank-capacity checks as a combined phone-only workflow" (ML L396, verified).

## 2. The design

### D1. Distance truth: the photographed odometer first, phone GPS as the cross-check

- **Odometer distance.** For fuel reconciliation, the distance over an interval is the difference of two odometer readings. Each reading is a photo of the employer's car odometer, taken in the app at every fuel event and at each shift start and end (SF L9-10).
- **GPS distance.** Phone-GPS distance over the same interval is a second, independent figure, compared with the first.
- **What the comparison detects.**
  - The odometer advances while the phone shows no movement: "car used without the driver's phone".
  - The odometer distance is below the GPS distance: "odometer tampering" (SF L12).
- **Rejected:**
  - GPS-only distance. The phone is the driver's own (A3) and can be left behind, switched off or spoofed. Summed fixes under-count on curves and sparse sampling, and over-count from jitter (H7; [12], [10]; web).
  - Rated economy × GPS distance. Rated figures do not predict a driver's mileage (H3; [2]; web).
- **Why.** Wheel-count distance carries only calibration error, while GPS carries geometry error, and the practitioner design ranks wheel sources above GPS (H10; [12]; web). Fleets run the same odometer-vs-GPS check at ±2% (H13; [16]; vendor). That threshold is not adopted as is (see D6).
- **Trace.**
  - EI's need row asks for an "Odometer photo at start/end of day and at each fill-up ... and GPS-distance vs odometer-delta reconciliation with a tolerance flag" (EI L592, verified). PL S11-02 makes this "new for My Driver", R1, owned by P23 (PL L356, verified).
  - The market's best-found pattern is the same check in Fleetio's style (ML L133, L379, verified).

### D2. Phone distance in R1: a filtered trace on the phone; map matching later

- **R1.** The Rust core computes trip distance on the phone. It keeps a fix only if it passes these gates (SF L15-19):
  - the accuracy radius is under a gate;
  - fixes are ordered by elapsed-realtime, not the wall clock;
  - the car is treated as stationary when Doppler speed says so, so jitter while parked adds no distance;
  - the mock-location flag is recorded.
- **Output.** A distance with an uncertainty band, plus its coverage, meaning the share of the interval with valid fixes (H7; [10], [12]; web).
- **Later.** An HMM/Viterbi map matcher in the core, over offline road data, once the offline-maps design provides the road graph (H8; [8], [9]; web). No third-party routing API (A7).
- **Rejected:**
  - A server-side OSRM or Valhalla match. A7 rules out third-party cloud and big servers.
  - An on-phone matcher in R1. It needs a road graph on the phone, which depends on another domain, and it fixes geometry, not the main lie (the phone left behind).
- **Why.** In D1 the GPS figure is only a cross-check with a tolerance, so a band is enough. Matching quality holds up to about 50 m of noise (H9; [11]; web). Sampling should be every 1-10 s (H8; [8]; web), which costs battery on the driver's own phone. That cost is a field-test risk (Appendix D).
- **Trace.**
  - EMS's path-sum has the same aim, with fixed constants (EI L288-296, verified):
    - an accuracy ceiling of 50 m;
    - at least 5 trusted samples;
    - segments under 10 m skipped (parked jitter);
    - segments implying more than 35 m/s skipped ("teleport");
    - a straight line × 1.35 circuity fallback.
  - PL gives these rows to P23 as "port as is" or "port with changes" (PL L92, L175-179, L238-239, L385; verified). The decision record neither adopts nor rejects the EMS constants: §5 item 1.
  - EI's own port verdict asks that the sampler run "for the whole duty or trip, not 4 hours" (EI L322, verified). That is consistent with D2 and is not decided in SF.

### D3. Consumption baseline: per vehicle, learned from full-to-full intervals, stratified

- **The baseline.** Each car's expected consumption is learned from its own full-to-full fill intervals, using the median and MAD, not the mean and SD (SF L26). It is shown in km/L, the unit used in Pakistan, and held as L/100 km internally. That the unit is km/L in Pakistan is inferred: no read source states it.
- **Strata.** The baseline is split by the interval's driving mix and season (SF L27-29):
  - urban share, from the phone trace: stops per km, idle minutes, speed profile;
  - hot or cold month, as a proxy for A/C use.
- **Before enough intervals exist.** The prior is the rated figure, degraded to a real-world estimate, with a wide band (SF L30).
- **Rejected:**
  - The rated or label figure as the expectation: labels are lab figures (H1-H3; [1], [5], [6]; web).
  - Mean and SD limits: the SD is inflated by the very outliers sought (H15; [17]; web).
- **Why.**
  - The same car easily varies ±20-40% with traffic, A/C, load and driver (H5, H6; [2]; web). A/C costs 5-25%, and over 25% in heat on short trips.
  - Below about 750 m between stops, mass and braking dominate consumption (H4; [7]; web).
  - Pakistan's hot season makes A/C the largest single modifier (SF L32; [2]; web). Applying that to Pakistan is inferred.
- **Trace.**
  - EI asks for a "Vehicle profile, a rolling km/L baseline, and anomaly flags. This is the core of fuel anti-fraud" (EI L593, verified). PL S11-03 makes it R1, owned by P23 (PL L357, verified).
  - The market's estimate of consumption noise is "perhaps ±15–25%", marked UNVERIFIED (ML L134, verified). It is narrower than the learner's ±20-40% (H6), which comes from the official fueleconomy.gov figures.

### D4. Fuel event: captured in the app as evidence

- **What the driver records** at each fill, with the in-app camera only and no gallery import (SF L35-39):
  - a photo of the pump display (litres and amount), and of the receipt if one is issued;
  - a photo of the odometer;
  - a full / not-full flag;
  - typed litres, amount and fuel type.
- **What the core adds** (SF L40):
  - an elapsed-realtime stamp and the location;
  - the fix accuracy and the mock flag;
  - a hash of each photo, taken at capture.

  It then appends the event to the hash-chained local log, which syncs to the employer's phone (A7, A10).
- **Rejected:**
  - Fuel cards. They are not the household model in Pakistan and need third-party processors (A7). Inferred; the market agrees that household drivers mostly pay cash (ML L123, verified).
  - Receipt-only evidence, because receipts are often not issued (an open risk).
  - On-device OCR in R1. It comes later; in R1 the employer sees the photos as evidence.
- **Why.**
  - The core control is to check receipts against the vehicle's specification (H13, H14; [14], [16]; vendor).
  - Checking the location at the timestamp against the station is a standard check (H11, H13; [13], [16]; vendor).
- **Trace.**
  - EI L591 asks for a "Fuel purchase log with receipt photo, pump/station geofence check at time of purchase, amount vs. expected consumption" (verified). EI L404 records that EMS had "No receipt OCR, fuel-pump photo checks or odometer photos" (verified).
  - The market's M6 is the same capture: "in-app camera receipt and odometer photo bound to GPS fix, time and a fuel-station geofence; gallery images rejected" (ML L418, verified).
  - EMS's evidence machinery is "verify by bytes, not client claims" (EI L740, verified; PL B5.1 R1 for P23, PL L476). Hashing at capture (D4) is in the same line, but the decision record does not take up byte verification by name: §5 item 6.

### D5. Fuel gap: computed only between full fills, conservatively, in litres and money

- **Formula.** Gap over an interval between two full fills = litres bought − distance (D1) / upper band of expected km/L (D3) (SF L45).
  - The full-to-full method removes tank-level change, the main noise term (H17; inferred, as LR L61 states).
  - Partial fills are summed into the enclosing full-to-full interval (SF L46).
- **Amount put to the employer.** Only the excess beyond the upper tolerance bound, priced at the litres' own purchase price, never the excess over the median (SF L47).
- **Rejected:**
  - Per-fill consumption: too noisy because of partial fills (H17).
  - A gap against the median: it turns normal variation into deductions. Under A8 a false positive becomes a pay deduction, so specificity comes first (SF L48).
- **Why.** H6, H15-H17; [17] (web).
- **Trace.**
  - EMS's rule for driver-claimed amounts maps here: flag beyond a tolerance, escalate beyond a cap (EI L693, verified; PL B2.3 R1 for P23, PL L429).
  - The market warns that pump-side short-fuelling ("~5%") blurs the signal, and that "only sustained gaps over many fills are evidence" (ML L117, L134, verified). The decision record handles noise through the upper band; it names no pump allowance: §5 item 3.

### D6. Flags: deterministic rules plus statistics, each explaining itself

- **Rule flags, per event** (SF L52-60; H12, H13; [13]-[16]; vendor):
  - litres above tank capacity;
  - two fills within a short window that together near the tank capacity;
  - an odometer reading that does not increase;
  - odometer distance vs GPS distance outside the combined band (D1, D2);
  - a fill location not at a fuel station, or a fix that is poor or mocked;
  - a fuel type that differs from the vehicle's;
  - a price per litre above the official notified price. That Pakistan sets regulated prices is inferred and outside the learning;
  - a fill outside the driver's shift.
- **Statistical flags** (SF L61-63; H15, H16; [17]; web):
  - a modified z-score on each full-to-full interval's km/L against the vehicle's stratum baseline, 0.6745·(x − median)/MAD, labelled above 3.5;
  - a tabular CUSUM on interval residuals, for slow, steady theft such as siphoning, with k at half the shift to detect and h at 4-5 σ.
- **Explanation.** Each flag states its rule, inputs and evidence in plain language (A8).
- **Rejected:**
  - Vendor thresholds as fixed constants (±2% odometer, 15% consumption, 2 h). They have no stated basis (H13; [16]). They become starting parameters, tuned in the field test.
  - Grubbs' test applied repeatedly, which masks outliers (H15).
  - Machine-learned scoring: it cannot be explained to the driver (A8), and the data it needs does not exist.
- **Why.** Cross-source checks catch what card or receipt data alone cannot (H14; vendor).
- **Trace.**
  - The market's fraud patterns match the rules one for one (ML L115-120, verified):
    - fake receipts;
    - collusion at the pump;
    - siphoning and jerrycans ("A fill larger than free tank space signals ... fuel going into a container", ML L118);
    - odometer tampering;
    - route padding.
  - Fleetio's meter validation "rejects readings lower than the previous or statistically too high" (ML L126, verified).
  - Samsara's location match is ±100 m / ±10 min (ML L123, from a search summary, so not adopted).
  - Gap-scan row G-43 adds an implausible-zero check: auto fuel resolving under 1 km prompts manual entry (GS L83, verified). It is not in the decision record: §5 item 7.

### D7. Calibration period: no deduction prompts until the baseline exists

- **Information only.** Until a vehicle has at least about 5 full-to-full intervals in a stratum, statistical flags are shown as information only (SF L69).
- **Still prompted.** Rule flags with hard evidence still prompt (SF L70):
  - over tank capacity;
  - phone-vs-odometer mismatch;
  - an odometer going backwards.
- **Rejected:** deduction prompts from the prior alone.
- **Why.** Control limits need a representative in-control base (about 25 points for a Shewhart chart). Limits estimated from little data misbehave (H16; [17]; web).
- **Effect on A8.** No answer changes. A8's flag-with-evidence still holds; only the prompt type depends on how strong the evidence is (SF L72).

### D8. The employer prompt and the driver notice: an evidence bundle, no driver input (A8)

- **The bundle.** A gap or flag produces an immutable evidence bundle (SF L75-80). It holds:
  - the interval, the readings and the photos, with their capture hashes;
  - the trace summary with its coverage;
  - the baseline, band and stratum;
  - the arithmetic, the flags and their rule text;
  - the amount.
- **The prompt.** The employer is prompted: "this happened; confirm to deduct their pay?".
- **On confirmation** (SF L81):
  - a deduction entry goes to the pay ledger, which the pay domain owns (A5);
  - the same bundle, with a full explanation, goes to the driver.

  There is no driver explanation inside the app (A8).
- **Trace.**
  - EMS's money-integrity rule fits the bundle: "Each fuel claim, cash hand-over or bonus has one writer, can be replayed safely, and is frozen once approved" (EI L63, verified).
  - Rates are "snapshotted on the document, so config edits never reprice history", and B3.2 asks for "Snapshot fuel price, per-km rate and km/L baseline onto each trip or fill" (EI L706, verified; PL L442 R1 for P23). D8's bundle carries the baseline and band it used, so it meets that rule for the baseline (inferred from SF L78).
  - The ledger for the deduction is EMS's append-only staff ledger, where "a fuel advance is an `advance`" (EI L59, L570, verified). Its design belongs to the pay domain (P26).

### D9. Anti-lying controls beyond the driver's capture

These are the controls (SF L85-90):
- **Spot checks.** The employer app can photograph the odometer at any time. This gives an independent reading and breaks a falsification chain that only the driver controls.
- **Monotonic readings.** Odometer readings must never go down.
- **Photo binding.** The plate or dashboard is captured with the first odometer photo of each shift, to bind the photo to the car. On-device image consistency checks come later.
- **Recorded gaps.** Mock location and gaps in fix coverage are recorded as evidence, never silently dropped.
- **Replicated log.** A hash-chained, append-only log is replicated to the employer's phone. Device-integrity measures come from the integrity domain (A7: Play Integrity only if skipping it costs more).

**Rejected:** trusting typed values alone.

**Why.**
- Odometer falsification and "mileage creeping" are the most common frauds (H12; [14]; vendor).
- Location at the timestamp is the main sign of fuelling a personal vehicle (H13; [16]; vendor).

**Trace.**
- The market sees no documented household odometer rollback. It judges that "the likelier risk is a fake or altered odometer photo" (ML L119, verified, UNVERIFIED in the source). This matches SF's open risk on photo binding.
- The hash chain is EMS's ranked-1 port (EI L59, verified).

### D10. Storage: compact, on the phones (A7, A10)

- **Records.** Fuel events and interval results are small structured records, kept 2 years (SF L95).
- **Photos.** Photos are downscaled, kept on the employer's phone for 2 years, and dropped from the driver's phone after sync.
- **Traces.** Raw traces are kept 90 days. Per-interval distance, coverage and stratum features are kept 2 years, so a gap can still be recomputed after the trail expires (SF L96).
- **Why.** A10. The photos are the storage cost.

### D11. Room for hardware later (A4)

- **Source interfaces.** The core defines two source interfaces, each with a fixed priority (SF L100):
  - distance: OBD odometer > photographed odometer > GPS;
  - fuel: OBD fuel rate or level > photo plus fill flag.
- **What an OBD-II dongle would supply later** (SF L101-105; H18; [18]; web):
  - odometer (PID 0xA6), on model year 2019 and later only;
  - fuel rate (0x5E) where supported;
  - fuel level (0x2F);
  - speed.
- **Rejected:** designing for a dongle now (A4).
- **Why.** OBD support varies and EVs need not support it, so photo capture stays as the fallback (H18, H19; [18], [19]; web).
- **Trace.**
  - EI ranks device principals and webhook ingest (B3.16) as the integration shape for "a hardware GPS tracker, an OBD-II dongle or a fuel-card feed" (EI L69, L720, verified).
  - The market: "Support varies by car: a 2018 VW Passat advertised 0xA6 but returned nothing"; whether South Asian and Gulf-market cars comply is UNVERIFIED; "A dongle the driver controls can be unplugged" (ML L125, L383, verified).
  - The open product question P-4 asks whether vehicle hardware is acceptable (`archive\docs\plan\work\replan\timeline-partD.md` L21, verified). A4 answers it for now.

## 3. From the learning

Learning-record numbers (LR §3 items H1-H19, LR §2 resources [1]-[19]) that each main choice rests on:

| Choice | Rests on |
|---|---|
| D1 odometer first, GPS cross-check | H3, H7, H10, H13; [2], [10], [12], [16] |
| D2 filtered trace in R1, map matching later | H7, H8, H9; [8], [9], [10], [11], [12] |
| D3 per-vehicle stratified robust baseline | H1-H6, H15; [1], [2], [5], [6], [7], [17] |
| D4 in-app fuel-event capture | H11, H13, H14; [13], [14], [16] |
| D5 full-to-full conservative gap | H6, H15, H16, H17; [17] |
| D6 rule and statistical flags | H12, H13, H14, H15, H16; [13]-[17] |
| D7 calibration period | H16; [17] |
| D8 evidence bundle | A8; D6 |
| D9 anti-lying controls | H12, H13; [14], [16] |
| D10 storage | A10 (no learning item) |
| D11 hardware room | H10, H18, H19; [18], [19] |

## 4. Proposals (X3)

The decision record names no improvement proposal. This paper therefore makes none: a proposal would be a design choice, and the successor has no learned state to make one from. The market-sourced ideas that the decision record does not take up are listed in §5 for the orchestrator, not proposed here.

## 5. Points the decision record does not settle (for the orchestrator)

Items 1, 2, 6 and 7 are the R1 port-ledger and gap-scan rows owned by P23. They are ruled per PL L5 (repair of review finding B-FUEL-1); no decision is added. Items 3-5, 8 and 9 are not decided in this paper: each is a mechanism a project source names for fuel, which SF neither adopts nor rejects.

1. **EMS path-sum rows** (PL L92, L175-179, L238-239, L385; EI L288-302):
   - Carried as R1 requirements on the ledger's own verdict, with no SF decision in conflict:
     - S1-21 → FUEL-023;
     - S4-09 and S6-08 → FUEL-024;
     - S12-06 → FUEL-025.
   - Moved to later with "needs a decision: P08 or the user" (Appendix D):
     - S4-10 → FUEL-030;
     - S4-11 and S6-09 → FUEL-031;
     - S4-12 → FUEL-032.
   - Mock fixes: they are not trusted samples, so they are excluded from distance (S4-09; EI L288), and they stay recorded as evidence (D9). FUEL-024 states both.
2. **EMS per-km running cost.** S4-13 (PL L179; EI L303) → FUEL-033, moved to later. It conflicts with D5, which prices a gap at the litres' own purchase price and uses no per-km rate.
3. **Pump short-fuelling allowance and a confidence rating.** The market reports pump short-fuelling of about 5% (ML L117, L134). It suggests "Fuel confidence rating instead of accusation ... show a range, not a verdict" (ML L430) and a difficulty-adjusted score (ML L429). D5's upper band is the only noise allowance in SF.
4. **Before/after fuel-gauge photo.** The market calls this "a cheap partial mitigation" for jerrycan filling, UNVERIFIED as practice (ML L135, L396). It is not in D4.
5. **Employer-added stations and OSM fuel coverage.** "OSM fuel coverage in Pakistani/Indian cities is uneven (UNVERIFIED), so let the employer add stations" (ML L131). FUEL-022 (later) takes station locations "learned or taken from offline map data"; R1's location rule (D6) has no stated station source.
6. **Byte verification, offline pending overlay, vehicle entity, media pipeline, derived tank model** (PL L346, L359, L433, L450, L476, L553):
   - Carried as R1:
     - S11-05 → FUEL-026;
     - B3.10 → FUEL-027;
     - B5.1 → FUEL-028;
     - B2.7 → FUEL-029.
   - Moved to later (Appendix D):
     - S10-33 → FUEL-034;
     - B9.8a → FUEL-035.
7. **Gap-scan rows G-42 and G-43** (GS L82-83) → FUEL-036 and FUEL-037, moved to later (Appendix D).
8. **Expense claims beyond fuel** (EI L609) and **detour detection** (EI L604, PL S11-14, later) are outside SF's scope.
9. **OCR engine (later).** ML records that ML Kit text recognition "covers Latin and Devanagari but not Arabic/Urdu script", so numbers would be parsed from Latin digits with a manual-entry fallback (ML L126, L380, L401). FUEL-020 names no engine.

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release | Source | Depends on |
|---|---|---|---|---|
| FUEL-001 | The Rust core records each fuel event with litres, amount, fuel type, full flag, an odometer photo and a pump-display photo (and a receipt photo when issued), captured with the in-app camera only and hashed at capture. | R1 | SF L35-40, L111; EI L591; ML L418 (verified) | A3, A4, A8 |
| FUEL-002 | Each fuel event carries an elapsed-realtime stamp, a location, its accuracy radius and the mock-location flag. | R1 | SF L40, L112; H7, [10] (web) | A7 |
| FUEL-003 | The core records an odometer photo reading at each shift start, shift end and fuel event, and refuses to accept as valid a reading lower than the previous one. | R1 | SF L10, L87, L113; EI L592, L743; ML L126, L133 (verified) | FUEL-004 |
| FUEL-004 | The vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard reference photos. | R1 | SF L114; EI L593, L714 (verified) | A4 |
| FUEL-005 | The core computes phone trip distance from fixes that pass an accuracy gate, a Doppler stationary gate and elapsed-realtime ordering, and reports it with an uncertainty band and a coverage share. | R1 | SF L15-20, L115; H7; [10], [12] (web) | A3, A7 |
| FUEL-006 | For each interval the core compares odometer distance with GPS distance and flags a mismatch outside the band as "phone not with car" or "odometer low". | R1 | SF L12, L116; EI L592 (verified) | FUEL-003, FUEL-005 |
| FUEL-007 | The core keeps a per-vehicle consumption baseline from full-to-full intervals (median, MAD), stratified by urban share and season, with the rated figure and a wide band as the prior. | R1 | SF L26-30, L117; H6, H15 (web); EI L593 (verified) | FUEL-004 |
| FUEL-008 | The core computes a fuel gap only between full fills, as the litres beyond the upper tolerance bound of expected consumption, in litres and in PKR at the litres' purchase price. | R1 | SF L45-47, L118; H17 (inferred) | FUEL-006, FUEL-007, A5 |
| FUEL-009 | The core raises the rule flags of D6: tank capacity, double fill, odometer not increasing, odometer-vs-GPS band, location not at a station or poor/mocked fix, fuel type, price above the notified price, and off-shift fill. | R1 | SF L52-60, L119; H12, H13 (vendor); ML L115-120 (verified) | FUEL-001-FUEL-006, FUEL-018 |
| FUEL-010 | The core raises statistical flags with a modified z-score per interval (label above 3.5) and a tabular CUSUM on residuals, with configurable parameters. | R1 | SF L61-63, L120; H15, H16, [17] (web) | FUEL-007 |
| FUEL-011 | Statistical flags are information only, with no deduction prompt, until a vehicle has about 5 full-to-full intervals in the stratum. | R1 | SF L69-71, L121; H16 (web) | FUEL-010 |
| FUEL-012 | Each flag produces an immutable evidence bundle with readings, photos and hashes, trace summary and coverage, baseline/band/stratum, arithmetic and rule text, in English and Urdu. | R1 | SF L75-80, L122; A1, A8 | FUEL-008-FUEL-010 |
| FUEL-013 | The employer receives a confirm-to-deduct prompt for a bundle, and a confirmation writes a deduction entry to the pay ledger. | R1 | SF L81, L123; A5, A8; EI L59, L63 (verified) | FUEL-012; pay domain (P26) |
| FUEL-014 | After confirmation the driver is notified with the full bundle, and the app offers the driver no input path on it. | R1 | SF L81, L124; A8 | FUEL-013 |
| FUEL-015 | The employer app (Android and iOS) can take an odometer spot-check photo at any time, recorded as an independent reading. | R1 | SF L86, L125; A2 | FUEL-003 |
| FUEL-016 | The fuel log is hash-chained and append-only and is replicated to the employer's phone. | R1 | SF L40, L90, L126; EI L59 (verified) | A7 |
| FUEL-017 | Fuel events and interval results are kept 2 years and raw traces 90 days; photos are downscaled, kept on the employer phone and dropped from the driver phone after sync. | R1 | SF L95-96, L127; A10 | FUEL-016 |
| FUEL-018 | The price check uses an official notified fuel-price list that the employer or an operator updates, with no third-party API. | R1 | SF L59, L128 (inferred) | A7 |
| FUEL-019 | The core map-matches traces on the phone (HMM/Viterbi) over offline road data. | later | SF L21, L129; H8, [8], [9] (web) | offline-maps design |
| FUEL-020 | The core reads the pump display, receipt and odometer by on-device OCR. | later | SF L41, L130; ML L380 (verified) | A1 |
| FUEL-021 | An OBD-II source adapter (odometer, fuel rate, level) plugs in behind the distance and fuel source interfaces. | later | SF L100-107, L131; H18, H19 (web); EI L720 (verified) | A4 |
| FUEL-022 | The location check takes station locations learned on the phone or from offline map data. | later | SF L132; ML L131 (verified) | FUEL-009 |
| FUEL-023 | The core computes trace distance in-house from haversine segments, with no routing or snap-to-road API. | R1 | PL L92 (S1-21, port as is; verified) | A7, FUEL-005 |
| FUEL-024 | The path-sum needs at least 5 trusted samples. It excludes from distance mock fixes and fixes with accuracy over 50 m (both still recorded as evidence, D9), segments under 10 m and segments implying over 35 m/s. | R1 | PL L175 (S4-09, port as is), PL L238 (S6-08); EI L288-291 (verified) | FUEL-005 |
| FUEL-025 | The trace sampler runs for the whole shift (trips for the whole duty, no 4-hour cap), and its distance feeds the odometer cross-check and the km/L logic. | R1 | PL L385 (S12-06, port with changes); EI L322-323 (verified) | FUEL-006, FUEL-007 |
| FUEL-026 | The core holds several vehicles per household, the assignment of a driver to a vehicle, and per-vehicle fences (parking spot); maintenance reminders and documents are later. | R1 | PL L359 (S11-05, new for My Driver); EI L595 (verified) | FUEL-004, A4 |
| FUEL-027 | The vehicle entity keeps its own odometer history, service history and fuel baseline. | R1 | PL L450 (B3.10, port with changes); EI L714 (verified) | FUEL-003, FUEL-007 |
| FUEL-028 | A photo counts as evidence only after its stored bytes are checked: a missing photo is refused, an oversized one is purged, and "store unavailable" is never taken as present. | R1 | PL L476 (B5.1, port as is); EI L740 (verified) | FUEL-001, FUEL-012 |
| FUEL-029 | A fuel entry logged offline is held as pending and counted in the balance until it syncs, and an identical pending entry raises a duplicate warning. The "syncing" badge is only a screen consumer (X1). | R1 | PL L433 (B2.7, port as is); EI L697 (verified) | A5, FUEL-001 |
| FUEL-030 | Leg ladder: breadcrumb sum if ≥ straight line, else straight line × 1.35, basis labelled. | later | PL L176 (S4-10); EI L293-296 (verified) | needs a decision: P08 or the user (Appendix D) |
| FUEL-031 | Origin fallbacks and origin sanity: fence centre for a missing or far depart punch; samples clipped to depart − 120 s / arrive + 120 s. | later | PL L177 (S4-11), PL L239 (S6-09); EI L297-301, L395 (verified) | needs a decision: P08 or the user (Appendix D) |
| FUEL-032 | Round trip: outbound + measured return, else outbound × 2; rounded once on the sum. | later | PL L178 (S4-12); EI L302 (verified) | needs a decision: P08 or the user (Appendix D) |
| FUEL-033 | Route fuel at a per-km rate, with the rate snapshotted onto each document. | later | PL L179 (S4-13); EI L303 (verified) | needs a decision: P08 or the user (Appendix D) |
| FUEL-034 | The media pipeline for receipt and odometer photos (EMS: any S3 store). | later | PL L346 (S10-33) | needs a decision: P08 or the user (Appendix D) |
| FUEL-035 | A fuel-tank model derived from fills and distance, flagging a negative tank and a stale count. | later | PL L553 (B9.8a); EI L815 (verified) | needs a decision: P08 or the user (Appendix D) |
| FUEL-036 | Completion-form rules: rupees to integer paisa at the boundary, rows need a name and price > 0, qty ≥ 1, empty fuel = auto, pre-fill from the record. | later | GS L82 (G-42) | needs a decision: P08 or the user (Appendix D) |
| FUEL-037 | Auto fuel resolving under 1 km prompts manual entry. | later | GS L83 (G-43) | needs a decision: P08 or the user (Appendix D) |

## Appendix B. Data

Retention follows D10 and A10. "Product server" is "none decided": SF puts data on the phones (A7) and names no server role. The sync path is the architecture's.

| Entity | Fields | Created by | Seen by | Retention suggested |
|---|---|---|---|---|
| Vehicle profile | id, tank capacity, fuel type, rated economy, plate/dashboard reference photos | employer | driver, employer | while the vehicle is in use, plus 2 years (inferred from A10) |
| Odometer reading | vehicle, reading, photo + hash, elapsed-realtime stamp, location, accuracy, mock flag, kind (shift start / shift end / fuel / employer spot check) | driver, or employer for a spot check | driver, employer | 2 years |
| Fuel event | vehicle, litres, amount, fuel type, full flag, pump/receipt/odometer photos + hashes, stamp, location, accuracy, mock flag, chain link | driver | driver, employer | 2 years; photos per D10 |
| Raw trace | fixes (position, accuracy, Doppler speed, elapsed-realtime, mock flag) | driver phone (core) | employer | 90 days |
| Interval result | vehicle, full-to-full bounds, odometer distance, GPS distance + band + coverage, litres, stratum features, gap in litres and PKR | core | employer; driver inside a confirmed bundle | 2 years |
| Baseline | vehicle, stratum, median, MAD, interval count, prior | core | employer | 2 years (inferred) |
| Flag | rule or statistic, inputs, evidence references, prompt type (info / prompt) | core | employer; driver inside a confirmed bundle | 2 years |
| Evidence bundle | interval, readings, photos and hashes, trace summary, baseline/band/stratum, arithmetic, rule text (English, Urdu), amount | core | employer; driver after confirmation | 2 years |
| Deduction entry | bundle reference, amount, confirmation time | employer confirmation into the pay ledger (pay domain) | driver, employer | per the pay domain |
| Fuel log chain | append-only entries with hash links | core | employer (replica) | 2 years |
| Fuel price list | fuel type, notified price, effective date | employer or an operator | driver, employer | 2 years (inferred: needed to recompute) |

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Location fixes | the phone's own location provider; core gates (D2) | none needed | without (D2, A7). Whether Android's fused provider counts as a cloud dependency is left to the architecture (inferred) |
| Distance accuracy beyond the band | on-phone HMM matcher over offline road data (FUEL-019, later) | hosted OSRM/Valhalla or a routing API | without; the hosted option was rejected in D2 (A7) |
| Fuel-station locations | offline map data, or stations learned on the phone (FUEL-022); employer-added stations (ML L131, §5 item 5) | a places API | without (A7) |
| Official fuel price | a list the employer or an operator updates (FUEL-018) | a price feed API | without (FUEL-018) |
| Reading photos (OCR) | on-device OCR, later (FUEL-020); R1 shows photos to the employer | cloud OCR | without. ML notes ML Kit lacks Urdu script (ML L380); no engine is chosen |
| Device integrity | measures from the integrity domain | Play Integrity | per A7: only if skipping costs more (D9) |
| Replication to the employer phone | phone-to-phone sync of the chained log (architecture) | a third-party sync service | without (A7) |
| Fuel and odometer from the car | OBD-II dongle behind the source interfaces, later (D11) | tracker/fuel-card vendor cloud via webhook (EI L720) | without, later (A4) |
| Fuel cards | none (cash and in-app capture) | card processor feeds | not used (D4) |

## Appendix D. Assumptions and open risks

**Assumptions** (SF L159-161):
- Assumes the employer funds fuel (a cash advance or reimbursement through the app ledger). If not: gaps become reimbursement disputes, and FUEL-013 changes to reject-reimbursement.
- Assumes one primary driver per car per shift. If not: intervals need per-driver attribution by shift.
- Assumes the driver's own phone travels in the car for the shift. If not: GPS coverage is low and FUEL-006 flags "phone not with car"; that is the intended detection, not a failure (inferred from D1).

**Learning gaps** (SF L136-146), each an open risk for the build or field test:
- **GPS error figures** (error-source sizes, smartphone accuracy, stationary drift, jitter over-count, filter practice): not read. D2's gates and bands stay unparameterised until the field test. The market's 1-3% GPS error is from informal tests and UNVERIFIED for cars in dense South Asian cities (ML L130, verified).
- **Odometer tolerances** (UNECE R39) and rollback fraud: not read. D1's tolerance rests only on cross-checks.
- **Rated-economy gaps** (NRCan, NEDC, the 5-cycle weights, the EPA FAQ): not read. D3's degradation factor for the prior is not sourced for Pakistan's fleet.
- **Vendor and OBD pages:** WEX, SparkFun OBD and Element's itemised lists were not read.
- **Tank level:** sensor accuracy and telematics theft detection were not read. This matters for FUEL-021.
- **Receipts as evidence:** not read. Whether Pakistani pumps issue receipts is unknown.
- **Statistics:** generalized ESD, box-plot fences, seasonal or regression baselines and multivariate methods were not read.
- **Formulas:** the MAF-to-fuel formula is unsourced; the formulas from [5] and [7] were reconstructed, not verbatim.
- **Vendor figures:** every fraud threshold and percentage from [13]-[16] is self-reported by a vendor.

**Phone behaviour.** These need device evidence; code yields only candidates (DOC §6 L157):
- Android OEM battery managers kill background location.
- Sampling every 1-10 s costs battery on the driver's own phone.
- The mock-location flag can be bypassed.
- The accuracy radius is a 68% figure, not a bound ([10]).
- Phone GPS distance accuracy in Pakistani city driving is unknown (ML L130).

**Detection risks:**
- **False-positive deductions** (SF L155): thin baselines, a wrong stratum, or partial fills mislabelled as full. Mitigated by D5 and D7; not proven.
- **Pump short-fuelling** (about 5%, ML L117, L134; verified from ML, figures UNVERIFIED there). It can make an honest driver look like a gap. Mitigated only by D5's upper band.
- **Odometer photo binding** (SF L156): a photo of another car's odometer, or of a screen. D9's plate binding is weak until image checks exist. The market rates a fake or altered photo as the likelier risk (ML L119).
- **Blind spots** (ML L132, L135; verified):
  - a genuine receipt from a colluding pump passes;
  - siphoning while parked cannot be seen;
  - jerrycan filling at a real stop is caught only when litres exceed tank capacity.

  The CUSUM (D6) targets slow siphoning, and a sensor or OBD 0x2F is the reliable detector (ML L383), which is later.
- **Consumption noise** (H6 vs ML L134): ±20-40% (official sources) against ±15-25% (market, UNVERIFIED). The band width is a field-test parameter.

**Legal and privacy risks:**
- **Pay deduction on the employer's confirmation** needs a check against Pakistani labour law (A8 note; EI L679, ML L280 per TL L84). Open legal risk, certainty unknown.
- **Photos and location of the driver** are personal data. Open privacy risk (P28's domain), certainty unknown.

**Other:**
- **The official fuel price list**: its source and update cadence are unknown (SF L158; inferred).
- **Device integrity** depends on the integrity domain (P22) and A7's Play Integrity trade-off.

**Ledger rows moved to later: "needs a decision: P08 or the user"** (repair of B-FUEL-1, per PL L5):
- **FUEL-030 (S4-10, leg ladder).** The straight-line × 1.35 estimate would stand in for missing GPS distance. D1 and D9 instead use missing coverage as evidence ("phone not with car"; gaps never silently dropped). SF makes no choice on how the ladder fits the cross-check.
- **FUEL-031 (S4-11, S6-09, origin fallbacks).** EMS's depart punch and customer fence have no counterpart in SF's odometer-to-odometer intervals. Mapping them is a choice SF does not make.
- **FUEL-032 (S4-12, round trip).** Outbound × 2 is an estimate tied to job legs. SF measures intervals between odometer readings and makes no choice on it.
- **FUEL-033 (S4-13, per-km fuel).** Conflicts with D5, which prices at the litres' purchase price, and with D3, which rejects rated figure × distance. The baseline snapshot itself is already in the bundle (FUEL-012).
- **FUEL-034 (S10-33, media pipeline).** The row names an S3 store (MinIO, Garage). That conflicts with D10, which keeps photos on the employer's phone (A7).
- **FUEL-035 (B9.8a, derived tank model).** Needs a starting tank level and a consumption rule for the derivation. SF uses full-to-full intervals only (D5) and names no tank model.
- **FUEL-036 (G-42, form rules).** "Empty fuel = auto" means the per-km auto fuel line (FUEL-033), which conflicts with D5.
- **FUEL-037 (G-43, implausible zero).** It checks auto fuel resolved from route distance (FUEL-033), which is moved to later.

## Journal (decisions / ruled out / corrections)

- 2026-12-05, successor start: SF found with its "a successor writes" line (SF L165), so no wait was needed. Decisions D1-D11 and FUEL-001 to FUEL-022 were taken from SF unchanged.
- The EMS port ledger and gap scan were DONE at start (PL and GS end with DONE lines). Their P23 rows were read and traced (§5). The L03 sections of the maps were used only to locate source lines; every source line cited here was read from EI or ML themselves.
- Ruled out: a read helper. The successor's task allows no helper, which outranks brief §7.
- Ruled out: adopting the EMS path-sum constants, a pump allowance, a gauge photo, or employer-added stations as design choices. None is in SF, so each is listed in §5 instead.
- No correction from the user or the orchestrator was received during this step.
- Correction, repair round (the orchestrator relaying review P12 finding B-FUEL-1, breaking): the 17 R1 rows of PL and GS owned by P23 are now ruled per PL L5.
  - 8 rows are carried as R1 on the ledger's own verdict (FUEL-023 to FUEL-029).
  - 9 rows are moved to later with "needs a decision: P08 or the user" (FUEL-030 to FUEL-037, Appendix D).
  - The mock-fix exclusion is stated in FUEL-024.
  - Non-breaking items (§5 items 3-5, 8, 9) are unchanged. No SF decision was changed or added.

DONE 2026-12-05 16:57:43 +05:00

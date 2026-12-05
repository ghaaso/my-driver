# P23 decision record: fuel and mileage (phone only)

Session 8ef178d7, kind analyse

Basis: P23-step2.md §1-§2; product-timeline.md §3.0 L67-93 (A1-A12, X1-X3); learning record `docs\learning\P23-learning-record.md` (resources [#] and held items H# = "What I now hold" item numbers). No other project file was read: the EMS and market maps and sources of step-2 §3 were not read, so every EMS/market trace is left for the successor (see Open risks R-SRC).

## Decisions

**D1. Distance truth: photographed odometer first, phone GPS as the cross-check.**
- Choice: for fuel reconciliation, distance per interval = the difference of two odometer readings. Each reading is a photo of the employer's car odometer taken in-app at every fuel event and at each shift start and end. Phone-GPS distance over the same interval is a second, independent figure, compared with the first.
- Rejected: (a) GPS-only distance. The phone is the driver's own (A3) and can be left behind, switched off or spoofed. Summed fixes under-count on curves and sparse sampling and over-count from jitter (H7, [12], [10]). (b) Rated economy × GPS distance. Rated figures do not predict a driver's mileage (H3, [2]).
- Reason: wheel-count distance has calibration error only, GPS has geometry error, and the practitioner design ranks wheel sources over GPS (H10, [12]). Two independent figures also turn the phone into a detector: odometer advancing while the phone shows no movement means "car used without the driver's phone", and odometer below the GPS figure means "odometer tampering". Fleets use the same driver-odometer vs GPS check, at ±2% (H13, [16]; a vendor threshold, not adopted as is: see D6).

**D2. Phone distance in R1: filtered trace on the phone; map matching later.**
- Choice: the Rust core computes the trip distance on the phone from fixes it keeps only when they pass these gates:
  - accuracy radius under a gate;
  - ordered by elapsed-realtime, not the wall clock;
  - stationary when Doppler speed says so, so jitter while parked adds no distance;
  - mock-location flag recorded.
  It reports distance with an uncertainty band and coverage, meaning the share of the interval with valid fixes (H7, [10], [12]).
- Map matching is later: an HMM/Viterbi matcher in the core over offline road data (H8, [8], [9]), once the offline-maps design provides the road graph. No third-party routing API (A7).
- Rejected: (a) a server-side OSRM or Valhalla match, because of A7 (no third-party cloud, no big servers). (b) A matcher on the phone in R1: it needs a road graph on the phone (a dependency on another domain), and it fixes geometry, not the main lie (phone left behind).
- Reason: in D1 the GPS figure is only a cross-check with a tolerance, so a band is enough. Matching quality holds up to about 50 m noise, and sampling should be 1-10 s (H8, H9, [8], [11]), a battery cost on the driver's own phone (field-test risk).

**D3. Consumption baseline: per vehicle, learned from full-to-full intervals, stratified.**
- Choice: each car's expected consumption (km/L, the unit used in Pakistan, with L/100 km internally) is learned from the vehicle's own full-to-full fill intervals. Medians and MAD are used, not mean and SD.
- It is stratified by the interval's driving mix and season:
  - urban share, from the phone trace: stops per km, idle minutes, speed profile;
  - hot or cold month, as an A/C proxy.
- Before enough intervals exist, the prior is the rated figure, degraded to a real-world estimate, with a wide band.
- Rejected: (a) the rated or label figure as the expectation, because labels are lab figures (H1-H3, [1], [5], [6]). (b) Mean and SD limits, because outliers inflate the SD (H15, [17]).
- Reason: the same car varies easily ±20-40% with traffic, A/C (5-25%, above 25% in heat on short trips), load and driver (H5, H6, [2]). Stop density under about 750 m makes mass and braking dominate (H4, [7]). Pakistan's hot season makes A/C the largest single modifier ([2]).

**D4. Fuel event: in-app capture as evidence.**
- Choice: at each fill the driver records, in-app with the in-app camera only (no gallery import):
  - a photo of the pump display (litres and amount), and of the receipt if one is issued;
  - a photo of the odometer;
  - a full / not-full flag;
  - typed litres, amount and fuel type.
- The core stamps elapsed-realtime and the location, records the fix accuracy and mock flag, hashes each photo at capture, and appends the event to the hash-chained local log, which syncs to the employer's phone (A7, A10).
- Rejected: (a) fuel cards. Not the household model in Pakistan, and they need third-party processors (A7); inferred. (b) Receipt-only evidence, because receipts are often not issued (an open risk). (c) On-device OCR in R1, which comes later; R1 shows the photos to the employer as evidence.
- Reason: receipts checked against the vehicle's specification are the core control (H13, H14, [14], [16]). Location at the timestamp vs the station is a standard check (H11, H13, [13], [16]).

**D5. Fuel gap: computed only between full fills, conservative, in litres and money.**
- Choice: gap over an interval between two full fills = litres bought − distance (D1) / upper band of expected km/L (D3). The full-to-full method removes tank-level change, the main noise term (H17, inferred).
- Partial fills are summed into the enclosing full-to-full interval.
- The amount put to the employer is only the excess beyond the upper tolerance bound, priced at the litres' own purchase price, never the excess over the median.
- Rejected: (a) per-fill consumption, too noisy because of partial fills (H17). (b) Gap against the median, which turns normal variation into deductions; A8 makes false positives a pay deduction, so specificity comes first.
- Reason: H6, H15-H17, [17].

**D6. Flags: deterministic rules plus statistics, each self-explaining.**
- Rules per event, each a flag with its evidence (H12, H13, [13]-[16]):
  - litres above tank capacity;
  - two fills within a short window that together near the tank capacity;
  - an odometer reading that does not increase;
  - odometer distance vs GPS distance outside the combined band (D1, D2);
  - fill location not at a fuel station, or fix accuracy poor or mocked;
  - fuel type differs from the vehicle's;
  - price per litre above the official notified price (Pakistan sets regulated prices; inferred, outside the learning);
  - a fill outside the driver's shift.
- Statistics:
  - a modified z-score (0.6745·(x−median)/MAD, label above 3.5) on each full-to-full interval's km/L against the vehicle's stratum baseline;
  - a tabular CUSUM on interval residuals for slow, steady theft (siphoning), with k at half the shift to detect and h at 4-5 σ (H15, H16, [17]).
  Each flag states its rule, inputs and evidence in plain language (A8).
- Rejected: (a) vendor thresholds as fixed constants (±2% odometer, 15% MPG, 2 h): they have no stated basis (H13, [16]). They become starting parameters, tuned in the field test. (b) Grubbs applied repeatedly, which masks outliers (H15, [17]). (c) Machine-learned scoring: unexplainable to the driver (A8), and needs data that does not exist.
- Reason: cross-source checks catch what card or receipt data alone cannot (H14).

**D7. Calibration period: no deduction prompts until the baseline exists.**
- Choice: until a vehicle has at least about 5 full-to-full intervals in a stratum, statistical flags are shown as information only.
- Rule flags with hard evidence still prompt (over tank capacity, phone-vs-odometer mismatch, odometer going backwards).
- Rejected: deduction prompts from the prior alone.
- Reason: control limits need a representative in-control base (about 25 points for Shewhart); limits estimated from little data misbehave (H16, [17]). This changes no answer: A8's flag-with-evidence still holds, and only the prompt type depends on evidence strength.

**D8. Employer prompt and driver notice: an evidence bundle, no driver input (A8).**
- Choice: a gap or flag produces an immutable evidence bundle. It holds:
  - the interval, readings and photos (with capture hashes);
  - the trace summary with coverage;
  - the baseline, band and stratum;
  - the arithmetic, the flags and their rule text;
  - the amount.
- The employer is prompted: "this happened; confirm to deduct their pay?". On confirmation, a deduction entry goes to the pay ledger (owned by the pay domain, A5), and the same bundle with a full explanation goes to the driver. There is no driver explanation inside the app (A8).
- Reason: A8, and an explainable rule-based design (D6).

**D9. Anti-lying controls beyond the driver's capture.**
- Choice:
  - Employer odometer spot checks: the employer app photographs the odometer at any time, which gives an independent reading and breaks a driver-only falsification chain.
  - Readings must be monotonic.
  - The plate or dashboard is captured with the first odometer photo of each shift, to bind the photo to the car (later: on-device image consistency).
  - Mock location and gaps in fix coverage are recorded as evidence, never silently dropped.
  - A hash-chained, append-only log is replicated to the employer's phone; device-integrity measures come from the integrity domain (A7: Play Integrity only if skipping costs more).
- Rejected: trusting typed values alone.
- Reason: odometer falsification and "mileage creeping" are the most common frauds (H12, [14]). Location at the timestamp is the main indicator for personal-vehicle fuelling (H13, [16]).

**D10. Storage: compact on phones (A7, A10).**
- Choice: fuel events and interval results are small structured records, kept 2 years. Photos are downscaled, kept on the employer's phone for 2 years, and dropped from the driver's phone after sync.
- Raw traces are kept 90 days. Per-interval distance, coverage and stratum features are kept 2 years, so a gap stays recomputable after the trail expires.
- Reason: A10; the photos are the storage cost.

**D11. Room for hardware later (A4).**
- Choice: the core defines two source interfaces, a distance source and a fuel source, with a fixed priority: OBD odometer > photographed odometer > GPS for distance; OBD fuel rate or level > photo plus fill flag for fuel.
- An OBD-II dongle later supplies:
  - odometer (PID 0xA6), available on MY2019+ only;
  - fuel rate (0x5E) where supported;
  - fuel level (0x2F);
  - speed.
- Rejected: designing for a dongle now (A4).
- Reason: H18, H19, [18], [19]. OBD support varies and EVs need not have it, so photo capture stays as the fallback.

## Requirements in outline

- FUEL-001 (R1): the Rust core records each fuel event with litres, amount, fuel type, full flag, odometer and pump/receipt photos captured in-app only, hashed at capture.
- FUEL-002 (R1): each event carries an elapsed-realtime stamp, location, accuracy radius and mock flag.
- FUEL-003 (R1): the core records an odometer photo reading at each shift start and end and at each fuel event; readings must be monotonic.
- FUEL-004 (R1): the vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard reference photos.
- FUEL-005 (R1): phone trip distance from the filtered trace (accuracy gate, Doppler stationary gate, elapsed-realtime order), with an uncertainty band and coverage.
- FUEL-006 (R1): odometer distance vs GPS distance is compared per interval; mismatches outside the band are flagged ("phone not with car", "odometer low").
- FUEL-007 (R1): a per-vehicle baseline from full-to-full intervals (median, MAD), stratified by urban share and season; the prior is the rated figure with a wide band.
- FUEL-008 (R1): the fuel gap is computed only between full fills, as the excess beyond the upper tolerance bound, in litres and PKR.
- FUEL-009 (R1): the rule flags of D6 (tank capacity, double fill, odometer, location, fuel type, price, off-shift).
- FUEL-010 (R1): statistical flags: a modified z-score per interval and a tabular CUSUM on residuals; parameters configurable.
- FUEL-011 (R1): calibration: statistical flags are information only until about 5 intervals per stratum.
- FUEL-012 (R1): an immutable evidence bundle per flag, with arithmetic and rule text in English and Urdu (A1).
- FUEL-013 (R1): an employer confirm-to-deduct prompt; the deduction goes to the pay ledger (interface to the pay domain).
- FUEL-014 (R1): the driver is notified with the full bundle after confirmation; no driver input path (A8).
- FUEL-015 (R1): employer odometer spot checks from the employer app (Android and iOS, A2).
- FUEL-016 (R1): a hash-chained, append-only fuel log, replicated to the employer phone.
- FUEL-017 (R1): retention of 2 years for events and interval results, 90 days for raw traces; photos downscaled and kept on the employer phone.
- FUEL-018 (R1): a price check against the official notified fuel price, from a list the employer or an operator updates (no third-party API).
- FUEL-019 (later): on-phone map matching (HMM/Viterbi) over offline road data.
- FUEL-020 (later): on-device OCR of the pump display, receipt and odometer.
- FUEL-021 (later): an OBD-II source adapter (odometer, fuel rate, level) behind the source interfaces.
- FUEL-022 (later): station locations learned or taken from offline map data for the location check.

## Open risks

Learning gaps, by name:
- **GPS error figures:** GPS error-source sizes, official accuracy, smartphone accuracy, stationary drift, quantified jitter over-count, Kalman/distance-filter practice: not read. D2's gates and bands are unparameterised until the field test.
- **Odometer tolerances:** odometer tolerances (UNECE R39) and odometer rollback fraud were not read. The D1 tolerance and rollback detection rest only on cross-checks.
- **Rated-economy gaps:** NRCan testing and L/100 km, NEDC figures, the 5-cycle weights (600.209-12) and the EPA FAQ were not read. The D3 prior's degradation factor is not sourced for Pakistan's fleet.
- **Vendor and OBD pages:** the WEX page, the SparkFun OBD tutorial and Element's itemised lists were not read.
- **Tank level:** tank-level sensor accuracy and telematics fuel-level theft detection were not read. That matters for FUEL-021.
- **Receipts:** fuel receipts as evidence (alteration, OCR) were not read. Whether Pakistani pumps issue receipts is unknown.
- **Statistics:** generalized ESD, box-plot fences, seasonal or regression baselines and multivariate methods were not read.
- **MAF formula:** the MAF-to-fuel formula is unsourced general practice.
- **Reconstructed formulas:** the formulas from [5] and [7] were reconstructed, not verbatim.
- **Vendor thresholds:** all fraud thresholds and percentages [13]-[16] are vendor self-reported.

Other risks:
- **R-SRC:** the EMS feature inventory, market landscape and P-decisions for L03 were not read in this step. The successor must trace EMS fuel features and market evidence into the design and record any conflict.
- **Phone behaviour (field test, DOC §6 L157):**
  - background location killed by Android OEM battery managers;
  - the battery cost of 1-10 s sampling on the driver's own phone;
  - the mock-location flag being bypassable;
  - the accuracy radius being a 68% figure, not a bound ([10]).
- **False-positive deductions:** thin baselines, stratum mis-assignment, or partial fills mislabelled as full. Mitigated by D5 and D7 and not proven.
- **Odometer photo binding:** a photo of another car's odometer, or a screen showing one. D9's plate binding is weak until image checks exist.
- **Legal:** deducting pay on the employer's confirmation needs a Pakistani labour-law check (A8 note): an open legal risk of unknown certainty. Photos and location as personal data: open privacy risk.
- **Official fuel price list:** its source and update cadence are unknown (D6, FUEL-018; inferred).
- **Assumptions:**
  - Assumes the employer funds fuel (cash advance or reimbursement through the app ledger). If not, gaps become reimbursement disputes and FUEL-013 changes to reject-reimbursement.
  - Assumes one primary driver per car per shift. If not, intervals need per-driver attribution by shift.

## Next step

A successor writes docs\product\design\FUEL-MILEAGE.md from this file and changes no decision.

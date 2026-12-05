## 3. "Do not port" list: EMS anti-patterns and known bugs, with the rule My Driver keeps instead

Every row names the EI line and the ledger rows it affects. None of these is ported; the right-hand column is the rule the design sessions carry (it is a rule, not a design).

| Id | EMS anti-pattern or known bug | EI line | Rule My Driver keeps instead | Ledger rows |
|---|---|---|---|---|
| DNP-01 | SOP steps hard-coded in code | L353 | Employer-defined checklist templates with per-day instances | S5-15, S5-24, S5-25 |
| DNP-02 | One fence per shop (no named places) | L175 | Many named places per employer, one per parking spot, polygons later | S2-16, S2-17 to S2-19 |
| DNP-03 | Phone uses raw point-in-radius while the server uses rule R1 | L177 | One Rust core runs R1 on every client and the vectors file is the contract | S2-22, S2-08 |
| DNP-04 | Offline depart can be punched twice (tracker and screen reconcile against different sources) | L315 | One trip-state authority | S4-20 |
| DNP-05 | sendPunch treats "landed" and "queued" the same | L316 | The record states whether it landed or is queued, and nothing claims delivery that did not happen | S4-21 |
| DNP-06 | Arrival anchor takes the first arrive punch | L317 | The anchor rule is stated explicitly in the trip design | S4-22 |
| DNP-07 | Payroll CSV for a window is frozen and cannot be regenerated | L248 | A pay run is versioned: a re-run writes a new revision with a reason, never overwrites | S3-25 |
| DNP-08 | Overnight shifts cannot be represented (calendar-day bucketing; start == end gives 1,440 min) | L247 | Duty sessions are not bucketed by calendar day | S3-24, S3-28 |
| DNP-09 | Code runs single-tenant (DEFAULT_SHOP_ID) though every table has shop_id | L516 | Real household isolation from day one | S9-03, S11-07 |
| DNP-10 | Bonus signal was empty (re-fail join on an unwritten column), so "clean" meant "no data" | L670 | Never pay on a metric whose source is not proven populated by an integration test through the public path | B1.2 |
| DNP-11 | Third-party and Google cloud services as defaults (R2, FCM, OSM tiles, Google Maps SDK, Google geocoder, emailed anchor) | L107-113, L324 | No third-party cloud API by default (A7); each one that remains is a stated seam | S1-12 to S1-17, S4-16, S4-26 |
| DNP-12 | Advance defects: actor="auto" in an FK column made auto-approve dead; a voided advance still blocked the cooldown; reject accepted a failed request | L674 | A seeded system-actor row; voids release the cooldown; reject only from pending | B1.6 |
| DNP-13 | The "% of accrued" advance cap uses lifetime gross earnings and stops binding within months | L565, L674 | Cap against accrual in the current pay period | S10-28, B1.6 |
| DNP-14 | Idempotency key minted per HTTP attempt (double charge) or held in a naive useState (swallowed a legitimate second payment) | L695 | Key bound to (record, amount, method), reused on retry, rotated on success | B2.5 |
| DNP-15 | Out-of-order replay of an old "consent given" re-grants consent | L709 | Consent events carry an ordering guard | B3.5 |
| DNP-16 | Outbox flaws: seq assigned at flush but visible at commit (a lower seq can be skipped forever); cursor seeded at 0 replays history as live messages | L717 | Commit-time ordering or a cursor lag; cursors seeded at head | B3.13 |
| DNP-17 | Correction cannot shorten a day (min(in), max(out) still pays 14.8 h with no flag) | L719 | Corrections supersede the original event and raise an "adjusted" flag | B3.15 |
| DNP-18 | Login lock checked before the PIN, so one wrong request per window re-armed it forever | L731 | Check the credential first, then count the failure | B4.4 |
| DNP-19 | PIN rotation bumps token_version, losing queued offline writes | L731 | Rotating a credential never invalidates queued writes already signed | B4.4 |
| DNP-20 | Public roster login (world-readable roster, 4-digit PIN) that leaks across tenants | L732 | Device pairing by QR or invite code | B4.5 |
| DNP-21 | head_size() returned None for both "missing" and "store down", so a gate passed with zero bytes | L740 | A storage check has distinct outcomes for missing, store-unreachable and present; absent evidence never passes a gate | B5.1 |
| DNP-22 | A production loop overwrote a completed bill with an empty completion; wizard upload-state map loses entries | L744, L362 | "Already done" guard; state persisted as records | B5.5, S5-20 |
| DNP-23 | Google Maps key and Sentry DSN committed in plain text | L759 | No secret in the repository | B6.7 |
| DNP-24 | No screen-level or cross-queue tests (a voice-note id was never back-filled) | L760 | Flow tests across queues and screens | B6.8 |
| DNP-25 | A jobs-load failure shows an empty board (an empty state looks like a dead API) | L768 | An empty state differs from a failed load | B7.2 |
| DNP-26 | Deploys with no minimum client version, and a server gate deployed before the client that satisfies it | L798 | Minimum-version and force-update endpoint from day one; deploy-ordering rule | B8.15, RK-10 |
| DNP-27 | Error tracking missing in production (no DSN set); doc rot (upcoming claims and placeholder URLs go stale first) | L801 | An operator error channel that is on by default and does not send personal data; no "upcoming" claims in docs | B8.18 |
| DNP-28 | Writes without client_id (notes, follow-ups, negotiate, assign, adjustments, media-create); orphan pending row satisfies the close gate | L361, L710 | Every client write carries a client id; a pending row counts only if tied to a real upload | S5-18, B3.6 |
| DNP-29 | log_payment accepts cash on a closed job | L360 | A money write against a settled record is refused; corrections are new events with a reason | S5-19 |
| DNP-30 | Thresholds (250 m / 100 m) kept in sync by a comment only | L363 | One constant held once in the shared core | S5-21 |
| DNP-31 | A failed offline create cannot be reached in the UI; a fully offline close unsupported | L364-365 | A failed create is visible and retryable; every driver action works offline | S5-22, S5-23 |
| DNP-32 | Timezone typo returns 500 for the whole settings module | L249 | Validate at entry and fail only that field | S3-26 |
| DNP-33 | "Never a peer comparison", no leaderboards or points (EMS decision B1.10) | L433, L678 | Own-past progress plus opt-in anonymous league (A6) | S7-10, B1.10 |
| DNP-34 | language_pref defaults to Urdu; Urdu hard-coded in a few places with no i18n framework | L438, L463 | English primary, Urdu available, template keys (A1) | S7-15, S7-21, S11-20 |
| DNP-35 | Job detail screen as a 1,454-line monolith (web) and 1,161-line screen (phone) | L464, L775 | Split trip and day detail into small units | S7-22, B7.9 |
| DNP-36 | Mobile local queue is plain JSON with no tamper detection; no signing of client payloads | L405-406 | Tamper-evident local store and signed records (data lives on phones, A7) | NP-04, NP-05 |
| DNP-37 | Auto-punch of a forgotten clock-out would fabricate evidence (EMS avoids it); manager correction hack that stores the reason in a note | L242, L696 | Correction as a new event with a reason field | S3-22, B2.6 |
| DNP-38 | Blockchain payroll (rejected) | L685 | The hash chain gives tamper-evidence | B1.17 |
| DNP-39 | Penalty and clawback kinds that act automatically | L679 | No automatic deduction, ever; a deduction exists only after the employer's confirmation (A8) | B1.11, C-02 |
| DNP-40 | Public OSM tile servers for production maps | L97, L324 | Offline or self-hosted tiles | S4-26, S11-15 |

## 4. Conflicts with the product statement and the user's answers

| Id | EMS rule or source | Against | The user's words | Settled by | Ledger rows |
|---|---|---|---|---|---|
| C-01 | "No leaderboards, no peer comparison" and "never a peer comparison" in notifications (EI L433, L476, L601, L678) | "competition so they want to use it" | "drivers get ... competition so they want to use it" (product statement) and "Competitions. Yes, the default is correct with anonymity, of course" | A6: own-past progress plus an opt-in anonymous league, private by default; EMS's reasoning (public standing humiliates, loss framing breeds gaming) becomes the risk list; k-anonymity from B3.11 | B1.10, B1.5, S7-10, S7-23, S11-11 |
| C-02 | "Additive only, no penalty kind", "gain-framed only, never loss-framed" (EI L433, L679) | The app deducts pay on the employer's confirmation | "Press confirm to deduct their pay" and "notification along with all of the evidence ... with full explanation" | A8: no automatic deduction; the employer confirms; the driver gets the evidence and full explanation. The legal check of deductions in Pakistan stays an open risk (EI L679, ML L280) | B1.11, B1.5, RK-04, S7-10 |
| C-03 | EMS dropped face recognition: "keep as an optional employer setting; no biometrics" (EI L746, B5.7) | Selfies and face recognition in scope | "Why will there be no face recognition or selfies? ... we're picking shit up from EMS" (planner's reading: include) | A9: designed with on-device matching, employer-configurable, a human fallback and the legal risk recorded | B5.7, S3-31, S6-05 |
| C-04 | "Flag, never block" with the manager as the only actor (EI L383, L432) | "Do you wish this happen? Press confirm to deduct" | "it's just going to flag with the evidence ... the app will just prompt the employer" | A8: consistent; flags never block the driver, a deduction needs the employer's confirmation | S2-21, S7-09 |
| C-05 | EMS depends on Cloudflare R2, FCM, OSM public tiles, Google Maps SDK, platform geocoder, emailed chain anchor (EI L107-113) | "built in Rust with little dependence on cloud APIs" | "no third-party cloud APIs ... skip [push and Play Integrity] if possible" | A7: no third-party cloud API by default; push and Play Integrity skipped unless skipping costs more than it saves (the architects show the trade-off) | S1-12 to S1-17, S4-16, S10-01, NP-01 |
| C-06 | Server is the source of truth, Postgres, media on R2 (EI L99-100) | "data to live in the phones ... no big servers" | "we want the data to live in the phones, and we want to not waste money on big servers" | A7 and A10: data on phones, compact records, small cheap server for 10,000-30,000 users | S1-07, S1-08, S4-02, B3.12 |
| C-07 | "Human decides pay, raw metrics only; no score or recommended pay" (EI L557, B1.9) | Computed employer-funded incentives | "drivers get incentives funded by the employer" | A5 and B1.8: the formula is published in rules the employer sets and approves; no hidden scoring | B1.9, S10-22, S11-10 |
| C-08 | Language default Urdu (EI L438) | English primary | "English will be the primary language" | A1 | S7-15 |
| C-09 | EMS ships Android-only with an internal APK and the battery-exemption permission (EI L753) | Google Play distribution; employer app on iPhone | "Employer app could be on Android or an iPhone" | A2 and A12 (default stands: Google Play, declared as a monitoring app); the battery-exemption permission is a policy risk | B6.1, S11-16 |
| C-10 | Market must-have M8 "the driver can contest" (ML L420) | No driver explanation inside the app | "we're not going to let the driver explain inside of the app" | A8: disputes happen outside the app; the driver receives all evidence | (no EMS row; recorded here for P08) |
| C-11 | Market must-have M7 "Play Integrity device verdict and App Attest" (ML L419) | Skip Play Integrity if possible | "I don't know what ... push and play is, but if it's possible, we're going to like even skip that as well" | A7: replacement integrity design (P22) with the trade-off shown | NP-01, S11-13 |
| C-12 | Market must-have M10 "rewards fulfilled by the employer outside the app" (ML L422) | The app holds and pays money | "Yes, the app will hold and pay money" | A5: rewards and pay go through the ledger; the money rail is ADR-006 | S10-24, S11-10, B2.8 |
| C-13 | Market must-have M3 "driver sees the same record the employer sees" (ML L415) against A8's pay-deduction flow | consistent | A8 sends the driver all evidence | A8 | B1.7, S11-18 |

## 5. Product-statement coverage (done criterion 3)

| Element of the product statement or answer | R1 or "new for My Driver" rows |
|---|---|
| Geofencing (comes / does not come) | S2-02 to S2-07, S2-17, S2-18, S2-20, S3-09, S10-04 |
| Map tracking | S4-04, S4-06, S4-15, S4-23, S11-04, S11-15, B3.17 |
| SOP and daily-workflow tracking | S5-01, S5-24, S5-25, S3-14, B5.5, S11-09 |
| Fuel-spend calculation with anti-spoofing | S4-09 to S4-13, S4-25, NP-03, S11-01 to S11-03, S11-13, B2.3, B5.1 |
| Employer-funded incentives | B1.1, B1.3, B1.8, S11-10, S10-23 |
| Competition | S11-11, B1.10, B3.11 |
| Rust | S1-01, S8-13, S12-21 (all ports are rewrites, EI L77) |
| Low cloud dependence | S1-12 to S1-17, S1-19 to S1-23, S4-26, S11-15, B8.9 to B8.11 |
| A5 pay and payroll | S3-07, S3-13, S10-24 to S10-27, B1.4, B1.6, B1.7, B2.1 to B2.8, RK-01 |
| A8 employer-confirmed deductions | B1.11, B1.5, S2-21, S7-09, S10-22, B2.2, B7.10 |
| A9 selfies and face recognition | S3-31, S6-05, B5.7, S3-04 |

## 6. Proposals (X3: for the orchestrator to put to the user; none applied)

1. **Real dwell timer.** EMS approximates dwell (S2-09). A time-in-place rule per named place gives "waiting" time (school pick-up, office) that the employer can see. Changes no answer.
2. **Fuel confidence range instead of a verdict** (ML D3): show fuel claims as a range with the tolerance, which suits A8's "employer decides".
3. **Difficulty-adjusted fairness** (ML D2, S11-12): traffic, distance and heat adjustments before a fuel or punctuality score drives a reward.
4. **WhatsApp payslip share** through the share intent, no cloud API (ML D7; EI L542 judged the EMS WhatsApp sender not applicable).
5. **Driver-owned portable record** (ML D5): verified attendance and reward tier the driver keeps when changing households; fits data living on the phone (A7, A10).
6. **Weekly employer coaching prompt** (ML D9) from the "needs attention" digest (B7.5).
7. **Rollups for compact on-phone records** (B3.12): daily summaries replace raw trails after 90 days to meet A10 at small size.

## 7. Open risks recorded by this ledger

- **EI row counts.** EI states 322 index rows but lists them nowhere; this ledger covers the itemised rows only. EI itself lists unread parts (EI L30-49), including the 1,440-line weekly payroll export `export_week_csv.py` and the missing "July 2026 strategy review"; P06 sweeps the repository for those. Settled by: P06.
- **§11 row count.** The brief expects 19 §11 rows; EI L591-610 holds 20 (see the counts table). The ledger covers all 20.
- **Deduction law.** The legality of wage deductions in Pakistan (EI L679, ML L280) is not checked here. Settled by: P28 and the user.
- **Battery-exemption permission on Google Play** (EI L753, A12). Needs a device and policy check in the build phase.
- **Face verification false rejects and consent law** (A9; EI L746, ML L104, L376). Settled by: P24 and P28.
- **Phone battery cost of a 12-hour sampler on the driver's own phone** (S4-24, A3). Needs device evidence; code gives candidates only (DOC section 6).
- **Money licensing** for an app that holds and pays money (A5, B2.8). Settled by: ADR-006 (P34) and the user.

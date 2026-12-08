### Part 2a: §7 visual cognitive-load rules, design tokens, UI conventions (EI L414-476)

UI work is parked (DOC decision 8, X1): a UI rule is recorded here as `port as is` with release `later`, and only the rules that are machinery (flag-never-block, template keys, one engine status) are R1.

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S7-01 | §7 rule 1 | L424 | "Big icons, short lines, a little Urdu alongside the English, one obvious button" (onboarding) | port as is | later | architecture | A1 | Valid for low-literacy drivers but UI design is parked (DOC decision 8, X1); Urdu is available and English primary (A1). |
| S7-02 | §7 rule 2 | L425 | Clock screen: one big button, current status, pending-sync indicator, recent punches | port as is | later | architecture | X1 | UI convention, parked (X1); the pending-sync state itself is S7-13 and O-row machinery. |
| S7-03 | §7 rule 3 | L426 | App hub is three cards (Jobs / Attendance / Profile) | port as is | later | architecture | X1 | The "three things per page" pattern the user named; parked until UI work starts (DOC decision 8). |
| S7-04 | §7 rule 4 | L427 | Jobs landing hub: three filtered task categories plus the intake FAB | port as is | later | architecture | X1 | Same rule applied to the jobs hub; parked (DOC decision 8). |
| S7-05 | §7 rule 5 | L428 | A short buzz confirms success without reading (low-literacy) | port as is | later | architecture | X1 | UI convention, parked (X1). |
| S7-06 | §7 rule 6 | L429 | Bilingual EN/Urdu notification copy for a low-literacy field population | port with changes | R1 | architecture | A1 | Notifications must be bilingual with English primary (A1); delivered as template keys (S7-10). |
| S7-07 | §7 rule 7 | L430 | Tap-chip labels: icon + Urdu + English | port as is | later | architecture | X1 | UI convention, parked (X1). |
| S7-08 | §7 rule 8 | L431 | "One primary fault + one primary action for v1" | port as is | later | architecture | X1 | UI convention, parked (X1). |
| S7-09 | §7 rule 9 | L432 | Flag-never-block: no new validation may return 4xx on an action taken in the field | port as is | R1 | P22 integrity | A8 | Same principle as the user's A8 (flag with evidence, employer decides) and S2-21; machinery, not UI. |
| S7-10 | §7 rule 10 | L433 | "Gain-framed only, never loss-framed, never a warning, never a peer comparison. Carry template keys and parameters, not English sentences" | port with changes | R1 | P27 rewards | A6, A8 | Template keys port as is (S11-20); "never a peer comparison" conflicts with the user's competition and is resolved by the opt-in anonymous league (A6), see conflict C-01; loss-framing of a deduction is dictated by A8 (full explanation), see C-02. |
| S7-11 | §7 rule 11 | L434 | Advance screen: "Request" is the one action, whole available amount in one tap, never render a negative | port with changes | later | P26 pay-ledger | A5 | The never-render-negative rule is a balance-display rule (A5); the screen is parked (X1). |
| S7-12 | §7 rule 12 | L435 | Banners have two tones only (amber reassures, red needs attention), one icon per banner | port as is | later | architecture | X1 | UI convention, parked (X1). |
| S7-13 | §7 rule 13 | L436 | One engine-wide status (ok / offline / server_unreachable / signed_out) instead of failure-specific words | port as is | R1 | architecture | A7 | Machinery that every client reads (L436); status names are re-chosen for local-first. |
| S7-14 | §7 rule 14 | L437 | Wizard steps never block: codes stay optional-forever | port as is | R1 | P25 workflow | — | Flag-never-block applied to checklist steps (L437). |
| S7-15 | §7 rule 15 | L438 | language_pref defaults to Urdu | do not port | — | architecture | A1 | The user made English primary and Urdu available (A1), so the default is English. |
| S7-16 | §7 rule 16 | L439 | "Reuse the existing design system and patterns rather than starting fresh" | not applicable | — | — | X1 | Agent-process guidance for EMS; no design system exists in this project yet (L439). |
| S7-17 | §7 Finding | L416-419 | No written "three things on a single page" rule exists in the repo; the "July 2026 strategy review §6 human factors" is missing | port with changes | later | architecture | X1 | The rule is applied in code but not written down (L416-420); the missing document is an open question for the user when UI work starts (EI L48). |
| S7-18 | §7 Tokens | L441-448 | Tailwind @theme tokens, status palette, statusConfig, UI primitives; phone app has no theme file | not applicable | — | — | X1 | React/Tailwind code is not reusable (L467); tokens in one theme module "from day one" (L475) is a later UI task. |
| S7-19 | §7 Touch targets | L450-455 | Touch sizes in practice (cards 48-72 px, inputs 56 px, minimum 44 px, hitSlop 8-20) | port as is | later | architecture | X1 | Not codified in EMS (L450); parked with UI work. |
| S7-20 | §7 Wizards | L457-460 | Create-job 4 steps, Arrival 6 steps, one or two inputs per step | port with changes | later | P25 workflow | X1 | Same as S5-28; step design is UI and parked. |
| S7-21 | §7 Known gaps | L463 | No i18n framework; "The client renders Urdu" describes code that does not exist | do not port | — | architecture | A1 | Replaced by a real i18n design (see S11-20). |
| S7-22 | §7 Known gaps | L464 | Job detail screen (1,161 lines) breaks the minimalism | do not port | — | — | X1 | A UI anti-pattern, not applicable until UI work starts. |
| S7-23 | §7 Tension | L476 | EMS "never a peer comparison" against My Driver's competition between drivers | port with changes | R1 | P27 rewards | A6 | Settled by A6 (anonymous opt-in league, private by default); see conflict C-01. |

### Part 2b: §8 offline behaviour and sync (EI L480-505)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S8-01 | §8 Principle | L482 | Every write succeeds instantly offline and drains later; failed writes become a visible list with Retry or Discard; nothing silently lost | port as is | R1 | architecture | A7 | Offline-first is required (ML M9) and data lives on the phone (A7). |
| S8-02 | §8 Machinery | L490 | Fixed drain order (outbox, pending media, punches, presence, pings, travel) | port with changes | R1 | architecture | A7 | The order principle (dependencies first) ports; the queue set is My Driver's own. |
| S8-03 | §8 Machinery | L490 | queueStore: a corrupt store is copied to <key>.corrupt before being read as empty | port with changes | R1 | architecture | A7 | Corruption guard stays; with SQLite the mechanism becomes integrity checks plus backup (L504-505). |
| S8-04 | §8 Machinery | L490 | Mutex serialising drain and queue access | port with changes | R1 | architecture | A11 | Rust async locking replaces it (L490). |
| S8-05 | §8 Machinery | L493-496 | Queue item fields: client_id UUID (dedup key), technician id tag so a shared phone never flushes one person's writes under another's session, attempt count, status queued/failed | port as is | R1 | architecture | A3 | A driver's own phone (A3) still needs the owner tag when the employer and driver share an app profile. |
| S8-06 | §8 Classifier | L497 | One classify(error, kind): landed / pause_auth / park / count_and_retry / free_retry / drop (drop only for pings and breadcrumbs) | port as is | R1 | architecture | — | "One origin-aware error classifier" (RK-06, L64). |
| S8-07 | §8 Classifier | L498 | Origin-aware: a status code is trusted only with the X-FixFlow-Api: 1 header (fixed a fleet-wide outage of parked writes) | port with changes | R1 | architecture | A7 | Same defence against an edge returning false refusals; the marker is renamed (L498). |
| S8-08 | §8 Idempotency | L499 | Money writes idempotent server-side | port as is | R1 | P26 pay-ledger | A5 | Required for pay and fuel claims (L499, RK-05). |
| S8-09 | §8 Reads | L500 | Job reads resume from server truth | port with changes | R1 | architecture | A7 | With phone-held data, "truth" becomes the replication rule decided in ADR-002. |
| S8-10 | §8 Machinery | L488 | Pending media queue (uploads drain later) | port with changes | R1 | architecture | A7 | Photos taken offline are queued; destination follows ADR-002 (L488). |
| S8-11 | §8 Machinery | L489 | Read caches (jobsCache, todayCache) | port with changes | R1 | architecture | — | Offline view of today and recent days (L489). |
| S8-12 | §8 Policy | L504 | Never delete queue items except telemetry; per-user tagging; per-kind policy table | port as is | R1 | architecture | — | The no-silent-loss rule (L504). |
| S8-13 | §8 Implementation | L505 | SQLite-backed queue in a shared core crate (rusqlite/sqlx) | port with changes | R1 | architecture | A11 | Naturally fits a Rust core (L505); store choice is ADR-002. |
| S8-14 | §8 Tests | L501 | About 435 phone test cases, a test file per queue and sync module | port as is | R1 | architecture | — | The cases specify the rewrite (L501). |

### Part 2c: §9 roles, permissions and multi-tenancy (EI L509-522)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S9-01 | §9 Roles | L511-513 | Roles tech and manager (DB CHECK), CurrentPrincipal and CurrentManager guards, a tech punches only as themselves, a manager can record for anyone | port with changes | R1 | architecture | A2, A5 | Becomes owner, family_member (view or approve) and driver (L521); manager recording for anyone is an auditable correction event (S3-05). |
| S9-02 | §9 Roles | L514-515 | Web console refuses non-manager logins; ops console has its own password and session | port with changes | later | architecture | A7 | Operator access matters only with a platform operator console (S1-06). |
| S9-03 | §9 Tenancy | L516 | shop tenant root with every table carrying shop_id, but code runs single-tenant (DEFAULT_SHOP_ID); tenant isolation is an open ADR | do not port | — | architecture | A7 | Real tenant isolation from day one is required (L521, S11-07). |
| S9-04 | §9 Settings | L517 | shop_setting: append-only versioned key/value registry with a typed code registry (tenancy/specs.py); managers edit via GET/PUT; money rates are snapshotted onto documents | port as is | R1 | architecture | A5 | Ports well as employer-policy settings (L522); the snapshot rule keeps pay evidence stable. |
| S9-05 | §9 Settings keys | L517 | Keys: labour rate, fuel rate per km, advance policy (enabled, cap fraction, absolute cap, cooldown, auto-approve threshold), PII minimisation, negotiate discount cap | port with changes | R1 | P26 pay-ledger | A5, A8 | Fuel rate and advance policy are employer settings (L517); labour rate and negotiate cap are repair-shop content (not applicable); PII minimisation maps to privacy settings (P28). |
| S9-06 | §9 Port change | L520 | Tenant is a household or employer with several members and one or more drivers, possibly shared across households | new for My Driver | R1 | architecture | A5, A7 | The product's tenant model (L520). |
| S9-07 | §9 Port change | L521 | A platform-operator role (fleet_admin) | new for My Driver | later | architecture | A7 | Operator needs exist but are not in the answers (L521). |

### Part 2d: §10 notifications, reports, scoring and ranking (EI L526-583)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S10-01 | §10 Push | L529 | FCM HTTP v1 notify_assignment, best-effort, failures swallowed | do not port | — | architecture | A7 | User wants Google push skipped if possible (A7); notification delivery is ADR-005. |
| S10-02 | §10 Push | L530-531 | device and device_token tables; phone registers its native FCM token (push.ts) | do not port | — | architecture | A7 | Tokens are an FCM artefact (A7); a delivery registration table is rebuilt per ADR-005. |
| S10-03 | §10 Push | L532 | 11 notification tests | not applicable | — | — | A7 | Tests of the FCM path. |
| S10-04 | §10 Local notifications | L535 | Geofence-triggered clock-in/out prompts, bilingual, high-importance channel (need no server) | port with changes | R1 | P21 location-presence | A1 | Needs no cloud (L568); the clock-in prompt becomes a duty/arrival prompt. |
| S10-05 | §10 Local notifications | L536 | "Start travel" and "back at workshop?" prompts, debounced 1 h and 10 min | port with changes | R1 | P21 location-presence | — | Becomes trip start and return prompts; see S4-07. |
| S10-06 | §10 Local notifications | L537 | Tapping a notification deep-links to the right screen | port as is | R1 | architecture | X1 | Navigation target is machinery; screen design is parked. |
| S10-07 | §10 Push verdict | L568 | FCM stays the only cloud push on Android; UnifiedPush or ntfy are self-host alternatives | port with changes | R1 | architecture | A7 | The user wants Google push skipped if possible (A7); UnifiedPush or ntfy and the trade-off are ADR-005. |
| S10-08 | §10 Customer messaging | L540 | WhatsApp customer messaging: wa.me click-to-chat logging, optional Meta Cloud API sender with HMAC webhooks, at most once per (job, kind) | not applicable | — | — | A7 | Repair-shop customers (L542); a cloud API (A7). A WhatsApp payslip share is a proposal (ML D7). |
| S10-09 | §10 Customer messaging | L541 | WhatsApp dispatcher hazard: enabling it with an unseeded cursor replays history as live messages | not applicable | — | — | — | Hazard of a feature not ported. |
| S10-10 | §10 Reports | L545 | Weekly payroll CSV Sunday 23:00 to R2, one row per tech per day with evidence flags, idempotent per window | port with changes | R1 | P26 pay-ledger | A5 | Payroll with evidence flags maps onto driver salary (L569); the exporter (1,440 lines, L45) is read by the gap scan. Same item as S3-07. |
| S10-11 | §10 Reports | L546 | Attendance board, monthly grid, per-tech days, variance report, selfie gaps | port with changes | R1 | P21 location-presence | — | Same items as S3-02, S3-03, S3-04. |
| S10-12 | §10 Reports | L547 | Evidence gaps report | port as is | R1 | P25 workflow | — | Same item as S5-10. |
| S10-13 | §10 Reports | L548 | Ops health and in-process API metrics | port with changes | later | architecture | A7 | Operator visibility for the small server (ADR-004), not user-visible. |
| S10-14 | §10 Reports | L549 | Telemetry app_event ingest (no tests) | port with changes | later | P28 privacy | A7, A10 | Product telemetry needs a privacy design before any ingest; EMS had no tests (L549). |
| S10-15 | §10 Scheduler | L552 | In-process APScheduler: weekly payroll | port with changes | R1 | P26 pay-ledger | A5 | Pay-run scheduling per household; see S1-20. |
| S10-16 | §10 Scheduler | L552 | Nightly DB backup | port with changes | R1 | architecture | A7 | A small server still needs backups and a restore gate (RK-12); phones hold the data copy (A10). |
| S10-17 | §10 Scheduler | L552 | Media sweeps | port with changes | R1 | architecture | A10 | Retention and orphan sweep for stored media (A10). |
| S10-18 | §10 Scheduler | L552 | 5-minute metric rollup | port with changes | later | architecture | A7 | Operator metrics only. |
| S10-19 | §10 Scheduler | L552 | Daily ledger-chain verify | port as is | R1 | P26 pay-ledger | A5 | The tamper check on money (S6-11). |
| S10-20 | §10 Scheduler | L552 | Optional WhatsApp dispatch job | not applicable | — | — | — | Customer messaging is not applicable (L542). |
| S10-21 | §10 Scheduler | L553 | Single replica only | port as is | R1 | architecture | A7 | A small cheap server runs a single instance; scale comes from phones holding data (A7). |
| S10-22 | §10 Scoring | L556-557 | tech_metrics: per-principal window stats "a HUMAN decides pay from, never a formula"; revenue, completions, refail, fuel stats by basis, category mix | port with changes | R1 | P27 rewards | A5, A8 | Base for scoring (L635); stays a panel for the employer, while the employer confirms any deduction (A8). |
| S10-23 | §10 Scoring | L558 | No leaderboard, bonus, commission, points or ranking exists; bonus spec 3.7 blocked because its refail signal is dead | new for My Driver | R1 | P27 rewards | A5, A6 | Incentives and competition are in the product statement (S11-10, S11-11). |
| S10-24 | §10 Staff money | L561 | staff_ledger append-only; kinds earning / advance / settlement / adjustment_credit (bonus) / adjustment_debit; sign from kind only; integer minor units; corrections are a void plus a re-log | port as is | R1 | P26 pay-ledger | A5 | "Ideal ledger for employer-funded incentives" (L570); ranked item 1 (RK-01). |
| S10-25 | §10 Staff money | L562 | Earned-wage advances: available = min(balance, accrued x bps, absolute cap), cooldown, auto-approve threshold, ship OFF | port with changes | R1 | P26 pay-ledger | A5 | Fuel and salary advances (RK-01); the lifetime-gross flaw is fixed (S10-28). |
| S10-26 | §10 Staff money | L562 | PaymentRail protocol, default manual cash (core/payment_rail.py) | port as is | R1 | P26 pay-ledger | A5, A7 | The seam the answer A5 needs; the real rail is ADR-006. |
| S10-27 | §10 Staff money | L563-564 | Everything covered by the hash chain; tests advances 29, ledger 21, money chain 37, ledger chain 15, payroll export 7 | port as is | R1 | P26 pay-ledger | A5 | Same as S6-11; tests specify the rewrite. |
| S10-28 | §10 Known limit | L565 | The "% of accrued" cap uses lifetime gross earnings, so it stops binding within months | do not port | — | P26 pay-ledger | A5 | Replaced by a cap on accrual in the current pay period. |
| S10-29 | §10 Media | L576 | Signed R2 PUT bound to content type and length, followed by a HEAD-verified /complete; 64 MB ceiling | port with changes | R1 | architecture | A7 | "Evidence verified by bytes" (RK-07); the destination is not R2 (A7). |
| S10-30 | §10 Media | L577 | On-device 720p / 2.5 Mbps compression | port with changes | R1 | architecture | A10 | Compact storage on phones (A10); photos first, video later. |
| S10-31 | §10 Media | L578 | Media phases before/after/closing/condition; manager can always delete, a tech only their own while the job is open | port with changes | R1 | P25 workflow | A8 | Delete rights change because evidence must not vanish once flagged (A8). |
| S10-32 | §10 Media | L579 | Stale-pending sweep with a canary guard | port as is | R1 | architecture | — | Prevents orphan pending rows (S5-18). |
| S10-33 | §10 Media | L580-581 | Media tests (service 45, router 19); useful for receipt, odometer and vehicle-condition photos; any S3 store works (MinIO, Garage) | port with changes | R1 | P23 fuel-mileage | A4 | The fuel evidence pipeline (S11-01, S11-02). |
| S10-34 | §10 Identity | L582-583 | name + PIN, PBKDF2, PIN policy, throttle, token-version revocation, 91 tests; argon2/pbkdf2 + jsonwebtoken crates | port with changes | R1 | architecture | A7 | Same as S1-09; identity design is ADR-007. |
| S10-35 | §10 Scoring | L571 | Scoring: not applicable, must be built | new for My Driver | R1 | P27 rewards | A5 | Same as S10-23. |
| S10-36 | §10 Verdict | L569 | Payroll CSV with evidence flags and variance report map directly onto driver salary | port with changes | R1 | P26 pay-ledger | A5 | Same as S3-07 and S3-03. |

### Part 2e: §11 what My Driver needs that EMS does not have (EI L591-610)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S11-01 | §11 Fuel accounting | L591 | Fuel purchase log with receipt photo, station geofence check, amount vs expected consumption, employer-funded fuel card or cash advance through the ledger | new for My Driver | R1 | P23 fuel-mileage | A4, A5, A8 | "Fuel-spend calculation with anti-spoofing" is in the product statement; EMS has only a cost-per-km estimate (L591). |
| S11-02 | §11 Odometer verification | L592 | Odometer photo at start/end of day and at each fill-up (OCR optional, local), GPS-distance vs odometer-delta reconciliation with a tolerance flag | new for My Driver | R1 | P23 fuel-mileage | A4, A8 | Mileage cannot be lied about without a car device (A4) only if the photo is bound to time and place. |
| S11-03 | §11 Fuel efficiency | L593 | Vehicle profile, rolling km/L baseline, anomaly flags | new for My Driver | R1 | P23 fuel-mileage | A8 | "Core of fuel anti-fraud" (L593). |
| S11-04 | §11 Trip logging | L594 | Trip as a first-class entity (start, stop, purpose, passengers, waypoints, waiting time) with stop detection (dwell clustering) and idle/waiting classification | new for My Driver | R1 | P21 location-presence | A3 | EMS has job travel legs only (L594); see S4-23. |
| S11-05 | §11 Vehicle entity | L595 | Multiple cars, assignment, per-vehicle fences (parking spot); maintenance and service reminders; documents (registration, insurance) | new for My Driver | R1 | P23 fuel-mileage | A4 | Vehicle entity and parking-spot fences are R1; maintenance and document reminders are later (ML D7). |
| S11-06 | §11 Named places | L596 | Home, office, school, regular destinations; polygon option | new for My Driver | R1 | P21 location-presence | — | Same as S2-17; polygon later (S2-19). |
| S11-07 | §11 Multi-tenancy | L597 | Household = tenant, drivers possibly shared across households, repository-level scoping or RLS from day one | new for My Driver | R1 | architecture | A7 | Same as S9-06; isolation matters more with phone-held data (A7). |
| S11-08 | §11 Household roles | L598 | Owner, family viewer, driver, platform admin; approval flows (a spouse approves a fuel advance) | new for My Driver | R1 | architecture | A5, A8 | Same as S9-01 and S9-07; the deduction confirmation of A8 is an approval flow. |
| S11-09 | §11 Config SOP | L599 | Template plus daily-instance checklist model with photo, odometer, checkbox steps | new for My Driver | R1 | P25 workflow | — | Same as S5-24 and S5-25. |
| S11-10 | §11 Incentives engine | L600 | Employer-funded rules (on-time %, zero fuel anomalies, safe-driving score, checklist completion) that post adjustment_credit rows | new for My Driver | R1 | P27 rewards | A5 | "Incentives funded by the employer" is in the product statement; the rewards are paid through the ledger (A5). |
| S11-11 | §11 Competition | L601 | Cross-household league (opt-in, anonymised), streaks, badges; needs a privacy design | new for My Driver | R1 | P27 rewards | A6 | "Competition so they want to use it" is in the product statement; own-past progress and the opt-in anonymous league are settled (A6); P27 may phase the league inside R1. |
| S11-12 | §11 Driving behaviour | L602 | Speeding, harsh braking or acceleration, phone use scoring from GPS speed and accelerometer | new for My Driver | later | P27 rewards | A7 | Not in the answers; sensors are on-device, but behaviour scoring raises consent and false-flag risks (ML D2). |
| S11-13 | §11 Device integrity | L603 | Play Integrity, root and emulator detection, signed payloads, sensor-fusion plausibility | new for My Driver | R1 | P22 integrity | A7 | A driver has strong motive to spoof for fuel (L603); Play Integrity is skipped if possible (A7), so the replacement is designed. |
| S11-14 | §11 Detour detection | L604 | Route vs expected-route comparison with offline routing (OSRM/Valhalla) or straight-line x circuity bands | new for My Driver | later | P23 fuel-mileage | A7 | A fuel-gap explainer, not required by the answers; a self-hosted router costs server resources (A7). |
| S11-15 | §11 Offline maps | L605 | Self-hosted vector tiles (PMTiles) | new for My Driver | R1 | architecture | A7 | Required by the low-cloud goal (ML M9, ADR-003). |
| S11-16 | §11 iOS | L606 | iOS support; BSSID and mock flags do not exist on iOS | new for My Driver | R1 | architecture | A2 | The employer app runs on iPhone (A2); the driver app is Android only, so the iOS app needs none of the spoof signals. |
| S11-17 | §11 Duty model | L607 | Overnight and split shifts and on-call duty; duty sessions not bucketed by calendar day | new for My Driver | R1 | P25 workflow | — | Same as S3-28. |
| S11-18 | §11 Earnings view | L608 | Driver-facing earnings view (balance, upcoming bonus, rank); /ledger/me and /advances/me exist | new for My Driver | R1 | P26 pay-ledger | A5, A6 | "The driver sees the same record" (ML M3); the screen is X1, the data and rule are R1. |
| S11-19 | §11 Expense claims | L609 | Expense claims beyond fuel (tolls, parking, car wash) on the same ledger and receipt pipeline | new for My Driver | R1 | P26 pay-ledger | A5 | Same machinery as fuel claims at low marginal cost. |
| S11-20 | §11 i18n | L610 | i18n framework with template keys from the server, rendered on the client | new for My Driver | R1 | architecture | A1 | English primary and Urdu available (A1); EMS hard-codes Urdu in a few places (L463). |

### Part 2f: §12 portability summary (EI L616-637, with the overall findings L639-642)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| S12-01 | §12 Geofence rule | L618 | Geofence verdict rule R1 + BSSID + test vectors; ports as-is (logic), effort S | port as is | R1 | P22 integrity | — | Same as S2-06, S2-07, S2-08. |
| S12-02 | §12 OS geofence | L619 | OS geofence monitoring (confirm, hysteresis, dwell re-check, debounce); ports with changes (multi-fence, polygons), effort M | port with changes | R1 | P21 location-presence | A11 | Same as S2-02 to S2-05 and S2-17 to S2-19. |
| S12-03 | §12 Attendance | L620 | Punches, day rollup, shifts, adjustments; ports with changes, effort M-L | port with changes | R1 | P25 workflow | — | Same as S3-01 to S3-14. |
| S12-04 | §12 Pings | L621 | On-duty pings to intervals, coverage, sampler liveness; ports as-is (logic), effort S-M | port as is | R1 | P21 location-presence | — | Same as S3-16 to S3-18. |
| S12-05 | §12 Privacy bounds | L622 | Sample only on duty, max-duration failsafe, no locate-now; ports as-is (policy), effort S | port as is | R1 | P28 privacy | A12 | Same as S3-20 and S3-21. |
| S12-06 | §12 Travel | L623 | Breadcrumbs, path-sum, fuel estimate; ports with changes (trips for the whole duty, odometer and km/L), effort M | port with changes | R1 | P23 fuel-mileage | A4 | Same as S4-09 to S4-13 and S4-25. |
| S12-07 | §12 Anti-spoof | L624 | Anti-spoof flags, clock trust windows, effective time; ports as-is, effort S-M | port as is | R1 | P22 integrity | — | Same as S6-01 to S6-10. |
| S12-08 | §12 Hash chain | L625 | Hash-chained money ledger plus external anchor; ports as-is, effort M | port with changes | R1 | P26 pay-ledger | A5, A7 | Same as S6-11; the emailed anchor is replaced by an anchor channel that does not depend on a third-party API (A7). |
| S12-09 | §12 Ledger | L626 | Staff ledger, advances, payment-rail seam; ports as-is (reuse for incentives and fuel advances), effort M | port as is | R1 | P26 pay-ledger | A5 | Same as S10-24 to S10-27. |
| S12-10 | §12 Offline | L627 | Offline queues, one classifier, origin marker; ports with changes (SQLite-backed), effort M | port with changes | R1 | architecture | A7 | Same as S8-01 to S8-14. |
| S12-11 | §12 Lifecycle | L628 | Job lifecycle state machine and evidence gates; ports with changes (configurable checklists), effort M-L | port with changes | R1 | P25 workflow | — | Same as S5-01 to S5-13. |
| S12-12 | §12 Media | L629 | Media signed-upload pipeline; ports with changes (receipts, odometer photos; self-hosted S3), effort S-M | port with changes | R1 | architecture | A7 | Same as S10-29 to S10-33. |
| S12-13 | §12 Identity | L630 | Identity (PIN + JWT, throttle, revocation); ports with changes (household roles), effort S | port with changes | R1 | architecture | A7 | Same as S1-09 and S10-34. |
| S12-14 | §12 Tenancy | L631 | Tenancy plus append-only settings registry; ports with changes (real isolation), effort M | port with changes | R1 | architecture | A7 | Same as S9-03 to S9-06. |
| S12-15 | §12 Payroll | L632 | Payroll CSV plus variance report; ports with changes, effort S-M | port with changes | R1 | P26 pay-ledger | A5 | Same as S3-03 and S3-07. |
| S12-16 | §12 UI rules | L633 | Low-cognitive-load UI rules; ports as-is (as written principles, "the rule must be written down first"), effort S | port as is | later | architecture | X1 | Same as S7-01 to S7-14; parked (DOC decision 8). |
| S12-17 | §12 Push | L634 | Push (FCM) plus local geofence prompts; ports with changes, effort S-M | port with changes | R1 | architecture | A7 | Local prompts port (S10-04, S10-05); FCM does not (S10-01). |
| S12-18 | §12 Metrics | L635 | Tech metrics panel; ports with changes (base for scoring), effort S | port with changes | R1 | P27 rewards | A5 | Same as S10-22. |
| S12-19 | §12 Not applicable | L636 | WhatsApp customer messaging, appliance catalog, customers, bill/negotiate | not applicable | — | — | — | Repair-shop content (L636); a negotiated bill has no My Driver equivalent. |
| S12-20 | §12 Ops console | L637 | Ops console: optional, concept only, effort S | port with changes | later | architecture | A7 | Same as S1-06. |
| S12-21 | §12 Overall | L641-642 | Build the Rust test suite from attendance/tests/test_derive.py, shared/verdict.py and the route and path-sum tests in jobs/tests/test_service.py: the cheapest way to carry behaviour over | port as is | R1 | architecture | A11 | The written rules and their test cases are the best assets (L641-642). |

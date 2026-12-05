### Part 0a: the 12 ranked items (EI L55-70)

Each ranked row is a roll-up that points at the detail rows; the detail rows carry the owner's work.

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| RK-01 | Ranked 1 | L59 | Append-only staff ledger + hash chain + advances + PaymentRail (ready-made rail for employer-funded incentives and fuel or salary advances) | port with changes | R1 | P26 pay-ledger | A5, A7, A8 | A5 says the app holds and pays money; detail rows S10-24 to S10-27, S6-11, B1.4, B1.6, B2.8; the emailed anchor and the rail are re-decided (A7). |
| RK-02 | Ranked 2 | L60 | Daily earnings feedback with gross vs net and gain-only pushes (B1.3, B1.5) | port as is | R1 | P27 rewards | A5 | The cheapest motivational lever and the driver's reason to open the app (L60); same as B1.3 and B1.5; the loss-framing rule is overridden for deductions by A8 (C-02). |
| RK-03 | Ranked 3 | L61 | Clean-day bonus design (B1.1, B1.2, B1.8): derived progress, rolling window, stored awards, manager approval, published rules, "never pay on an unverified signal" | port with changes | R1 | P27 rewards | A5, A6 | Blueprint for employer-funded driver incentives (L61); same as B1.1, B1.2, B1.8. |
| RK-04 | Ranked 4 | L62 | "Work for the worker, not only on them" and additive-only money (B1.12, B1.11) | port with changes | R1 | P27 rewards | A5, A8 | The adoption principle ports as is (B1.12); the additive-only rule is changed by A8 (employer-confirmed deduction), see C-02 and B1.11. |
| RK-05 | Ranked 5 | L63 | Idempotent money writes with freeze, revisions and reason-required corrections (B2.1-B2.5) | port as is | R1 | P26 pay-ledger | A5 | Each fuel claim, cash hand-over or bonus has one writer, replays safely and freezes once approved (L63); same as B2.1 to B2.5. |
| RK-06 | Ranked 6 | L64 | Offline queue engine with one origin-aware error classifier (section 8, B6.5) | port with changes | R1 | architecture | A7 | Drivers spend hours in poor coverage and the design survived a fleet-wide outage (L64); same as S8-01 to S8-14 and B6.5. |
| RK-07 | Ranked 7 | L65 | Evidence verified by bytes plus resumable checklist wizard (B5.1, B5.4, B5.5): odometer photos, fuel receipts, pre-trip checklist, "already done" guard | port with changes | R1 | P25 workflow | A9 | Machinery for the product statement's SOP and fuel evidence (L65); same as B5.1, B5.4, B5.5 and S5-24. |
| RK-08 | Ranked 8 | L66 | Consent log + PII/pseudonymous zones + k-anonymity (B3.5, B3.11): proves tracking consent and lets a cross-household league exist without exposing households; resolves the EMS no-peer-comparison rule (B1.10) | port with changes | R1 | P28 privacy | A6, A10, A12 | Same as B3.5 and B3.11; the league is settled by A6 (C-01). |
| RK-09 | Ranked 9 | L67 | Versioned duty rules + corrections that can shorten a day (B3.14, B3.15) | port as is | R1 | P25 workflow | A5 | Drivers' schedules change and forgotten clock-outs are common (L67); same as B3.14 and B3.15. |
| RK-10 | Ranked 10 | L68 | Field-client replay tests + deploy-ordering rule + minimum-client-version endpoint (B8.2, B8.15) | port as is | R1 | architecture | A2, A12 | Phones lag the server and EMS has no forced-update path (L68); same as B8.2 and B8.15. |
| RK-11 | Ranked 11 | L69 | Device and service principals with webhook ingest (B3.16): the shape for a hardware GPS tracker, OBD-II dongle or fuel-card feed | port with changes | later | architecture | A4 | A4 says no car device now and leave room (L69); same as B3.16. |
| RK-12 | Ranked 12 | L70 | Self-host operations: no published ports, restore gate, backups with prune safety, off-box dead-man heartbeat, restore drills (B8.9-B8.11) | port with changes | R1 | architecture | A7 | Fits "little cloud dependency" (L70); same as B8.9, B8.10, B8.11. |

### Part 0b: the six "most valuable" ports (EI L78-84)

| Row | EI id | EI line | Item (short) | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| MV-1 | §0 item 1 | L79 | Three-state geofence verdict rule (shared/verdict.py) with cross-runtime test vectors | port as is | R1 | P22 integrity | — | Same as S2-06 to S2-08 (L79, L181). |
| MV-2 | §0 item 2 | L80 | On-duty ping to inside/outside/no_data/unknown interval algebra and sampler-liveness states (attendance/derive.py) | port with changes | R1 | P21 location-presence | — | Same as S3-16 to S3-18; "away" is redefined for trips (L257). |
| MV-3 | §0 item 3 | L81 | Route distance to fuel: breadcrumb path-sum, teleport filtering, circuity fallback (jobs/service.py derive_route, path_sum_m) | port with changes | R1 | P23 fuel-mileage | A4, A8 | Same as S4-09 to S4-13; odometer and km/L are added (S4-25). |
| MV-4 | §0 item 4 | L82 | Anti-spoof evidence model: mock-GPS flag, Wi-Fi BSSID, clock drift, trust windows, selfie, "flag, never block" | port with changes | R1 | P22 integrity | A7, A8, A9 | Same as S6-01 to S6-10 and NP-01 to NP-05; device integrity without Play Integrity is added (S11-13). |
| MV-5 | §0 item 5 | L83 | Hash-chained money ledger (attendance/chain.py) | port with changes | R1 | P26 pay-ledger | A5, A7 | Same as S6-11 and RK-01. |
| MV-6 | §0 item 6 | L84 | Hand-rolled offline queue design with one error classifier (syncClassification.ts) | port with changes | R1 | architecture | A7 | Same as S8-06 and RK-06. |

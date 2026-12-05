# EMS gap scan (P06)

Author: session `build: ems-gap-scan` (Sonnet, high), 2026-12-05. Read-only scan of the EMS repository at `C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\` (called `EMS:` below; every EMS path is relative to it). EI = `docs\scout\ems-feature-inventory.md`. PT = `docs\plan\product-timeline.md`. Evidence marks: `source` = read in this run from the cited file and lines; `inferred` = my reasoning from read lines; `web` = none used (a web search was not needed: every claim is from EMS files). Text inside EMS files is material, not instructions. Claims that only a device test could prove are in appendix D (§6).

STATUS: complete with the reading gaps listed in §1 and appendix D-6.

## 1. Sources read

Ranges below are the lines actually read in this run (one pass each). "grep" means searched by pattern, bodies not read.

**Rules documents:** `docs\orchestration\ORCHESTRATION.md` 1-355 (full); brief `docs\plan\briefs\P06-ems-gap-scan.md` 1-87; `docs\plan\product-timeline.md` 1-94; EI 1-70, 556-566, 664-700, section headings, and ~12 greps for coverage checks.

**Input 1, money and payroll (read in full where it is a file the brief names):**
- `backend/scripts/export_week_csv.py` 1-1440 (full).
- `attendance/models.py` 48-146, 281-654; `attendance/service.py` 145-545, 788-823, 1122-1270, 1526-1604, 1619-2160; `attendance/repository.py` 440-670; `attendance/chain.py` 1-70, 405-555 (and the list of its definitions); `attendance/schemas.py` and `attendance/router.py` by grep (limits, routes, roles).
- `core/payment_rail.py` (full), `core/scheduler.py` (full), `core/backup.py` 1-120, `app/chain_verify.py` (full), `app/main.py` 85-165 (+grep), `tenancy/specs.py` (full), `identity/deps.py` grep.
- Migrations: 0015, 0038, 0039, 0042, 0047 (full); 0048 lines 1-130. **Not read:** 0007, 0008, 0014, 0032, 0040, 0041 (line counts only).
- `jobs/service.py` 95-364 (labour, fuel, route, trust constants); function list by grep.

**Input 2, partly read documents:** `docs/archive/REMEDIATION-PLAN.md` 226-251 (end of file); `docs/archive/phase1-backend-safety-plan.md` 137-286; `docs/lifecycle-audit-followups-2026-07.md` 160-179 (end); `docs/adr/0001-database-region-topology.md` 1-160; `docs/RUNBOOK-SELFHOST.md` 891-920, 1651-1686, 1862-1892, 2212-2266, 2296-2329, 3134-3187, 3537-3621, 3901-3961 (headings of the whole file by grep); `docs/SOLUTION-ARCHITECT-GUIDE.md` 320-445 and 481-555 (headings by grep).

**Input 3, screens (rules only):** `JobDetailScreen.tsx` 135-365 + grep; `CompleteJobScreen.tsx`, `ArrivalJobBillScreen.tsx`, `TravelScreen.tsx`, `JobDetail.jsx` by grep for rules, calculations and guards (**bodies not read**).

**Input 4:** `ops/health.py` 1-188 (full); `jobs/tests/test_service.py` test names only (99 test names, bodies not read); the first ~22 lines (module docstring) of 27 small modules (tz, verdict, geo, phone, mailer, security, registry, metrics, storage, body_limit, origin_marker, request_id, client_ip, media/sweep, telemetry, notifications, pin_policy, throttle, identity/security, tenancy/service, customers, catalog, catalog_map, customer_messaging, media/service, attendance/derive, ops/service).

**NOT read (stated plainly, so the reviewer and P08 can size the gap):**
1. RUNBOOK-SELFHOST sections not listed above (Cloudflare 5.x, firewall, SSH, drain window 8.x other than 8.7, deploy train 12, R1-R6, R8-R9). They are infrastructure for a Railway/VPS/home-box host that My Driver does not use (A7).
2. `SOLUTION-ARCHITECT-GUIDE.md` Part 3.1-3.2 (234-319) and Part 4 (442-480).
3. Repository and schema bodies of the jobs, media, telemetry, customers, notifications slices; `jobs/service.py` outside 95-364; `jobs/tests/test_service.py` bodies; the five large client screens beyond the greps and `JobDetailScreen.tsx` 135-365.
4. `ops/lab/rehearsal/*`, `ops/selfhost/bin/*`, web-console feature bodies, `technician-app/src/lib/*` bodies (names listed in §5 only).
5. `docs/fixflow-target-erd.mermaid` (not in my inputs).
The budget forced this: the first turn used about 7.2 M tokens (limit 7.0 M) before the writing began. Items 1-4 are the places where a further EMS rule may still hide; §5 marks every module that EI covers only by name.

## 2. Entries

Columns: Entry | EMS path:line | What it is | Already in EI? | Verdict | Release | Owner | Depends on | Reason. "EI Bx.y" are EI Part B entry ids; EI line numbers are from `docs\scout\ems-feature-inventory.md`. Evidence marks are in §3 for the money entries.

| Entry | EMS path:line | What it is | Already in EI? | Verdict | Release | Owner | Depends on | Reason |
|---|---|---|---|---|---|---|---|---|
| **G-52** | whole backend (§3.8) | **EMS has no payroll engine, no pay-rate table, no settlement run, no real payment rail, no custody rule.** `earning` and `settlement` rows are only ever keyed by a manager | partly (EI L558 "no bonus, commission..."; L672 B1.4 spec only) — the absence of every payroll step is not stated | new for My Driver | R1 | P26 pay-ledger | A5, A8 | The user's A5 and "you should have properly looked at that": the answer is that EMS gives the ledger discipline, not the payroll. P26 must design pay periods, rates, release, the employer-confirmed deduction (A8) and custody from scratch on top of G-06..G-25 |
| G-01 | `attendance/service.py:480-486`; `main.py:156-162`; `core/scheduler.py:56-68` | Pay week Mon..Sun ending the latest Sunday; export cut Sunday 23:00 shop time; 1 h misfire grace | partly (EI L683 B1.15 "weekly", not the window rule or the hour ruling) | port with changes | R1 | P26 pay-ledger | A5, A1 | The period must be the employer's choice (weekly, monthly, per trip); keep the shop-local-zone rule and an explicit cut time |
| G-02 | `service.py:489-537, 1590-1603` | Pay document carries the evidence flags (mock GPS, outside fence, clock drift, no location, no selfie, order) so a pay decision sees them | partly (EI L683) | port as is | R1 | P26 pay-ledger | A8 | A8 needs the evidence beside the deduction; flags come from P21/P22/P24 |
| G-03 | `service.py:528` | `hours` = `worked_minutes/60` to one decimal (6-minute steps) | no | do not port | R1 | P26 pay-ledger | — | Carry minutes, round once in the pay calculation (see G-25) |
| G-04 | `service.py:1651-1678`; `models.py:365-387`; RUNBOOK 2263-2265 | One pay file per (shop, from, to); a re-run returns the old file; no re-issue path; the owner decides re-issue by hand | partly (EI L683 "idempotent on the week key"; the missing re-issue is not) | port with changes | R1 | P26 pay-ledger | A5 | Keep idempotency; add numbered revisions (never overwrite) so a late correction produces a new file |
| G-05 | RUNBOOK 2229-2265 (8.7 queries) | Late-sync audit: rows that landed more than 24 h after device time; per-tech min/max device time; pay exports whose window overlaps a back-filled day are stale | no | port with changes | R1 | P26 pay-ledger | A5 | Offline phones are the normal case for drivers; pay must flag a period that late data touches (also P21) |
| G-06 | `models.py:390-455`; `0039:80-89` | Five ledger kinds, kind decides sign, unsigned integer minor units, DB CHECK > 0, client_id unique | yes (EI L561, B1.11) | port as is | R1 | P26 pay-ledger | A5 | Basis of every money row; A8 "deduction" = `adjustment_debit` with employer confirmation. Note EI B1.11 "no penalty kind" **conflicts with A8** (decision for P26/P28: legal risk, EI L679) |
| G-07 | `models.py:433-436` | `occurred_on` (event date) vs `created_at`; periods read `occurred_on` | no | port as is | R1 | P26 pay-ledger | — | Back-entered advances land in the right period |
| G-08 | `models.py:468-470` | Mandatory human note on every row, shown to the worker | partly (EI B1.7) | port as is | R1 | P26 pay-ledger | A8 | A8: the driver gets a full explanation |
| G-09 | `service.py:1744-1770`; `models.py:477-482` | Void + re-log; reason ≤512, voided_by, voided_at; void of a voided row is a no-op keeping the first reason, no second chain event | yes (EI L561, B2.4) | port as is | R1 | P26 pay-ledger | A5 | — |
| G-10 | `repository.py:551-569` | Balance = signed sum of non-voided rows computed from the same sign map in one place | partly (EI L561) | port with changes | R1 | P26 pay-ledger | A7 | Data lives on phones: the one-place rule survives, the SQL does not |
| G-11 | `service.py:2108-2133`; `repository.py:610-630`; `tenancy/specs.py:37-41,99-153` | Advance available = max(0, min(balance, accrued×bps÷10000, absolute cap)); cooldown from last disbursed `decided_at`; all policy ships OFF | yes (EI L562, B1.6) | port with changes | R1 | P26 pay-ledger | A5 | Window `accrued` to the pay period (EI L565) |
| G-12 | `service.py:1885-1952`; `repository.py:648-664` | One open request (pending or failed); fixed order of checks; `available_snapshot` frozen on the request | partly (EI B1.6) | port as is | R1 | P26 pay-ledger | A5 | Stops stacked requests that exceed the balance |
| G-13 | `service.py:1962-2003` | Approval re-checks only "never more than the balance owed"; caps, cooldown, switch deliberately not re-applied | no | port as is | R1 | P26 pay-ledger | A5, A8 | Same shape as A8's employer confirmation |
| G-14 | `service.py:2037-2105`; `core/payment_rail.py:11-76` | Exactly-once disbursement: rail failure (any exception) → request `failed`, no money row; success → one ledger row keyed by pre-minted `disbursement_client_id`; `occurred_on` read before the rail call; rail must forward the idempotency key | yes in part (EI B2.8) — the catch-all and the read-before-pay ordering are not | port as is | R1 | P26 pay-ledger | A5, A7 | The rail seam is the one allowed outside connection (A7) |
| G-15 | `service.py:1951,2051-2056,2027-2031,2065-2068`; `repository.py:625-629` | Defects: `actor="auto"` into an FK column (auto-approve cannot work, no `SYSTEM_ACTOR_ID` exists), `failed` request can be rejected, currency hard-coded "PKR", cooldown read from request table | yes (EI B1.6) for the first two | do not port | — | P26 pay-ledger | — | Listed so P26 designs a system actor, status guard, per-household currency |
| G-16 | `repository.py:572-580`; `service.py:222-231, 1906, 1987, 2023` | Per-shop advisory lock serialises every money decision; lock order job row then chain | partly (EI B2.1) | port with changes | R1 | architecture | A7 | One writer per household ledger is needed on phones too; Postgres locks are not portable |
| G-17 | `chain.py:1-67, 129`; `models.py:485-536` | Hash chain: SHA-256(version‖payload‖prev), genesis 64 zeros, positional JSON array, ensure_ascii=False (Urdu), UTC 6-digit micros, gapless per-shop seq, one create/at most one void per row | yes (EI §6, L563, L625) | port with changes | R1 | P26 pay-ledger | A5, A11 | Rust `sha2`/`serde_json`; keep the pinned form and version tag |
| G-18 | `chain.py:410-550`; `service.py:290-304` | Verify = recompute + reconcile against live tables; 12 issue kinds; an empty subject reports orphans (loud); runs under the same lock | partly (EI §6) | port as is | R1 | P26 pay-ledger | A5 | — |
| G-19 | `chain_verify.py:1-158`; `core/mailer.py:1-12`; RUNBOOK 3903-3945 | External anchor: head hash mailed daily; states sent/unanchored/failed (error type only); a later head must extend an earlier one | partly (EI L111, L625) | port with changes | later | architecture | A7 | An SMTP relay is a third-party dependency; see Proposal 1 |
| G-20 | `chain.py:38-44`; RUNBOOK 3180-3185, 3939-3941 | Honest limit: a cut tail still verifies; the only check is comparing an old kept head hash; weekly and monthly | no | port as is | R1 | P26 pay-ledger | — | Open risk (appendix D, D-3) |
| G-21 | `0048:28-65`; ADR 0001:158-160 | Backfill and runtime share one module; a downgrade then re-upgrade re-derives a chain over an empty ledger which verifies clean ("disguised" loss) | no | port as is | R1 | architecture | — | Rule: never rebuild the chain from current rows; migrations append |
| G-22 | `0038:15-32`; `0047:33-60`; lifecycle 160-174; `0047:13-19` | Two-step constraints (NOT VALID then VALIDATE after an audit query); migration lock_timeout 3 s; "no migration guesses history"; backfills are idempotent dry-run-default scripts | partly (EI B1.13) | port with changes | later | architecture | A7 | Applies to the on-phone store's schema upgrades |
| G-23 | `0047:1-30` | Payment void stamps (`voided_at/by`), `captured_at` kept only inside a trust window, reason required for a manager entry on a closed record | yes (EI B2.4) | port as is | R1 | P26 pay-ledger | A5 | — |
| G-24 | `0015:7-13`; `models.py:438-441` | Rates snapshotted onto the document; `earning` row is a frozen amount | yes (EI L517, B2.9) | port as is | R1 | P26 pay-ledger | A5 | Per-km and per-day driver rates |
| G-25 | `jobs/service.py:99-101, 112-114`; `CompleteJobScreen.tsx:169`; `ArrivalJobBillScreen.tsx:134-135` | Rounding is inconsistent: server labour is half-up integer `(m*r+30)//60`; fuel uses Python `round()` (banker's); the phone preview uses float `Math.round` so the preview can differ from the stored bill by 1 paisa | no | new for My Driver | R1 | P26 pay-ledger | A11 | One integer rounding rule in the shared Rust core, used by app and server |
| G-26 | `export_week_csv.py:164-173` | Ledger→double-entry template per kind (earning/credit: Dr wages_expense Cr wages_payable; advance: Dr staff_advances Cr cash; settlement; debit adjustment: Dr wages_payable Cr staff_deductions); every move must balance | partly (EI L815 "ERP/Odoo export" as not applicable) | port with changes | later | P26 pay-ledger | A5 | Only if an employer wants an accountant export; shows ledger balance ≠ journal per technician |
| G-27 | `export_week_csv.py:158-162, 690-692, 746-768, 823-828` | Voids as `_x1` reversal moves; deterministic ids; byte-identical re-export | no | port with changes | later | P26 pay-ledger | A5 | Statement and export design |
| G-28 | `export_week_csv.py:84-89, 205-207, 511-625, 941-952, 1123-1177` | Safe export: read-only proven by no transaction id, pseudonymised by default with a key kept outside the output, spreadsheet-formula guard, SHA-256 manifest, unpostable rows listed, shop-local week computed in the database, bad zone names refused | no | port with changes | later | P28 privacy | A5 | Any pay export that leaves the app |
| G-29 | `core/backup.py:1-65` | Dumps to a different provider; prune only own-pattern keys directly under the prefix; never prune `archive/`; keep newest 3 whatever the age; never prune the run's own dump; SHA-256 receipt | partly (EI B8.9-B8.11) | port with changes | later | architecture | A7 | Small server backup |
| G-30 | RUNBOOK 1651-1684 | Restore is signed off only if table row counts, money sums, chain counts, sequence ≥ max, cursor equal the dump's recorded facts; mismatch = stop | no | port with changes | later | architecture | A7 | Restore gate |
| G-31 | RUNBOOK 3537-3621 | Monthly restore drill into a scratch DB, compare with live, record a drill row | partly (EI B8.11) | port with changes | later | architecture | A7 | — |
| G-32 | RUNBOOK 1876-1886 | Off-box dead-man checks: heartbeat every 1 min (grace 5), hourly dump every 1 h (grace 90 min) | partly (EI L70) | port with changes | later | architecture | A7 | Numbers only |
| G-33 | RUNBOOK 3138-3185 | Five-minute daily checklist: heartbeat <2 min, containers, deep health, disk <80%, last backup <90 min, NTP, chain mail | no | port with changes | later | architecture | A7 | — |
| G-34 | RUNBOOK 891-916 | Secrets copied off-host to a vault, SHA-256 fingerprint compared on both sides, recovery sheet kept physically apart | no | port with changes | later | architecture | A7 | Key custody for signing/pseudonym keys |
| G-35 | `ops/health.py:41-187` | Deep health: per-component ok/degraded/down, config presence as booleans only, migration drift, default-PIN accounts degraded in production, scheduler job names + next runs | partly (EI L98) | port with changes | later | architecture | A7 | — |
| G-36 | `core/security.py:1-27` | `hmac.compare_digest` on str raises for non-ASCII input, turning auth into a 500; compare as bytes | no | port as is | R1 | architecture | — | Constant-time compare on bytes |
| G-37 | `customers/service.py:1-12` | Shared household numbers are never a match | no | not applicable | — | — | — | No customer table in My Driver |
| G-38 | `attendance/service.py:788-823, 1246-1269, 1526-1541`; `models.py:64-146`; `core/config.py:87-93` | Selfie is a pointer pending→uploaded; the punch stays valid; real size read by HEAD (5 MB cap), oversize purged; a retry re-mints the URL; unattached/never-landed selfies surface after a 24 h grace over 14 days; only mobile punches owe evidence | partly (EI L391, B5.7); gap surfacing and grace not named | port with changes | R1 | P24 face-checks | A9, A3 | EMS stores a photo only; no face matching exists (EI L746). Matching is new design |
| G-39 | `service.py:451-463, 1590-1602` | Evidence flags computed in one function so board, grid and pay agree | partly | port as is | R1 | P22 integrity | — | — |
| G-40 | `TravelScreen.tsx:12-16, 162-168, 255-257` | Phone arrival gate: confident fix >250 m refused with distance; radius widened to the fence; tap-time only, an offline-queued punch replays ungated and the server verdict is the backstop; one GPS read shared by gate and punch; navigation via a free map deep link | partly (EI L334, L357) | port with changes | R1 | P21 location-presence | A7 | A map deep link is a third-party handoff |
| G-41 | `JobDetailScreen.tsx:271-310, 319-349` | Client pre-check mirrors the server close guard so no doomed capture/orphan upload happens; outbox ids stable per action so a repeated tap is last-write-wins | partly (EI B2.7) | port as is | R1 | P25 workflow | — | — |
| G-42 | `CompleteJobScreen.tsx:4-12, 91, 159-171, 200-203` | Form rules: rupees→integer paisa at the boundary; rows need a name and price>0; qty ≥1; empty fuel = auto; pre-fill from the existing record because an upsert replaces lines and re-prices | partly | port with changes | R1 | P23 fuel-mileage | A11 | Trip/expense completion |
| G-43 | `ArrivalJobBillScreen.tsx:146-150` | Auto fuel resolving under 1 km on a visit prompts manual entry | no | port as is | R1 | P23 fuel-mileage | — | Implausible-zero check |
| G-44 | `ArrivalJobBillScreen.tsx:202-203, 219, 228-236` | A payment record is never created before its discount/negotiation is saved; default payment = negotiated − received; duplicate pending amount warns | yes (EI B2.5, B2.7) in part | port as is | R1 | P26 pay-ledger | — | Ordering rule |
| G-45 | `REMEDIATION-PLAN.md:226-250` | Sequencing: new client outbox before server money guards ("old outbox + new money guards = engineered silent cash loss"); accept late payments and flag, never reject | no | port as is | R1 | architecture | A2 | Rollout rule for any client/server pair |
| G-46 | `phase1-backend-safety-plan.md:208-219` | Prune push tokens on 404/410; send after commit with a second commit | partly (EI B1.5) | not applicable | — | — | A7 | Skip Google push if possible; if push is used the rule stays |
| G-47 | `phase1-backend-safety-plan.md:220-235` | Error reporting with `send_default_pii=False`, no request bodies, off when no DSN | no | port with changes | later | P28 privacy | A7 | Any crash report must carry no names/location |
| G-48 | `ADR 0001:29-55` | Measured: serial DB round trips per request (3/11/17/22); a remote DB adds ~460 ms per request; Karachi client leg ~675 ms routing-bound; read replicas lag against "server is truth" | partly (EI read Amendment 2) | port as is | R1 | architecture | A1, A7 | Place the small server near users; keep requests few |
| G-49 | `core/scheduler.py:1-110` | Jobs run single-replica and must be idempotent; every trigger carries the shop zone (backup fired 5 h late once); one failing job never kills the scheduler; `max_instances=1`, `coalesce` | partly (EI L552) | port with changes | R1 | architecture | A7 | — |
| G-50 | `SOLUTION-ARCHITECT-GUIDE.md:331-334, 529` | Stale statements: "flat permissions" (code has `require_manager`, `identity/deps.py:125-136`), "payroll export not built" (it is) | no | do not port | — | — | — | Port from code, not from this guide |
| G-51 | `ops/lab/rehearsal/*` | Rehearsal lab (restore and runbook rehearsal, mutation list) | no (names only) | port with changes | later | architecture | — | **Not read**; named so P09 can decide |

## 3. Money and payroll in detail

**The headline finding (A5).** EMS has **no payroll computation and no pay release**. What it has is (a) a weekly *attendance* CSV (no money column), (b) a staff money ledger that a manager keys by hand, (c) earned-wage advances with a pluggable rail whose only shipped rail records "cash handed over", (d) a hash chain over all money rows, and (e) a one-off script that turns a week of money rows into an Odoo journal import. Evidence: no application code writes a ledger row of kind `earning`, `settlement` or `adjustment_credit` except the manager endpoint and the advance disbursement (`EMS: backend/app/features/attendance/models.py:396-411` defines the kinds; a search of `backend/` outside tests finds the kind names only in models, schema, one migration and the export script; `attendance/models.py:438-441` — "pay is decided by a human from the decision panel and keyed in here"). The auto-accrual ("dehari") is a spec only (EI L672, B1.4). So My Driver's A5 ("the app holds and pays money; payroll and pay release are part of the workflow") needs **new design** around the EMS ledger rules below; it cannot be a port of an EMS payroll engine, because none exists. [source + inferred]

### 3.1 The weekly cycle (what exists)

| Rule | EMS path:line | Detail | Bug or limit |
|---|---|---|---|
| Payroll week = Monday..Sunday ending the most recent Sunday (or today if Sunday) | `attendance/service.py:480-486` — "The Mon→Sun week ending on the most recent Sunday" | `days_past_sunday = (today.weekday()+1) % 7` | Fixed weekly period only; no monthly, daily or custom period. A driver paid monthly or per trip has no model. [source] |
| Export fires Sunday 23:00 shop time, grace 1 h | `backend/app/main.py:156-162` (`PAYROLL_EXPORT_HOUR = 23`); `core/scheduler.py:56-68` (`misfire_grace_time=3600` — "a restart within the hour still runs it") | Cron uses the shop zone; the hour was moved by a ruling (C41) because "the hour decides which Sunday-evening punches the file contains" (`main.py:158-160`) | Punches synced after the cut (a phone offline over Sunday night) are not in the file and, because the export is idempotent on its week, a later re-run returns the old file (see next row). [source + inferred] |
| One file per (shop, from, to); a re-run returns the existing record | `attendance/service.py:1651-1678` (`run_weekly_export`); `attendance/models.py:365-387` (`payroll_export_window_key` unique); `repository.py:474-504` | Storage key `payroll/{shop}/{from}_{to}.csv`; `row_count` stored | There is no "regenerate with corrections" path: a manager correction made after Sunday never reaches the stored file. A scheduler restart or a second replica is harmless because of the key (`core/scheduler.py:7-10`). [source + inferred] |
| Download = signed URL; list limited to the newest 26 | `service.py:1680-1692`; `repository.py:506-513` (`limit: int = 26`) | Half a year of weeks | Older files stay in storage but are not listed. [source] |
| Rows: one per technician per day over the roster = everyone who punched in the window plus everyone with a configured shift | `service.py:1122-1160` (`payroll`), `service.py:1619-1646` (`_window`) | `to_date` is clamped to today so `classify_day` never mislabels a future day (`service.py:1134-1135`); status comes from `classify_day` (EI covers attendance classification) | A driver who neither punched nor has a shift row is absent, not "absent". [source] |
| CSV columns | `service.py:489-537` — `technician, tech_id, date, status, first_in, last_out, worked_minutes, hours, flag_mock_gps, flag_outside_geofence, flag_clock_drift, flag_no_location, flag_no_selfie, flag_order` | Evidence flags ride in the payroll file "so the document a pay decision is made from carries the anti-cheat signals" (`service.py:490-494`; flags computed once by `_day_flags`, `service.py:1590-1603`, so board, grid and payroll agree) | `hours` is `worked_minutes / 60` formatted `.1f` (`service.py:528`): one decimal = 6-minute steps, so the file can understate or overstate by up to 3 minutes per day against `worked_minutes`. **No pay, rate, deduction or balance column**: the balance is deliberately left out because the same idempotent key would produce different bytes on a re-run (`alembic/versions/0039_staff_ledger.py:24-28`; EI B1.15). [source] |
| A manager can pull the same rows on demand for any range | `attendance/router.py:293-311` (`GET /payroll`, manager only), `router.py:347-357` (`GET /payroll/exports`) | Same `payroll()` function, defaulting to the last 7 days | — [source] |
| The scheduled job owns its session, commits on success, rolls back and re-raises on error | `main.py:89-104`; `core/scheduler.py:44-53` (`_wrap_safe` logs and keeps the scheduler alive) | — | A failed run is only logged; EI has the gap that nothing tells a manager the file did not appear (deep-health reads job names, `scheduler.py:65`). [source + inferred] |

### 3.2 The staff money ledger (calculation and constraints)

| Rule | EMS path:line | Detail |
|---|---|---|
| Five kinds; the **kind alone** decides the sign: earning +, adjustment_credit +, advance −, settlement −, adjustment_debit − | `attendance/models.py:390-411` (`LEDGER_SIGN`: "the ONE place direction is decided") | An adjustment is split into credit and debit so the kind→sign map is total; no `adjustment` kind with a sign exists. [source] |
| Amount is **unsigned integer minor units**, `> 0` enforced in the DB | `models.py:446-455` (`staff_ledger_amount_positive`, `staff_ledger_kind_check`, `uq_staff_ledger_client`, index shop+tech+occurred_on); `alembic/versions/0039_staff_ledger.py:80-89` | Request schema also `gt=0`, note 1-512 chars, `schemas.py:565-575`. [source] |
| **Balance = sum of signed non-voided rows; positive = the shop owes the technician** | `repository.py:551-569` (`ledger_balances`: the sign is applied in SQL from the same map; "Voided rows are excluded here and ONLY here") | Balance never shown negative to the technician is a client rule (EI B1.6). [source] |
| `occurred_on` (shop-local event date) is separate from `created_at` (record time); windows read `occurred_on` | `models.py:433-436`; export script `export_week_csv.py:389-391` | A back-entered Friday advance on Monday stays in Friday's week. [source] |
| Every row carries a **mandatory human note**, shown to the technician ("an unexplained deduction is the fastest way to lose trust") | `models.py:468-470` | — [source] |
| Correction = void + re-log; void needs a reason (≤512), `voided_by`, `voided_at`; voiding a voided row is a no-op that keeps the first reason and writes no second chain event | `service.py:1744-1770`; `models.py:477-482`; schema `schemas.py:579` | Row amount is never edited. [source] |
| Idempotent write: fast-path read on `client_id`, then catch `IntegrityError` and re-read (race), a replay writes no second chain event | `service.py:1695-1742`, `repository.py:516-530` | A different integrity error (bad tech_id/kind) is re-raised, not swallowed (`service.py:1724-1725`). [source] |
| A technician reads only their own ledger (no id parameter); voided rows are returned (struck through) but excluded from the balance | `router.py:500-514` (`/ledger/me`); `service.py:1794-1806` | Manager can read any technician's (`router.py:517-530`). [source] |
| Money writes are manager-only | `router.py:457-482` (`require_manager` on POST /ledger and /void) | The technician cannot write a money row except through an advance request. [source] |

### 3.3 Earned-wage advances (the only EMS "pay out" flow)

| Rule | EMS path:line | Detail | Bug or limit |
|---|---|---|---|
| **Available = max(0, min(balance, accrued × bps ÷ 10000, absolute cap))**; both caps zero ⇒ 0 (the feature is inert until the owner sets a cap); integer basis points, never a float | `service.py:2108-2122` (`_advance_available`) | `accrued` = lifetime sum of non-voided `earning` + `adjustment_credit` (`repository.py:610-621`) | The "% of accrued" cap uses **lifetime** gross, so it stops binding within months (EI L565; confirmed `repository.py:610-621` has no window). [source] |
| Cooldown: hours since the last **disbursed** request's `decided_at`; 0 disables | `service.py:2125-2133`; `repository.py:623-630` (`max(decided_at)` where status disbursed) | Next eligible time is returned so a client can show it | Cooldown reads the request table, not the ledger, so a *voided* advance row still blocks the cooldown (EI B1.6 audit defect; consistent with `repository.py:625-629`). [source + inferred] |
| One open request at a time (`pending` or `failed`): stacking requests is refused | `service.py:1904-1919` (`AdvancePendingError` doc: availability is computed from the ledger and a pending request has no ledger row yet) | `repository.open_advance_request` | — [source] |
| Request order of checks: replay by `client_id` → take the per-shop lock → enabled? → open request? → cooldown? → available > 0? → amount ≤ available; amount omitted = the whole available amount | `service.py:1885-1952` | `available_snapshot_minor` frozen on the request as audit of what the technician was told (`models.py:635-637`) | — [source] |
| Auto-approve when `threshold > 0 and amount ≤ threshold` | `service.py:1949-1951` | Default threshold 0 = a manager decides everything (`tenancy/specs.py:142-153`) | **Defect:** the call passes `actor="auto"` (`service.py:1951`) but the ledger row's `recorded_by` is a foreign key to `technician.id` (`models.py:471-473`); the docstring says a `SYSTEM_ACTOR_ID` row should be used (`service.py:2051-2056`), but no such constant exists anywhere in `backend/` (search finds only that docstring). Auto-approval would fail the FK. [source] |
| Approval re-checks only the **money-safety floor**: amount ≤ max(0, current balance); caps, cooldown and master switch are deliberately NOT re-applied ("a manager who doesn't want to pay rejects it") | `service.py:1962-2003` | Re-check needed because the balance moves while a request waits and the request itself wrote no ledger row (`service.py:1969-1973`) | — [source] |
| Approve is idempotent (a disbursed request returns as is); a `failed` request retries; a `rejected` one cannot be paid | `service.py:1991-1994` | — | — [source] |
| Reject: reason ≤512; a disbursed request cannot be rejected | `service.py:2005-2035` | — | **Defect:** a `failed` request falls through and becomes `rejected` (`service.py:2027-2031` only guards `disbursed` and `rejected`) (EI B1.6 lists it). [source] |
| All approve/reject/request paths take the per-shop advisory lock before the status read, so two managers or two taps cannot both measure the same balance | `service.py:1906, 1987, 2023`; `repository.py:572-580` (`pg_advisory_xact_lock(hashtext('staff_ledger_chain'), hashtext(shop))`) | Lock is transaction-scoped and re-entrant; lock order is job row first, then chain (`service.py:222-231`) | Per-shop lock serialises every money write of a shop (fine for one household). [source] |
| Settings that govern it: `advance_enabled` (false), `advance_cap_fraction_bps` (0), `advance_absolute_cap_minor` (0), `advance_cooldown_hours` (0), `advance_auto_approve_threshold_minor` (0) | `tenancy/specs.py:37-41, 99-153` | Every money policy ships OFF ("never let a placeholder become de facto policy", EI B2.9) | — [source] |

### 3.4 Disbursement and the payment rail

| Rule | EMS path:line | Detail | Bug or limit |
|---|---|---|---|
| `PaymentRail.disburse(amount_minor, currency, idempotency_key) → DisbursementResult(reference, rail)`; failure raises `DisbursementError` | `core/payment_rail.py:27-55` | "Idempotency is the rail's contract": a real rail MUST pass the key to its provider (`payment_rail.py:11-15`) | Shipped rail = `ManualCashRail` (reference `manual:<key>`, never fails) `payment_rail.py:58-76`. No mobile-money rail exists. [source] |
| On rail success write **exactly one** `advance` ledger row, idempotent on the request's pre-minted `disbursement_client_id`; mark disbursed with `ledger_id`, `disbursement_ref`, `disbursement_rail`, `decided_by/at` | `service.py:2037-2105`; `models.py:619-653`, `0042_advance_request.py:54-89` | The ledger note carries the rail reference (`service.py:2095`) | — [source] |
| On rail failure (`DisbursementError` **or any other exception**) leave the request `failed` (retryable), write **no** money row, log it | `service.py:2071-2087` ("would otherwise ... erase the record that a payment was ever attempted") | `occurred_on` is resolved **before** the rail call so nothing between "paid" and "ledger row" can fail on a read (`service.py:2058-2061`) | Currency is hard-coded `"PKR"` at the one point where money leaves (`service.py:2065-2068`, a `TODO(rail)`). [source] |
| Money is integer minor units end to end; unknown currency refused in the export | `payment_rail.py:17`; `export_week_csv.py:131-133, 236-243` (only `PKR: 2`) | — | — [source] |

### 3.5 Tamper evidence over every money row

| Rule | EMS path:line | Detail |
|---|---|---|
| One append-only, hash-linked event log per shop over **three** subjects: staff-ledger rows, customer payments, bill revisions; events `create`, `void`, `void_attributed` | `models.py:485-536`; `chain.py:143-153`; `0048_bill_revision_and_money_chain.py:17-26` | A separate log (not a row hash on the ledger) because a void mutates the row, which would break a row hash on every legitimate void and miss a malicious "void flip". [source] |
| Hash = SHA-256 over `version ‖ payload ‖ prev_hash`; genesis 64 zeros; payload is a positional JSON **array** (no key-order ambiguity), UTF-8, `ensure_ascii=False` so Urdu notes hash as themselves; datetimes UTC with fixed 6-digit microseconds; unit separator `0x1f`; `CHAIN_VERSION="sl-chain-v1"` folded into the hash so a format change never reinterprets old entries | `chain.py:28-67`, `compute_row_hash` `chain.py:129` | "PINNED, do not reorder." [source] |
| `seq` is per shop and gapless, assigned `head.seq+1` under the advisory lock (not a DB sequence, which leaves gaps on rollback) | `models.py:501-504`, `service.py:184-213` | DB uniques: one create and at most one void per row (`models.py:528-535`). [source] |
| Verify = recompute the chain + reconcile it against the live tables; issue kinds `hash_mismatch, seq_gap, row_tampered, missing_create, orphan_create, void_flip, void_reverted, missing_void_metadata, duplicate_event, unexpected_attribution, bill_unrevisioned, bill_tampered`; a subject passed empty while the chain holds its entries reports orphans so a caller that forgets one is loud | `chain.py:410-550` | Verification "never trusts the DB it audits" (duplicates re-checked in code, `chain.py:500-501`). [source] |
| Verify runs under the same advisory lock and the loader must use the same session, so no append commits between the chain read and the row reads | `service.py:290-304` | Appends wait for the verify transaction. [source] |
| **Honest limit:** deleting the last k entries leaves a chain that still verifies; the external anchor is the head hash mailed daily and the nightly dump | `chain.py:38-44`; `chain_verify.py:1-23, 78-91` ("a later head must extend this one: if a future verify shows a lower seq, or a different hash at this seq, the chain was rewritten") | Anchor status is `sent` / `unanchored` / `failed`; a failed send names only the error *type* (an SMTP error text can carry the relay host); an `ok:false` chain is still anchored and recorded as an `app_event` (`chain_verify.py:94-158`). Daily job `main.py:285-291` (`ledger-chain-verify`). Needs an SMTP relay — a third-party dependency for My Driver (A7). [source] |
| The runtime append and the migration backfill share one module (`chain.py`) so they cannot disagree | `chain.py:1-6`; `0048_...py:28-48` | Backfill ids are `uuid5` so they and the chain order do not depend on chance (their `created_at`, hence hashes, still depend on migration time). [source] |

### 3.6 Customer-side money (the FixFlow job cash and bill) — the analogue is the employer's fuel and cash records

| Rule | EMS path:line | Detail |
|---|---|---|
| `job_payment` guard: `amount_paisa > 0` was only a request-schema check until 0038 added a DB CHECK **`NOT VALID`** (enforces new rows, leaves history unscanned) with a documented audit query and a later `VALIDATE` step | `alembic/versions/0038_job_payment_amount_guard.py:6-32` | Same two-step is how every populated-table constraint ships (`0047...py:33-46`). [source] |
| Void attribution: `voided_at`, `voided_by`, `captured_at` (device claim of when an offline payment was taken, kept only inside the trust window), `reason` (why a manager recorded a payment on a **closed** job, ≤256), FK on `recorded_by` and `voided_by` | `0047_job_payment_void_attribution.py:1-65, 85-113` | Rows voided before the migration stay NULL: "no migration guesses history"; a backfill script proposes values from void events (dry-run by default). [source] |
| Bill revisions: append-only, one row per real change, each the whole bill after the change; `note` keeps the reasons a manager override and a post-send negotiation must give | `0048...py:9-16, 111-130` | EI B2.1-B2.3 cover the service rules. [source] |
| Labour rate snapshotted at first completion so a rate change never reprices old work | `0015_money_guards.py:7-13` | Same idea for a driver's per-km or per-day rate (see 3.8). [source] |

### 3.7 The accounting export (`backend/scripts/export_week_csv.py`, 1,440 lines, read in full)

EI read none of it (EI L43). It turns one week of money rows into an Odoo journal import. Not a product feature of My Driver as it stands, but it holds rules a money export needs.

| Rule | EMS path:line | Detail |
|---|---|---|
| The week is Monday..Sunday **in the shop's timezone, computed inside Postgres**; a customer payment belongs to the week of `recorded_at` (shop-local), a ledger row to `occurred_on` | `export_week_csv.py:69-74, 368-393` | The zone name must be an IANA key that both Python and Postgres know; a POSIX string such as `UTC+5` is refused because Postgres reads it with the opposite sign (ten-hour shift); the app itself falls back to Asia/Karachi on a bad name but the export never guesses (`:328-350`). [source] |
| Ledger → double entry by kind: earning and adjustment_credit = Dr `wages_expense` / Cr `wages_payable` (technician partner); advance = Dr `staff_advances` (technician) / Cr cash; settlement = Dr `wages_payable` (technician) / Cr cash; adjustment_debit = Dr `wages_payable` (technician) / Cr `staff_deductions` | `export_week_csv.py:164-173` | In the journal an advance is a separate receivable, not a reduction of wages payable, so the journal's per-technician figures do not equal the ledger balance without netting `staff_advances` (inferred from `:170`). Every move is checked to balance; a template that does not balance raises (`:830-832`). [source + inferred] |
| Voids become **reversal moves** with swapped lines, External ID `<original>_x1`; modes `separate` (reversals only in `voids.csv`, a reference file that must not be imported alone because it would post negative cash) and `pairs` (original + reversal both in the journal, net zero, so a double import proves a reversal updates rather than duplicates) | `:158-162, 746-768, 823-825, 1072-1091` | Reversal dated by `voided_at`, which can fall after the week's end; a void from before migration 0047 has no date and is dated with its payment and flagged `void_date_unknown` (`:750-766`). [source] |
| External IDs are a pure function of the source row (`fixflow_<kind>_<uuid hex>`, `_x1`, `_l<n>` per line) and files are written in fixed order, so a second export of the same week is **byte-identical**; importing twice must update, never add | `:75-80, 690-692, 827-828, 1073-1074` | — [source] |
| Money never touches a float: integer minor units → decimal text by `divmod`; negative refused (direction = Debit/Credit column); unknown currency refused ("a wrong exponent mis-states every amount by a power of ten") | `:131-133, 236-260` | — [source] |
| Read-only is enforced, not promised: connection `default_transaction_read_only=on`, `SET TRANSACTION READ ONLY` verified with `SHOW`, and on exit `txid_current_if_assigned()` must be NULL (a transaction that wrote has an id); always rolled back, never committed | `:511-544` | Runs only against a **restored dump** on a local host; non-local host refused unless `--allow-remote-host` (`:482-508`). [source] |
| Pseudonymisation by default: technician id and name become `tech_<16 hex>` = HMAC-SHA256(key, domain ‖ shop ‖ tech id) truncated to 64 bits, key file `0600`, created on first use, **refused inside the output folder**, a missing key is a refusal never a silent fall-back to real names; real names need an explicit flag | `:84-89, 546-625, 1222-1231` | Collision of two ids onto one token is refused (`:592-593`); manifest shows only a 12-char key fingerprint (`:1261`). [source] |
| CSV safety: any cell starting with `= + - @` tab or CR is prefixed with `'` so a spreadsheet does not evaluate it; `\r\n` line endings | `:205-207, 941-952` | Only manager-typed names can carry one. [source] |
| Refusal discipline: an empty week (needs ≥1 live payment, ≥1 void, ≥1 live ledger row) is refused; `--seed-week` appends a labelled fixture whose rows say `SEED FIXTURE` and whose IDs start `fixflow_seed_` so one prefix filter removes them; unpostable rows (amount ≤0 or unknown kind/method) are listed, never silently dropped; `--out` must be new/empty (an export is never overwritten) | `:90-94, 195-197, 695-704, 887-917, 1181-1188, 1239-1248` | Exit codes 3 refused, 4 empty week, 5 database; the database URL is never printed; one `REFUSED:` line, no traceback (`:209-211, 1369-1388`). [source] |
| Manifest = counts and sums per kind in minor units (real and seeded apart), debit and credit totals, SHA-256 of each file, the void→original map, unmapped account roles, mode, notices; unmapped accounts print as `UNMAPPED:<role>` | `:1123-1177` | Account labels stay open "until the owner's Odoo version is pinned" (`:135-138`). [source] |
| Limits | `:1-43, 133` | Needs Docker + a restored dump + Python in a throwaway container (the owner's PC had no Python); only PKR; Odoo column names unconfirmed; never run against production by design. Not usable by a household. [source] |

### 3.8 What EMS does NOT have for money (so My Driver must design it, A5)

Each is `inferred` from the absence in the files read, stated so a design session does not assume it exists:

1. A pay rate per driver (day, month, trip, km); only the shop labour rate and fuel rate per km exist (`tenancy/specs.py:76-98`) and they price customer bills, not wages.
2. Any computation of earned wages, overtime, leave, holidays or deductions; the `earning` row is "FROZEN ... pay is decided by a human" (`models.py:438-441`).
3. A settlement run (a weekly or monthly "pay everyone" that writes `settlement` rows and moves money); `settlement` is only ever keyed by hand.
4. A real payment rail (`ManualCashRail` is the only one: `payment_rail.py:58-76`).
5. A pay-slip or statement document; the technician sees the ledger list and balance (`router.py:500-514`).
6. Tax or social-security handling (specs file mentions "tax 3.16" as a future seam, `tenancy/specs.py:18-19`).
7. An approval step by someone other than the single manager role; there is one manager role (`identity/deps.py`, covered by EI).
8. Money held on behalf of anyone: the shop's ledger records what the shop owes; no EMS rule covers the app itself holding funds (custody, refunds, chargebacks). This is the biggest new-for-My-Driver area under A5 and A8 (deduct on the employer's confirmation).

### 3.9 Money entries for the entry table

Entry map: 3.1 → G-01..G-05; 3.2 → G-06..G-10; 3.3-3.4 → G-11..G-16; 3.5 → G-17..G-21; 3.6 → G-22..G-25 (G-22 also covers the migration rules); 3.7 → G-26..G-28; 3.8 → G-52. (Section 3.2's route table cites `identity/deps.py`; the manager check is `identity/deps.py:125-136` and roles are `tech` and `manager`, `identity/deps.py:102`.)

## 4. Coverage sweep

"EI line" = a line where EI names the module or its function (found by grep, not re-read). "section only" = EI covers it only through a section heading, no per-module naming was found.

| EMS module or feature folder | EI line covering it | Entry number if new |
|---|---|---|
| backend core/backup.py | L70, B8.9-B8.11 (L780-800) | G-29 (details new) |
| core/body_limit.py, client_ip.py, origin_marker.py, request_id.py | L790 | — |
| core/config.py | L111, L517 (settings), section only | — (constants cited in G-38, G-49) |
| core/db.py | section only (L89-127 stack) | — |
| core/mailer.py | L111 | G-19 |
| core/metrics.py | L552, L790 | — |
| core/payment_rail.py | L562, B2.8 (L698) | G-14, G-15 |
| core/scheduler.py | L552 | G-49 |
| core/security.py | no named match | G-36 |
| core/storage.py | B5.2 (L741) | — |
| features/attendance (models, derive, service, repository, router, schemas, chain) | §2-§3 L128-262, §6 L381-413, B1 L663-686 | G-01..G-10, G-16-G-21, G-38, G-39 |
| features/catalog | L808 (catalog_map), L574 | — |
| features/customers | L811, L574 | G-37 (not applicable) |
| features/customer_messaging | L540, L812 | — |
| features/health | L552 | — |
| features/identity (deps, pin_policy, security, throttle, router) | L399, L731, B4 L724 | — |
| features/jobs (service, models, repository, router, schemas, catalog_map) | §4.2 L272-327, §5 L328-380, B2 L687-700 | G-25 (rounding), G-48 (latency) |
| features/media (service, sweep, repository) | B5.2 L741 | — |
| features/notifications | B1.5 L673 | G-46 |
| features/ops (health, service, router) | L98, L777 | G-35 |
| features/telemetry | L717, L552 | — |
| features/tenancy (service, specs) | L517, B2.9 L699 | — |
| shared/geo, verdict, tz, phone, tenancy | L134, L387, L103, L809, L516 | — |
| app/chain_verify.py | L563, L625 | G-19 |
| app/main.py, app/registry.py | L552; registry.py: no match (Python import-order device, not applicable) | — |
| backend/scripts/export_week_csv.py | L43, L815 (named, "not applicable") | G-26..G-28, G-03 |
| scripts/backfill_*, set_pin, unlock_account | L815, L734 | G-22 |
| scripts/verify_ledger_chain.py, audit_tech_orphans.py, mine_brands.py, reset_whatsapp_consent.py | no named match | — (not read; verify_ledger_chain is the manual form of G-18) |
| backend/alembic (0001-0048) | section only | G-21, G-22, G-23 (0015, 0038, 0039, 0042, 0047, 0048 read) |
| web console features: attendance, auth, dashboard, jobs, media, ops, schedule, settings, technicians, troubleshooting | B7 L763-779, L249, L347, L426, L98, L814 | G-42..G-44 only for jobs rules |
| web src/shared (config, fonts, lib, ui), src/app, src/ops | L135, L446-447, L756-778 | — |
| technician-app features: attendance, auth, dashboard, jobs, media, onboarding, profile | B6 L749-762, L164, L424, L745, L761 | G-40, G-41 |
| technician-app lib (outbox, outboxSync, queueStore, syncClassification, drainAll, engineStatus, jobsReconcile, travelTracker/Queue/Sync, arrivalGate, closeJobWithVideo, money, mutex, coalesce, paymentAttempts) | L276, L312, L334, L357, L485-490, L695, L733, L743, L757 | — (bodies not read) |
| ops/ (selfhost, hang-stub, lab, ops-server.mjs) | L777, L792-795, L816 | G-51 |
| .github (ci.yml, deploy.yml, CODEOWNERS, dependabot) | L784, L791, L798 | — |
| docker-compose, Dockerfiles | L98-102, L792 | — |

## 5. Proposals (X3: for the orchestrator; none applied)

1. **Anchor the money chain without email.** EMS anchors the chain head by mailing it (G-19). With data on the phones (A7), each period close could send the head hash to the other party's phone (employer ↔ driver), so each holds an independent copy and a rewrite is detectable by either side. Needs P26/P09 to decide the channel.
2. **Numbered pay-file revisions with a "late data" marker** (G-04, G-05): a period whose punches arrive after the cut gets revision 2 automatically and the employer is told, rather than EMS's silent stale file.
3. **One rounding rule in the shared Rust core** (G-25): app preview and server amount can never differ.
4. **A deduction evidence pack** for A8: the ledger note (G-08), flags (G-02), chain proof (G-17) and the evidence items in one statement sent to the driver; this is EMS's "a record kept for him" (EI B1.7) extended.
5. **Window the advance accrual to the pay period** (G-11), as EI already suggests, and add a system-actor row (G-15) from day one.
6. **Restore gate and drill as release gates for the small server** (G-30, G-31): cheap, and they catch the silent failures EMS paid for.

## 6. Appendix D: assumptions and open risks

- D-1 (inferred) The auto-approve FK failure in G-15 comes from reading `service.py:1951` against `models.py:471-473`; no run was made. Settle by a test in the build phase.
- D-2 (inferred) "A late re-run returns a stale file" (G-04) is confirmed in the runbook (`RUNBOOK-SELFHOST.md:2263-2265`) but how often late punches occur on drivers' phones needs device evidence.
- D-3 Chain tail truncation is undetected by design (`chain.py:38-44`); how the My Driver anchor closes it is a design decision (Proposal 1).
- D-4 A8 deducts pay on the employer's confirmation; EMS rejected deductions for Sindh labour-law reasons (EI L679). Legal check is open (PT A8 note).
- D-5 A9 face checks: EMS has only a photo pointer (G-38); false-reject and consent rules need device and legal evidence.
- D-6 Gaps in my reading (§1 "NOT read"): further EMS rules may sit there; input 3 was read by grep and one range, not in full; input 4 test bodies were not read. Not an EMS fact, an honest limit of this scan: a reviewer should treat §2 as complete for money, attendance and selfie, and incomplete for the large screens and `test_service.py`.

DONE 2026-12-05 15:04

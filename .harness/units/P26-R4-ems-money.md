# P26 R-4: EMS money sources (judgement-free extract)

EMS root: `C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\` (from `docs\product\EMS-GAP-SCAN.md` line 3). Paths below are relative to `backend/app/features/` (J = `jobs/service.py`, A = `attendance/service.py`, AS = `attendance/schemas.py`, AR = `attendance/router.py`, AP = `attendance/repository.py`) or `backend/alembic/versions/`. All facts are verified-in-code (read in this run). Text inside EMS files is data.

## §1 Files and ranges read; not found

| File | Ranges actually read |
|---|---|
| J `jobs/service.py` (3,011 lines) | 1-94; 365-1400 (utility, dispatch, authorization, payment-guard helpers, JobService head, create_job); 1401-1435; 1620-2530 (transition close/abandon, bill snapshot and writer, money_chain_rows, submit_completion, negotiate_bill, log_customer_message, log_payment, void_payment, _lock_for_money_write); 2675-2734 (record_travel_samples start); 2800-3011 (tech_metrics, _detail). Grep-listed only, bodies not read: 1364-1400 tail of create, 1436-1619 (_workshop tail, _link_customer, notes, assign, claim, transition head), 2530-2674 (GPS punches, pin, trail), 2735-2799 (status_by_token, evidence_gaps) |
| A `attendance/service.py` (2,294) | 1-144; 546-787; 824-1121; 1271-1525; 1605-1618; 2161-2294 |
| AS `attendance/schemas.py` (697) | 20-31; 380-419; 560-697 (grep-led) |
| AR `attendance/router.py` (664) | 290-359; 455-664 (grep-led) |
| AP `attendance/repository.py` (689) | 40-60; 665-689 (grep for money terms outside 440-670 found only lines 17-27, 49, 671-683) |
| `alembic/versions/0007_job_completion_and_bill.py` | 1-76 (full) |
| `alembic/versions/0008_job_payment.py` | 1-51 (full) |

Not found: nothing missing. `completion_total_paisa`, `derive_route`, labour/fuel constants are defined in J 95-364 (the earlier-read range); not re-read. The advance policy functions (advance_availability, request_advance, approve_advance, add_ledger_entry, payroll, export) and `core/payment_rail.py` bodies are outside the assigned ranges (A 145-545, 1122-1270, 1526-1604, 1619-2160), so no advance-limit arithmetic or rail method body appears here; only names, imports and route/schema surfaces.

## §2 Rules table

| # | path:line | verbatim quote (short) | what the rule does |
|---|---|---|---|
| 1 | 0007:25-26 | `bill_original_paisa ... BigInteger`, `bill_negotiated_paisa` | Job bill figures are stored as integer paisa (nullable BigInteger). |
| 2 | 0007:27-32 | `bill_status String(16) ... server_default 'none'` | Job has a bill_status column defaulting to 'none'. |
| 3 | 0007:41 | `fuel_paisa BigInteger nullable=False default 0` | job_completion stores fuel in paisa, default 0. |
| 4 | 0007:40 | `time_spent_mins Integer ... default 0` | job_completion stores minutes spent, default 0. |
| 5 | 0007:51 | `UniqueConstraint("job_id", name="uq_job_completion_job")` | One completion per job. |
| 6 | 0007:63-64 | `qty Integer default 1`, `unit_paisa BigInteger default 0` | job_material lines carry qty and unit price in paisa. |
| 7 | 0008:31-32 | `amount_paisa BigInteger nullable=False`; `method String(16) default 'cash'` | job_payment amount is integer paisa; method defaults to cash. |
| 8 | 0008:42 | `method IN ('cash', 'card', 'online')` | Payment method is limited to cash, card, online (check constraint). |
| 9 | 0008:40-41 | `voided Boolean default false`, `void_reason String(256)` | Payments are voided by flag with a reason, not deleted. |
| 10 | 0008:43 | `UniqueConstraint("client_id", name="uq_job_payment_client")` | A payment client_id is unique (idempotency key). |
| 11 | J:19-30,79-86 | `KEY_FUEL_RATE_PAISA_PER_KM`, `KEY_LABOUR_RATE_PAISA`, `KEY_NEGOTIATE_TECH_DISCOUNT_CAP_MINOR` | Labour rate, fuel rate and technician discount cap are per-shop tenancy settings. |
| 12 | J:20-26 | `MoneyChain, MoneyChainRows, PaymentRowView, BillRevisionView` | Jobs imports the attendance-owned money chain (hash chain) types. |
| 13 | J:756-757 | `_MAX_PAYMENT_REASON = 256` | Payment/void/correction reason is at most 256 chars. |
| 14 | J:910-922 | `return principal is None or principal.role != "manager"` | Only a manager may record or void a payment on a closed job; technician or no principal is refused. |
| 15 | J:925-934 | `_check_payment_replay ... existing.job_id != job_id or existing.amount_paisa != amount_paisa` | Re-sending a payment client_id for same job and amount is a replay; any other reuse is a 409 conflict. |
| 16 | J:981-997 | `jobs_payment_backdate_ceiling_hours` / `jobs_payment_future_tolerance_seconds` | A payment's device capture time is kept only inside a back/forward window; outside it the payment is dated by the server. |
| 17 | J:1000-1013 | `_claim_in_utc` | An untrusted capture claim is kept in the event payload as ISO UTC, or dropped on overflow; never refuses a payment. |
| 18 | J:1098-1102 | `MoneyChain(self._repo.session)` | The money chain is built on the repository's session so appends commit with the row. |
| 19 | J:1413-1423 | `_money_rates ... effective_int(... KEY_LABOUR_RATE_PAISA)` | Labour and fuel rates are read from per-shop settings; env vars are seed defaults only, no fallback. |
| 20 | J:1647-1648 | `close requires the work-completion form (or abandon)` | A normal close needs a completion; abandon is the no-completion exit. |
| 21 | J:1649-1658 | `"closed_at": now ... "abandoned": True` | Close and abandon both set status closed. |
| 22 | J:1693-1704 | `_bill_snapshot ... sorted(...) labour=completion.labour_rate_paisa ... fuel=completion.fuel_paisa` | A bill revision records sorted material lines, labour rate, minutes, fuel, fuel basis and fuel rate. |
| 23 | J:1717-1733 | `THE one writer of job.bill_original_paisa, bill_negotiated_paisa, bill_status and bill_sent_at` | All bill column writes go through one function that appends a revision. |
| 24 | J:1727-1731 | `A change that changes nothing writes nothing` | An unchanged bill writes no revision. |
| 25 | J:1755-1758 | `if new_negotiated is not None: row.bill_status = "negotiated" elif new_original ... "generated"` | bill_status becomes negotiated if a negotiated figure exists, else generated if an original exists. |
| 26 | J:1764 | `rev=(latest.rev + 1) if latest is not None else 1` | Bill revisions are numbered from 1 per job. |
| 27 | J:1780-1782 | `self._money_chain.bill_revised(...)` | Each bill revision appends a money-chain entry. |
| 28 | J:1823-1824 | `job is closed — the completion can no longer be changed` | A closed job's completion is refused (409). |
| 29 | J:1835-1837 | `try_lock_unclosed(row.id)` | Completion takes the job row lock via conditional UPDATE before reading; a concurrent close wins. |
| 30 | J:1859-1878 | `frozen`: bill_sent_at set / negotiated figure / any non-voided payment | A resubmitted completion is frozen once the bill was sent, a figure negotiated, or a non-voided payment exists. |
| 31 | J:1891-1892 | `_is_identical_completion ... return await self._detail(row)` | An identical resubmit of a frozen completion is an idempotent success writing nothing. |
| 32 | J:1893-1894 | `if not is_manager: raise JobConflictError(frozen)` | A non-manager edit of a frozen bill is refused. |
| 33 | J:1899-1909 | `note ... JobReasonRequiredError ... kind = "override"` | A manager's correction of a frozen bill needs a reason (max 256); revision kind is override. |
| 34 | J:1911-1924 | `Snapshot BOTH money rates at FIRST submission` | Labour and fuel rate per km are copied onto the completion at first submit and reused on resubmits. |
| 35 | J:1938-1939 | `fuel_paisa, fuel_basis, fuel_distance_m = body.fuel_paisa, "manual", None` | An explicit fuel figure (including 0) is stored with basis "manual". |
| 36 | J:1928-1932,1953-1958 | `bill the derived ROUND TRIP ... else 0, None, None` | If fuel is omitted, bill derived round-trip route fuel; no route gives 0. |
| 37 | J:1933-1934 | `circuity factor is deliberately NOT snapshotted` | Circuity factor is a distance-model parameter, not snapshotted with the rates. |
| 38 | J:1982 | `original = completion_total_paisa(body, completion.labour_rate_paisa, fuel_paisa)` | Original bill total comes from completion_total_paisa (body, pinned labour rate, fuel). |
| 39 | J:1995-2003 | `Work completed — bill Rs {original // 100:,}` | Event text shows rupees as paisa integer-divided by 100. |
| 40 | J:2013-2020 | `payload={"fuel_paisa", "fuel_basis", "fuel_distance_m", "outbound_m", "return_m", "override"}` | Each completion event records fuel provenance and an override flag. |
| 41 | J:2041-2045 | `row.job_type != "home-visit" and ... try_transition(... "ready")` | Completion moves a non-home-visit job open/waiting to ready, server-side. |
| 42 | J:2060 | `payload={"auto": True}` | The auto ready event is marked auto so no customer message is sent. |
| 43 | J:2097-2099 | `sorted((m.name.strip(), m.qty, m.unit_paisa) ...)` | Identical-completion test compares material lines as a multiset. |
| 44 | J:2113-2127 | `Who — the job's assigned technician or a manager` | Negotiation allowed to the job's technician or a manager. |
| 45 | J:2114-2117 | `Below the original — accepted and FLAGGED, never refused for want of a note` | A negotiated figure below the original is accepted and flagged. |
| 46 | J:2149-2153 | `the bill can no longer be renegotiated` | Negotiation on a closed job is refused (409). |
| 47 | J:2159-2160 | `no bill yet — submit the completion form first` | Negotiation needs an existing original bill. |
| 48 | J:2163-2166 | `bill_sent_at is not None ... is_manager and note is None` | After the bill was sent, a manager must give a note to change the figure. |
| 49 | J:2167-2184 | `capped = reference - amount_paisa ... if cap > 0 and capped > cap: raise JobForbiddenError` | A technician's discount above the shop cap (cap > 0) is forbidden; cap 0 means no cap. |
| 50 | J:2169-2172 | `reference = max(original, first) if first is not None else original` | Cap is measured against the larger of current original and the first original since a manager last set the bill. |
| 51 | J:2203-2215 | `"below_original", "discount_paisa", "reason_missing", "by_manager"` | Negotiation event payload records original, negotiated, prior, discount, missing-reason and manager flags. |
| 52 | J:2260-2264 | `if kind == "bill" and row.bill_sent_at is None: ... _write_bill(row, kind="send", sent_at=now)` | The first bill send stamps bill_sent_at and writes a send revision (allowed after close). |
| 53 | J:2282-2289 | `Idempotent on client_id ... two layers of dedup` | A payment dedups on client_id by lookup plus IntegrityError recovery. |
| 54 | J:2337-2346 | `existing.recorded_by == actor ... _with_receipt(..., replayed=True)` | A replayed payment returns success with a receipt marked replayed; recorder's replay is answered before the actor guard. |
| 55 | J:2347-2349 | `_lock_for_money_write(row, principal, "a payment can no longer be logged")` | A payment takes the job row lock; a technician on a closed job gets 409. |
| 56 | J:2356-2361 | `a payment on a closed job needs a reason`; length > 256 refused | A closed-job payment (manager only) needs a non-blank reason of at most 256 chars. |
| 57 | J:2362 | `stored_reason = reason if job_closed else None` | On an open job the reason is ignored and not stored. |
| 58 | J:2366-2376 | `JobPayment(job_id, client_id, amount_paisa, method, recorded_by, captured_at, reason)` | A payment row stores those fields. |
| 59 | J:2391-2393 | `self._money_chain.payment_created(...)` | Each new payment appends a money-chain entry once. |
| 60 | J:2394-2399 | `payload {payment_id, amount_paisa, method, job_closed}` | Payment event payload holds ids, amount, method, closed flag (plus captured_at_claimed when untrusted). |
| 61 | J:2405-2407 | `Payment Rs {amount_paisa // 100:,} ({method})` | Payment event text shows rupees; closed-job text appends the reason. |
| 62 | J:2454-2456 | `a void needs a reason` | A void needs a non-blank reason. |
| 63 | J:2457 | `voided_by = principal.tech_id if principal is not None else actor` | voided_by is the principal's id, never from the request body. |
| 64 | J:2463-2464 | `if payment.voided: return await self._detail(row)` | Voiding a voided payment is a no-op keeping the first reason. |
| 65 | J:2465-2468 | `_lock_for_money_write ... try_void_payment(... voided_by=voided_by)` | Void takes the job lock and flips voided conditionally on voided = false. |
| 66 | J:2476-2478 | `payment_voided(...)` | Only the request that flipped the void appends a money-chain entry. |
| 67 | J:2516-2524 | `_closed_job_refuses_money_write ... lock_job_status` | Non-managers take the unclosed-only lock; a manager takes the same lock without the status predicate and learns whether the job was closed. |
| 68 | J:2812-2814 | `Per-principal window stats a HUMAN decides pay from — never a formula` | tech_metrics is a pay decision aid, not a pay calculation. |
| 69 | J:2816-2818 | `Revenue attributes by job_payment.recorded_by` | Revenue per technician is the sum of non-voided payments by recorder; manager-recorded cash shows as manager rows. |
| 70 | J:2841-2842 | `start_date = from_date or (end_date - timedelta(days=6))` | Default metrics window is the last 7 days in the shop's timezone ("the attendance payroll precedent"). |
| 71 | J:2849-2855 | `Local-midnight bounds, half-open [start, end)` | The window is half-open local-day bounds converted to UTC. |
| 72 | J:2893-2902 | `unattributed_paisa` | Payments with no recorder are totalled as unattributed. |
| 73 | J:2937-2940 | `total_revenue_paisa=sum(...) + unattributed_paisa` | Report total = per-row revenue plus unattributed. |
| 74 | J:2989-2996 | `received = sum(... if not p.voided)`; `payable = negotiated if not None else original or 0`; `balance = payable - received` | Job balance is payable (negotiated, else original) minus non-voided payments. |
| 75 | A:27 | `from app.core.payment_rail import DisbursementError, PaymentRail, get_payment_rail` | Attendance imports the payment-rail interface, a disbursement error type and a factory. |
| 76 | A:102-108 | `KEY_ADVANCE_ABSOLUTE_CAP_MINOR, KEY_ADVANCE_AUTO_APPROVE_THRESHOLD_MINOR, KEY_ADVANCE_CAP_FRACTION_BPS, KEY_ADVANCE_COOLDOWN_HOURS, KEY_ADVANCE_ENABLED` | Advance policy is five per-shop settings: enabled, absolute cap, cap fraction (bps), cooldown hours, auto-approve threshold. |
| 77 | A:42-53 | `LEDGER_SIGN, AdvanceRequest, PayrollExportRecord, StaffLedger, StaffLedgerChain` | Attendance owns the staff ledger, its hash chain, advance requests and payroll export records. |
| 78 | A:123-142 | `DEFAULT_MAX_SELFIE_BYTES = 5 * 1024 * 1024`, drift 120 s, selfie grace 24 h, ping interval 5 min, ping backdate 240 h, away flag 30 min | Attendance tuning constants (not money). |
| 79 | A:560-563 | `The advance disbursement rail (3.4). Defaulted lazily to manual-cash ... self._rail = rail or get_payment_rail()` | The service takes an injectable rail, defaulting to a manual-cash rail. |
| 80 | A:825-865 | `create_adjustment ... source="manual" ... create_adjustment(original_event_id, new_event_id, manager_id, reason)` | A manager attendance correction appends a new manual punch event plus an audit row; the log is never edited. |
| 81 | A:1058-1061 | `if roll.status != "holiday": working += 1`; `in ("present","field","half"): present += 1` | Month grid counts working days as non-holiday and present days as present, field or half. |
| 82 | A:1088 | `classify_day(day, punches, shift)` | Day status (present/field/half/absent/holiday/leave) comes from classify_day; worked_minutes is carried on each day row. |
| 83 | A:1272-1287 | `DEFAULT_SHIFT.start_local ... working_days ... grace_minutes` | A tech with no shift row gets DEFAULT_SHIFT (start, end, working_days, grace_minutes). |
| 84 | A:1610-1613 | `shop_today ... for callers outside a request (the payroll job)` | A shop-local today is provided for the payroll job. |
| 85 | A:2166-2191 | `_effective_time ... [server_now - backdate_ceiling, server_now + future_tolerance]` | Punch effective time uses the device clock only inside that window, else server time (D8). |
| 86 | A:2273-2276 | `_local_day_window_utc` | A day is local midnight to next local midnight, in UTC. |
| 87 | AS:27 | `LedgerKind = Literal["earning","advance","settlement","adjustment_credit","adjustment_debit"]` | The five staff-ledger kinds. |
| 88 | AS:25-26 | `The kind carries the row's direction (the amount is always unsigned)` | Ledger amounts are unsigned; kind gives direction via LEDGER_SIGN. |
| 89 | AS:567-574 | `client_id UUID; tech_id 1-64; kind; amount_minor gt=0; occurred_on date; note 1-512; shop_id` | A ledger entry request: idempotent on client_id, positive amount, a date, a required note of 1-512 chars. |
| 90 | AS:578-579 | `LedgerVoidRequest.reason min_length=1, max_length=512` | A ledger void needs a reason of 1-512 chars. |
| 91 | AS:582-599 | `signed_minor ... voided ... void_reason` | A ledger row view carries a server-computed signed amount, voided flag and void reason. |
| 92 | AS:602-608 | `Positive balance = the shop owes him` | Ledger balance positive means the shop owes the technician. |
| 93 | AS:626-643 | `ChainVerifyResult ... ledger_row_count, payment_row_count, bill_revision_count, head_hash, head_seq` | The chain verify result reports counts, head hash and seq, first break and issues for the staff ledger, payments and bill revisions. |
| 94 | AS:647-661 | `AdvanceAvailability: enabled, available_minor, accrued_minor, balance_minor, absolute_cap_minor, cap_fraction_bps, cooldown_hours, cooldown_active, next_eligible_at` | The advance availability read exposes those fields. |
| 95 | AS:649-650 | `available_minor is already floored at zero` | Available advance is never shown negative. |
| 96 | AS:655-656 | `accrued_minor # gross credits earned (earning + adjustment_credit)`; `balance_minor # net of advances/settlements` | Accrued = earning plus adjustment_credit; balance is net of advances and settlements. |
| 97 | AS:664-671 | `amount_minor: int \| None gt=0 ... omit it to request the full currently-available amount` | An advance request may omit the amount to ask for the full available figure; client_id dedups a retry. |
| 98 | AS:674-675 | `AdvanceRejectBody.reason min_length=1, max_length=512` | A rejection needs a reason of 1-512 chars. |
| 99 | AS:678-697 | `status: pending/disbursed/failed/rejected; available_snapshot_minor; decided_by/at; reject_reason; ledger_id; disbursement_ref; disbursement_rail` | An advance request records status, the availability at request time, decision actor/time, reject reason, ledger link and disbursement ref and rail. |
| 100 | AS:680-682 | `failed is retryable` | A failed advance can be retried. |
| 101 | AS:383-399 | `PayrollDay: tech_id, date, status, first_in, last_out, worked_minutes, flagged_* ` | The payroll export row is per tech per day: attendance status, times, worked minutes and six evidence flags; no money columns. |
| 102 | AS:382,402-406 | `Payroll export (ERP / Sunday cycle)`; `PayrollExport: shop_id, from_date, to_date, rows` | The export is a date range of day rows; the schema comment names a "Sunday cycle". |
| 103 | AS:409-417 | `PayrollExportFile: id, from_date, to_date, row_count, created_at, download_url` | A generated weekly CSV is on record with a signed download URL. |
| 104 | AR:293-310 | `GET /payroll ... end_date = end or today(UTC); start_date = start or end_date - 6 days` | The payroll export defaults to the last 7 days (UTC date); manager only. |
| 105 | AR:347-357 | `GET /payroll/exports ... require_manager` | Manager lists generated weekly payroll CSVs, newest first. |
| 106 | AR:458-473 | `POST /ledger ... require_manager ... service.add_ledger_entry(body, actor=principal.tech_id)` | Only a manager adds a staff-ledger row (advance, earning, settlement); the actor is the principal. |
| 107 | AR:476-497 | `POST /ledger/{entry_id}/void ... require_manager`; 404 if not found | Only a manager voids a ledger row, append-only. |
| 108 | AR:500-514 | `GET /ledger/me ... days 1-365, default 90`; no path parameter | A technician reads only own ledger and balance (default 90 days, max 365). |
| 109 | AR:517-530 | `GET /ledger ... require_manager; days 1-3650, default 365` | A manager reads one technician's ledger (default 365 days, max 3650). |
| 110 | AR:533-550 | `GET /ledger/verify ... require_manager ... service.verify_ledger_chain(shop_id, load_money=jobs.money_chain_rows)` | A manager triggers the chain rescan and reconciliation with staff ledger, payments and bill revisions. |
| 111 | AR:554-565 | `GET /advances/available` self-scoped | A technician reads own advance availability. |
| 112 | AR:568-585 | `POST /advances ... AdvanceError -> 409` | A technician requests an advance; a policy refusal is 409. |
| 113 | AR:588-598 | `GET /advances/me` | A technician lists own advance requests. |
| 114 | AR:601-613 | `GET /advances ... require_manager ... status, tech_id filters` | A manager lists the advance queue by status or tech. |
| 115 | AR:616-638 | `POST /advances/{request_id}/approve ... "Approve and disburse an advance (manager)"`; 404 not found; 409 AdvanceError | A manager approval disburses; error maps to 409. |
| 116 | AR:641-663 | `POST /advances/{request_id}/reject ... reason` | A manager rejects with a reason. |
| 117 | AP:666-678 | `list_advance_requests ... order_by(AdvanceRequest.requested_at.desc())` | Advance requests list newest first, filtered by tech and status. |
| 118 | AP:681-689 | `list_active_tech_names ... the human-readable column in the payroll CSV` | Names of active technicians feed the payroll CSV. |

## §3 Lines bearing on the six questions

**Q1 Staff-ledger account set / kinds**
- AS:27 `LedgerKind = Literal["earning", "advance", "settlement", "adjustment_credit", "adjustment_debit"]`
- AS:25-26 kind carries direction, amount unsigned; `models.LEDGER_SIGN` is the single sign map (A:43 import; map body not in ranges read)
- AS:567-574 request fields; AS:582-599 `signed_minor`, `voided`, `void_reason`; AS:602-604 "Positive balance = the shop owes him"
- AS:655-656 accrued = earning + adjustment_credit; balance net of advances/settlements
- AR:463 "Record a staff-money row — advance / earning / settlement (manager)"; AR:480 void is "append-only, kept for the audit trail"
- A:42-53 StaffLedger, StaffLedgerChain; AS:611-643 hash chain over staff ledger, payments and bill revisions (subject_type: `staff_ledger`, `job_payment`, `job_bill_revision`, `job`)
- Job-side money tables: 0008:24-44 job_payment; 0007:34-52 job_completion; 0007:54-65 job_material; J:1760-1778 job_bill_revision fields (rev, kind, original_minor, negotiated_minor, sent_at, materials, labour_rate_minor, time_spent_mins, fuel_minor, fuel_basis, fuel_rate_minor_per_km, actor, note)
- Bill revision kinds seen: "completion", "override" (J:1840, 1909), "negotiate" (J:2189), "send" (J:2264)

**Q2 Payout / PaymentRail interface**
- A:27 import `DisbursementError, PaymentRail, get_payment_rail`
- A:560-563 "The advance disbursement rail (3.4). Defaulted lazily to manual-cash ... `self._rail = rail or get_payment_rail()`"
- A:546 constructor argument `rail: PaymentRail | None = None`
- AS:696-697 `disbursement_ref`, `disbursement_rail` on AdvanceOut; AS:680-681 statuses `disbursed`, `failed` (retryable)
- AR:620 "Approve and disburse an advance (manager)"
- Method names, arguments and any idempotency key of PaymentRail: none found in the ranges read (the rail file is outside the assignment). Only the advance request `client_id` (AS:664-667, "dedups a retried request") appears as an idempotency key.

**Q3 Pay period; pay-release / approval workflow (who releases, holds)**
- Pay period: AS:382 "Payroll export (ERP / Sunday cycle)"; AR:297 "Weekly attendance export for payroll / ERP (defaults to the last 7 days)"; AR:306-307 default `end_date = end or datetime.now(UTC).date()`, `start_date = start or (end_date - timedelta(days=6))`; J:2841-2842 same six-days-back default in shop timezone, "the attendance payroll precedent"; AS:410 "A generated weekly CSV on record"; A:1612 "the payroll job"
- Release/approval: none for pay. Ledger rows are added only by a manager (AR:462), voided only by a manager (AR:479). Advance: technician requests (AR:568-585), manager approves and disburses (AR:616-638) or rejects with reason (AR:641-663); AS:679-682 statuses `pending` awaits a decision, `disbursed`, `failed` retryable, `rejected`; A:103 `KEY_ADVANCE_AUTO_APPROVE_THRESHOLD_MINOR` (use not in ranges read)
- J:2812 tech_metrics is "stats a HUMAN decides pay from — never a formula"; AS:385-386 the export "is the document pay is decided from"
- Hold: no pay hold or release flag found in ranges read.

**Q4 Order of deductions; floor or cap**
- No pay calculation or deduction order in the ranges read. PayrollDay (AS:383-399) has no money fields.
- Floors/caps present: AS:649-650 `available_minor` floored at zero; AS:657-658 `absolute_cap_minor`, `cap_fraction_bps`; A:103-106 the cap setting keys; J:2174-2184 technician discount cap (`cap > 0 and capped > cap`); AS:572 `amount_minor gt=0`.
- Signs: `adjustment_debit` and `advance`/`settlement` direction defined by `LEDGER_SIGN` (map body not in ranges read).

**Q5 Advance limits and recovery terms**
- Limits (names and surfaced fields only): A:103-108 `KEY_ADVANCE_ABSOLUTE_CAP_MINOR`, `KEY_ADVANCE_CAP_FRACTION_BPS`, `KEY_ADVANCE_COOLDOWN_HOURS`, `KEY_ADVANCE_ENABLED`, `KEY_ADVANCE_AUTO_APPROVE_THRESHOLD_MINOR`; AS:653-661 `enabled, available_minor, accrued_minor, balance_minor, absolute_cap_minor, cap_fraction_bps, cooldown_hours, cooldown_active, next_eligible_at`; AS:664-671 amount optional, `gt=0`, omit = full available; AS:690 `available_snapshot_minor` stored on request
- Request/decision: AR:568-585, 616-663; AS:678-697
- Instalments, recovery from pay, final-pay terms: none found in the ranges read. Only AS:656 "balance_minor # net of advances/settlements; positive = shop owes him" (an advance reduces the ledger balance).
- Numeric default values of the five settings: not in ranges read.

**Q6 Expense / fuel-spend / float / reimbursement**
- Fuel as a customer-bill line, not a staff expense: 0007:41 `fuel_paisa`; J:1928-1958 manual (`"manual"`) or derived round trip, else 0; J:1948 `rate_paisa_per_km=completion.fuel_rate_paisa_per_km`; J:1911-1924 rate pinned at first submission; J:2013-2018 provenance payload; J:2910-2918 per-technician fuel stats by basis (`fuel_paisa`, `distance_m`) in tech_metrics
- Customer cash taken by technician: J:2269-2417 log_payment (`recorded_by`), 0008:32 methods cash/card/online; J:2816-2818 "manager-recorded counter cash is a normal flow and appears as labeled manager rows"
- J:2011-2012 "why was fuel Rs X on the bill we sent"
- Float, cash handover, expense claims or reimbursement of a technician: none found in the ranges read.

DONE 2026-12-05 16:46

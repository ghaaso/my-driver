# WORKFLOW: SOPs, daily checklists, errands, hours and overtime, and the shared record (machinery only)

Brief: `archive\docs\plan\briefs\P25-step2.md` (the version cited), with the orchestrator's message of 2026-12-05 (at most 22 tool calls, no helper, one drafting pass, every learning gap in appendix D, risks R-1 and R-3 carried). Author: session `analyse: P25 learn-workflow-sop` (Opus, high). Learning record: `docs\learning\P25-learning-record.md`, cited as **LR#n** (line n of its "What I now hold"). Id prefix `WF-`. Machinery only (X1): screens are named as consumers, never designed.

**Citation marks.** `EI` = `archive\docs\scout\ems-feature-inventory.md`, `ML` = `docs\research\market-landscape.md`, `PT` = `docs\plan\product-timeline.md`, `LED` = `docs\product\EMS-PORT-LEDGER.md`, `GAP` = `docs\product\EMS-GAP-SCAN.md`. Marks (DOC §6 L155): **v** verified (read by me in this session: PT L17-L93, the ledger and gap-scan rows quoted below, the L05 map sections); **m** source line taken from the L05 maps or the ledger row that quotes it, source not re-read (the orchestrator's limits and my window did not allow re-reading EI/ML; the maps and ledger quote the lines); **w** web (learning step, 2026-12-05); **i** inferred.

## 0. Scope and what this paper owns

Owned here (LED rows with owner "P25 workflow", v): RK-07, RK-09, S3-05, S3-06, S3-11, S3-12, S3-14, S3-15, S3-22, S3-27, S3-28, S5-01, S5-05, S5-06, S5-07, S5-10, S5-12, S5-13, S5-24, S5-25, S5-28, S7-14, S10-12, S10-31, S11-09, S11-17, S12-03; GAP G-41. Not owned, consumed only: pay amounts, deductions and payroll (P26 pay-ledger, GAP G-01..G-04 v), movement, geofence and trips (P21/P23), tamper evidence and device integrity (P22), selfies and faces (P24), rewards (P27), retention law (P28), storage and sync engine (P30). This paper defines the events and records those consume or emit.

## 1. The design

### 1.1 One append-only event log per household is the shared record

- Every fact (punch, checklist step answer, errand transition, correction, approval, waiver, flag) is an **event** appended to the household's log; current state (a day's hours, an instance's status) is a pure function of the log and the rule version in force. Nothing is updated in place. Reasons: insert-only corrections protect pay evidence (LED S3-05, EI L199 m; S3-12, EI L219 m); record-level last-write-wins loses concurrent edits (LR#25); an event history is the standard way to make long-running workflows durable and replayable (LR#10).
- Each event carries: a globally unique id made on the device (idempotency key: replays are no-ops, EI L339 m, LED S5-01 v; LR#11, LR#38), author (driver or employer key), device time at creation **and** a monotonic elapsed offset from the session start (device clock can be wrong, intervals cannot be faked without rooting; LR#39), the location fix with its accuracy when the event type asks for place (LR#22, LR#37), the rule/template version it was made under, and for a correction the id of the event it supersedes (revision chain, never overwrite; LR#38).
- Both parties' apps hold the same log for their household (A7 "data lives on the phones", PT L83 v). The driver sees exactly what the employer sees about the driver's work (wage evidence in the driver's view, ML L282, L415 m). Sync, storage format and compaction are P30's; tamper evidence (hash chain, signatures) is P22's: this paper needs only that the log is append-only and ordered per author.

### 1.2 Duty rules, shifts and the duty day

- A **duty rule set** is versioned Type-2: each version has `valid_from`; an edit makes a new version and never rewrites past days (EI L718 B3.14 m; LED RK-09 v "port as is"). Fields: working days (7-day mask; rest days are the zeros), one or more **segments** per day (start, end in local time; split shifts = several segments; overnight = end before start), grace minutes (EMS default 10, EI L218 m), time zone id (stored even though Pakistan has no DST today: LR#15), the **workweek start** (fixed, chosen once: LR#27), and the hours preset (1.3).
- **Duty day.** A day's hours belong to the duty day on which the duty segment **starts**, not the calendar day (LR#35; EI L607 m: overnight and on-call are unrepresentable in EMS's calendar bucketing; LED S3-28, S11-17 v). A punch is matched to the nearest planned segment within a configurable window; unplanned work forms its own unplanned session.
- **Duty states** inside a session: `working`, `waiting` (on duty, idle at a place: the employer's errand is paused), `break` (relieved), `on_call` (off premises, reachable). Waiting is counted as working time by default (engaged to wait, LR#28); `on_call` counts only for interruptions (LR#28). The employer can set per rule set whether waiting counts (Assumes, D-A3).
- **Punches** (duty start, duty end, break start/end) are events. A forgotten duty end is **never auto-punched** (LED S3-22 v, EI L242 m: auto-punching fabricates pay evidence). Instead the open session is closed for computation at the planned segment end and flagged `open_duty`; the employer resolves it with a correction event (S3-05). Where a project source contradicts my learning: Dynamics 365 auto-inserts the missing clock-out at the profile end (LR#34); I follow EMS because the record is pay evidence and A8 makes deductions turn on it.
- **Corrections** are events with a required reason that can lengthen **or shorten** a day (EI L719 B3.15 m; LED RK-09 v), set any field of a punch, or void it. Corrections are made by the employer; the driver sees each one with its reason.
- **Leave and rest**: the driver requests leave, the employer approves (LED S3-27 v). Day classification uses EMS's `classify_day` ported as a pure function (LED S3-14 v): `rest` / `holiday` / `leave` / `absent` / `half` / `present`, plus `late` after grace and `order_violation` (end before start; worked minutes clamp to 0; LED S3-15 v).

### 1.3 Hours and overtime computation

- Input: the day's events + the rule version in force on that duty day. Output (a derived, recomputable **hours record**): worked minutes, waiting minutes, break minutes, planned minutes, late minutes, overtime minutes by rule, rest checks, classification, flags. Minutes are carried; rounding happens once, in pay (GAP G-03 v; LR#31: rounding is lawful only if neutral over time).
- Overtime is computed by a **rule preset** that is data, not code (gap 6: no product is built around the local hour laws, ML L400 m): daily threshold, weekly threshold over the fixed workweek (weeks never averaged, LR#27), optional averaged cap over a reference period (LR#32), weekly rest day check, daily rest check (minimum hours between duty end and next start, LR#32). R1 ships one preset, **Punjab domestic worker**: 8 h/day, 48 h/week, maximum 56 h/week with overtime, one weekly rest day (ML L280 m) — its coverage of drivers is unverified in the source (ML L280 m "UNV"), so it is an open legal risk (D-L1). Further presets (UAE 12-hour rest, Saudi 10-hour cap, ML L277-278 m) are "later".
- The computation emits **flags**, never blocks: `over_daily`, `over_weekly`, `over_cap`, `short_rest`, `no_rest_day`, `late`, `absent`, `open_duty`. Flags about the employer's demands (short rest, no rest day) are shown to both sides (i, from ML L257 m: drivers in the region work up to 18 h without a day off).
- Hours are **approved** by the employer per pay period; approval is an event; a correction after approval creates a new revision of the hours record, never an edit (GAP G-04 v "numbered revisions"). P26 reads approved hours records; pay rates, overtime premium and deductions are P26's.

### 1.4 SOPs and daily checklists: template, schedule, instance

- **Template** (employer-defined; EMS had none, steps were hard-coded: EI L353, L377 m; LED S5-24, S5-25, S11-09 v): an ordered list of steps, a pause point (when it is to be run), and a version. A published version is immutable; editing publishes a new version; instances keep the version they were made from (LR#20, LR#21: a template store that keeps no old versions loses audit). R1 offers starter templates from EI L367-377 (m): morning vehicle check (tyres, oil, coolant, cleanliness photo), school run, office drop, wait, evening return, park and lock with odometer photo.
- **Step types** (R1): `check` (yes/no), `choice` (one of a list), `number` (with unit and bounds: odometer, fuel litres), `photo` (minimum count, camera-only: no gallery pick, LR#37; replaces EMS's fixed "2 before + 2 condition", LED S5-12 v), `place` (a location fix with accuracy; accept threshold configurable, LR#37), `time` (a stamped moment), `scan` (barcode/QR, for example a fuel pump receipt code; later). No free-text driver field on any step that a flag can attach to (A8; see R-1 in 1.7). Each step: required or optional, and whether a missing answer raises a flag.
- **Pause points** tie a template to a moment instead of a clock where possible: `duty_start`, `before_trip`, `on_arrival`, `park_and_lock`, `duty_end`, or a scheduled time (LR#23: checklists placed before the step that cannot be undone).
- **Schedule.** Recurrence uses a subset of RFC 5545 (LR#13-15): DAILY / WEEKLY with BYDAY / MONTHLY with BYMONTHDAY (incl. -1) or BYDAY with ordinal, INTERVAL, COUNT or UNTIL, plus exception dates (EXDATE) and extra dates (RDATE); start stored as local time + zone id. Days that do not exist are skipped, not shifted (RFC default, LR#14), and the employer sees which dates are skipped. Rest days and approved leave suppress duty-bound instances.
- **Instances are materialised ahead** on the employer's phone and synced: each scheduled instance is created a fixed horizon ahead (default 7 days) with its date window (LR#17), so it exists on the driver's phone before going offline. Instances bound to pause points are created when the pause point fires.
- **Instance state machine** (guarded transition table, legal from-states per action; a forbidden transition is refused locally and on merge: EI L337-340 m, LED S5-01 v; LR#1, LR#5):

| From | Action (by) | To |
|---|---|---|
| scheduled | window opens (system) | open |
| open | first step answered (driver) | in_progress |
| in_progress | step answered (driver) | in_progress |
| in_progress / open | finish (driver) | done, or done_with_gaps if a required step is unanswered or its evidence is not on the device |
| open / in_progress | window closes (system) | missed (flag) |
| any non-final | waive with reason (employer) | waived |
| done_with_gaps | late evidence arrives (system) | done |

- **Flag-never-block** (EI L437 m, LED S7-14 v): a missing step never stops the driver's work or duty end; it produces `done_with_gaps` or `missed` and a flag. EMS's server close gate (EI L330, L343-344 m) is kept as a **status**, not a block: on the driver's own phone, offline (A3, A7), a block would stop real work and invite fake answers (i). The **wizard** is resumable and forward-only; the draft survives process death; an "already done, do not overwrite" guard stops a replayed step from replacing a later answer (EI L744, L351 m; LED RK-07, S5-13 v).
- **Evidence integrity.** A photo step counts as answered only when its bytes are in the device's local store with their hash recorded in the event; a pending capture never satisfies a step (fixes EMS's orphan pending row that satisfied the close gate, EI L361 m). Client and record use one shared constants table for thresholds (fixes EI L363 m: 250 m / 100 m kept in sync "only by a comment"). Evidence cannot be deleted by either party once a flag cites it (LED S10-31 v, A8).

### 1.5 Errands

- An **errand** is a one-off or recurring task the employer asks for (pick up, drop, buy, wait). States: `requested` → `accepted` (driver) → `en_route` → `at_place` ⇄ `waiting` → `done` | `abandoned` (driver, reason from a fixed list) | `cancelled` (employer). Wait and abandon need a reason (EI L342 m, LED S5-05 v) chosen from a list, not typed (A8). Claim/assign: an errand may be offered to the household's driver or assigned; "who took the school run" is answered by the accept event (EI L728 m).
- `at_place` uses P21's geofence/arrival event (EMS's arrival gate: accuracy ≤ 100 m and > 250 m from the pin, EI L348 m; the constants move to the shared table). `waiting` time counts as working time (1.2). An errand may carry a checklist instance (for example "school run" with a drop-off photo).
- Errands and checklist instances share the same transition-table machinery (one engine, two tables) (i; LR#12: data-driven tables keep the rules inspectable).

### 1.6 Day close, flags, the employer prompt

- **Closing a duty day works offline** (lazy write: local first, synced when possible, LR#24). It writes a `day_closed` event with the hours record's inputs, the instance statuses and the list of evidence still pending on the device. EMS deliberately did not support fully offline close (EI L365 m); I reverse that because drivers are on their own phones with patchy data (A3) and A7 puts the data on the phones (i).
- **Flags** from 1.2-1.5 (late, absent, open duty, missed step, done with gaps, missing odometer photo, over hours) are events. Per A8 (PT L84 v): the app shows the employer the flag with its evidence and the prompt "this happened; confirm to deduct their pay?"; on confirmation P26 books the deduction and the driver is notified with the evidence and a full plain explanation built from the flag's evidence (events, photos, times, places, rule version). The driver does not explain inside the app.
- A **"needs attention" digest** (EI L771 B7.5 m) groups open flags per day for the employer; a month view consumes the day classifications (EI L772 m; UI not designed, X1).

### 1.7 R-1 and R-3 (carried from P11's ledger/gap review)

- **R-1, voice remarks against A8.** Settled in the design: EMS's driver voice notes (EI L745 B5.6 m) are **not ported** as a channel attached to flags, errands or checklist steps, because A8 says "we're not going to let the driver explain inside of the app" (PT L71, L84 v). No step type takes free text or voice from the driver. A non-explanatory operational note (for example "car needs service") would not be an explanation, but the line is thin; it is offered as Proposal 1, not applied (X3). The text of the P11 review's R-1 row was not read in this step (window; see journal); this settlement answers the risk as the orchestrator stated it.
- **R-3, the evidence-gaps report as backstop when day close works offline.** Settled in the design: the EMS evidence-gap report (EI L347, L547 m; LED S5-10, S10-12 v "port as is") is ported as a standing query over the log: every `day_closed`, instance or errand whose required evidence is still pending on the driver's device more than N days later (EMS N = 2) is listed for the employer and the driver, and each such item is a flag that A8's prompt can cite. With 1.4's rule (pending evidence never satisfies a step) and 1.6's pending list in `day_closed`, the report is the backstop the review asked for. What stays open: whether evidence can be lost on the device before it syncs (D-R3).

### 1.8 Pay hand-off and the weekly export

- WF emits per pay period: approved hours records (with revisions), day classifications, flags with evidence references, and the "evidence flags per day" EMS's payroll CSV carried (EI L545, L683 m; GAP G-02 v). The period definition is the employer's (GAP G-01 v); the pay file and its revisions are P26's.

## 2. From the learning (the record numbers each main choice rests on)

| Choice | Learning record |
|---|---|
| Append-only event log as the shared record; state derived; revision chains | LR#10, LR#25, LR#38 |
| Device-made ids as idempotency keys; replay safe | LR#11, LR#38 |
| Device time + monotonic elapsed; accuracy stored with each fix | LR#22, LR#37, LR#39 |
| Guarded transition tables for instances and errands; one engine, data-driven | LR#1, LR#2, LR#5, LR#12 |
| Versioned templates; instances keep their version | LR#3, LR#20, LR#21 |
| Pause points before irreversible moments; required vs optional; waiver with reason | LR#23 |
| RFC 5545 subset; local time + zone id; invalid dates skipped visibly | LR#13, LR#14, LR#15, LR#16 |
| Materialise instances ahead on a horizon | LR#17 |
| Flag-never-block; done_with_gaps; offline close | LR#24, LR#26, LR#40 |
| Pending evidence never satisfies a step; camera-only photo; accuracy thresholds | LR#37, LR#40 |
| Duty day anchored at segment start; split/overnight; waiting counts as work | LR#28, LR#35 |
| Fixed workweek, weekly threshold, no averaging; averaged and rest checks as optional rules | LR#27, LR#32 |
| Minutes carried, rounding once in pay | LR#31 |
| Approval then hand-off; corrections after approval are new revisions | LR#33, LR#34 |
| Hours presets as data per jurisdiction | LR#30, LR#32, LR#33 |
| Coupled lifecycles kept apart (errand status vs duty state vs day status) | LR#19 |

## 3. Proposals (X3: written, not applied)

1. **Operational notes, not explanations.** Let the employer enable a `note` step type (choice list plus optional short text) on templates for operational facts ("tyre low", "car needs service"), never attachable to a flag or a deduction. Changes A8's reach only if the user reads it as explanation; hence a proposal.
2. **Rest-compliance nudges for the employer.** Before the employer assigns an errand that would break the preset's daily rest or weekly rest day, the app warns the employer (does not block). Improves the value proposition and lowers legal risk (ML L257, L400 m).
3. **SOP-completion streaks as a reward input.** Expose "days with every required step done" to P27 as a reward signal (ML L433 D6, L74 m). P27 decides.
4. **Employer waiver as a first-class action.** A waived step or instance (with reason) is excluded from flags and deductions, so an employer's own change of plan is never counted against the driver (i; LR#23).

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release | Source | Depends on |
|---|---|---|---|---|
| WF-01 | Every workflow fact is stored as an append-only event; no event is updated or deleted after it is written. | R1 | LED S3-05 v; EI L199 m; LR#10 | P30, P22 |
| WF-02 | Each event carries a device-made unique id, and re-applying an event with a known id changes nothing. | R1 | EI L339 m; LED S5-01 v; LR#11 | WF-01 |
| WF-03 | Each event records device time, monotonic elapsed offset, author, rule/template version, and (where the type requires place) a location fix with its accuracy. | R1 | LR#22, LR#37, LR#39 | P22 |
| WF-04 | A correction is a new event with a required reason that references the event it supersedes and can shorten or lengthen a day. | R1 | EI L718-719 m; LED RK-09, S3-05, S3-12 v | WF-01 |
| WF-05 | Duty rule sets are versioned with valid_from, and an edit never changes the computed hours of a day before valid_from. | R1 | EI L718 m; LED RK-09 v | — |
| WF-06 | A rule set supports a 7-day working mask, one or more segments per day, overnight segments, grace minutes, time zone id and a fixed workweek start. | R1 | EI L218, L247, L607 m; LED S3-11, S3-28, S11-17 v | — |
| WF-07 | Hours of a session are attributed to the duty day on which the planned segment starts. | R1 | EI L607 m; LR#35 | WF-06 |
| WF-08 | A forgotten duty end is never auto-punched; the session is computed to the planned end and flagged open_duty until the employer corrects it. | R1 | LED S3-22 v; EI L242 m | WF-04 |
| WF-09 | classify_day returns rest, holiday, leave, absent, half or present plus late and order_violation as a pure function of events and rule version. | R1 | LED S3-14, S3-15 v; EI L223-230 m | WF-05 |
| WF-10 | Waiting time is counted as working time unless the employer's rule set says otherwise; on-call counts only interruptions. | R1 | LR#28 | D-A3 |
| WF-11 | Overtime and rest checks come from a data preset; R1 ships the Punjab domestic worker preset (8 h/day, 48 h/week, max 56 h, weekly rest day). | R1 | ML L280 m; ML L400 m | D-L1 |
| WF-12 | Hours computation carries minutes and never rounds; rounding happens once in pay. | R1 | GAP G-03 v; LR#31 | P26 |
| WF-13 | Hours computation raises flags (over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty) and never blocks a punch. | R1 | EI L437 m; LED S7-14 v | — |
| WF-14 | The employer approves hours per pay period; a later correction produces a new numbered revision of the hours record. | R1 | GAP G-04 v; LR#34 | P26 |
| WF-15 | The driver requests leave and the employer approves; approved leave and rest days suppress duty-bound checklist instances. | R1 | LED S3-27 v | — |
| WF-16 | Employers define checklist templates with ordered steps of type check, choice, number, photo, place and time, each required or optional. | R1 | EI L353, L377, L599 m; LED S5-24, S5-25, S11-09 v | — |
| WF-17 | A published template version is immutable, and each instance records the version it was made from. | R1 | LR#20, LR#21 | WF-16 |
| WF-18 | Starter templates for morning vehicle check, school run, office drop, wait, evening return, and park and lock with odometer photo are provided. | R1 | EI L367-377 m; LED S5-24 v | WF-16 |
| WF-19 | A template is bound to a pause point (duty start, before trip, on arrival, park and lock, duty end) or to a schedule. | R1 | LR#23 | WF-16 |
| WF-20 | Schedules support DAILY, WEEKLY with weekdays, MONTHLY by day (incl. last day) or ordinal weekday, INTERVAL, COUNT or UNTIL, exception dates and extra dates, in local time with a zone id. | R1 | LR#13-15 | — |
| WF-21 | Scheduled instances are created a configurable horizon ahead (default 7 days) and reach the driver's phone before their window opens. | R1 | LR#17 | P30 |
| WF-22 | Instance and errand transitions follow a transition table; a forbidden transition is refused on the device and on merge. | R1 | EI L337-340 m; LED S5-01 v | WF-01 |
| WF-23 | A driver can always finish an instance; unanswered required steps make it done_with_gaps and raise a flag instead of blocking. | R1 | EI L437 m; LED S7-14 v | WF-13 |
| WF-24 | The checklist wizard resumes after process death, moves forward only, and never lets a replayed step overwrite a later answer. | R1 | EI L351, L744 m; LED RK-07, S5-13 v | WF-02 |
| WF-25 | A photo step is satisfied only when the photo bytes are in the local store and their hash is in the event; a pending capture never satisfies it. | R1 | EI L343, L361 m; LED S5-06 v; GAP G-41 v | P22 |
| WF-26 | Photo steps can require a minimum count and camera-only capture. | R1 | LED S5-12 v; LR#37 | P24 (camera) |
| WF-27 | Distance and accuracy thresholds used on the device and in the record come from one shared constants table. | R1 | EI L363 m | P21 |
| WF-28 | Errands follow requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled, and wait and abandon take a reason from a fixed list. | R1 | EI L342, L728 m; LED S5-05, S5-28 v | P21 |
| WF-29 | No step, errand or flag accepts free text or voice from the driver as an explanation. | R1 | PT L71, L84 v (A8) | — |
| WF-30 | A duty day can be closed offline, and the close event lists evidence still pending on the device. | R1 | LR#24; i (reverses EI L365 m) | P30 |
| WF-31 | The evidence-gap report lists every closed day, instance or errand whose required evidence is still pending more than N days (default 2) after close, to both parties. | R1 | EI L347, L547 m; LED S5-10, S10-12 v | WF-30 |
| WF-32 | Evidence cited by a flag cannot be deleted by either party. | R1 | LED S10-31 v | P28 retention |
| WF-33 | Each flag reaches the employer with its evidence and a confirm-deduction prompt; on confirmation the driver gets the evidence and a generated plain explanation. | R1 | PT L84 v (A8) | P26, P13 notifications |
| WF-34 | A per-day "needs attention" digest groups open flags for the employer. | R1 | EI L771 m | WF-13 |
| WF-35 | WF hands P26 approved hours records, day classifications and evidence flags per day for the employer's pay period. | R1 | EI L545, L683 m; GAP G-01, G-02 v | P26 |
| WF-36 | Additional hours presets (UAE, Saudi) and averaged-cap rules over a reference period. | later | ML L277-278 m; LR#32 | WF-11 |
| WF-37 | Scan step type (barcode/QR) and signature step. | later | LR#21, LR#37 | WF-16 |
| WF-38 | Employer can waive an instance or step with a reason, excluding it from flags. | R1 | LR#23 | WF-13 |
| WF-39 | Items a driver adds (places, errand stops, fuel stations, checklist choice items) are stored as pending_review until the employer approves them, and duplicates are resolved by a merge-pointer event (merged_into), never by deleting a record. | R1 | PL L449 B3.9 (EI L713 m), port as is; fits the WF-01 append-only log | WF-01 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by | Retention suggested |
|---|---|---|---|---|
| Event (envelope) | id, household, author key, type, device_time, elapsed_ms, session_id, rule/template version, supersedes, payload, location {lat, lon, acc} when required | driver or employer app | driver, employer | per payload type below (A10) |
| DutyRuleSet version | id, valid_from, working mask, segments[], grace_min, tz id, workweek_start, preset id, waiting_counts | employer | driver, employer | 2 years after last use (A10, attendance) |
| Punch / duty-state event | kind (start, end, break, waiting, on_call), segment ref | driver | driver, employer | 2 years (A10 attendance) |
| Correction | target event id, new values or void, reason | employer | driver, employer | 2 years |
| Hours record (derived, cached) | duty day, revision, worked/waiting/break/planned/late/OT minutes, classification, flags, rule version | computed on both phones | driver, employer | recomputable; approved revisions 2 years |
| Approval | period, hours-record revisions approved | employer | driver, employer | 2 years |
| Leave request / decision | dates, kind, decision | driver / employer | driver, employer | 2 years |
| Template version | id, version, steps[] {type, label, required, flag_if_missing, min_photos, accuracy_m, bounds}, pause point, schedule | employer | driver, employer | while any instance cites it |
| Schedule | RRULE subset, EXDATE[], RDATE[], dtstart local + tz, horizon_days | employer | driver, employer | with template |
| Instance | template version, window, status, step answers (event refs) | employer phone (materialised) or pause point | driver, employer | 2 years (A10) |
| Evidence blob | hash, mime, bytes, captured_at, step ref | driver | driver, employer | 2 years if cited by a flag, else per P28 |
| Errand | id, kind, place, requested_by, status, reasons | employer / driver | driver, employer | 2 years |
| Flag | kind, subject event ids, evidence refs, status (open, prompted, confirmed, dismissed, waived) | computed | driver, employer | 2 years |
| Preset (hours law) | id, jurisdiction, thresholds, rest rules, source note | product | driver, employer | product data |

Product server sees none of these by default (A7); what it relays is P30's.

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Schedule instances when the app is closed | materialise ahead on the employer's phone and sync (WF-21); evaluate windows on app wake and on the OS's local alarms | server cron + Google push to wake | without (A7); device wake behaviour is D-D1 |
| Time that cannot be faked | monotonic elapsed + device time; server receipt time when synced | trusted time API | without; strength is D-D2 |
| Place stamp on a step | on-device GNSS fix with accuracy (P21) | fused location of a Google API | P21 decides; WF stores accuracy either way |
| Photo evidence | camera capture to the local store with hash | cloud storage | without (A7, A10) |
| Hours law presets | shipped as data with the app | legal-data API | without |
| Notifying the employer of a flag | P13's channel | Google push | P13 decides |

## Appendix D. Assumptions and open risks

Assumptions (each: Assumes <point>; if not: <what changes>):
- D-A1. Assumes one driver per household in R1; if not: errands need assignment between drivers and hours records per driver (the model already keys by author).
- D-A2. Assumes the employer's phone is the authority for templates, schedules and approvals; if not (two employers in one household): approvals need a role rule (P15's).
- D-A3. Assumes waiting counts as working time by default; if not: the default flips and the Punjab preset's weekly totals drop.
- D-A4. Assumes pay periods are the employer's choice (GAP G-01); if not: approval periods are fixed weekly.
- D-A5. Assumes Pakistan time (no DST) for R1 but stores zone ids; if not (a DST zone): schedule expansion must handle gaps and overlaps per RFC 5545 (LR#15).
- D-A6. Assumes horizon materialisation of 7 days is enough offline cover; if not: longer horizon or pause-point-only instances.
- D-A7. Assumes "no explanation inside the app" (A8) also excludes free-text answers on checklist steps that could carry one; if not: Proposal 1 opens.

Open legal risks:
- D-L1. Whether the Punjab Domestic Workers Act 2019 covers private drivers and whether its hours apply as encoded (ML L280 m marks coverage UNV); certainty low; settled by P28 or a lawyer.
- D-L2. Deductions for flags (A8) under Pakistani labour law (EI L679 m, ML L280 m via PT L84 v); certainty low; carried, not a block (PT L84).
- D-L3. Rounding, waiting-time and sleep-time rules for live-in or long-duty drivers in Pakistan are unknown; my learning covers only US (LR#28, LR#30) and UK (LR#32) rules; certainty none for Pakistan.

Claims that need device evidence (build or field test):
- D-D1. That instances and windows fire on time on drivers' Android phones without Google push when the app is backgrounded (Doze, OEM task killers).
- D-D2. That monotonic elapsed time survives app restarts well enough to bound a step's time (it resets on reboot; LR#39 is ODK's design, not tested here).
- D-D3. That the resumable wizard keeps drafts across process death on low-end phones (EI L351 m says EMS did; not verified on drivers' phones).
- D-D4. That location accuracy at a step meets the accept threshold in garages and basements (LR#22, LR#37).

Carried risks:
- D-R1 (R-1). Settled in 1.7 (no voice or text explanation); residual: Proposal 1's line between note and explanation, the user's call. The P11 row's own text was not read (journal).
- D-R3 (R-3). Settled in 1.7 (evidence-gap report as standing query); residual: evidence lost on the device before sync (phone reset, uninstall) leaves a permanent gap that the report shows but cannot recover; settled by P30's backup design.

Learning gaps (from the learning record's Gaps), each a named open risk:
- D-G1. Checklist design discipline read only through the WHO case: item count, wording and do-confirm vs read-do are not grounded; the starter templates (WF-18) may be too long or badly ordered; settled by a field test with drivers.
- D-G2. Workflow-pattern catalogue descriptions and resource (allocation) patterns not read: errand assignment (WF-28) may miss known allocation patterns (delegation, escalation, deallocation).
- D-G3. BPMN gateway, task and data-flow detail not read: no effect expected on R1 (no BPMN engine), noted.
- D-G4. Statechart benefits and drawbacks not read.
- D-G5. Only one field-service product studied in depth (no Salesforce): status models (1.4, 1.5) rest on one vendor plus EMS.
- D-G6. SafetyCulture and proof-of-delivery apps not read: evidence step types rest on Dynamics 365 inspections and ODK.
- D-G7. Next-occurrence rule for recurring tasks completed late or early (from due date vs completion date) not documented in any source read; WF-20 uses fixed calendar recurrence only.
- D-G8. EU Working Time Directive not read; Pakistan's own working-time law not studied at all in the learning step (D-L3).
- D-G9. US regulation sections 785.23, 778.301-302 and 516 not read; not needed for R1.
- D-G10. Product-side rounding and tolerance configuration not documented in sources read; WF-12 avoids rounding in hours.
- D-G11. Scheduling and dispatch optimisation not studied; errands are assigned by hand in R1.

## Journal (decisions / ruled out / corrections)

- 2026-12-05 ~16:00. Correction: the orchestrator's message overrides the brief's §7-§8 (no helper, at most 22 tool calls, one drafting pass). Followed.
- Decision: owned rows taken from LED and GAP owner columns (both files present; their done state not checked). P11 review's R-1 and R-3 rows: my search of `docs\product` did not surface their text; the window-ceiling hook reported 223 K at that point (checkpoint passed), so I designed against the orchestrator's one-line statement of each risk instead of reading further.
- Decision: EI and ML source lines are cited as quoted by the L05 maps and LED rows, marked **m**, not re-read (window); a reviewer should verify the m-marked lines.
- Decision: follow EMS (no auto-punch) over Dynamics 365's auto-inserted clock-out (LR#34), because the record is pay evidence under A8.
- Decision: reverse EMS's "fully offline close unsupported" (EI L365 m) for drivers' own phones (A3, A7), with R-3's report as the backstop.
- Ruled out: a BPMN or workflow engine on the device (LR#4-#12 studied; a transition table covers errands and instances at far less cost, X2).
- Ruled out: record-level last-write-wins (LR#25).
- Ruled out: driver voice notes as ported from EI L745 (A8).
- Window at writing: about 230 K tokens by the hook's notices; tool calls in this step: 12.

DONE 2026-12-05 16:56:22 PST (repair B-WF-1: WF-39 added)

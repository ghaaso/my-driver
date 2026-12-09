# P42-design-b: learning extract for screen design (WORKFLOW, PAY-LEDGER, REWARDS, PRIVACY)

Learning only: facts with citations; no proposal, no verdict. Paths: W = `docs\product\design\WORKFLOW.md`, P = `docs\product\design\PAY-LEDGER.md`, R = `docs\product\design\REWARDS.md`, V = `docs\product\design\PRIVACY.md`. All four read in full. Citation form `file:line`. R = read directly, I = inferred (the paper itself marks it inferred, or I joined two lines). "Release" = as the paper states. All four papers say "machinery only (X1)": no screens are designed in them; screens are named only as consumers.

Side key: owner = employer; driver = the driver's phone; both.

---
## PAPER 1: WORKFLOW (id prefix WF-)

### A. Person-facing rows

| Id | Side | Citation | What the person does or sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States / values given | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| WF-06 / 1.2 duty rule set | owner | W:21 "A duty rule set is versioned Type-2" | Sets working days, shift segments, grace minutes, time zone, workweek start, hours preset | Employer, to set or edit rules | not stated | - | 7-day working mask (rest days = zeros); segments per day (start, end local time; split = several; overnight = end before start); grace minutes (EMS default 10); tz id; workweek start (fixed, chosen once); preset id; waiting_counts | Driver sees same rules (W:155 "Seen by driver, employer") | version has valid_from; an edit makes a new version, never rewrites past days | R1 | R |
| WF-07 duty day | both | W:22 "belong to the duty day on which the duty segment starts" | Hours of an overnight shift appear under the day the segment started | System | each session | - | punch events | day's hours | punch matched to nearest planned segment within a configurable window; unplanned work = own "unplanned session" | R1 | R |
| WF-10 duty states / punches | driver | W:23 "`working`, `waiting` ..., `break` ..., `on_call`" | Driver punches duty start, duty end, break start/end; sets waiting / on_call | Driver | each shift | - | punch events | - | working; waiting (on duty, idle at a place, errand paused); break (relieved); on_call (off premises, reachable). Waiting counts as working by default; on_call counts only interruptions; employer sets per rule set whether waiting counts | R1 | R |
| WF-08 forgotten duty end | both | W:24 "never auto-punched" | Employer sees an open session flagged and fixes it with a correction; driver sees the correction and reason | System closes session for computation at planned segment end; employer resolves | not stated | open session | - | flag `open_duty` | open_duty until employer corrects | R1 | R |
| WF-04 correction | both | W:25 "required reason that can lengthen or shorten a day" | Employer corrects a punch (any field, or voids); driver sees each correction with its reason | Employer | not stated | - | target event id, new values or void, reason | correction + reason to driver | correction; void | R1 | R |
| WF-15 leave | both | W:26 "the driver requests leave, the employer approves" | Driver requests leave; employer approves; approved leave and rest days suppress duty-bound checklist instances | Driver requests, employer decides | not stated | - | dates, kind, decision (W:160) | - | request / decision (no state names given) | R1 | R |
| WF-09 day classification | both | W:26 "`rest` / `holiday` / `leave` / `absent` / `half` / `present`, plus `late` ... and `order_violation`" | Each day is classed; month view consumes classification (UI not designed) | System, pure function | per day | - | events + rule version | classification | rest, holiday, leave, absent, half, present; late (after grace); order_violation (end before start, worked minutes clamp to 0) | R1 | R |
| WF-13 hours record and flags | both | W:30-32 | Both see derived hours record and flags; flags never block a punch | System | per day | - | day events + rule version in force | worked, waiting, break, planned, late, overtime minutes by rule, rest checks, classification, flags | flags: over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty. Flags about employer demands (short rest, no rest day) shown to both sides (marked i, W:32) | R1 | R / I |
| WF-11 overtime preset | owner | W:31 "Punjab domestic worker: 8 h/day, 48 h/week, maximum 56 h/week" | Preset in force sets overtime and rest checks | Product ships preset | - | - | preset data | thresholds | daily threshold, weekly threshold (fixed workweek), optional averaged cap, weekly rest day check, daily rest check. Later presets UAE, Saudi (WF-36) | R1 (Punjab); later others | R |
| WF-14 approval | owner | W:33 "Hours are approved by the employer per pay period" | Employer approves hours per pay period; driver sees approval (W:159) | Employer | per pay period (period chosen by employer, W:76, W:188) | hours records | period, revisions approved | - | approval is an event; correction after approval = new numbered revision of hours record | R1 | R |
| WF-16 template | owner | W:37 "ordered list of steps, a pause point ..., and a version" | Employer builds checklist/SOP templates | Employer | not stated | - | steps, pause point, version | - | published version immutable; edit publishes new version; instances keep their version | R1 | R |
| WF-16 step types | both | W:38 "`check` ... `choice` ... `number` ... `photo` ... `place` ... `time` ... `scan`" | Driver answers steps in the checklist | Driver | per instance | - | check yes/no; choice one of list; number with unit and bounds (odometer, fuel litres); photo (min count, camera-only, no gallery); place (location fix with accuracy, accept threshold configurable); time (stamped moment); scan later | - | each step required or optional, and whether a missing answer raises a flag. No free-text driver field on any step a flag can attach to | R1 (scan later: WF-37) | R |
| WF-18 starter templates | owner | W:37 "starter templates from EI L367-377" | Starter templates offered | Employer | - | - | - | - | morning vehicle check (tyres, oil, coolant, cleanliness photo), school run, office drop, wait, evening return, park and lock with odometer photo | R1 | R |
| WF-19 pause points | both | W:39 "`duty_start`, `before_trip`, `on_arrival`, `park_and_lock`, `duty_end`, or a scheduled time" | Checklist appears at a moment instead of a clock | Pause point fires | - | - | - | - | five pause points + scheduled time | R1 | R |
| WF-20 schedule | owner | W:40 "DAILY / WEEKLY with BYDAY / MONTHLY ..." | Employer sets recurrence; sees which dates are skipped (days that do not exist are skipped, not shifted) | Employer | - | - | recurrence subset, exception dates, extra dates, start local time + zone | skipped dates list | rest days and approved leave suppress duty-bound instances | R1 | R |
| WF-21 instance materialisation | both | W:41 "created a fixed horizon ahead (default 7 days)" | Instance already on driver's phone before going offline | System on employer's phone | horizon default 7 days | - | - | instance with date window | pause-point instances created when the point fires | R1 | R |
| WF-22/23 instance states | both | W:44-52 transition table | Driver works through a checklist; may always finish | see states | per instance | - | step answers | status | scheduled -> open (window opens, system); open -> in_progress (first step answered, driver); in_progress -> in_progress; in_progress/open -> done or done_with_gaps (finish, driver; gaps if required step unanswered or evidence not on device); open/in_progress -> missed + flag (window closes, system); any non-final -> waived (employer, with reason); done_with_gaps -> done (late evidence arrives, system) | R1 | R |
| WF-24 wizard | driver | W:54 "resumable and forward-only; the draft survives process death" | Driver continues a checklist after app death; cannot go back; a replayed step cannot overwrite a later answer | Driver | - | - | - | - | resumable, forward-only | R1 | R |
| WF-25 photo evidence | driver | W:55 "counts as answered only when its bytes are in the device's local store" | Photo step is satisfied only when photo stored locally with hash; a pending capture never satisfies | System | per photo step | - | photo bytes, hash in event | - | pending vs stored; evidence cannot be deleted by either party once a flag cites it (WF-32) | R1 | R |
| WF-28 errand | both | W:59 "`requested` -> `accepted` (driver) -> `en_route` -> `at_place` <-> `waiting` -> `done` / `abandoned` / `cancelled`" | Employer requests; driver accepts, travels, arrives, waits, finishes or abandons; employer can cancel | employer requests/cancels; driver accepts/abandons; at_place from P21 arrival event | - | - | kind, place, requested_by, status, reasons | status | requested, accepted, en_route, at_place, waiting, done, abandoned (driver, reason from fixed list), cancelled (employer). Wait and abandon need a reason chosen from a list, not typed. May be offered to the household driver or assigned; "who took the school run" answered by accept event. May carry a checklist instance | R1 | R |
| WF-30 offline day close | driver | W:65 "Closing a duty day works offline" | Driver closes the duty day with no signal | Driver | per duty day | - | `day_closed` event: hours-record inputs, instance statuses, list of evidence still pending on device | - | - | R1 | R (I: reverses EMS) |
| WF-33 flag prompt to employer | owner | W:66 "this happened; confirm to deduct their pay?" | Employer sees flag with its evidence and the prompt text; confirms | Employer | per flag | flag raised | flag kind, evidence refs | flag + evidence + prompt | flag status: open, prompted, confirmed, dismissed, waived (W:166) | R1 | R |
| WF-33 notice to driver | driver | W:66 "driver is notified with the evidence and a full plain explanation built from the flag's evidence" | Driver receives evidence plus generated explanation (events, photos, times, places, rule version); driver does not explain in app | System after employer confirms | per confirmed flag | employer confirmation | - | evidence + generated explanation | - | R1 | R |
| WF-34 digest | owner | W:67 "A needs attention digest groups open flags per day" | Employer sees digest; month view consumes classifications | System | per day | - | - | open flags grouped per day | - | R1 | R |
| WF-31 evidence-gap report | both | W:72 "listed for the employer and the driver" | Both see closed days/instances/errands whose required evidence is still pending more than N days; each item is a flag | System standing query | N = 2 days default | - | - | list of pending items | pending > N days | R1 | R |
| WF-38 waiver | owner | W:104, W:51 "waive with reason" | Employer waives an instance or step with a reason; excluded from flags and deductions | Employer | - | - | reason | - | waived | R1 (W:147); Proposal 4 calls it first-class | R |
| WF-39 driver-added items | both | W:148 "stored as pending_review until the employer approves" | Driver adds places, errand stops, fuel stations, checklist choice items; employer approves; duplicates resolved by merged_into pointer | Driver adds; employer approves | - | - | - | - | pending_review; merged_into | R1 | R |
| WF-35 export to pay | owner | W:76 "approved hours records, day classifications, flags with evidence references" | per pay period, handed to payroll | System | per pay period | approval | - | - | - | R1 | R |

### B. Screens, wording, notifications, language, hidden-from statements

- No screens designed; consumers named: "month view consumes the day classifications (EI L772 m; UI not designed, X1)" (W:67); Machinery only (W:3).
- Exact prompt text to employer: "this happened; confirm to deduct their pay?" (W:66).
- Driver notified "with the evidence and a full plain explanation built from the flag's evidence (events, photos, times, places, rule version). The driver does not explain inside the app." (W:66). No step, errand or flag accepts free text or voice from the driver as an explanation (WF-29, W:138). Voice notes not ported (W:71). Proposal 1 (not applied): a `note` step type (choice list plus optional short text) for operational facts, never attachable to a flag or deduction (W:101).
- Driver sees "exactly what the employer sees about the driver's work (wage evidence in the driver's view)" (W:17). Both apps hold the same log (W:17).
- Driver sees each correction with its reason (W:25). Employer sees which recurrence dates are skipped (W:40).
- Flags about employer demands (short rest, no rest day) shown to both sides (W:32, marked i).
- Reasons for wait/abandon chosen from a list, not typed (W:59).
- Notification channel for flags: "P13's channel; Google push" left to P13 (W:180; WF-33 depends on P13 notifications, W:142). No timing, text or channel stated.
- Language: not stated in this paper (no English/Urdu statement).
- Wizard: resumable, forward-only, draft survives process death (W:54).
- Photo capture camera-only, no gallery pick (W:38).
- Proposals not applied (W:99-104): P2 warn employer, not block, before assigning an errand that would break daily rest or weekly rest day; P3 expose "days with every required step done" to rewards; P4 waiver first-class.
- Flag-never-block: a missing step never stops the driver's work or duty end (W:54).

### C. Gaps (not filled)

- No wording for any screen label, status name shown to a person, or flag text; only status identifiers.
- No notification timing, text, language, or channel (deferred to P13, W:142, W:180).
- Who sees "needs attention" digest: only employer stated; whether driver sees open flags before the employer prompts is not stated except that evidence-gap report goes to both (W:72).
- How the driver is told a checklist window is open / about to close / missed: not stated.
- How often leave requests or approval occur: not stated; approval states beyond "approval is an event" not named.
- Leave request status names not given.
- Errand: how errand is offered/assigned screen-wise, fixed reason lists contents not given.
- What the driver sees when `open_duty` is set before employer correction: not stated.
- What the driver sees of flag status (open/prompted/confirmed/dismissed/waived) not stated.
- Number of steps/length of starter templates unknown (D-G1, W:209).
- Offline close: what driver sees about pending evidence beyond "list" not stated.
- Whether driver can see waiver reasons not stated.
- Which language(s) generated plain explanation uses: not stated here.
- Evidence-gap and flag UX for driver "at_place" wait reasons: not stated.

---
## PAPER 2: PAY-LEDGER (id prefix PAY-)

### A. Person-facing rows

| Id | Side | Citation | What the person does or sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States / values given | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| PAY-008 pay run | owner | P:68 "A pay run for a period computes each component, writes the payslip and posts gross to Wages payable" | Employer runs payroll for a period; payslip produced | Employer's posting device | monthly default, weekly allowed (P:72, P:253) | approved hours (W) | period, rate snapshot, component lines, evidence flags | payslip (derived, never stored as truth P:200) | idempotent per household and period; later correction = numbered revision; stale flag when late-synced data touches the period (P:73); weekly option = Mon..Sun week with explicit cut time in household zone (P:253) | R1 | R |
| PAY-009 release | owner | P:68 "Release creates a pending transfer ... On the employer's release the pending is posted; if cancelled it is voided" | Employer releases pay; may hold, partly release, cancel | Employer | per pay run | pay run | pending transfer from employer wallet to driver wallet | - | pending, posted, partly posted (rest back to payable), voided, held (reason code, max age, then employer is prompted) | R1 | R |
| PAY-010 gross-to-net | both | P:76-77 "gross ... then statutory deductions ... then advance recovery, then employer-confirmed deductions (A8), then net" | Payslip lines show gross, deductions, net | System | per run | - | - | each deduction line keeps its legal basis (statute, contract term, written consent, or employer confirmation with evidence) | gross = base pro-rated by attendance + overtime + allowances + rewards. Deduction floor: net never below configured share of gross or legal minimum; excess carries forward as a receivable | R1 | R |
| PAY-011 advance | both | P:81-82 "An advance is a linked chain ... recovered by a fixed instalment schedule recorded at grant time" | Driver requests; employer approves; recovery in each run | Driver proposes, employer approves | not stated | EMS-style limits | amount (may be omitted = full available), cooldown | availability: `available_minor`, `accrued_minor`, `balance_minor`, caps, cooldown (P:255) | request status pending / disbursed / failed (retryable) / rejected (rejection needs reason 1-512 chars); one open request, available_snapshot frozen; five employer settings: enabled, absolute cap, cap fraction (bps), cooldown hours, auto-approve threshold; policy ships OFF; on leaving, balance recovered from final pay first, remainder a receivable settled outside app | R1 | R |
| PAY-012 proposed deduction | owner | P:87 "creates a proposed deduction carrying the evidence reference; it is not a ledger entry. The employer confirms" | Employer confirms flag deduction | Employer | per flag | flag from P21/22/23/24 | flag id, evidence, amount | - | proposed -> confirmed / withdrawn (P:202) | R1 | R |
| PAY-012 notice to driver | driver | P:87 "The driver is notified with the entry id, amount, evidence and the explanation text" | Driver is notified of deduction; no explanation path | System, on confirmation | per deduction | confirmation | - | entry id, amount, evidence, explanation text | driver sees a proposed deduction only once confirmed (P:202) | R1 | R |
| PAY-013 withdrawal | both | P:87 "A withdrawal after posting is a reversal (D2), also notified" | Employer withdraws a confirmed deduction; driver notified | Employer | not stated | confirmed deduction | - | reversal shown | reversal keeps original date | R1 | R |
| PAY-014 expense float | both | P:93 "The employer funds an expense float ... The driver records each expense with evidence" | Employer funds float; driver records expenses with evidence; employer approves; out-of-pocket reimbursed in next run | Employer funds/approves; driver records | not stated | - | amount, category, evidence refs, float or out-of-pocket | - | approval state; unexplained float after period ages as clearing item and feeds the A8 flag path | R1 | R |
| PAY-015 rewards in pay | both | P:98 "paid in the pay run or released at once through D8" | Reward paid with pay or immediately | Employer | not stated | - | - | - | product never funds reward | R1 | R |
| PAY-017 payout | driver | P:216 "manual cash recorded through the PaymentRail port" | Driver is paid by cash (recorded with reference) or mobile-money/bank rail | Employer | per release | rail chosen by P07/P09 | disbursement_ref, disbursement_rail | - | failure leaves request `failed` with no money row (P:252) | R1 | R |
| PAY-022 no negative | both | P:118 "Driver and employer wallets never go below zero; the check counts pending items" | Payout limited to available balance | System | - | - | - | - | - | R1 | R |
| Driver reads own ledger | driver | P:16 "the worker reads their own ledger"; P:90 "voided rows struck through and the reason shown" (EMS port B1.7 via P:110) | Driver reads own ledger and balance; voided rows struck through with reason | Driver | default window 90 days, max 365; employer up to 3,650 (P:266) | - | - | ledger | five EMS kinds: earning, advance, settlement, adjustment_credit, adjustment_debit mapped to transaction types (P:251). Transaction state: pending / posted / voided | R1 (EMS ports) | R |
| PAY-021 period close | both | P:113 "At each period close a closing-balance transaction is carried forward" | Closed periods can leave the phone and be fetched on demand | Posting device | each period | - | - | - | records kept 2 years | R1 | R |
| PAY-007 posting device | owner | P:62 "enforced by the household's designated posting device, the employer's primary device. Other devices propose; the poster posts" | Employer's primary phone posts; driver's phone proposes | - | - | - | - | - | - | R1 | R |
| Hold prompt | owner | P:69 "after which the employer is prompted" | Employer prompted when a hold reaches its maximum age | System | at max age (value not stated) | held pending | - | - | - | R1 | R |

### B. Screens, wording, notifications, language, hidden-from

- Machinery only (X1): "no screen is designed; screens are named only as consumers" (P:3).
- Driver deduction notice contents: entry id, amount, evidence, explanation text; "There is no driver explanation path (A8)" (P:87).
- Payslips are generated from the ledger, never stored (P:109, P:200).
- "the worker reads their own ledger with voided rows struck through and the reason shown" (P:110); "driver-facing earnings data (L372 S11-18; the screen is X1)" (P:110).
- "never render a negative" on the advance screen (P:119, quoting EMS S7-11).
- Every ledger row carries a mandatory human note (EMS G-08) shown to the worker (P:90).
- Telling the driver about a confirmed deduction: "delivered at the driver's next sync" until ADR-005; Google push is the alternative (P:219).
- Proposed deduction seen by employer; driver only once confirmed (P:202).
- Employer and driver both see pay records (Appendix B, P:196-207); product server sees clearing/suspense/statement lines and wallet balances only where D6 needs it (P:204-206).
- Language: not stated in this paper.
- EMS message rule "gain-framed only, never loss-framed" meets A8's full explanation in port conflict C-02; "D11 follows A8" (P:90).
- Advance availability floored at zero shown (P:255).
- Proposals not applied: P-1 record-only wallet (no custodian); P-2 legal default floor (P:150-151).

### C. Gaps

- Wording of payslip, deduction notice, and explanation text not given (only that explanation is generated from evidence).
- Notification channel/timing: only "next sync" interim (P:219); no text.
- Pay-run states for a person: no named list of run states beyond idempotent/revision/stale/period close; no names for "approved" vs "released".
- Hold reason-code list and maximum age value not given.
- Advance request: how the driver asks (screen), whether instalment count is chosen by whom, not stated.
- Float: how often funded, cap, ageing period not stated.
- Hold-prompt and stale-flag: what each party sees not stated.
- Whether driver sees the proposed deduction pre-confirmation: states "driver only once confirmed" (P:202) — no more.
- Payout rail for R1 not chosen (P07/P09); what driver sees when payout fails beyond `failed`/retryable.
- Pay-run frequency for daily-wage drivers undecided (PAY-030, later).
- Employer's "receivable settled outside the app" view not described.
- Legal floor value, statutory deductions (PAY-023 later) unknown.
- Which party sees what in reconciliation/suspense: product server operations only.
- Language of notices not stated.

---
## PAPER 3: REWARDS (id prefix RWD-)

### A. Person-facing rows

| Id | Side | Citation | What the person does or sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States / values given | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| RWD-01 score | driver | R:25-30 | Weekly score from recorded events | System, on phone | weekly | - | on-time attendance, trips with trail, reconciled fuel/expense entries, flag-free days, each as rate per scheduled work day | score | quality duties weigh as much as volume; checklist completion and safe-driving not inputs (R:33; AD-03, AD-04) | R1 | R |
| RWD-02 baseline | both | R:37 "average of the best 8 of the last 20 weekly scores" | Own baseline; before 20 weeks uses weeks available and marked provisional | System | weekly | - | - | baseline, provisional mark | provisional / not provisional | R1 | R |
| RWD-04 progress | driver | R:38 "Progress is the gap between this week and the baseline, plus a personal goal" | Driver sees this week's gap to baseline, progress to each accepted goal, current streak, from first day | System | - | - | - | gap, goal progress, streak | - | R1 | R |
| RWD-03 goal | both | R:39 "proposed by the employer and accepted by the driver in the app; the acceptance is recorded" | Employer proposes a specific number; driver accepts in app | Employer proposes; driver accepts | one acceptance tap per goal (R:134, AD-08) | - | metric, target, period, proposed-at, accepted-at | - | proposed -> accepted (no other states named) | R1 | R |
| RWD-05 streak | driver | R:89-90 | Streak counts consecutive scheduled work days meeting day's minimum (on time and checked in) | System | per scheduled work day | duty schedule (P25) | - | current length | off days, approved leave, holidays neither count nor break; small number of automatic freeze days per month; milestones at set lengths (values at build time AD-15) | R1 | R |
| RWD-06 reward entry | both | R:81 "first enters the ledger as pending. It becomes payable at the end of a hold window" | Reward appears as pending, then payable, then paid | System; employer approves/pays | weekly (week close + flag-review window) | - | rule, driver, amount, hold-ends-at, cancel reason and flag ref | - | reward entry state: pending / payable / paid / cancelled (R:206); a flag confirmed in the window cancels that goal's pending reward only | R1 | R |
| RWD-06 reward kinds | both | R:77-80 | Goal rewards (announced in advance, amount set by employer); recognition rewards (sent at will with a reason); streak milestones and tier titles (non-monetary by default; employer may attach own bonus) | Employer | not stated | - | amount, reason | - | money never pools across households | R1 | R |
| RWD-07 rules and budget | both | R:82 "The employer sets a budget and a per-period cap. The rules of every reward are visible to the driver before the period starts" | Employer sets budget, per-period cap, rules; driver reads rules before period | Employer | per period | - | budget, cap, rule conditions | rules to driver | - | R1 | R |
| RWD-19 | driver | R:187 "Every rule that affects the driver's score, rewards and eligibility is readable by the driver" | - | - | - | - | - | rules | - | R1 | R |
| RWD-08 payout step-up | driver | R:176; R:101 "risk-based step-up on payout and on changing payout details" | Step-up on payout or payout-detail change | System | per payout / change | - | - | - | mechanism not decided (AD-13: assumes on-device credential) | R1 | R |
| RWD-10 employer view | owner | R:70 "An employer sees their own driver's own-past progress and rewards, and the driver's league tier only if the driver chooses to share it" | Employer sees own driver's progress and rewards; league tier only with consent | Driver sets share consent | - | - | share consent on/off | progress, rewards, tier (if shared) | Employers never see other households' drivers | R1 | R |
| RWD-20 daily earnings | driver | R:188 "gross accrued and net balance shown apart, daily figures stored ... silence on zero-activity days" | Driver sees each day what they did, earned, are owed, without asking | System | daily | P26 | - | gross accrued, net balance | - | R1 | R |
| RWD-21 goal reward | owner | R:189 "only the employer's approval writes the money" | Employer approves goal reward proposal | Employer | per goal | - | - | - | progress visible from day one | R1 | R |
| RWD-22 | both | R:190 "reachable in about 3-5 weeks" | Thresholds set reachable | Employer sets | - | - | - | - | - | R1 | R |
| RWD-11 league opt-in | driver | R:57 "Opt-in per driver (A6), off by default; leaving is possible at any time" | Driver joins/leaves league | Driver | - | - | league identity: handle, season, opted-in flag | - | opt-in / off | later (R:179; PR-1 asks orchestrator whether R1) | R |
| RWD-13 league display | driver | R:69 "A driver sees their own percentile band, their tier, and the five handles above and below" | Percentile band, tier, five handles above and below with positions and gap to next place; handle scores never shown; bottom of cohort never listed | System | weekly close; league results at next sync (R:116) | opted in | - | band, tier, +-5 handles | tiers with one-step promotion, small demotion zone, no demotion below base tier, no tier skipping; "unranked this week" below minimum scheduled days; "under review" for exceptional jump; provisional | later | R |
| RWD-11 handle | driver | R:68 "generated handle: no name, no employer, no photo, no location finer than the country ... re-drawn each season" | Driver appears under a handle | - | handle re-drawn each season (quarterly) | - | - | handle | - | later | R |
| RWD-15 screening | driver | R:99 "A hit removes the week from the league, not from the driver's record; the driver is told why" | Driver told why the week was removed, with evidence | System | - | - | - | reason, evidence | repeated cases withdraw league participation for a period | later | R |
| Notifications (RWD-09) | both | R:111-113 | Driver: weekly result; goal reached; reward pending, then paid. Employer: weekly summary of own driver; reward due for approval or payout | System, local | weekly / event | - | template key + parameters | - | removed from R1: "streak at risk" and "promotion-zone notice" (R:114; AD-07) | R1 | R |

### B. Screens, wording, notifications, language

- Machinery only (X1): "screens are named as consumers (the driver's progress view, the employer's own-driver summary), never designed" (R:10). B6.9 driver's progress view "named consumer; not designed" (R:142).
- Notification set fixed; wording "reports progress; it never shames ("Handle X took your spot" is rejected)" (R:115); no template shames or names another driver (RWD-09, R:177).
- Notifications "scheduled locally on the device from data already synced, so no push service is needed"; league results arrive at next sync (R:116).
- Template keys plus parameters, not English sentences; bilingual need met by template keys (R:119, A1 English primary, Urdu available).
- Removed from R1: loss-framed alerts "streak at risk (one reminder late in a scheduled day)" and "promotion-zone notice on the last day" (R:114); needs the user's word (AD-07, R:236). Rejected: high-frequency nudges, loss-framed alerts (R:117).
- Daily earnings push "only on an increase" is later (RWD-24, R:192; AD-10).
- Visibility: employer never sees other households' drivers (R:70); league handle only; no names on boards (R:71); bottom of cohort never listed (R:69); employer does not see league by default (R:71); driver sees handle list with positions and gaps, not scores (R:69).
- Rules visible to driver before period starts (R:82, R:175); every scoring/eligibility rule readable (R:187).
- Goal: "specific and stretching" (R:39).
- Rejected UX: lotteries, public ranking, friend boards, instant payout, calendar-day streaks (R:83, R:62, R:91).
- Budget/cap set by employer (R:82).
- Proposal PR-1: ship league in R1 only if relay cheap; orchestrator decides (R:163).

### C. Gaps

- Notification text, timing (day/hour), and screen for weekly result, goal reached, reward pending/paid: not given.
- Numeric parameters (freeze days per month, milestone lengths, soft/hard steps, minimum ranked days, k, cohort size) deferred to build (AD-15, R:244).
- Hold window length ("week close plus the flag-review window") has no number (AD-01).
- How the employer sees and approves "reward due for approval or payout" (screen/state names) not specified; AD-02 assumes approval.
- Goal reward vs period rolling window undecided (RWD-23).
- Whether an employer can decline/withdraw a goal after driver accepts: not stated.
- How driver sees cancelled reward and reason (state shown): not described beyond entry state "cancelled" with reason.
- Share-consent toggle location and wording: not stated.
- Where hidden rating lives (AD-12) and cohort retention (AD-11) open.
- Cross-household league minimum group size/k open (AD-09).
- Cohort supply when few drivers opt in: merge rule open (OR-11).
- What the driver sees while a score is "provisional" beyond a mark: not stated.
- Weekly day/time of close not stated.

---
## PAPER 4: PRIVACY (id prefix PRV-)

### A. Person-facing rows

| Id | Side | Citation | What the person does or sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States / values given | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| PRV-002 roles | both | V:43-46 "Employer ... Household delegate ... Driver: always sees all of their own data" | Employer sees household records; delegate (optional, granted by employer) reads named record types only; driver sees all own data | Employer grants delegate | - | - | role grant: grantee, permitted record types, granted/revoked at | - | employer / delegate / driver. Minimised delegate view (strips name, phone, address, coordinates, timeline, payments, route) is later PRV-031 | R1 (delegate scoping by record type); PRV-031 later | R |
| PRV-004 notice | both | V:259 PRV-004; V:58 "notice and affirmative consent screens ... are still shown and logged" | Notice shown before each runtime permission prompt, versioned, English primary, Urdu available | App | before each runtime permission | - | notice version + hash, language | notice text | - | R1 | R |
| PRV-005/006 consent | driver | V:64-76 | Driver grants consent per purpose with an affirmative tap; withdraws in the same place with the same effort; withdrawal stops that stream at once | Driver | - | notice shown | notice version/hash, language shown, device time, monotonic counter, purpose, action | employer sees "stream stopped by driver at T", no other automated penalty | purposes (never bundled): shift location; background location; fuel and expense photos; selfie check; on-device face match; pay ledger; anonymous league (opt-in). Actions: grant / withdraw (never dismissal). Ordering guard: an out-of-order old "given" never re-grants (PRV-029) | R1 | R |
| Consent log mirror | both | V:64 "mirrored to the employer's phone" | Employer's phone mirrors consent log | - | - | - | - | - | - | R1 | R |
| RL1 / PRV-007 | driver | V:93 | Location captured only between shift start and shift end; no off-duty capture; no break-glass mode in R1 | System | during shift | - | - | - | on-duty on-demand location by employer not decided (O-4, V:342) | R1 | R |
| RL2 / PRV-008 | driver | V:94 "A persistent notification is shown whenever any capture runs. The app has a unique icon, no hidden mode and no icon hiding." | Driver sees persistent notification while capture runs | System | while capture runs | - | - | notification | - | R1 | R |
| RL3, RL4 | driver | V:95-96 | App has no microphone, screen, messages, contacts, call log, other-app, browsing, keystroke access; no sale/share of data; no third-party analytics or ad SDK | - | - | - | - | - | - | R1 | R |
| RL5 / PRV-011 | both | V:97 "Pay is never deducted without the employer's explicit confirmation of that one flag. The driver is notified with the full evidence and a plain explanation in their language." | Employer confirms one flag; driver notified with evidence and plain explanation in their language | Employer | per flag | - | - | evidence, explanation | - | R1 | R |
| RL6 / PRV-012 | both | V:98 | Flags are evidence only; no score or decision with legal or pay effect without a human step | - | - | - | - | - | - | R1 | R |
| RL7 / PRV-013 | both | V:99 | No cross-household read; league data has no identifier and a minimum group size (number open O-2) | - | - | - | - | - | - | R1 (league later per REWARDS) | R |
| RL8 / PRV-014 | driver | V:100 "The face template and the match run only on the driver's phone and never leave it. A non-biometric fallback (the employer reviews the selfie) is always available." | Driver consents separately to face match; may refuse (employer reviews selfie instead) with "no consequences at all" (V:61) | Driver | - | separate explicit consent | selfie image, face template | employer sees selfie in fallback | - | R1 | R |
| RL10 / PRV-015 | both | V:102; V:107-113 | No location history older than 90 days readable by anyone; deletion automatic and tested | System | automatic | - | - | - | Location trails 90 days; attendance, fuel, expense, pay, reward records 2 years; consent log 2 years after processing ends. Open: location part of deduction evidence unreadable after 90 days while pay record stands (O-9) | R1 | R |
| PRV-016 compaction | driver | V:116-120 | Trail compacted at shift close; full resolution kept only around flagged events until flag closed or 90 days | System | at shift close | - | - | - | raw fixes only during active shift | R1 | R |
| Storage placement | both | V:122-124 | Pay and attendance on both phones; trails on driver's phone; employer's phone holds summaries and flag evidence and fetches more on request | - | on request | - | - | - | - | R1 | R |
| PRV-017/018 export | driver / owner | V:133-142 | Driver exports all own data at any time, no employer approval: trails within 90 days, ledger, flags with evidence, deductions, consent log; JSON and CSV plus readable summary. Employer exports household data | Driver / employer | any time | - | - | export bundle | on separation both keep 2-year records | R1 | R |
| PRV-025 age | both | V:155; V:280 | Driver under 18 refused or limited | App | at onboarding (inferred) | - | - | - | - | R1 | I |
| PRV-024 contract clause | both | V:158; V:279 | Monitoring and deduction terms in the written contract record | Employer and driver | accepted once | - | clause text version, accepted-at | - | - | R1 | R |
| PRV-019 breach | owner | V:274 "notifies within 72 hours" | Breach procedure notifies within 72 hours | Employer (controller) | on breach | - | breach record | - | recipients before a Commission exists open (O-7) | R1 | R |
| Play disclosure PRV-021 | driver | V:194 "in-app prominent disclosure, shown immediately before the runtime prompt, that names "location", says "even when the app is closed" and lists every feature" | Driver sees prominent disclosure before runtime prompt | App | before prompt | - | - | disclosure text | request coarse location where enough (PRV-022) | R1 | R |
| Employer app | owner | V:201 "collects no location" | Employer app declares honest labels | - | - | - | - | - | - | R1 | R |
| Deduction notice record | driver | V:301 | Deduction notice: flag ref, amount, evidence, explanation, language | Employer confirmation | - | - | - | - | - | R1 | R |

### B. Screens, wording, notifications, language

- Machinery only; "no screen is designed" (V:5). Export "screen design is out of scope (X1)" (V:140).
- Consent screens "still shown and logged" as transparency and platform condition (V:58); entry holds notice version/hash, language, device time, purpose, action (V:64-71); "an affirmative tap, never dismissal" (V:70); withdrawal "same place and same effort" (V:74); employer shown "stream stopped by driver at T", no other penalty (V:76).
- Language: English primary, Urdu available (V:28, V:67); deduction explanation "in their language" (V:97).
- Play: persistent notification, unique icon, store listing disclosure, in-app prominent disclosure naming "location", saying "even when the app is closed", listing every feature; background-location declaration text: "shift and trip location record for the household's driver attendance and fuel checks" (V:191-195).
- Persistent notification whenever any capture runs; no hidden mode, no icon hiding (V:94).
- Not visible: face template only on driver's phone (V:100, V:304); trails on driver's phone (V:124); league aggregate has no identifier (V:99); no cross-household read (V:47).
- Employer sees stream-stopped marker only, no explanation or penalty (V:76).
- Delegate sees only named record types (V:45); minimised view later (V:286).
- Proposals not applied (V:246-248): X3-1 driver "pause" for private stop with visible marker for employer and no location stored; X3-2 driver "seen" receipt on deduction notices with no explanation field; X3-3 drop CNIC.
- No CNIC image/number stored unless a named workflow needs it (V:103).
- Selfie retention not fixed (O-8, V:346).
- Notification of deduction channel: not specified here.

### C. Gaps

- Exact wording of notice text, disclosure beyond quoted phrases, consent purpose labels, and withdrawal confirmation: not given.
- Delegate's field-level view undecided (O-3).
- How driver sees employer's access (e.g., what employer has viewed): not stated.
- Whether employer is told when location/stream resumes after withdrawal: not stated.
- On-demand location during shift (O-4); private-use pause is a proposal only.
- Selfie retention (O-8); league group size k (O-2); breach recipient (O-7).
- What driver sees when location evidence older than 90 days is cited by a 2-year deduction (O-9).
- Family-member consent clause (O-1) not carried.
- Notice re-presentation when notice version changes: not stated.
- Age check method: not stated.
- Whether consent grant screens appear at first launch or per feature timing beyond "before each runtime permission": not stated further.
- Export delivery format on screen / where saved: not stated.
- Driver onboarding order is in EMS inventory (EI:754) not here.

---
## Row counts (A tables, counted by script on the Side column)

- WORKFLOW: 28 rows (owner 10, driver 5, both 13).
- PAY-LEDGER: 15 rows (owner 5, driver 3, both 7).
- REWARDS: 19 rows (owner 2, driver 10, both 7).
- PRIVACY: 21 rows (owner 2, driver 8, both 10, driver/owner 1).

DONE 2026-12-08 00:05 +0500

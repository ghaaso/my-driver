# REWARDS: employer-funded rewards, scores, own-past progress, the opt-in anonymous league, anti-gaming and notifications (machinery only)

Brief: `archive\docs\plan\briefs\P27-step2.md` (this is the version cited). Decisions: learner P27, `archive\.harness\P27-STATE.md` D1-D10 (session be156b71), written up unchanged by its successor. Learning: `docs\learning\P27-learning-record.md` ("What I now hold" items are cited `H#`, its resource rows `[#]`). The user's words: `docs\plan\product-timeline.md` §1.1 (L17) and §3.0 (L67-93); they outrank the brief and this paper. User answers are cited `A#` / `X#` (timeline L77-93).

**Evidence marks** (DOC §6 L155): `verified` = the source line was read in this run and says what is cited; `web` = a learning-record item, read from public pages by the learner (resource rows [1]-[13]); `inferred` = reasoned here or by the learner, not read in a source. EMS inventory = `archive\docs\scout\ems-feature-inventory.md` (EI); market landscape = `docs\research\market-landscape.md` (ML); port ledger = `docs\product\EMS-PORT-LEDGER.md` (PL, DONE 2026-12-05 16:33:49).

## 0. Scope and what this paper owns

- Owns: what is scored, own-past progress and goals, streaks, employer-funded rewards and their ledger entries, the opt-in anonymous league across households (A6), anti-gaming and reward-fraud controls, and the notifications that go with them. It replaces the rewards part of P03 (brief §1).
- Machinery only (X1): screens are named as consumers (the driver's progress view, the employer's own-driver summary), never designed. Decision 8 (three things per page) stays parked.
- Does not own: the pay ledger, pay periods, deductions and the payment rail (P26 pay-ledger; A5, A8; PL G-52 `verified`); the duty schedule and day close (P25, `docs\product\design\WORKFLOW.md` §1.2, §1.6); movement and fuel checks that produce the events scored here (P21-P23); the league relay's form (architects P07/P09; D10).
- Port-ledger rows owned by P27 (PL L46-48, L264, L277, L335-336, L348, L364-366, L397, L405-420, L497 `verified`) are answered row by row in §2.11; rows the decisions do not cover are listed there, not designed (the successor makes no decision).

## 1. The problem

- The product statement asks that "drivers get incentives funded by the employer (not by the product's builders) and competition so they want to use it" (timeline L17 `verified`). The user confirmed the default: own-past progress plus an opt-in anonymous league, no public ranking, employers never see other households' drivers (A6), and the app holds and pays money (A5).
- A household has one driver, so competition needs a cross-household peer pool; no product offers anonymised cross-employer cohorts (ML L397 `verified`; ML L244 "no product with employer-funded rewards for a single-household driver" `verified`).
- EMS was "deliberately anti-leaderboard, anti-penalty and anti-formula" (EI L665 `verified`): "Public relative standing reads as humiliation in this workplace" (EI L678 `verified`). PL conflict C-01 (PL L606 `verified`) resolves this by A6 and keeps the EMS reasoning as the risk list; this paper does the same.
- The evidence: reward individual improvement, not rank (Cohen & Shmueli: own-improvement pay 31 % vs peer-based 15 %, ML L216 `verified`); public ranks hurt, private ranks neutral (ML L229 `verified`); removing rank feedback raised sales ~11 % (ML L228 `verified`); small weekly groups of similar drivers plus small prizes worked (PNAS 2024, ML L215 `verified`); vendors concede that engagement fades, punishment breeds resentment and wrong metrics reward the wrong thing (ML L235 `verified`); drivers substitute rather than comply (ML L236 `verified`).

## 2. The design

### 2.1 What is scored (D1)

- The score is built only from events the app already records and checks:
  1. on-time attendance against the employer's schedule;
  2. trips completed with a location trail;
  3. fuel and expense entries that reconcile;
  4. days with no confirmed flag.
- Each event is a **rate per scheduled work day**, never a raw count. Quality duties (reconciled fuel, no confirmed flags) weigh as much as volume.
- Rejected: raw counts such as more trips or more km (they reward padding and quantity over quality, H3 `web`); employer star ratings (subjective, fail procedural justice, H5 `web`); driver self-reports (gameable, H18, H19 `web`).
- Reasons: goals on one visible measure drive out the others (H3); rule-based verifiable inputs read as fair (H5); rating systems keep out gameable individual statistics (H18); Strava admits only eligible, machine-checked data (H19).
- Source trace: EMS's incentives-engine need lists "on-time %, zero fuel anomalies, safe-driving score, checklist completion" (EI L600 `verified`); EMS counted "*clean* jobs ... not raw jobs, because 'a raw threshold … is trivially gamed'" (EI L669 `verified`); ML D6 "reward tiers tied to completed SOP days, not just driving score" (ML L433 `verified`). D1 names no checklist-completion input and no safe-driving input; see §2.11 and Appendix D (AD-03, AD-04).

### 2.2 Own-past progress and goals (D2)

- Each driver has a **personal baseline**: the average of the best 8 of the last 20 weekly scores. Before 20 weeks it uses the weeks there are and is marked **provisional**.
- Progress is the gap between this week and the baseline, plus a personal goal.
- A goal is specific and stretching, **proposed by the employer and accepted by the driver** in the app; the acceptance is recorded.
- Rejected: "do your best" with no number (H3); goals imposed without acceptance (H3); comparison with other drivers as the main view (ruled out by A6; discourages most people, H13).
- Reasons: specific, difficult, accepted goals with feedback perform best (H3); informational, not controlling, competence feedback keeps intrinsic motivation (H6, H7); best 8 of 20 is a proven robust ability estimate (WHS Rule 5.2b, H17); "beat your own best" is the practitioner remedy for losing ranks (H13).
- Source trace: "paying for own improvement (31%) beat paying by peers' improvement (15%)" (ML L216 `verified`); "reward individual improvement, not rank" (ML L243 `verified`); EMS "Progress is visible from day one ('otherwise a lottery')" (EI L669 `verified`) and "cohort still maturing" badge (EI L677 `verified`) match the provisional mark (`inferred`).

### 2.3 Comparing drivers across households (D3)

- The league never compares raw scores. Each driver's weekly **league value** has three parts:
  1. **Improvement over their own baseline** (D2), plus reliability. This cancels household conditions (route, traffic, schedule load) as a handicap cancels course difficulty (H16, H17).
  2. **Shrinkage toward neutral** when the driver has few weeks, the weight rising with weeks of data (the 0.6 → 0.9 pattern, H16).
  3. An **uncertainty penalty**: rank by mean − k·spread, so a new driver cannot top a cohort on two lucky weeks (H18; TrueSkill's μ − 3σ).
- A driver needs a **minimum number of scheduled work days** in the week to be ranked; below it they are "unranked this week" (mirrors WHS's ≥ 8 acceptable scores before conditions are judged, H17).
- Rejected: raw cross-household ranking (unfair, conditions differ, H16); per-household condition factors (too little data per household; would need server-side modelling against A7).
- Reason: a single condition scalar fails when conditions interact with the person (H16); measuring each driver against their own baseline avoids that.
- Source trace: ML D2 asks for "'Difficulty-adjusted' scores (traffic, distance, heat, AC)" (ML L429 `verified`) after Samsara's separate "Difficulty" score (ML L72 `verified`). D3 meets the same need by own-baseline improvement instead of a condition score; for the own-past view (§2.2) no adjustment is needed because the household is the same (`inferred`).

### 2.4 League shape (D4)

- **Opt-in per driver** (A6), off by default; leaving is possible at any time.
- **Weekly cohorts of about 20-30 drivers** matched on similar activity level, each with a weekly close.
- **Tiers** with one-step promotion, a small demotion zone, and no demotion below the base tier; no skipping tiers.
- A **quarterly season** with a soft reset of visible tiers; the **hidden rating carries on**.
- No placement series and no promotion-series gate.
- Rejected: any global or public ranking (A6); friend boards (drivers in other households are strangers); permanent boards (shut out newcomers, H13); hard resets (volatility and fatigue, H15); promotion series (stall climbs, H15); two resets a year ("ranked fatigue", H15).
- Reasons: weekly small matched cohorts keep a win in reach and reward consistency (H14); keeping visible rank separate from the hidden rating lets resets happen without harming fairness (H15).
- Source trace: ML D1 "Cross-household anonymised driver cohorts with weekly-reset leaderboards of small similar groups, private by default" (ML L428 `verified`); PNAS "weekly leaderboard of up to 10 similar drivers" (ML L215 `verified`); Samsara "weekly leaderboard reset" (ML L72 `verified`). D4's cohort of 20-30 is larger than PNAS's 10; the learner's basis is Duolingo's 20-30 (H21, cohort size from a third party, H14 / [4]) and the k ≥ 20 rule (EI L715 `verified`) (`inferred` link; see AD-09).

### 2.5 Anonymity and what each party sees (D5)

- In the league a driver has a **generated handle**: no name, no employer, no photo, no location finer than the country. The handle is **re-drawn each season**.
- A driver sees their own **percentile band**, their **tier**, and the **five handles above and below** them. Handle scores are never shown; only positions and the gap to the next place. The bottom of the cohort is never listed.
- **Employers never see other households' drivers** (A6). An employer sees their own driver's own-past progress and rewards, and the driver's league tier **only if the driver chooses to share it**.
- Rejected: names on boards (exposure of the lowest performer and screenshots, H21, [13]); the employer seeing the league by default (controlling; risks discipline by rank, H7, H21); raw ranks or full lists (H13).
- Reason: H13 (percentile and nearby band), H21, [13], A6. Source trace: "Public ranks hurt, private ranks neutral" (ML L229 `verified`); EMS "no route returns one worker's data to another" (EI L678 `verified`), kept for every route except the league's own pseudonymous list (`inferred`).
- Open: no re-identification theory was read (OR-1).

### 2.6 Rewards (D6)

- Three kinds, **all funded by the employer** (A5), never by the builders:
  - **Goal rewards**: an amount the employer sets for reaching an accepted goal (§2.2), announced in advance. Money tied to goal attainment raises commitment (H3, H4).
  - **Recognition rewards**: an amount the employer sends at will with a reason. Unexpected rewards do not undermine intrinsic motivation (H7).
  - **Streak milestones and tier titles**: non-monetary by default. An employer may attach their own bonus to their own driver's milestone or tier. **Money never pools across households.**
- Every earned reward first enters the ledger as **pending**. It becomes **payable** at the end of a **hold window** (week close plus the flag-review window). A flag confirmed in that window on the events behind the reward **cancels the pending reward for that goal only**.
- The employer sets a **budget** and a **per-period cap**. The rules of every reward are **visible to the driver before the period starts**.
- Rejected: lotteries or random-chance cash prizes (variable-ratio "black hat"; gambling-law risk unread, H2, H12); cross-household cash prize pools (A5 funding rule; collusion risk, §2.8); builder-funded prizes (A5); instant payout (earn-then-reverse fraud exploits it, H20).
- Reasons: H3, H4, H5, H7, H12, H20, A5, A10 (reward records kept 2 years).
- Source trace: "a bonus is an `adjustment_credit`" in the staff ledger (EI L570 `verified`); "Store an **award row**, so two approval taps cannot double-pay" (EI L670 `verified`); "Active bonus and advance parameters are readable *before* the period starts" (EI L676 `verified`); "The app maker is not the funder in any of these; the incentive is a fleet budget line" (ML L239 `verified`). ML M10 and ML L386 propose fulfilment outside the app (ML L422, L386 `verified`); A5 ("the app will hold and pay money") overrides them. A cancelled pending reward is not a debit of paid money, so EMS's "A re-fail is a flag, never a debit" (EI L669 `verified`) holds for paid money (`inferred`); deductions are P26's under A8 (PL C-02, L607 `verified`).

### 2.7 Streaks (D7)

- A streak counts **consecutive scheduled work days** that meet the day's minimum (on time and checked in). Off days, approved leave and holidays neither count nor break it.
- Each driver gets a small number of automatic **freeze days per month**. Milestones at set lengths.
- Rejected: calendar-day streaks (push work on off days; unpaid-work and legal risk, [13]); streaks with no slack (losing a long streak demotivates, H14).
- Reason: H2, H14, [13]. The scheduled work day comes from the duty schedule owned by P25 (WORKFLOW.md §1.2; `inferred` interface).

### 2.8 Anti-gaming and fraud resistance (D8)

1. **Inputs**: league and streak inputs come only from device-recorded, machine-checked events (§2.1). Employer confirmations do not raise league scores; this closes employer-driver collusion to inflate a league place.
2. **Eligibility rules** are written in advance, with a list of what makes a week ineligible.
3. **Bounded week-to-week jumps** after the WHS soft and hard caps (H17): a rise above a set step counts at half; a hard step is the maximum; an exceptional jump is held as "under review" rather than ranked.
4. **Screening** on the event stream (impossible speeds, duplicate trips, clock or GPS anomalies). A hit removes the week from the league, not from the driver's record; the driver is told why (H19; A8 style of evidence).
5. **One league identity per verified driver account.** A new account inherits nothing and starts provisional (§2.3 uncertainty), which blunts multi-accounting.
6. **Pending-then-payable money** (§2.6); **risk-based step-up** on payout and on changing payout details (H20).
7. **Penalties** after H17 and H19: removal from that week; repeated cases withdraw league participation for a period; the driver is notified with the evidence.
8. Each **quarterly reset** re-sorts the board and clears inflated places (H15).

- Rejected: user-to-user flagging across households (anonymity means no peer can judge; it invites abuse, H19); deleting records as a penalty (the record must stay for pay and audit, A10).
- Reasons: H3, H15, H17, H18, H19, H20, A8.
- Source trace: EMS "Before fuel or trip data feeds a bonus, lock who can edit it" (EI L681 `verified`) and "Never pay on a metric whose data source has not been proven populated" (EI L670 `verified`) bear on inputs 1-2; EMS's 35 m/s teleport filter (EI L602 `verified`) is the only existing speed screen; ML "monitored employees broke rules more" is carried via the domain map (ML L262, not re-read here).

### 2.9 Notifications (D9)

- A small fixed set:
  - Driver: weekly result; goal reached; reward pending, then paid.
  - Employer: a weekly summary of their own driver; reward due for approval or payout.
- Removed from R1 (review P12, finding B-RWD-1): D9's "streak at risk (one reminder late in a scheduled day)" and "promotion-zone notice on the last day". They warn of a loss, against the ported rule S7-10 "never a warning" (PL L264 `verified`) and B1.3 "push only on an increase" (PL L407 `verified`). They need the user's word (AD-07).
- Wording reports progress; it never shames ("Handle X took your spot" is rejected).
- Notifications are **scheduled locally on the device** from data already synced, so no push service is needed for them (A7). League results arrive at the next sync.
- Rejected: high-frequency nudges and loss-framed alerts (protect the channel, H14; white hat over black hat, H12; controlling feedback lowers intrinsic motivation, H7).
- Reasons: H7, H12, H14, A7, X2.
- Source trace: EMS "Send template keys plus parameters, not English sentences", "Best-effort: a failed push never fails the transaction", "Push only on an increase" (EI L673, L671 `verified`); PL B1.5 ports the template keys and send-after-commit and drops FCM (PL L409 `verified`). The A1 bilingual need (English primary, Urdu available) is met by template keys (`inferred`). ML D9 "Coaching prompts for the employer (a weekly conversation, not just a report)" (ML L436 `verified`) is served in part by the employer's weekly summary (`inferred`). See AD-07.

### 2.10 Where it runs (D10)

- Everything except cohort assembly runs **on the phone**: scores, baseline, streaks, reward ledger entries, notifications, and ranking within a cohort once the cohort's values are downloaded.
- Once a week a phone uploads **only its handle, its league value and its eligibility flag** to a small **league relay**. The relay forms cohorts, returns the cohort's handle-value list and **keeps no personal data**.
- Rejected: server-side scoring (A7, X2); peer-to-peer cohort building (cannot match strangers without a meeting point).
- Reason: A7, X2. The relay's form is the architects' choice (P07, P09); this paper fixes only what crosses it.
- Source trace: PL C-06 "data on phones, compact records, small cheap server for 10,000-30,000 users" (PL L611 `verified`); EMS "External sharing is aggregates only, with k ≥ 20" (EI L715 `verified`): see AD-09.

### 2.11 Port-ledger rows owned by P27, answered

| PL row | Ledger verdict | Where answered here |
|---|---|---|
| RK-03, B1.1, B1.2, B1.8 (PL L47, L405, L406, L412) | port with changes / as is, R1 | §2.1 (clean, not raw), §2.6 (award row = pending entry; rules published before the period). From the ledger's R1 verdicts (review P12, B-RWD-2): B1.1's rules for goal rewards → RWD-21 (R1); B1.8's "thresholds reachable in about 3-5 weeks" → RWD-22 (R1); B1.1's rolling window that resets on award conflicts with D6's periods → RWD-23 (later, needs a decision: P08 or the user; AD-05) |
| RK-04, B1.12 (PL L48, L416) | port with changes / as is, R1 | principle carried by D1 (only events already recorded: no new field for the driver) (`inferred`); goal acceptance (D2) is one tap per goal, not per reward: AD-08 |
| S7-10, S7-23, B1.5, B1.10 (PL L264, L277, L409, L414) | C-01, C-02 | §2.4-§2.5 (A6 league), §2.9 (template keys, local scheduling) |
| S10-22, S12-18 (PL L335, L397) | base for scoring | §2.1 inputs; the employer's raw metrics panel is not in D1-D10 (left to P25/P26 owners) |
| S10-23, S10-35, S11-10 (PL L336, L348, L364) | new for My Driver, R1 | §2.1, §2.6 |
| S11-11 (PL L365) | new, R1 ("P27 may phase the league inside R1") | §2.4; phased to later with the reason in Appendix A and the Proposal |
| S11-12, B1.16 (PL L366, L420) | later | driving-behaviour scoring: **not decided by D1-D10**; not an input of D1. Carried as AD-04 |
| RK-02, B1.3 (PL L46, L407) | port as is, R1 | daily earnings feedback carried from the ledger's verdict (review P12, B-RWD-2) → RWD-20 (R1); its "push only on an increase" daily push is not in D9's fixed set → RWD-24 (later, needs a decision: P08 or the user; AD-10) |
| B1.9 (PL L413) | port with changes | formula published (D6 rules before the period; RWD-19); maturity badge ≈ provisional mark (D2) (`inferred`) |
| B6.9 (PL L497) | port with changes | the driver's progress view is a named consumer (X1); not designed |

## 3. From the learning (record numbers each main choice rests on)

| Choice | Learning-record items | Resource rows |
|---|---|---|
| D1 verified events as per-day rates, quality weighted equal | H3, H5, H18, H19 | [1], [9], [5] |
| D2 best-8-of-20 baseline, accepted specific goals | H3, H6, H7, H13, H17 | [1], [2], [8], [7], [12] |
| D3 own-baseline improvement, shrinkage, mean − k·spread, minimum days | H16, H17, H18 | [6], [12], [9] |
| D4 opt-in weekly matched cohorts, tiers, soft quarterly season | H13, H14, H15 | [7], [4], [10] |
| D5 handles, percentile band, ±5, no bottom list, employer by consent | H7, H13, H21 | [7], [4], [5], [13] |
| D6 employer-funded goal / recognition / milestone; pending → payable | H2, H3, H4, H5, H7, H12, H20 | [1], [8], [7], [11] |
| D7 work-day streaks with freezes | H2, H14 | [1], [4], [13] |
| D8 eligibility, caps, screening, one identity, step-up, resets | H3, H15, H17, H18, H19, H20 | [1], [10], [12], [9], [5], [11] |
| D9 few informational, locally scheduled notifications | H7, H12, H14 | [8], [7], [4] |
| D10 on-phone scoring, minimal relay | (A7, X2; no learning item) | — |

Gaps in the learning that these choices carry (record "Gaps" and Top-up): anonymity theory (OR-1), Glicko-2 (OR-2), reward-fraud depth (OR-3; the top-up saw search snippets only: velocity caps, delayed referral pay, shared device fingerprints, verified ID), behavioural economics beyond CORE (OR-4), the reward-contingency taxonomy (OR-5), WHS Rule 6 and Appendix G (OR-6).

## 4. Proposals (X3: written, not applied)

- **PR-1 (learner P27):** ship the league in R1 only if the relay is cheap; the orchestrator decides. Reason: R1 as decided holds own-past progress, streaks, rewards and anti-fraud on the money, and puts the league later (inferred from A6's "opt-in" and the relay dependency); the product statement names "competition so they want to use it" (timeline L17 `verified`) and PL S11-11 set the league to R1 with leave to phase it (PL L365 `verified`).

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release (R1 / later) | Source (path:line) | Depends on (U-id or other Id) |
|---|---|---|---|---|
| RWD-01 | The weekly score is computed only from recorded, checked events (on-time attendance, trips with a trail, reconciled fuel and expense entries, flag-free days), each as a rate per scheduled work day, with the quality duties weighted equal to volume. | R1 | D1; H3, H5, H18, H19 (web); `archive\docs\scout\ems-feature-inventory.md:600`, `:669` (verified); `docs\research\market-landscape.md:433` (verified) | A5; P21-P23 event sources; P25 schedule |
| RWD-02 | Each driver's baseline equals the mean of the best 8 of the last 20 weekly scores and is marked provisional while fewer than 20 weeks exist. | R1 | D2; H17 (web); `docs\research\market-landscape.md:216` (verified); `archive\docs\scout\ems-feature-inventory.md:677` (verified, maturity badge) | RWD-01 |
| RWD-03 | A goal exists only when the employer has proposed a specific number and the driver has accepted it in the app, and the acceptance is stored with its time. | R1 | D2; H3 (web) | A5; RWD-02 |
| RWD-04 | The driver's progress data gives this week's gap to the baseline, progress toward each accepted goal and the current streak, from the first day. | R1 | D2, D7; `archive\docs\scout\ems-feature-inventory.md:669` ("visible from day one", verified) | RWD-02, RWD-03, RWD-05; X1 |
| RWD-05 | A streak counts consecutive scheduled work days meeting the day's minimum; off days, approved leave and holidays neither count nor break it, and a monthly freeze allowance is applied automatically. | R1 | D7; H2, H14, [13] (web) | P25 duty schedule |
| RWD-06 | Every earned goal, recognition or milestone reward is written as one pending ledger entry, becomes payable only after week close plus the flag-review window, and is cancelled (that goal only) by a flag confirmed in that window on its underlying events. | R1 | D6; H20 (web); `archive\docs\scout\ems-feature-inventory.md:570`, `:670` (verified) | A5, A8; P26 ledger |
| RWD-07 | The employer's reward budget, per-period cap and every reward rule are stored before the period starts and readable by the driver from that moment. | R1 | D6; H5 (web); `archive\docs\scout\ems-feature-inventory.md:676` (verified) | A5 |
| RWD-08 | Rewards are paid through the app's money flow, funded only from the employer's budget, and a payout or a change of payout details requires a risk-based step-up. | R1 | D6, D8; A5; H20 (web); `docs\research\market-landscape.md:239` (verified) | A5; P26; P07/P09 rail |
| RWD-09 | The notification set is the fixed list of §2.9, generated on the device from synced data as template keys with parameters, and no template shames or names another driver. | R1 | D9; H7, H12, H14 (web); `archive\docs\scout\ems-feature-inventory.md:673` (verified) | A1, A7 |
| RWD-10 | An employer's queries return only their own driver's progress and rewards, and the league tier only while the driver's share consent is on. | R1 | D5; A6; `docs\research\market-landscape.md:229` (verified) | A6 |
| RWD-11 | The league is opt-in per driver, off by default, leavable at any time; it uses a per-season generated handle and weekly matched cohorts of about 20-30 with tiers, one-step promotion, a demotion zone and a base-tier floor. | later | D4, D5; H13, H14 (web); `archive\docs\scout\ems-feature-inventory.md:601`, `:678` (verified); `docs\research\market-landscape.md:428` (verified) | A6; RWD-17; PR-1 |
| RWD-12 | The league value is improvement over own baseline plus reliability, shrunk toward neutral by weeks of data and ranked by mean − k·spread; a driver below the minimum scheduled days in a week is unranked that week. | later | D3; H16, H17, H18 (web); `docs\research\market-landscape.md:429` (verified) | RWD-02 |
| RWD-13 | The league display data holds the driver's percentile band, tier, the five handles above and below with positions and the gap to the next place, and never handle scores or the bottom of the cohort. | later | D5; H13 (web) | RWD-11; X1 |
| RWD-14 | A week-to-week rise above the soft step counts at half, no rise exceeds the hard step, and an exceptional jump is held "under review" instead of ranked. | later | D8; H17 (web) | RWD-12 |
| RWD-15 | Event-stream screening (impossible speeds, duplicate trips, clock or GPS anomalies) removes the week from the league but not from the record, tells the driver why with the evidence, and repeated hits withdraw league participation for a period. | later | D8; H19 (web); A8; `archive\docs\scout\ems-feature-inventory.md:602` (verified) | P22 integrity |
| RWD-16 | Each quarter the visible tiers reset softly while the hidden rating continues. | later | D4; H15 (web) | RWD-11 |
| RWD-17 | Once a week a phone sends the relay only its handle, league value and eligibility flag; the relay returns the cohort's handle-value list and stores no personal data. | later | D10; A7; `docs\product\EMS-PORT-LEDGER.md:611` (verified) | A7; P07/P09 |
| RWD-18 | Reward records are kept 2 years, locally first. | R1 | D6; A10 (`docs\plan\product-timeline.md:86`, verified) | A10 |
| RWD-19 | Every rule that affects the driver's score, rewards and eligibility is readable by the driver. | R1 | D1, D6, D8; H5 (web); `archive\docs\scout\ems-feature-inventory.md:676` (verified) | — |
| RWD-20 | The driver sees what they did, earned and are owed each day without asking: gross accrued and net balance shown apart, daily figures stored (not recomputed), the day boundary following the shift in local time, and silence on zero-activity days. | R1 | ledger verdict, not a P27 decision: `docs\product\EMS-PORT-LEDGER.md:46` RK-02, `:407` B1.3 (port as is, R1, P27) (verified); `archive\docs\scout\ems-feature-inventory.md:671` (verified) | A5; P26 pay ledger |
| RWD-21 | A goal reward counts clean scheduled days, not raw ones; its progress is derived from the recorded events and visible from day one; a pure module with an injected clock emits a reward proposal and only the employer's approval writes the money; a flag is never a debit of paid money. | R1 | ledger verdict, not a P27 decision: `docs\product\EMS-PORT-LEDGER.md:405` B1.1 (port with changes, R1, P27: "the employer approves, never an automatic payout") (verified); `archive\docs\scout\ems-feature-inventory.md:669` (verified) | A5; RWD-03, RWD-06 |
| RWD-22 | Goal and bonus thresholds are set so they are reachable in about 3-5 weeks, sanity-checked against the driver's recorded data. | R1 | ledger verdict, not a P27 decision: `docs\product\EMS-PORT-LEDGER.md:412` B1.8 (port as is, R1, P27) (verified); `archive\docs\scout\ems-feature-inventory.md:676` (verified) | RWD-02, RWD-03 |
| RWD-23 | A threshold reward's window is rolling and resets on award, not monthly. | later (needs a decision: P08 or the user) | `docs\product\EMS-PORT-LEDGER.md:405` B1.1 (verified); conflicts with D6's per-period cap and rules "visible ... before the period starts" | AD-05 |
| RWD-24 | The driver gets a push only on an increase of the day's gross figure. | later (needs a decision: P08 or the user) | `docs\product\EMS-PORT-LEDGER.md:407` B1.3 (verified); a daily earnings push is not in D9's fixed set, which rejects high-frequency nudges | AD-10 |

Release split (learner, `inferred`): R1 = own-past progress, streaks, rewards and anti-fraud on the money; later = the league (from A6's "opt-in" and the relay dependency). PL S11-11 set the league to R1 with leave to phase it (PL L365); PR-1 asks the orchestrator.

## Appendix B. Data

| Entity | Fields | Created by | Seen by (driver / employer / product server / nobody) | Retention suggested |
|---|---|---|---|---|
| Weekly score | driver, week, per-input rates, score, eligible flag, screening hits | driver's phone (from recorded events) | driver; employer (own driver) | 2 years with attendance (A10, `inferred` link) |
| Baseline | driver, week, best-8-of-20 value, provisional flag | driver's phone | driver; employer (own driver) | as weekly score |
| Goal | id, household, driver, metric, target, period, proposed-at, accepted-at | employer proposes; driver accepts | driver; employer | 2 years (reward record, A10) |
| Streak | driver, current length, freezes used this month, milestones reached | driver's phone | driver; employer (own driver) | as weekly score |
| Reward rule | id, kind (goal / recognition / milestone bonus), amount, conditions, period, published-at | employer | driver; employer | 2 years (A10) |
| Reward budget | household, period, budget, per-period cap | employer | employer; driver (rules) | 2 years (A10) |
| Reward entry | id, rule, driver, amount, state (pending / payable / paid / cancelled), hold-ends-at, cancel reason and flag ref | phone (earn); employer (recognition); ledger (pay) | driver; employer | 2 years (A10); paid money per P26 |
| Share consent | driver, tier-sharing on/off, changed-at | driver | driver; employer (effect only) | while the account exists (`inferred`) |
| League identity | handle, season, account ref, opted-in flag | driver's phone | driver; product server sees handle only | season (handle re-drawn) |
| League submission | handle, week, league value, eligibility flag | driver's phone | product server (relay) | open: "keeps no personal data" (D10); AD-11 |
| Cohort list | cohort id, week, handle-value pairs | relay | driver's phone (displays positions only) | the week (`inferred`) |
| Hidden rating / tier | handle or account, mean, spread, tier, season | driver's phone (state file D3/D4 do not say where the hidden rating lives) | driver (tier); nobody (rating) | open: AD-12 |
| Notification | template key, parameters, scheduled-at | driver's or employer's phone | recipient | short (`inferred`) |

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Notifications (§2.9) | local scheduling on the phone from synced data; league results at the next sync | push service (Google's) | without (D9, A7) |
| Cohort assembly (§2.10) | own small league relay receiving handle, value, eligibility | hosted leaderboard or game-services backend | own relay; its form is P07/P09's (D10, A7) |
| Scoring, baseline, streaks, ranking within a cohort | on the phone | server-side scoring | on the phone (D10, X2) |
| Reward payout (§2.6) | the app's ledger; the payment rail chosen by P07/P09 | payment provider | the one outside connection A5 implies (A7 reading, timeline L83) |
| Step-up on payout and payout-detail change (D8.6) | on-device credential (PIN or device biometric) | third-party identity or risk service | not decided by D1-D10; AD-13 |
| Trustworthy event inputs (D8.1, D8.4) | on-device checks and P22's integrity design | device-attestation service (Play Integrity) | skip if possible (A7); P22's call |
| Clock for weeks, holds and streaks | device clock checked against the sync's time | network time service | not decided; clock tampering is OR-8 |

## Appendix D. Assumptions and open risks

**Assumptions** (points the answers and D1-D10 leave open):

- AD-01. Assumes the "flag-review window" in the hold is the window P25/P26 set for confirming flags; if not: the hold length (OR-3) needs its own number and RWD-06 a stated duration.
- AD-02. Assumes payable rewards are paid when the employer acts on the "reward due for approval or payout" notice (D9 wording; PL B1.1 "the employer approves, never an automatic payout", PL L405 `verified`); if not: payable rewards would pay automatically and the PL B1.1 note is contradicted.
- AD-03. Assumes checklist / SOP completion is not a D1 input because D1 names only the four listed events; if not: a fifth rate is added (EI L600, ML L433 `verified` name it).
- AD-04. Assumes driving-behaviour scoring (PL S11-12, B1.16, later) is outside this paper's decisions; if not: a later requirement with duty-bounded sampling and explicit consent is needed (EI L684 `verified`).
- AD-05. **Needs a decision: P08 or the user.** B1.1's "rolling and resets on award, not monthly, because a calendar window creates cliffs" (EI L669, PL L405 `verified`) conflicts with D6's periods (per-period cap; rules visible before the period starts), so it is RWD-23 (later). Assumes period-based goals in R1; if the rolling window is chosen: goal windows become rolling and the per-period cap needs a rolling form.
- AD-06. Settled by the ledger's verdict (B1.8, PL L412, port as is, R1): RWD-22. Assumes D2's "stretching" goal and B1.8's "reachable in about 3-5 weeks" agree; if not: P08 or the user decides which wins.
- AD-07. **Needs the user's word.** The warning notices "streak at risk" (one reminder late in a scheduled day) and "promotion-zone notice on the last day" (D9) are removed from R1 (review P12, B-RWD-1): EMS rule 10 says "never a warning" (EI L433 `verified`), PL S7-10 overrides it only for peer comparison and deductions (PL L264 `verified`), and B1.3 says "push only on an increase" (PL L407 `verified`). If the user allows them: they come back as an X3 change to S7-10, the promotion-zone notice with the league (later).
- AD-08. Assumes one acceptance tap per goal is not "an extra tap to earn a reward" (EI L680 `verified`); if it is: acceptance must ride an existing step.
- AD-09. Assumes the cohort's handle-value list sent to phones satisfies the k-anonymity rule; EMS's rule is "External sharing is aggregates only, with k ≥ 20" (EI L715 `verified`) and PL C-01 names k-anonymity from B3.11 (PL L606); per-handle values are pseudonymous individual values, not aggregates; if the rule binds: the relay returns positions and gaps only, or cohorts carry k ≥ 20.
- AD-10. Daily earnings feedback (PL RK-02, B1.3, R1, owner P27; EI L671 `verified`) is carried from the ledger's verdict as RWD-20 (R1), its figures coming from P26's pay ledger. Its "push only on an increase" daily push is RWD-24 (later): **needs a decision: P08 or the user**, because D9's fixed set has no daily earnings notice. If it is allowed: D9's set gains a daily gain-only notice.
- AD-11. Assumes the relay drops each submission after the cohort week; if not: retention of handle-value pairs needs a number and P28's review.
- AD-12. Assumes the hidden rating lives on the phone with the rest of D10; if it lives on the relay: the relay holds a per-handle history across weeks, against "keeps no personal data".
- AD-13. Assumes step-up uses an on-device credential; if not: an outside service conflicts with A7.
- AD-14. Assumes enough drivers opt in for cohorts of 20-30 (ML Q6, L459 `verified`); if not: OR-11's merge rule decides.
- AD-15. Assumes rewards in Pakistani rupees within the employer's budget; parameters k, freeze days, milestone lengths, soft and hard steps, minimum ranked days and cohort size are set at build time; if any is fixed by the user: it replaces the build default.

**Open risks** (from the decision record, unchanged; certainty given where legal):

- OR-1 Anonymity theory unread: re-identification by small cohorts, rare activity patterns or screenshots unassessed (ICO guidance refused).
- OR-2 Glicko-2 unread: the uncertainty ranking rests on TrueSkill [9] only; k and the spread update open.
- OR-3 Reward-fraud depth unread: collusion, holds, velocity limits, separation of duties from snippets and two vendor pieces [11]; hold length and caps are design guesses.
- OR-4 Behavioural economics beyond CORE unread (loss aversion, present bias, commitment devices, lotteries); D6's lottery rejection rests on H2, H12 and legal caution.
- OR-5 Reward-contingency taxonomy and competition's effect on intrinsic motivation unread; the league's effect on opted-in drivers is unknown.
- OR-6 WHS Rule 6 and Appendix G, Baseball-Reference and Statcast unread; normalisation rests on [6] and [12] Rule 5.
- OR-7 Duolingo, Strava and vendor figures are self-reported ([4], [5], [11]); ML L225 likewise marks vendor results as not independent (via the domain map).
- OR-8 **Drivers' phones (device evidence needed; a field-test risk, not a conclusion):** local notification delivery when the app is killed, battery cost, clock tampering, GPS quality.
- OR-9 **Legal (uncertain, unread):** whether rewards are wages for tax and labour law in Pakistan; whether streaks and goals create working-time obligations ([13] is US law only); gambling law if any chance element is added; interaction of A8 deductions with pending rewards; EMS's note that "wage deductions are legally constrained in Sindh" (EI L679 `verified`). Certainty: low; no Pakistani source read.
- OR-10 Employer behaviour: punitive or impossible goals ([1]); acceptance and caps mitigate, do not prevent.
- OR-11 Cohort supply: with few opted-in drivers early, cohorts may not fill; minimum size and merge rule open.
- OR-12 Tracing: the learner read no EMS or market line; the successor traced the decisions here (§2, Appendix A) and changed none; conflicts found are AD-02 to AD-10.
- OR-13 No cultural learning: Pakistan-specific attitudes to ranking, rewards and employer-driver relations not studied.
- OR-14 EMS backlash evidence: "documented backlash" to points and badges (EI L678 `verified`) and "engagement fades after novelty" (ML L235 `verified`); the effect of this design on drivers is unmeasured until the field test.

## Journal (decisions / ruled out / corrections)

- 2026-12-05, successor: decisions D1-D10 taken from `archive\.harness\P27-STATE.md` unchanged; RWD-01 to RWD-19 kept with their ids and releases.
- Source tracing done this run: EI L60-62, L66, L433, L476, L557-558, L570-571, L600-602, L608, L665, L669-682, L684, L715-716, L761, L776; ML L72, L215-216, L228-229, L235-236, L239-240, L243-244, L384-386, L397, L422, L428-429, L433, L436, L458-459, L462; PL rows owned by P27 and conflicts C-01 to C-09; EMS-GAP-SCAN.md (only G-52 touches rewards, owner P26).
- Ruled out: none added; the learner's rejections stand.
- Corrections: none to decisions. Tensions with source rules recorded as AD-02 to AD-10 for the orchestrator.
- 2026-12-05, repair round (orchestrator message; review `archive\docs\product\reviews\P12-design-review-all.md` B-RWD-1, B-RWD-2): D9's "streak at risk" and "promotion-zone" notices removed from R1 (§2.9, AD-07, needs the user's word). RK-02/B1.3, B1.1 and B1.8 carried as R1 requirements RWD-20 to RWD-22 from the ledger's verdicts. B1.1's rolling window (RWD-23) and B1.3's daily push (RWD-24) moved to later because they conflict with D6 and D9: "needs a decision: P08 or the user" (AD-05, AD-10). Nothing else changed.

DONE 2026-12-05 16:57:38 +05:00

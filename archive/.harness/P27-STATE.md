Session be156b71, kind analyse

# P27 rewards-competition: decision record (step 2, short form)

Read for this record: `docs\plan\briefs\P27-step2.md` §1-§2 and `docs\plan\product-timeline.md` §3.0 (L67-93) only, as the orchestrator's message set. No EMS map or source line was read, so nothing here is yet traced to an EMS or market line. The successor does that tracing and changes no decision. Citations: `A#`/`X#` = user answers (timeline L77-93); `H#` = "What I now hold" item # in `docs\learning\P27-learning-record.md`; `[#]` = that record's resource row #.

## Decisions

**D1. What is scored: verified work events only, as rates, with every major duty in.**
- Choice: the score is built only from events the app already records and checks:
  - on-time attendance against the employer's schedule;
  - trips completed with a location trail;
  - fuel and expense entries that reconcile;
  - days with no confirmed flag.
- Each event is a rate per scheduled work day, never a raw count.
- Quality duties (reconciled fuel, no confirmed flags) weigh as much as volume.
- Rejected:
  - raw counts (more trips, more km), which reward padding and quantity over quality (H3);
  - employer star ratings, which are subjective and fail procedural justice (H5);
  - driver self-reports, which are gameable (H18, H19).
- Reason:
  - Goals on one visible measure drive out the others (H3).
  - Rule-based, verifiable inputs read as fair (H5).
  - Rating systems keep out individual statistics that can be gamed (H18).
  - Strava admits only eligible, machine-checked data (H19).

**D2. The main frame is own-past progress (A6), computed like a handicap.**
- Choice: each driver has a personal baseline, the average of the best 8 of the last 20 weekly scores. Before 20 weeks it uses the weeks there are, marked provisional.
- Progress is shown as the gap between this week and the baseline, plus a personal goal.
- A goal is specific and stretching, proposed by the employer and accepted by the driver in the app (acceptance recorded).
- Rejected:
  - "do your best" with no number (H3);
  - goals imposed without acceptance (H3);
  - comparison with other drivers as the main view, which A6 rules out and H13 shows discourages most people.
- Reason:
  - Specific, difficult, accepted goals with feedback perform best (H3).
  - Competence feedback that is informational, not controlling, keeps intrinsic motivation (H6, H7).
  - Best 8 of 20 is a proven, robust ability estimate (H17).
  - A "beat your own best" goal is the practitioner remedy for losing ranks (H13).

**D3. Comparing drivers across households: normalise first, then rank by a conservative estimate.**
- Choice: the league never compares raw scores. Each driver's weekly league value has three parts:
  1. Improvement over their own baseline (D2), plus reliability. This is the part that cancels household conditions (route, traffic, schedule load), as a handicap cancels course difficulty (H16, H17).
  2. Shrinkage toward neutral when the driver has few weeks, with weights rising with weeks of data (0.6 → 0.9 pattern, H16).
  3. An uncertainty penalty: rank by mean − k·spread. A new driver therefore cannot top a cohort on two lucky weeks (H18).
- A driver needs a minimum number of scheduled work days in the week to be ranked; below it they are "unranked this week". This mirrors the WHS rule of at least 8 scores before conditions are judged (H17).
- Rejected:
  - raw cross-household ranking, which is unfair because conditions differ (H16);
  - per-household condition factors, which are too little data per household and would need server-side modelling against A7.
- Reason: H16, H17, H18. A single condition scalar fails when conditions interact with the person (H16). Measuring each driver against their own baseline avoids that.

**D4. League shape: opt-in, anonymous, weekly cohorts, tiers, soft quarterly season.**
- Choice:
  - Opt-in per driver (A6), off by default, and leaving is possible at any time.
  - Weekly cohorts of about 20-30 drivers matched on similar activity level, each with a weekly close.
  - Tiers with one-step promotion, a small demotion zone, and no demotion below the base tier.
  - No skipping tiers.
  - A quarterly season with a soft reset of visible tiers; the hidden rating carries on.
  - No placement series and no "promotion series" gate.
- Rejected:
  - any global or public ranking (A6);
  - friend boards (drivers in other households are strangers);
  - permanent boards, which shut out newcomers (H13);
  - hard resets, which bring volatility and fatigue (H15);
  - promotion series, which stall climbs (H15);
  - two resets a year, which brought "ranked fatigue" (H15).
- Reason: weekly small matched cohorts keep a win in reach and reward consistency (H14). Keeping visible rank separate from the hidden rating lets resets happen without harming fairness (H15).

**D5. Anonymity and what each party sees.**
- Choice:
  - In the league a driver has a generated handle: no name, no employer, no photo, no location finer than the country. The handle is re-drawn each season.
  - A driver sees their own percentile band, their tier, and the five handles above and below them.
  - Handle scores are never shown; only positions and the gap to the next place.
  - The bottom of the cohort is never listed.
  - Employers never see other households' drivers (A6).
  - An employer sees their own driver's own-past progress and rewards. They see the driver's league tier only if the driver chooses to share it.
- Rejected:
  - names on boards, because of the exposure of the lowest performer and screenshots (H21, [13]);
  - the employer seeing the league by default, which is controlling and risks discipline by rank (H7, H21);
  - showing raw ranks or full lists (H13).
- Reason: H13 (percentile and nearby band), H21, [13], A6.
- Open: no re-identification theory was read (risk OR-1).

**D6. Rewards: employer-funded, rules published in advance, paid through the app's ledger after a hold.**
- Choice: three kinds, all funded by the employer (A5), never by the builders.
  - **Goal rewards:** an amount the employer sets for reaching an accepted goal (D2), announced in advance. Money tied to goal attainment raises commitment (H3, H4).
  - **Recognition rewards:** an amount the employer sends at will with a reason. Unexpected rewards do not undermine intrinsic motivation (H7).
  - **Streak milestones and tier titles:** non-monetary by default. An employer may attach their own bonus to their own driver's milestone or tier. Money never pools across households.
- Every earned reward first enters the ledger as **pending**. It becomes payable at the end of a hold window (week close plus the flag-review window). A flag confirmed in that window on the events behind the reward cancels the pending reward for that goal only.
- The employer sets a budget and a per-period cap.
- The rules of every reward are visible to the driver before the period starts.
- Rejected:
  - lotteries or random-chance cash prizes. They are variable-ratio "black hat" and the gambling-law risk is unread (H2, H12);
  - cross-household cash prize pools (A5 funding rule; collusion risk, D8);
  - builder-funded prizes (A5);
  - rewards paid instantly, because earn-then-reverse fraud exploits instant payout (H20).
- Reason: H3, H4, H5, H7, H12, H20, A5, A10 (reward records kept 2 years).

**D7. Streaks count scheduled work days and have slack.**
- Choice:
  - A streak counts consecutive scheduled work days that meet the day's minimum (on-time and checked in).
  - Off days, approved leave and holidays neither count nor break it.
  - Each driver gets a small number of automatic "freeze" days per month.
  - Milestones at set lengths.
- Rejected:
  - calendar-day streaks, which push work on off days and raise an unpaid-work and legal risk ([13]);
  - streaks with no slack, because losing a long streak demotivates (H14).
- Reason: H2, H14, [13].

**D8. Anti-gaming and fraud resistance.**
- Choice:
  1. League and streak inputs come only from device-recorded, machine-checked events (D1). Employer confirmations do not raise league scores. This closes employer-driver collusion to inflate a league place.
  2. Eligibility rules are written in advance, with a list of what makes a week ineligible.
  3. Week-to-week jumps are bounded, after the WHS soft and hard caps (H17):
     - a rise above a set step counts at half;
     - a hard step is the maximum;
     - an exceptional jump is held as "under review" rather than ranked.
  4. Screening on the event stream (impossible speeds, duplicate trips, clock or GPS anomalies). A hit removes the week from the league, not from the driver's record. The driver is told why (H19, A8 style of evidence).
  5. One league identity per verified driver account. A new account inherits nothing and starts provisional (D3 uncertainty), which blunts multi-accounting.
  6. Pending-then-payable money (D6). Risk-based step-up on payout and on changing payout details (H20).
  7. Penalties after H17 and H19: removal from that week; repeated cases withdraw league participation for a period; the driver is notified with the evidence.
  8. Each quarterly reset re-sorts the board and clears inflated places (H15).
- Rejected:
  - user-to-user flagging across households, because anonymity means no peer can judge and it invites abuse (H19);
  - deleting records as a penalty, because the record must stay for pay and audit (A10).
- Reason: H3, H15, H17, H18, H19, H20, A8.

**D9. Notifications: informational, few, generated on the phone.**
- Choice: a small fixed set.
  - Driver: weekly result; goal reached; reward pending, then paid; streak at risk (one reminder late in a scheduled day); promotion-zone notice on the last day.
  - Employer: a weekly summary of their own driver; reward due for approval or payout.
- Wording reports progress; it never shames ("Handle X took your spot" is rejected).
- Notifications are scheduled locally on the device from data already synced, so no push service is needed for them (A7). League results arrive at the next sync.
- Rejected: high-frequency nudges and loss-framed alerts. Protecting the channel (H14) and white-hat over black-hat (H12) argue against them, and controlling feedback lowers intrinsic motivation (H7).
- Reason: H7, H12, H14, A7, X2.

**D10. Where the league runs (A7: data on phones, no big servers).**
- Choice: everything except cohort assembly runs on the phone:
  - scores, baseline, streaks, rewards ledger entries, notifications;
  - ranking within a cohort, once the cohort's values are downloaded.
- Once a week a phone uploads only its handle, its league value and its eligibility flag to a small league relay. The relay forms cohorts, returns the cohort's handle-value list and keeps no personal data.
- Rejected: server-side scoring (A7, X2); peer-to-peer cohort building (cannot match strangers without a meeting point).
- Reason: A7, X2. The relay's form is the architects' choice (P07 and P09); this record fixes only what crosses it.

## Requirements in outline (RWD-)

- RWD-01 (R1) Score from verified work events only, as per-scheduled-day rates, quality duties included. D1
- RWD-02 (R1) Personal baseline = best 8 of last 20 weekly scores; provisional below 20. D2
- RWD-03 (R1) Employer-proposed, driver-accepted specific goals with recorded acceptance. D2
- RWD-04 (R1) Own-past progress view data: gap to baseline, goal progress, streak. D2, D7
- RWD-05 (R1) Streaks on scheduled work days, leave-neutral, monthly freeze allowance. D7
- RWD-06 (R1) Rewards ledger entries: goal, recognition, milestone; pending → payable after hold; cancellable by a confirmed flag on the underlying events. D6
- RWD-07 (R1) Employer reward budget, per-period cap, rules published to the driver before the period. D6
- RWD-08 (R1) Reward payout through the app's money flow (A5), with step-up on payout and payout-detail change. D6, D8
- RWD-09 (R1) Local notification set and wording rules (no shaming, no loss framing). D9
- RWD-10 (R1) Employer view: own driver only; league tier only with the driver's consent. D5
- RWD-11 (later) Opt-in anonymous league: generated handle per season, weekly matched cohorts of 20-30, tiers, one-step promotion, base-tier floor. D4, D5
- RWD-12 (later) League value = improvement plus reliability, shrinkage by weeks of data, ranked by mean − k·spread, minimum days to be ranked. D3
- RWD-13 (later) Display: percentile band, ±5 handles, gaps only, no bottom list. D5
- RWD-14 (later) Week-to-week soft and hard caps; exceptional jumps held for review. D8
- RWD-15 (later) Event-stream anomaly screening; week removal with evidence to the driver; repeat → temporary league withdrawal. D8
- RWD-16 (later) Quarterly season, soft visible reset, hidden rating continues. D4
- RWD-17 (later) League relay: weekly upload of handle, value and eligibility only; returns the cohort list; holds no personal data. D10
- RWD-18 (R1) Reward records kept 2 years, locally first (A10). D6
- RWD-19 (R1) The driver can see every rule that affects their score, rewards and eligibility. D1, D6, D8

Release split: R1 = own-past progress, streaks, rewards and anti-fraud on the money; later = the league. This is inferred from A6's "opt-in" and the relay dependency. **Proposal (X3):** ship the league in R1 only if the relay is cheap; the orchestrator decides.

## Open risks

- **OR-1 Anonymity theory unread.** Re-identification by small cohorts, rare activity patterns or screenshots is unassessed. The ICO guidance was refused (record Gaps).
- **OR-2 Glicko-2 unread** (top-up skipped: window line). The uncertainty-ranking design rests on TrueSkill [9] only. The choice of k and the spread update are open.
- **OR-3 Reward-fraud depth unread** (top-up skipped). Collusion, holds, velocity limits and separation of duties come from snippets and two short vendor pieces [11]. The hold length and caps are design guesses until studied.
- **OR-4 Behavioural economics beyond CORE unread.** Loss aversion, present bias, commitment devices and lottery incentives are not studied. D6's rejection of lotteries rests on H2 and H12 and on legal caution.
- **OR-5 Reward-contingency taxonomy and the effect of competition on intrinsic motivation unread.** The league's effect on the motivation of drivers who opt in is unknown.
- **OR-6 Handicap Rule 6 and Appendix G unread;** Baseball-Reference and Statcast unread. Normalisation rests on [6] and [12] Rule 5.
- **OR-7 Self-reported figures.** Duolingo, Strava and vendor numbers are company claims ([4], [5], [11]).
- **OR-8 Drivers' phones.** Every claim about behaviour on drivers' phones is a field-test risk, not a conclusion: local notification delivery when the app is killed, battery cost, clock tampering, GPS quality.
- **OR-9 Legal (uncertain, unread).** Whether rewards are wages for tax and labour law in Pakistan. Whether streaks and goals create working-time obligations ([13] is US law only). Gambling law if any chance element is added. Interaction of A8 deductions with pending rewards.
- **OR-10 Employer behaviour.** An employer may set punitive or impossible goals ([1] goal-setting misuse). Acceptance (D2) and caps mitigate this but do not prevent it.
- **OR-11 Cohort supply.** With few opted-in drivers early, cohorts of 20-30 may not fill. The minimum cohort size and merge rule are open.
- **OR-12 Not traced to EMS.** This record did not read the EMS inventory, the market landscape or the P-decisions tagged L07. A conflict there is the successor's to report, not to resolve by changing a decision here.
- **OR-13 No cultural learning.** Pakistan-specific attitudes to public ranking, rewards and employer–driver relations were not studied.

## Next step

A successor writes `docs\product\design\REWARDS.md` from this file and changes no decision.

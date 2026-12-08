# My Driver showcase: storyboard

Session P46 (kind build, Sonnet). Deliverables: this file and `prototype\showcase\index.html`. Date: 2026-12-08. **Second build (same day, on the user's words "the animation isn't showing the driver incentives like the leaderboard and all of the other stuff"):** seven scenes added (9, 11, 14, 15, 17, 18, 19), all twelve existing scenes shortened (none dropped); the coverage table is in section 5.

A short silent animation of the driver's phone and the owner's phone side by side, for the user to talk over while screen-recording. The picture shows what happens; the user's voice explains the mechanics. Total **4 min 52 s** of scenes (19 scenes), plus a 3 s hold at the end.

## 1. Blueprint

**There is no EMS blueprint.** The EMS animation was looked for in `EMS_workshop1` (documents, program pages, evidence, branches, worktrees, git history) and not found; the user ruled "build without it". The technique is therefore this session's own, kept as simple as the job needs:

- **One page, one clock.** `index.html` plus plain CSS and JavaScript, no install, no network, no build step. A single time value `t` drives everything (screens, taps, travelling dots, counters), so pause, speed, jump and recording are exact.
- **Scenes are a data list** (`js\scenes.js`): order, length, caption, the quiet stretch and a timed cue list per scene. A scene is cut, reordered or retimed by editing that list, not the player (`js\player.js`).
- **Screens are a separate library** (`js\screens.js`): each function draws one phone screen. The owner screens follow `docs\design\UI-PLAN.md` (the four tabs and the five states of Home) in the look of `prototype\owner-ui\css\tokens.css` (copied byte for byte into `prototype\showcase\css\tokens.css`).
- **A 1920×1080 stage** scaled to the window; two phones; a centre column with the clock and a "travelling dot" that shows cause and effect between the phones.
- **Controls** (play/pause, restart, scene jump, speed, hide) float over the stage and can be hidden for recording.

### Illustrative parts (to say when presenting)

- The **driver screens are a sketch**: the driver side is not designed yet. They are drawn simply, in the same look, from `docs\learning\P42-ui-learning-record.md` §2 (DR-01 to DR-34). The stage carries a small "sketch" tag on the driver and a footnote.
- The **owner screens are simplified** versions of the real pages (UI-PLAN B2), at most four things each; they are not the clickable prototype itself.
- **Names, places and money are stand-ins** (a Lahore household; driver "Imran"; Rs 55,000 base; a Rs 800 deduction; 28.4 L at Rs 290).
- The scenario is imagined from `docs\design\scenarios\P44-driver-scenarios.md` situations (first day, an ordinary day, an errand, a fuel fill, being found, a late start, payday); it is not a record of any real household.

## 2. Storyboard

Driver phone on the left, owner phone on the right. "Beam" = the dot that travels between the phones when one side's act reaches the other. "Quiet" = the stretch with nothing moving, for the voice. On-screen words: a short caption under the stage, the scene name top left, the day and time in the middle. Nothing else is explained in text.

| # | Title | Seconds | Starts at |
|---|---|---|---|
| 1 | Sign up | 10 | 0:00 |
| 2 | Invite code | 12 | 0:10 |
| 3 | Profile and approval | 14 | 0:22 |
| 4 | Setup finishes | 12 | 0:36 |
| 5 | Duty on | 10 | 0:48 |
| 6 | On the road | 16 | 0:58 |
| 7 | Errand | 16 | 1:14 |
| 8 | Fuel fill | 10 | 1:30 |
| 9 | Checklist and leave (new) | 20 | 1:40 |
| 10 | Find my driver | 10 | 2:00 |
| 11 | Traffic and emergency (new) | 14 | 2:10 |
| 12 | End of day | 8 | 2:24 |
| 13 | A late start, flagged | 24 | 2:32 |
| 14 | Advance and expense (new) | 16 | 2:56 |
| 15 | Face check and driving (new) | 16 | 3:12 |
| 16 | Payday | 30 | 3:28 |
| 17 | A goal and my progress (new, incentive) | 18 | 3:58 |
| 18 | A reward is earned (new, incentive) | 20 | 4:16 |
| 19 | The weekly league (new, incentive, **next release**) | 16 | 4:36 |
| | **Total** | **292** (4:52) | |

(Sum: 10+12+14+12+10+16+16+10+20+10+14+8+24+16+16+30+18+20+16 = 292 s; the page adds a 3 s hold.)

**What was shortened (scenes 1-8, 10, 12, 13, 16: all twelve existing scenes) and the cost.** Their cues were squeezed in proportion (the scene's `pace` in `scenes.js`): 1: 14→10, 2: 16→12, 3: 18→14, 4: 16→12, 5: 14→10, 6: 20→16, 7: 20→16, 8: 14→10, 10: 12→10, 12: 10→8, 13: 28→24, 16: 34→30 (−44 s in all). Their quiet stretches shrank with them (the figures below); where the voice needs more room, press Space (pause) or slow to 0.5×. No existing scene or step was dropped.

### 1. Sign up (10 s). Caption: "Both sign up". Day 1, 08:00
- **Driver:** picks "Driver", creates a passkey (green "Passkey saved").
- **Owner:** picks "Owner", creates a passkey; then Home opens as the setup chain.
- **Cause and effect:** none yet; two people start in parallel.
- **Quiet:** 6.8 s to 10 s.
- **For the user to explain:** one app with two roles; the passkey is the login; nothing is shared until the invite.

### 2. Invite code (12 s). Caption: "The owner invites the driver". Day 1, 08:05
- **Owner:** Home shows only the next steps of the chain; taps "Show the invite code"; a 4-digit code with a ten-minute countdown ticking, and a QR.
- **Driver:** "Join a household"; the four digits are typed in one by one, then Join; the profile screen opens.
- **Cause and effect:** a dashed amber dot goes from the owner to the driver ("in person": the code is shown face to face, never sent). After Join, the owner gets a banner "Imran joined" and the chain advances to "Driver's profile: waiting".
- **Quiet:** 6.8 s to 12 s.
- **For the user to explain:** why in person; single-use, 10 minutes; the chain idea (only the next steps, finished ones leave the page; UI-PLAN A3.5).

### 3. Profile and approval (14 s). Caption: "The owner approves the profile". Day 1, 08:15
- **Driver:** photos tick one by one (NIC front/back, licence, selfie, photo), fields fill in, "Send to owner", then "Waiting for the owner".
- **Owner:** banner "Profile to decide"; the next chain step lights up; one decision page (five thumbnails, a "signed by the phone" mark, Accept / Decline); Accept.
- **Cause and effect:** driver sends, a dot travels right and the owner is notified; owner accepts, a dot travels left and the driver screen turns to a green "Accepted".
- **Quiet:** 10.9 s to 14 s.
- **For the user to explain:** duty cannot start before the owner accepts; what the owner sees as evidence; the owner decides, the app does not.

### 4. Setup finishes (12 s). Caption: "Setup, on both phones". Day 1, 08:30
- **Driver:** a notice before each permission (notifications, location, keep running), Allow each time; then three consent switches and the monitoring contract; Accept.
- **Owner:** the chain moves by itself through places, shifts, vehicle, pay settings; the progress bar fills ("k of 9"); the contract step waits on the driver and clears when the driver accepts; ends on "Setup complete".
- **Cause and effect:** the driver's final Accept (dot to the right) clears the owner's last waiting step.
- **Quiet:** 9 s to 12 s.
- **For the user to explain:** one gate per page; setup runs in parallel on both sides; why consent is per purpose.

### 5. Duty on (10 s). Caption: "The driver starts duty". Day 2 Monday, 08:00
- **Driver:** big "Start duty" button; tap; it turns green "On duty" and an ongoing notice appears.
- **Owner:** Home (an ordinary day): Today line "Not started" changes to "On duty · at Home" with "Present" and "Synced just now"; then a tap on Today opens the day timeline with the first row.
- **Cause and effect:** driver's tap, dot to the right, the owner's Today line changes (it flashes once).
- **Quiet:** 5 s to 10 s.
- **For the user to explain:** duty starts and stops only by the driver's tap; Today is one fused status (duty, place, verdict, freshness); the other cards on Home (Needs you, Driver, Money).

### 6. On the road (16 s). Caption: "A trip, seen live". Day 2, 08:35
- **Driver:** a prompt "Leaving Home: start a trip?" is tapped; a map shows the route with the dot moving from Home to School; at the end "Arrived · School, 6.4 km · 22 min".
- **Owner:** Today becomes "On duty · moving"; tap opens the live map with the same dot moving at the same moment; afterwards the day timeline shows the trip row.
- **Cause and effect:** location samples travel as small dots; the owner's dot is the driver's dot.
- **Quiet:** 10.8 s to 16 s.
- **For the user to explain:** prompts, not tracking everything; the owner sees live position only while on duty; stale or offline shows neutral, never a guess.

### 7. Errand (16 s). Caption: "The owner sends an errand". Day 2, 11:00
- **Owner:** Driver card, "Send errand"; picks Pharmacy, 11:30; Send; then a timeline that fills: Requested, Accepted, On the way, At the pharmacy, Done.
- **Driver:** banner "New errand"; a screen with one button at a time: Accept, On my way, I have arrived, Done.
- **Cause and effect:** owner's Send (dot to the left) creates the driver's task; each driver tap (dot to the right) moves the owner's timeline one step.
- **Quiet:** 14 s to 16 s.
- **For the user to explain:** no free text; the states are fixed; the driver can also wait or abandon; the owner can cancel.

### 8. Fuel fill (10 s). Caption: "Fuel, with its evidence". Day 2, 13:15
- **Driver:** the in-app camera: pump display, odometer, receipt (flash each time); a confirm screen with the proposed litres, price, amount, odometer; Confirm.
- **Owner:** the Day timeline (duty, trip, errand); after the driver confirms, a new line "Fuel · 28.4 L, Rs 8,236, odometer 48,617" slides in.
- **Cause and effect:** driver's confirm (dot to the right) adds one line to the owner's day.
- **Quiet:** 7.5 s to 10 s.
- **For the user to explain:** camera only (no gallery), the app proposes and the driver confirms; how fuel checks against the odometer and the baseline later.

### 9. Checklist and leave (20 s, new). Caption: "A checklist, and a leave request". Day 2, 13:40
- **Owner:** first the household's checklist page: template "Before trip" with four steps (check, choice, number, photo), published, bound to "before every trip". Then the Day timeline gains "Checklist: Before trip, 4 of 4, photo attached". Then a banner "Leave to decide" and a decision page (days, kind, shift days, "Streak is not broken"); Approve.
- **Driver:** a banner "Before trip"; the checklist screen, the four rows tick one by one; Finish. Later a Leave screen: pick Fri 3 and Sat 4 Jan, Send, "Waiting for your owner", then "Approved. Approved leave does not break your streak."
- **Cause and effect:** the driver's Finish (dot to the right) adds one line to the owner's day; the leave Send (dot right) raises a decision; Approve (dot left) turns the driver's request green.
- **Quiet:** 16 s to 20 s. **Source:** OW-13, OW-40, DR-13, DR-15 (P42); WF-16 to WF-26, WF-15.
- **For the user to explain:** templates are built once with step types and bound to pause points or schedules (duty start, before trip, on arrival, park and lock, duty end); the driver can always finish; leave has no other state than requested/approved.

### 10. Find my driver (10 s). Caption: "The owner looks for the car". Day 2, 15:30
- **Owner:** Driver card, Find; an arrow ring with a distance range "300–400 m", then "150–250 m", then "Under 50 m" with a green pulsing ring; then "Session ended".
- **Driver:** a notice card "Your owner is finding you" stays on the screen for the whole session.
- **Cause and effect:** owner's start (dot to the left) puts the visible notice on the driver's phone.
- **Quiet:** 7.1 s to 10 s.
- **For the user to explain:** only the owner starts it; at most 15 minutes; the driver always sees it.

### 11. Traffic and emergency (14 s, new). Caption: "Two alerts: traffic, then an emergency". Day 2, 16:20, then 16:34
- **Both phones:** a banner "Closure near School: the 17:00 pickup may be late". Owner Home puts the alert in Needs you (amber, Daily count 1); the driver sees a Traffic card with "Until 19:30".
- **Driver:** an Emergency screen with three big buttons (Accident, Breakdown, Other); taps Breakdown; "Your owner has been told. Time and position were sent", with a Call owner button.
- **Owner:** an urgent banner "Emergency · Breakdown, Imran 16:34", then the Emergency page: kind, time, a map with the position, the street, Call and WhatsApp (the call button is tapped).
- **Cause and effect:** the alert is raised by the system for both; the driver's one tap (dot to the right) becomes the owner's urgent page.
- **Quiet:** 10.5 s to 14 s. **Source:** OW-37, OW-38, DR-20, DR-23; WATCH-009, TRAF-001 to -005.
- **For the user to explain:** alerts are worded as their effect on a trip or pickup; urgent only when a trip is running or a pickup is within two hours, otherwise daily; an emergency is one tap and a kind, no text, goes to every owner; it is urgent, not a flag.

### 12. End of day (8 s). Caption: "Duty ends". Day 2, 17:30
- **Driver:** "End duty"; the screen shows "7 h 40, 62 km".
- **Owner:** Today becomes "Off duty · day closed", "Present", "7 h 40 · 62 km" (flashes once).
- **Cause and effect:** driver's tap, dot to the right, Today closes.
- **Quiet:** 3.6 s to 8 s.
- **For the user to explain:** nothing for the owner to do on an ordinary day; Needs you stays empty.

### 13. A late start, flagged (24 s). Caption: "Something needs the owner". Day 3 Tuesday, 08:20, then 08:42
- **Owner:** Today "Not started, grace passed"; a banner "Duty not started"; Home reorders so Needs you is on top, in the urgent colour; Open leads to the flag (kind, "soft", Rs 800 proposed, evidence line); the evidence page (timeline, proofs, plain explanation in English/Urdu); Confirm opens the money sheet, then a fingerprint step, then "Deduction posted".
- **Driver:** still off duty at first; taps Start duty at 08:42; the owner's flag gains "Duty on at 08:42"; after the owner confirms, a banner "Pay notice" and a screen with the amount, the evidence and the plain explanation, no reply field; "Seen" appears.
- **Cause and effect:** a missed start raises a flag by itself; the driver's late tap updates the evidence; the owner's confirm reaches the driver; the driver's "Seen" returns to the owner.
- **Quiet:** 21.4 s to 24 s (plus the stretches while each page is open).
- **For the user to explain:** the app never accuses, it raises evidence; only the owner's confirmed deduction posts; money acts ask for the fingerprint; the driver can see exactly what the owner sees; urgent versus daily versus record tiers.

### 14. Advance and expense (16 s, new). Caption: "Money the driver asks for". Day 18 Wednesday, 12:00
- **Driver:** an Advance screen ("Available now Rs 22,000"), picks Rs 15,000, Ask, "Waiting for your owner", then "Approved, taken from your December pay". Then an Expense screen: Parking, Rs 1,200, a receipt photo, "Out of pocket", Send; "Waiting", then "Approved. Paid back in the next pay run."
- **Owner:** a banner "Advance to decide" and a decision page (asked, available, taken from, "Within your policy"); Approve. A second banner "Expense to approve" and a decision page (parking, receipt photo, paid by Imran); Approve; Home again.
- **Cause and effect:** each request (dot to the right) becomes one decision on the owner's phone; each Approve (dot to the left) closes it on the driver's.
- **Quiet:** 13 s to 16 s. **Source:** OW-45, OW-47, DR-29, DR-30; PAY-011, PAY-014.
- **For the user to explain:** an advance exists only if the owner's policy is on (it ships off); the available figure is capped and one request is open at a time; loans (OW-46) are not shown; an expense out of pocket is reimbursed in the next run, one from a float is just recorded.

### 15. Face check and driving (16 s, new). Caption: "A face check, and the week's driving". Day 26 Thursday, 08:00, then 18:00
- **Driver:** a camera screen with an oval guide: "Look at the camera", "Turn your head left", "Now smile", then a green "Verified". Later a "My driving" page: nine figures of the week, each beside the driver's own 4-week average (no score).
- **Owner:** the Day timeline gains "Face check passed, selfie saved, verified"; later the Driving page: the weekly score (82) counting up in a ring, a bar for each of the last four weeks and this one, and the one metric that moved most ("Harsh braking per 100 km, 4.1, avg 2.3"), with "All 9 metrics" below.
- **Cause and effect:** the driver's pass (dot to the right) becomes one line in the owner's day; the Driving page is the same figures plus the score, which only the owner gets.
- **Quiet:** 12 s to 16 s. **Source:** OW-26, OW-27, DR-19, DR-33; FACE-01 to -09, DRIVE-002/-003/-007.
- **For the user to explain:** random actions on the live camera, a few attempts, then the check locks; the score is 0 to 100, not an input to pay, rewards or goals (D-36); the driver sees figures not a score.

### 16. Payday (30 s). Caption: "Payday, step by step". Day 30, 18:00
- **Owner:** Home turns Money into a stepper (approve hours, run pay, release, record payment, driver answers, send statement); Pay run pages: hours 208 h; payslip (Rs 55,000 base, minus Rs 800, net Rs 54,200); release; Record payment (Bank, amount, fingerprint); a Payment timeline "Waiting for Imran", then "Imran: Received", "Posted"; then "Send statement", "Statement confirmed".
- **Driver:** the Pay tab with the figure so far; a notice "Payment from your owner, Rs 54,200"; two buttons Received / Not received; later the statement with Confirmed / Not confirmed.
- **Cause and effect:** owner records, dot to the left, the driver gets the notice; driver taps Received, dot to the right, the owner's payment becomes Posted; owner sends the statement, driver confirms.
- **Quiet:** 26.5 s to 30 s (plus the pauses between steps).
- **For the user to explain:** why the driver's two-tap answer matters (a missing answer is shown on both phones); nothing posts silently; the two sides see the same record.

### 17. A goal and my progress (18 s, new, incentive). Caption: "Incentives: a goal the driver accepts". Day 31 Tuesday, 09:00
- **Owner:** Money > Rewards: Budget Rs 10,000, Cap per period Rs 4,000, "Locked once the period starts"; Goal: none, taps "Propose a goal"; the goal "Clean on-time days, 24 of 26 days, reward Rs 3,000" reads "Waiting for Imran", then "Accepted by Imran"; later the progress bar fills to 18 of 24.
- **Driver:** a banner "A goal from your owner" and the goal page (target, reward, "the rules were fixed before the period began"), Accept; then **My progress**: a ring counts to this week's score 78, "your baseline 74, provisional", "+4 against your baseline", the goal bar 18 / 24, and "12 days in a row" ticking to 13 with "1 freeze day left this month".
- **Cause and effect:** the owner's proposal (dot left) reaches the driver; the driver's Accept (dot right) is what makes the goal exist and is stored with its time; the owner sees the same progress.
- **Quiet:** 14.5 s to 18 s. **Source:** OW-18, DR-31; RWD-01 to -05, -07, -19, -21, -22.
- **For the user to explain:** the score is built only from checked events (on-time days, trips with a trail, reconciled fuel and expenses, flag-free days), as rates per scheduled day; the baseline is the mean of the best 8 of the last 20 weeks; compare with your own past, not with others; streaks count scheduled work days only (off days and leave neither count nor break); thresholds are set to be reachable in 3 to 5 weeks.

### 18. A reward is earned (20 s, new, incentive). Caption: "Incentives: the reward, then a thank-you". Day 37 Monday 18:00, then Day 40
- **Driver:** a banner "Goal reached, Clean on-time days: 24 of 26"; My rewards lists "Goal: clean on-time days, Rs 3,000, **Pending**, waiting for the review window", later "**Payable**, review window closed", then "Approved, paid in the pay run" with a banner "Reward approved". Later a banner "A thank-you from your owner, Rs 1,000, Careful in the rain" and a second row "Thank-you, Paid".
- **Owner:** a banner "Reward due for approval, Imran Rs 3,000" and a decision page (goal, reached, reward, "Paid from: Reward budget", "No flag in the review window"); Approve. Later a "Thank-you" page: amount Rs 1,000, reason "Careful in the rain", "Paid from your reward budget, Rs 6,000 left"; Send.
- **Cause and effect:** reaching the goal is automatic and only creates a pending entry; the owner's Approve (dot left) is the only thing that writes money; the thank-you (dot left) is a separate, owner-chosen reward with a reason.
- **Quiet:** 16.5 s to 20 s. **Source:** OW-51, DR-31; RWD-06, -08, -21, PAY-015, RWD-09 (the four notices: weekly result, goal reached, reward pending, reward paid).
- **For the user to explain:** every reward is pending until the week closes plus the flag-review window; a flag confirmed in that window cancels that one reward only (not shown on screen); rewards are always funded by the owner's own budget and are paid in the run or at once, as a record of the payout; recognition rewards are sent at will with a reason; the three kinds are goal rewards, recognition rewards and (non-money by default) streak milestones and tier titles.

### 19. The weekly league (16 s, new, incentive, **next release**). Caption: "Incentives: the league (next release)". Day 44 Monday, then Day 51
- **Driver:** a "Weekly league" page with a **"Next release"** tag: anonymous, off until joined, leave any time; the Join switch and Join. Then the board: tier Silver, "Top 30 % this week", "Gap to the next place: 2", a list of handles with positions (the driver's own handle "AmberHeron · you" highlighted at 9); after the week closes the highlighted row moves up to 8. A switch "Share my tier with my owner" is turned on.
- **Owner:** Rewards page with a League row "Not shared"; after the driver's switch it reads "Silver · shared".
- **Cause and effect:** only the driver's choice (dot to the right) reveals the tier to the owner; the owner never sees the league or other households' drivers.
- **Quiet:** 12.5 s to 16 s. **Source:** RWD-11 to -17 (later), RWD-10 (the share rule), REWARDS.md sections 2.3 to 2.5.
- **ILLUSTRATIVE, and not in the first release:** DEFINITION UR-6 puts the league later (RWD-11 to -17 are "later"). It is drawn from the design paper `docs\product\design\REWARDS.md` because the user asked for the leaderboard; the sketch shows three handles above and below, the design shows five; handle scores are never shown, only positions and the gap to the next place.
- **For the user to explain:** opt-in and anonymous; weekly small groups of 20 to 30 matched on activity, tiers with one-step promotion and a soft quarterly reset; ranked on improvement over your own baseline plus reliability, so household differences do not decide it; no public ranking, no names, no loss-framed warnings.

## 3. How to use the page

Open `prototype\showcase\index.html` in a browser (no server needed). It starts playing by itself.

| Action | How |
|---|---|
| Play / pause | button, or Space |
| Restart | button, or R |
| Jump to a scene | the scene list, ‹ › buttons or ← → keys, or click the progress bar |
| Speed | the speed list (0.5× to 2×), or ↑ ↓ |
| Hide the controls (for recording) | "Hide (H)" button, or H; press H again to bring them back |
| Start with the controls already hidden | add `#clean` to the address, for example `index.html#clean` |
| Start at a scene or second, paused | `#scene=7`, `#t=95`, `#paused` (combine with `&`) |
| Full screen | button, or F |
| Still frames / self-check (for the builder) | `#static` switches the motion off; `#selftest` steps through the whole film and writes the result in the tab title |

The stage is 16:9 and scales to the window, so a 1920×1080 browser window or full screen records cleanly.

## 4. Changing the film afterwards

Everything is in `prototype\showcase\js\scenes.js`:
- **Cut a scene:** delete its block. **Reorder:** move the block (each scene begins by drawing both phones).
- **Retime:** change the scene's `dur` and the `at` of its cues; `quiet` is a note of the voice stretch. A scene can be shortened without touching its cues by setting `dur` and `pace` (= new length / old length); scenes 1 to 8, 10, 12, 13 and 16 do this.
- **Change a caption:** the `caption` field; leave it empty for none.
- **New screen:** add a function to `js\screens.js` and use its name in a `show` cue.

## 5. Coverage: what the film shows and what it leaves out

Method: the feature lists of `docs\learning\P42-ui-learning-record.md` (owner OW-01 to OW-57, driver DR-01 to DR-34) and the rewards section of `docs\product\DEFINITION.md` (RWD-01 to RWD-24; text in `docs\product\design\REWARDS.md`) were compared with the scene list. "New" = added in the second build.

### Driver incentives (DEFINITION section 7, REWARDS)

| Incentive | In DEFINITION | Shown |
|---|---|---|
| Weekly score from checked events, own baseline (best 8 of 20), provisional mark | RWD-01, -02 (R1) | Scene 17 (new) |
| Goal proposed by the owner, accepted by the driver, stored with its time; thresholds reachable in 3 to 5 weeks | RWD-03, -21, -22 (R1) | Scene 17 (new) |
| Progress: gap to baseline, goal progress, streak, freeze day | RWD-04, -05 (R1) | Scene 17 (new) |
| Budget, per-period cap, rules fixed before the period and readable by the driver | RWD-07, -19 (R1) | Scene 17 (owner side; "Read the rules" button on the driver side) (new) |
| Reward pending, then payable after the flag-review window, then approved by the owner; paid in the run or at once, owner-funded | RWD-06, -08, PAY-015 (R1) | Scene 18 (new) |
| Recognition reward (sent at will, with a reason) | REWARDS 2.6, OW-51 (R1) | Scene 18 (new) |
| Fixed notices: goal reached, reward pending, reward paid | RWD-09 (R1) | Scenes 17, 18 (banners) (new) |
| The leaderboard: opt-in anonymous weekly league, tiers, handles, percentile band, share-my-tier with the owner | RWD-10 to -17 (**later**, UR-6) | Scene 19 (new), **illustrative, tagged "Next release"** |
| Driving score is **not** a reward input | DRIVE-007, D-36 | Said in scene 15's note; not drawn |

Not shown, with the reason: daily earnings view (RWD-20, only the "Pay so far" figure of scene 16); the flag-cancels-a-pending-reward case (RWD-06, said, not drawn); streak milestones and tier titles (non-money by default, small); promotion-zone and streak-at-risk notices (taken out of R1 by AD-07, not in the definition); lotteries and cross-household prizes (rejected by the design); league anti-gaming screening and the quarterly reset (RWD-14 to -16, background rules).

### Other feature groups

| Group (P42 ids) | Shown |
|---|---|
| Sign-up, invite, profile, approval, permissions, consent, contract (OW-01, -03, -04; DR-01 to -04) | Scenes 1 to 4 |
| Duty on and off, Today, day timeline, live position, trips (OW-20 to -22; DR-08, -09) | Scenes 5, 6, 12 |
| Errands (OW-40; DR-12) | Scene 7 |
| Fuel fill with photos and confirm (OW-35; DR-16, -17) | Scene 8 |
| Find my driver (OW-23; DR-22) | Scene 10 |
| Late-start flag, evidence, confirm deduction, deduction notice (OW-29 to -33; DR-27) | Scene 13 |
| Pay run, release, record payment, handshake, statement (OW-41 to -44, -48; DR-25, -26, -28) | Scene 16 |
| **Checklists and leave** (OW-13, -40; DR-13, -15) | Scene 9 (new) |
| **Traffic alerts and emergency** (OW-37, -38; DR-20, -23) | Scene 11 (new) |
| **Advances and expenses** (OW-45, -47; DR-29, -30) | Scene 14 (new) |
| **Face check and driving** (OW-26, -27; DR-19, -33) | Scene 15 (new) |

### Still not shown, and why

- **Settings and one-time setup pages** (rarely seen): owner recovery OW-02, delegates OW-06, licence-expiry notices OW-07, face enrolment OW-08 and driver DR-05, named places / shifts / vehicles / fuel price / pay settings / driving settings / watchdog tiers / contract record OW-09 to -12, -14 to -17, -19 (they appear only as ticks in the setup chain of scene 4), household export, archive, consent mirror, notices, map packs OW-53 to -57, driver self-export DR-34, payout details DR-07.
- **Rare events:** a new or reset driver phone OW-05 and DR-06, withdraw a deduction OW-34, loans OW-46, final settlement OW-50, odometer spot check OW-28.
- **Small driver tools:** arrival check DR-10, navigation hand-off DR-11, driver-added items for review DR-14, photo quality check DR-18, parking photo DR-21, call or WhatsApp the owner DR-24 (buttons are drawn, not used).
- **Owner background views:** the daily "needs attention" digest OW-31, flag and record tiers OW-32 (only the urgent and daily counts of Home), daily money check OW-49, ledger rows OW-52, hours corrections OW-39 (only "approve hours" in scene 16).

Any of these can be added as one more scene block in `scenes.js` (the screens library has the pieces: decision page `o-dec`, chips, checklist rows, the ring), within the 5:00 limit only by shortening another scene.

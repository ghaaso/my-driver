# My Driver UI plan: owner side first

Session P42b (b975907f), UI/UX design lead, kind analyse, Opus high. Deliverable of the design lead. Part A (classification, techniques, how X is computed) is written; Part B (applying the techniques to every feature, page map, path structure, prototype build split) follows the user's answer on A3. No `DONE` line until Part B ends.

Knowledge base: `docs\learning\P42-ui-learning-record.md` (closed 2026-12-08 00:13), cited as `LR`. Feature ids OW-nn / DR-nn are the record's. Backend surface: `.harness\units\P42b-backend-surface.md` (cited `BS`).

## 0. The user's method (settled; it outranks this plan)

The user's words are relayed in full in the orchestrator's message of 2026-12-08 (method of 2026-12-07; the meaning of X; domain transfer; generic questions go to skills; process and pace). In short, as settled:
- At most 3 to 4 things per page; this replaces the parked EMS "three things per page" rule. Owner side first.
- Classify features by nature first. Then the techniques, in the user's order: chain, grouping, aggregation; where they do not apply, feature fusion / dimensionality reduction, sequence coding; then a tree (or variant, forest, graph) for pathfinding.
- Each technique is chosen by what the representation must preserve and what it must convey.
- X = how many distinct values the **system** must still tell apart after a technique is applied, for that use case; the technique chosen must keep X and do its own job. X is not a perception limit.
- If every original value must be recoverable, the representation is reversible.
- The techniques are carried from numbers to app features as concepts.
- Generic UI/UX questions are settled from skills, with the source recorded here, never asked.

## A1. Owner features classified by nature (57)

**Inputs.** The record's columns for each OW row: who acts and trigger, how often, prerequisites, data in, states / values; and LR §3.5 (who confirms what).

**Rule.** A decision list, applied in order; the first rule that matches places the feature. A feature that also has a part of another nature keeps one class and lists that part as "secondary" (Part B can split it).

| # | Class | Rule (first match wins) | Count | Features |
|---|---|---|---|---|
| 1 | **Decision** | An item raised by the driver or by the system's checks (not by the owner's own act) waits in a named pending / open state, and the owner alone picks its outcome | 10 | OW-04 accept profile, OW-05 approve new phone, OW-32 flag list, OW-33 flag + confirm deduction, OW-39 hours and corrections, OW-40 errands / leave / waivers / driver-added items, OW-44 payment handshake follow-up, OW-45 advances, OW-47 expense approval (secondary: float funding is a money task), OW-51 reward approval (secondary: progress is a watch) |
| 2 | **Setup gate** | Done once (or once per instance: per join, per permission, per model change), and another feature names it as a prerequisite | 10 | OW-01 sign-up, OW-03 invite driver, OW-08 face enrolment code, OW-09 named places, OW-10 shifts, OW-11 vehicles, OW-15 pay settings (floor before first deduction), OW-19 contract record (owner part I), OW-56 notices before permissions, OW-57 map packs (system) |
| 3 | **Standing rule** | The owner sets values the system applies later; a default exists or the feature is optional; set or edited on wish, on change or per period | 7 | OW-06 delegates, OW-12 fuel price, OW-13 checklist templates (starters exist), OW-14 face-check settings, OW-16 driving settings, OW-17 watchdog tiers, OW-18 reward budget and goals (per period) |
| 4 | **Money task** | The owner starts an act that writes a pay-ledger record | 8 | OW-34 withdraw deduction, OW-41 pay run, OW-42 release / hold, OW-43 record payment, OW-46 loans, OW-48 period statement, OW-50 final settlement, OW-52 ledger notes and voids |
| 5 | **Alert** | The system raises it and delivers it to the owner (push, digest item, notice, report) | 10 | OW-07 licence expiry, OW-25 last sync (secondary: the per-phone time is a watch), OW-29 evidence-gap report (secondary: day evidence is a watch), OW-30 urgent pushes, OW-31 daily digest, OW-36 daily notices, OW-37 driver emergency, OW-38 traffic, OW-49 daily money check, OW-55 consent mirror |
| 6 | **Watch** | The owner opens it to read recorded state; nothing is written | 7 | OW-20 today / month / day / trip, OW-21 live position, OW-22 trips and trail, OW-26 driving, OW-27 face-check results (secondary: manual "verified by employer" is a decision), OW-35 fuel evidence bundle, OW-54 archive |
| 7 | **Tool** | The owner starts an action now (a session, a call, a photo, a file, a recovery); no pending state, no money | 5 | OW-02 recovery, OW-23 find my driver, OW-24 call / WhatsApp, OW-28 odometer spot check, OW-53 household export |

Total 57; unplaced none. Mixed features (secondary part named): 6.

Observations that bind Part B (R from the record, the reading is this session's):
- Only class 2 is "done once and not gone back to", the user's condition for the chain. Classes 1 and 5 recur without end; class 6 is continuous.
- Classes 1 and 5 are the owner's inbound flow (20 features); classes 3, 4, 7 are owner-started (20); class 6 is look-up (7); class 2 is onboarding (10).

## A2. The techniques carried from numbers to app features

"Item" = one instance a feature produces (one flag, one payment, one trip). "Value" = a state or kind from the record's States column (defined exactly in A3).

| Technique | Carried over: what it means for features | Applies when the set is... | Preserves | Conveys | Reversible? Reversible form |
|---|---|---|---|---|---|
| **Chain** | Features as nodes of a prerequisite graph (edge A→B when B lists A as prerequisite); the page shows only the first unfinished node(s); a finished node leaves the page | done-once (class 2), with a stated prerequisite order, and completion is a recorded state | the order and each node's done / not done | "what to do next" and how far along | Yes, as to the steps: the full ordered list stays reachable (one "all steps" view); the page view alone is not |
| **Grouping** | Features or items that share a subject (driver, car, day, money) or a class sit under one entry that shows a summary; pushing it opens the members, not aggregated | members share a key, and one summary line is meaningful for the group | membership; every member still reachable | "this area exists, and its state" | Yes: nothing is merged, the members are one level down |
| **Aggregation** | Many items become one value: a count, the worst state, the latest, a sum of money | items are comparable on one measure (count, order of urgency, money, time) | only the chosen statistic | how much / how bad, at a glance | No by itself; reversible as a pair (the aggregate on the page plus the list behind it) |
| **Feature fusion** | Several different features about the same object at the same time become one new representation carrying information from each (for example attendance verdict + open flags + live duty state → one "today" status) | the features describe one object at one time and the combination has a defined meaning | the joint state, as far as the fused code keeps its parts | one combined answer instead of several | Reversible only if the fused code is one-to-one on the parts' values (each part still readable, e.g. a status with marks per part) |
| **Dimensionality reduction** | One item with many attributes is shown by the few attributes that keep apart what matters (a trip's 9 driving metrics → the score and the one metric off its average; an evidence package → kind, grade, amount) | items have many attributes and only some of them separate the values that matter at this spot | the separations that matter | the gist of one item | No as a projection; reversible only by keeping the full record one level down |
| **Sequence coding** | Order (time or a state machine) is encoded as position: a timeline, a step number, an ordered list; repeats may be run-length coded ("5 trips") | order is part of the meaning (a day, a handshake, an errand, a chain) | order and adjacency; with counts kept, the repeats | what happened, in what order, where it stands now | Yes if not truncated (run-length coding is reversible when the counts are kept) |
| **Tree / forest / graph (pathfinding)** | The navigation structure: tree = each screen has one parent, a path home → area → item → detail; forest = several roots (for example one tree per tab, or per driver); graph = cross-links where one item belongs to several homes (a flag belongs to the day, the money and the flag list) | tree when each feature has one natural home; graph when items have several; forest when the owner has separate top-level jobs | every leaf is reachable; depth = taps | where things are and how to get there | Navigation loses nothing; "reversible" here means every node has a path back (parent links) |

A technique is judged on two counts: **(a)** it keeps the X values of A3 apart at its spot; **(b)** it respects the page cap of 3-4 things. A technique that keeps apart values the system treats the same fails "doing its job" (it spends page room on no difference).

## A3. How X is computed

### A3.1 Definitions
- **Spot.** One place on the path where a representation shows a set S of features or items: the home page, an area page, a list, a detail. X is computed per spot, because what the system does next depends on what is offered at that spot.
- **Value.** One state or kind an item of S can be in, as named in the record's "States / values" column (and LR §1.4a for flag kinds). Where states co-occur on one item (a flag has a kind, a grade, a tier and a status), a value is the tuple. Quantities (how many, how much) are not values; a threshold on a quantity is (for example "silent over 24 h").
- **Tells apart.** Two values must be kept apart at a spot if **any** of these differs between them:
  - **T1 backend:** the system does something different (a different call, state transition, record or delivery: push vs digest vs record). Source: the record's states, the backend (`BS`, the server routes), and the design papers.
  - **T2 rulings:** a ruling requires them kept apart (for example RL-27: "not received" and silence never post; RL-04: only a confirmed flag deducts; A8: a failed face check is never a deduction prompt). Source: LR §3.3, §3.5.
  - **T3 offered act:** the acts the system offers at this spot differ (confirm vs wait vs nothing to do). Source: the record's "Data in" and "Who acts", LR §3.5.
  
  If none differs, the two values are equivalent at that spot.

### A3.2 The procedure (anyone following it gets the same number)
1. Name the spot and the set S.
2. List every value of S from the record (tuples where states co-occur).
3. For each value write its **signature** at this spot: (T1 effect, T2 ruling key, T3 acts offered here).
4. Group values with identical signatures. **X = the number of distinct signatures.**
5. Check the bottom spot: if a ruling needs every original value recoverable (for example RL-06 and INT-13: the evidence must be readable in full), the deepest spot on that path must have X = all values, so its representation must be reversible.

### A3.3 How X rules a technique in or out
A representation maps the values of S to what it shows. It **passes** if:
- (i) it never shows two signatures the same way (it keeps X); and
- (ii) it does not spend separate shows on values with the same signature where page room is short (it does its own job); and
- (iii) it fits the 3-4 cap.

Its **capacity** is the number of distinct things it can show at the spot:
- a plain count: 2 classes (zero / not zero)
- a count per tier: one class per tier
- a chain node: one class per step and sub-state
- a status badge: one class per state

### A3.4 Worked set 1: the owner's flags (OW-30 to OW-33, §1.4a)
S = every flag. Raw values: about 45 kinds (LR §1.4a) × grade (hard / soft) × tier (urgent / daily / record) × status (open, prompted, confirmed, dismissed, waived). That is over 1,000 tuples.

| Spot | Acts offered there (T3) | Signatures (T1 / T2) | X |
|---|---|---|---|
| Home | open | no open flag (nothing to do) · urgent open (pushed at once, WATCH-001) · daily open (digest) · record-tier open (list only) | **4** |
| Flag list (OW-32) | open, dismiss | each status is a different backend state: open, prompted, confirmed (posts a deduction), dismissed, waived; tier orders the list but adds no new act | **5** (status) |
| Flag detail (OW-33) | confirm deduction (amount), dismiss | kind (each has its own rule text and evidence, RL-06), grade (shown with the integrity level, INT-04), deduction-eligible or not (A8; FUEL-011 info-only flags in calibration) | **all values**: must be reversible (RL-06, INT-13) |

Techniques at the home spot (X = 4):
- *Aggregation* as a count per tier, plus the worst tier: passes (capacity 4).
- *Aggregation* as one total ("7 flags"): fails, because it merges urgent with record tier.
- *Grouping* by domain (location, fuel, face, ...): fails here. It keeps 9 groups apart that the system treats the same at home, and it merges the tiers. It can serve as an ordering inside the list.
- *Chain*: fails, because flags recur and are never done once.
- *Fusion* into one 4-state status mark: passes.

At the detail spot, *dimensionality reduction* passes on top (kind, grade, amount, one-line rule), and only with the full package one level down. Without that it fails rule 5.

### A3.5 Worked set 2: the owner's setup chain (class 2)
S = the setup gates on the path to the driver's first duty and the first pay run. Prerequisites are from the record (OW-04: "before acceptance duty cannot start"; OW-15: "floor set before the first deduction posts"; OW-20: "shift defined"; OW-08: only when face mode needs enrolment).

At the home spot, the values are the chain positions with their sub-states:
1. sign up
2. invite code to show
3. code shown and live (10 min)
4. code expired (T1: refused after expiry; T3: show a new code)
5. waiting for the driver's profile (T3: no act)
6. profile to decide (OW-04)
7. places
8. shifts
9. vehicle
10. pay settings
11. face enrolment code, when the mode needs it
12. waiting for the driver's contract acceptance
13. all done

Each has a different act offered or a different backend gate, so **X = 13**.
- *Chain* showing the current node and its sub-state: passes (capacity 13, one thing on the page).
- *Aggregation* "Setup 4/9": fails, because it merges which step is next, and each step needs a different act.
- *All steps as a list*: keeps X but breaks the 3-4 cap, so it fails.
- Places, shifts, vehicle and pay settings do not all depend on one another, so the chain is a partial order: several nodes can be available at once. See question Q2.

### A3.6 Worked set 3: a payment and its handshake (OW-43, OW-44, OW-49; RL-27)
Values (LR OW-44):
- pending within the window
- pending past the window (no answer)
- "Not received"
- "Received" → posted
- "Handed over" → posted
- posted without acknowledgement
- voided

| Spot | Signatures | X |
|---|---|---|
| Home (money) | nothing waiting (posted, handed over, voided: no act) · waiting within window (no act; the driver gets reminders) · needs the owner, past window (daily item, OW-49; acts: evidence, void, post without acknowledgement) · needs the owner, "Not received" (urgent push, WATCH-002; same acts) | **4** |
| Payment detail | all 7 apart: posted-with-received vs posted-with-handed-over vs posted-without-acknowledgement are different records, and RL-27 makes the missing answer shown on both phones | **7** |

Techniques:
- Home: *aggregation*, as the count waiting plus the worst state, passes (capacity 4).
- Home: *fusion* of the payment state with the pay-run state into one "pay" badge passes only if the badge keeps these 4 plus the pay-run states that offer a different act (the pending payable, OW-42).
- Detail: *sequence coding* (the payment's timeline: recorded → answered → posted / voided) keeps all 7 in order. It passes and is reversible.

## A4. What the UI can call today (backend on `origin/build`)

From `BS`, a Sonnet reader of `crates/md-ffi` and `crates/md-server`, read with `git show` only.

**The FFI covers almost none of the features today.**
- It exports 13 callable entries.
- Owner coverage: 1 full (OW-24), 1 partial (OW-05), 55 none.
- Driver coverage: 1 full (DR-11), 3 partial, 30 none.

**What is missing:**
- No view-state records or `query(view-id)` call, though ADR-001:70 plans `handle(command)`, `query(view-id)` and `ingest(batch)`. So no list, today view, ledger or flag view can be filled.
- One record writer only, `Session::write_duty_started`.
- No owner action calls.
- No change notification to the UI. The server has an owner WebSocket and a polled outbox (`BS`, routes.rs:1239, 996-1009).
- Server routes exist for enrol, invite and revoke, fuel prices, media, waivers and anchors. No FFI call wraps them.

**What the UI is to be built with.**
- The documents: native Kotlin with Jetpack Compose (Android) and Swift with SwiftUI (iPhone owner app), through UniFFI, with thin shells (ADR-001:44, 63, 67-72). UI is not built in that phase (ADR-001:65). The Android shell is parked (BUILD-PLAN:133).
- The documents are silent on how a prototype is built: a gap.
- The reader recommends a browser prototype (HTML / CSS / JavaScript served by Node) over a JSON stub that copies the `md-ffi` names and types. It needs nothing installed, since Node is on the PC. The real FFI would need `uniffi-bindgen`, which is a download.

This feeds the prototype plan in Part B. It is not decided here.

## Questions that are the user's own (parts of the method)

- **Q1. Is X computed per spot (home, list, detail), or once per feature set?** Recommended: per spot. The same flags need X = 4 at home and every value at the detail. One X per set would force the home page to keep apart values the system treats the same there.
- **Q2. When the setup prerequisites branch, so that several next steps are available at once, does the chain show all of them or one?** The options are all available steps up to the 3-4 cap, or one forced linear order. Recommended: the available ones up to the cap, ordered by what unblocks the driver's first duty.
- **Q3. The "system tells apart" test is T1 backend behaviour, T2 rulings and T3 the acts the system offers at that spot. Is T3 accepted?** Recommended: yes. The offered acts are system outputs, not human perception, and without T3 the home page and the detail page get the same X.
- **Q4. Are mixed features (6 of 57) split, with each part going to the class of its nature in Part B, or kept whole in their first-matching class?** Recommended: split in Part B, and keep one primary class for the counts.

## The user's rulings on Part A (2026-12-08, relayed by the orchestrator; recorded 00:25 +05:00)

The user answered "Yes, all five":
- **UR-A1.** X is computed per spot, not once per set.
- **UR-A2.** When the setup prerequisites branch, the chain shows the available steps up to the cap, ordered by what unblocks the driver's first duty.
- **UR-A3.** T3 (the acts the system offers at a spot) is part of "the system tells apart".
- **UR-A4.** The six mixed features are split. Each part goes to its own class, and one primary class is kept for the counts.
- **UR-A5.** The prototype is a browser prototype at phone size, on stand-in data that copies the `md-ffi` names. Nothing is installed. It proves structure and flow; the real app stays Kotlin and Swift.
- Pace, in the user's words: "I'm expecting that it will be done in this 5-hour usage limit."

# Part B. The method applied to the owner side

## B0. Conventions used in Part B
- **Page ids** are the contract names used by the prototype (§B4). Tabs: `home`, `day`, `money`, `household`.
- **Things on a page.** The page cap of 3-4 counts the content blocks. The top bar (title and back) and the tab bar are chrome, not things.
- **X** is per spot (UR-A1). A3.2 gives the procedure, and T1, T2 and T3 are as in A3.1.
- **Split parts** (UR-A4) are marked "(part)". The primary class is A1's.

## B1. Every owner feature: spot, technique, X, why

| Feature (part) | Class | Spot(s) (page id) | Technique there | X at the spot | Why it passes · nearest alternative fails |
|---|---|---|---|---|---|
| OW-01 sign-up | Setup | `setup-signup` | Chain node 1: one page, role and passkey | 2: owner / driver (T1: the other role's functions are unreachable) | One gate per page keeps the cap. A single onboarding form with every gate fails the cap. |
| OW-02 recovery | Tool | `recovery` (household › rules › account) | Grouping: 3 paths as 3 rows | 3: synced passkey, second device, code (different acts) | The rows keep the 3 acts apart. A single "Recover" button merges them. |
| OW-03 invite driver | Setup | `home` chain; `setup-invite` | Chain; the code shown with a countdown | 3: live, expired, used (T1: refused after 10 min or after use) | The countdown keeps live apart from expired. A static code fails: an expired code looks live. |
| OW-04 accept profile | Decision | `home` chain; `decision` | Chain at home. Reduction at the decision: 5 documents become thumbnails plus the integrity level, each image full-size one tap away | `decision`: 4 integrity levels (T2 INT-04) × new / changed version (T1) = 8; acts accept / decline | Reduction keeps the level and the version on one page. Full-size images fail the cap. |
| OW-05 approve new phone | Decision | `inbox` → `decision` | Aggregation in the inbox. Reduction at the decision: device, time, new-device-chain mark | 2: waiting (records refused, T1) / approved | Keeps the refusal visible. A plain notice fails, because it offers no act (T3). |
| OW-06 delegates | Rule | `delegates` | Grouping per person, with record types as switches | Per delegate: granted / revoked × each record type (T1 access) | Keeps every grant visible. A role-only picker fails (PRV-002 names the record types). |
| OW-07 licence expiry | Alert | `inbox` (daily at 30 days, urgent on the day); `hh-driver` status mark | Aggregation in the inbox; status mark | 3: valid, expiring, expired (tiers differ, T1) | The mark has capacity 3. A bare date fails, because it hides the tier. |
| OW-08 face enrolment code | Setup | `home` chain (only when the mode needs enrolment); `setup-face` | Chain; code with countdown | 4: not needed, code live, enrolled, failed to enrol | The chain shows the node only when the mode needs it. Always showing it fails (T3: no act). |
| OW-09 places | Setup | `home` chain; `edit-place`; `hh-places` | Chain. At `hh-places`, grouping by kind | `hh-places`: 5 kinds plus the fuel-station mark (T1 verdict and fuel rules) | Grouping by kind keeps the marks. A map-only list fails: kind and fuel mark are hidden. |
| OW-10 shifts | Setup | `home` chain; `edit-shift`; `hh-places` | Chain. Sequence coding: a 7-day week strip | 7 days × work / rest, plus overnight / split marks | The strip keeps the day order and the rest days at a glance. A rule list fails: it needs reading to find the rest day. |
| OW-11 vehicles | Setup | `home` chain; `edit-vehicle`; `hh-car` | Chain. Grouping per vehicle (profile, assigned driver, parking fence) | Per vehicle: assigned / not (T1 fuel rules) | Grouping keeps the assignment with the car. A flat field list fails the cap with several cars. |
| OW-12 fuel price | Rule | `hh-car` › `edit-rule` (fuel price) | Reduction: current price and effective date per fuel type; history below | One per fuel type (T1: price-above-notified rule) | Keeps the type apart. A single price fails with two fuel types. |
| OW-13 checklist templates | Rule | `hh-places` › `edit-checklist` | Grouping by pause point. Sequence coding of the steps | 5 pause points plus schedules; step order (T1) | The steps' order is meaning, so sequence passes. An unordered list fails. |
| OW-14 face-check settings | Rule | `hh-driver` › `edit-rule` (face) | Reduction to one 3-way mode choice, plus schedule and photo switch | 3 modes (T1) | A 3-segment control keeps 3. An on/off toggle fails. |
| OW-15 pay settings | Setup | `home` chain; `edit-rule` (pay) | Chain. Grouping into period and cut time, floor, acknowledgement window, advances | Floor set / unset (T1: gates the first deduction); advances on / off | The chain catches the gate. Burying it in settings fails: a deduction could be prompted with no floor. |
| OW-16 driving settings | Rule | `hh-car` › `edit-rule` (driving) | Grouping of 3 numbers | 1 rule set (quantities are not values) | It is a simple form. No technique is needed beyond the group. |
| OW-17 alert tiers | Rule | `hh-rules` › `edit-rule` (alerts) | Grouping by tier, with kinds as rows that move between tiers | 3 tiers (T1 delivery) | Keeps 3 tiers. One switch per kind fails, because it keeps only on / off. |
| OW-18 reward budget and goals | Rule | `rewards` | Sequence: set before the period starts. Grouping into budget, cap, rules, goals | Goal proposed / accepted (T1); before / after period start (T1: locked) | Keeps the lock visible. A free settings page fails: an edit after the start would look possible. |
| OW-19 contract | Setup | `home` chain (a waiting node); `hh-driver` | Chain (waiting) | 2: waiting / accepted | The chain shows the wait. Hiding it fails, because duty cannot start. |
| OW-20 today (part) | Watch | `home` Today card | Fusion of duty state, place, day verdict and data freshness into one line with marks | 10: off duty / rest; on duty moving / stopped / waiting × present or late; not started past grace; open past the cap; unknown (offline, loading: neutral) | Fusion keeps the parts as marks on one line. A colour dot fails (capacity 4). |
| OW-20 day / month / trip (part) | Watch | `day` (timeline), `month` (grid), `trip` | Sequence coding on `day`. Aggregation per day on `month`: one day-class mark plus a late-data mark | `month`: 10 day classes plus the late-data mark (T1 pay) | The month grid keeps each class as a mark. One "attendance %" fails, because it merges no-show with leave. |
| OW-21 live position | Watch | `live` (from the home Today card when on duty; from `day`) | Reduction: one point, an accuracy ring, staleness | 3: live / stale / not offered off duty (T2 RL-01) | Keeps "not offered" honest. Showing the last point off duty fails RL-01. |
| OW-22 trips and trail | Watch | `day` rows; `trip` | Sequence coding (stops in order). Reduction on `trip`: distance, partial mark, waiting | partial / full (T1); matched / interpolated / unmatched (3) | Keeps the order and the partial mark. A distance total fails, because it hides partial. |
| OW-23 find my driver | Tool | `home` Driver card → `find` | Reduction: direction arrow and distance range. Mode switch to "close" | 5: live, close, low accuracy, no fix yet, session ended (15 min) | Keeps every act-changing state. A map pin alone fails: it has no range and no close mode. |
| OW-24 call / WhatsApp | Tool | `home` Driver card; `hh-driver` | Grouping of the call, WhatsApp and find buttons | 2: WhatsApp present / absent (T3: offered or not) | One tap from home. A contact page fails, because it adds a tap. |
| OW-25 last sync (alert part) | Alert | `inbox` daily item | Aggregation | 2: silent over a duty day / not | Daily tier only. |
| OW-25 last sync (watch part) | Watch | `home` Today card (fused as neutral plus "last synced"); `hh-driver` | Fusion | Covered by the Today card's X of 10 | A neutral state with its age passes. Showing the last state as current fails the neutral rule. |
| OW-26 driving | Watch | `day` › `driving` | Reduction: weekly score plus the metric furthest from its 4-week average; all 9 below | 9 metrics, each beside its average (T2: shown together) | The reversible pair passes. The score alone fails, because it hides which metric moved. |
| OW-27 face results (watch part) | Watch | `day` › `face-checks` | Sequence (per-day list). Aggregation: 14-day gap count | 3: verified, verified by employer, flag | Keeps all 3. |
| OW-27 manual confirm (part) | Decision | `inbox` → `decision` | Decision template | 2: confirm presence / leave as flag | It is the owner's act (T3). |
| OW-28 odometer spot check | Tool | `hh-car` › `spot-check` | A single action page (camera) | 1 | One act. |
| OW-29 evidence-gap report (alert part) | Alert | `inbox` daily | Aggregation: count of items pending over N days | 2: over N / not | |
| OW-29 day evidence (part) | Watch | `day` | Sequence (the day's records, verdicts, crossings, corrections) | All the day's values (DEF:300) | |
| OW-30 urgent pushes | Alert | Push banner (simulated); `home` Needs-you card; `inbox` | Aggregation per tier, with the worst on top | `home`: 4 (A3.4) | A count per tier passes. One total fails. |
| OW-31 daily digest | Alert | `inbox` "Daily" group | Grouping by tier. Aggregation: count | 3 tiers | |
| OW-32 flag list | Decision | `inbox` | Grouping by tier. Sequence: newest first in a tier | 5 statuses (A3.4) | Keeps the statuses. Grouping by domain fails at this spot (A3.4). |
| OW-33 flag and confirm deduction | Decision | `flag` → `evidence`; confirm sheet | Reduction on `flag` (kind, grade, integrity level, amount, a one-line rule). Full package on `evidence`, reversible | `flag`: deduction-eligible or not × grade × level; `evidence`: all values (RL-06, INT-13) | The reversible pair passes. The summary alone fails A3.2 step 5. |
| OW-34 withdraw a deduction | Money task | `ledger` row → confirm sheet | Single act | 2: confirmed / reversed | |
| OW-35 fuel evidence bundle | Watch | `evidence` (fuel variant) | Reduction: gap in litres and Rs, baseline label; full bundle below | Baseline provisional / established (T1: info-only flags); re-read difference shown / none | Keeps "provisional" apart. Hiding it fails FUEL-011. |
| OW-36 daily notices | Alert | `inbox` daily | Aggregation | 2 kinds (distance, duty outside the window) | |
| OW-37 driver emergency | Alert | Push; `home` top card (overrides Today) | None: shown whole (kind, time, place, call) | 3 kinds (accident, breakdown, other) | Nothing is reduced: every field changes the act. Hiding it in the inbox fails (urgent). |
| OW-38 traffic | Alert | `inbox`; `home` Needs-you when urgent | Reduction to the effect sentence ("the 14:00 pickup may be late") | 3 tiers | The effect sentence passes TRAF-001. The raw incident fails. |
| OW-39 hours and corrections | Decision | `payrun` step 1 (approve hours); `day` (correct with a reason) | Sequence (the payday stepper); a correction row in the day timeline | 8 hour-flag kinds (T1 pay) plus open duty | Keeps open duty apart (T1). A total-hours number fails. |
| OW-40 errands, leave, waivers, driver-added items | Decision | `inbox` → `decision` | Aggregation in the inbox; decision template | 4 item types × their pending states | One template keeps the acts. Separate screens per type fail the page budget. |
| OW-41 pay run | Money task | `home` Money card (payday); `money`; `payrun` | Sequence coding: the stepper hours → run → release → pay → driver answer | 5 steps plus a stale revision (T1) | The stepper keeps the order. A single "Run pay" button fails: it hides the hours approval. |
| OW-42 release or hold | Money task | `payrun` step 3 | Choice of 4 outcomes | 5: pending, paid, partly paid, voided, held | |
| OW-43 record payment | Money task | `record-payment` | Form. Reduction: proposed fields beside the receipt crop | 9 kinds × 4 methods (T1: receipt needed or not) | |
| OW-44 handshake follow-up | Decision | `home` Money card; `payments`; `payment` | Aggregation at home; sequence coding on `payment` | `home` 4; `payment` 7 (A3.6) | As in A3.6. |
| OW-45 advances | Decision | `inbox` → `decision`; `balances` | Decision template; grouping on `balances` | pending, disbursed, failed, rejected | |
| OW-46 loans | Money task | `balances` › `loan` | Sequence: instalments in order | Plan versions (T1) | |
| OW-47 expense approval | Decision | `inbox` → `decision` | Decision template | approve / not | |
| OW-47 float funding (part) | Money task | `balances` | Grouping; float age as an aggregate | | |
| OW-48 period statement | Money task | `money` (after the pay run) | Single act plus the answer mark | 3: not sent, confirmed, not confirmed | |
| OW-49 daily money check | Alert | `inbox` daily | Aggregation by kind, with the oldest age | 4 kinds (T1) | |
| OW-50 final settlement | Money task | `hh-driver` › `end-employment` | Sequence: settlement lines in order | Loan remainder whole / instalments (T3) | |
| OW-51 reward approval | Decision | `inbox` → `decision` | Decision template | pending, payable, paid, cancelled | |
| OW-51 progress (part) | Watch | `rewards` | Aggregation: progress toward each goal | | |
| OW-52 ledger notes and voids | Money task | `ledger` | Sequence: rows by date, voided rows struck through with the reason | voided / live (T1) | |
| OW-53 export | Tool | `export` | Single act | 1 | |
| OW-54 archive | Watch | `month` (older than 90 days: "fetch from archive") | Same grid; the fetch state is shown | 2: on phone / in archive (T1) | |
| OW-55 consent mirror | Alert | `inbox`; `hh-driver` consent marks | Aggregation; status marks per purpose | given / withdrawn per purpose | |
| OW-56 notices before permissions | Setup | Notice sheet before each permission (find, camera) | One sheet per permission | 1 | |
| OW-57 map packs | Setup | `setup-all` (system step with progress); `hh-rules` storage | Chain (system node) | 3: not downloaded, downloading, ready | |

Every one of the 57 features has a spot: 63 rows, including 6 split parts.

## B2. The page map and the path structure

**Path structure: a forest of 4 trees with cross-links, that is, a graph whose spanning forest is the tabs.**
- The 4 tabs are the owner's 4 separate jobs: now, the day, money, the household. So there is one tree per job.
- Every feature has exactly one home node in its tree (B1).
- The inbox, alerts and the home cards are cross-links into the trees. A flag belongs to its day, to money and to the inbox, and a plain tree would force one of these homes and hide the others.
- Chosen over a single tree, which gives home too many children (more than 4), and over a free graph, which gives no predictable back path.
- Back always returns to the parent in the tree the page belongs to, after a cross-link too. (Navigation details are settled in B3.)

**Pages (40).** Things per page are listed in their order. Each page has at most 4 things.

| Tab / tree | Page id | Things (≤ 4) | Depth (taps from home) |
|---|---|---|---|
| home | `home` | State-dependent, see the table below | 0 |
| home | `inbox` | Urgent group · Daily group · Record group (each a count and rows) | 1 |
| home | `flag` | Summary (kind, grade, level) · Amount and rule line · Evidence link · Acts (confirm / dismiss) | 2 |
| home | `evidence` | Records and timeline · Proofs and integrity · Photos / readings · Plain explanation (English / Urdu) | 3 |
| home | `decision` | What and who · Evidence · Acts | 2 |
| home | `find` | Arrow and distance range · Map with both points · Call / WhatsApp | 1 |
| setup | `setup-signup` | Role · Passkey | before home |
| setup | `setup-invite` | Code / QR with countdown · New code | 1 |
| setup | `setup-face` | Code with countdown · What the driver does | 1 |
| setup | `setup-all` | All steps in order, done ones ticked (the reversible view of the chain) | 1 (2 from `household`) |
| day | `day` | Today's fused status · Timeline · Day evidence link | 1 |
| day | `month` | Grid of day marks · Legend counts · Archive fetch | 2 |
| day | `trip` | Route / stops · Distance, partial, waiting · Purpose / passengers | 2 |
| day | `live` | Map with point and ring · Staleness · Call | 1 from the home card; 2 from `day` |
| day | `driving` | Weekly score · Biggest change · All 9 metrics | 2 |
| day | `face-checks` | Today's check · List · 14-day gaps | 2 |
| money | `money` | This period (pay so far, stepper on payday) · Waiting payments · Balances link · Statement | 1 |
| money | `payrun` | Stepper · Current step body · Payslip lines | 2 |
| money | `payments` | Waiting · Done (by date) | 2 |
| money | `payment` | Timeline (A3.6) · Receipt · Acts | 3 |
| money | `record-payment` | Kind and method · Amount and receipt · Confirm | 2 (3 from `payments`) |
| money | `balances` | Advances · Loans · Float | 2 |
| money | `loan` | Plan · Instalments · Change plan | 3 |
| money | `rewards` | Budget and rules · Goals · Progress | 2 |
| money | `ledger` | Rows by date · Filter by period | 2 |
| household | `household` | Driver · Places and hours · Car and fuel · Rules and account | 1 |
| household | `hh-driver` | Profile and licence mark · Phones and consent marks · Face settings · End employment | 2 |
| household | `hh-places` | Places by kind · Shifts week strip · Checklists | 2 |
| household | `hh-car` | Vehicles · Fuel price · Driving settings · Spot check | 2 |
| household | `hh-rules` | Pay and rewards · Alerts · Account and data (delegates, export, recovery, map storage) | 2 |
| household | `edit-place` | Map · Name and kind · Radius | 3 |
| household | `edit-shift` | Week strip · Times and grace · Cap and preset | 3 |
| household | `edit-checklist` | Pause point / schedule · Steps in order · Publish | 3 |
| household | `edit-vehicle` | Profile · Assignment · Parking fence | 3 |
| household | `edit-rule` | One rule group's fields (pay, face, driving, fuel price, alerts) · Save | 3 |
| household | `delegates` | People · Record types · Invite | 3 |
| household | `export` | What is exported · Export | 3 |
| household | `recovery` | 3 paths | 3 |
| household | `end-employment` | Settlement lines · Loan remainder choice · Confirm | 3 |
| household | `spot-check` | Camera · Reading | 3 |

Overlays (not pages): the confirm sheet (money and deductions, with per-operation authentication simulated), the notice sheet (before a permission), the push banner and the toast.

**The deepest path is 3 taps from home.** Three paths reach it:
- `home` → `inbox` → `flag` → `evidence`
- `money` → `payments` → `payment`
- `household` → `hh-*` → editor

Every feature is reachable in at most 3 taps from home. Through a home card's cross-link, the urgent and payday items are 1 tap away.

**What `home` holds in each state of the owner's life** (things in order; ≤ 4):

| State | Home holds | Techniques and X |
|---|---|---|
| Fresh install | Nothing yet: the app opens on `setup-signup` (role and passkey). | Chain node 1, X 2 |
| Mid-setup | (1) The available chain steps, up to 3, ordered by what unblocks the driver's first duty: invite → driver's profile → accept → contract, then places → shifts → vehicle → pay settings → face code. A waiting step counts as one. (2) Progress "k of n" with a link to `setup-all`. (3) The Driver card, once a driver has joined. | Chain, X 13 (A3.5); aggregation for the progress line |
| An ordinary day | (1) Today: the fused status line (B1 OW-20, X 10), tap → `day` or `live`. (2) Needs you: a count per tier and the top item, tap → `inbox` (X 4). (3) Driver: call · WhatsApp · find. (4) Money: waiting payments and next payday (X 4, A3.6). | Fusion, aggregation, grouping |
| An urgent flag open | (1) Needs you moves to the top, in the urgent colour, with the urgent item itself (kind, time, one line, Open → `flag`). (2) Today. (3) Driver. (4) Money. A driver emergency replaces (1) with the emergency card (kind, time, place, Call). | Reduction on top of the aggregation; X 4 kept |
| Payday | (1) Today. (2) Money becomes the payday stepper (approve hours → run pay → release → record payment → driver answers) with the next step as the button, tap → `payrun`. (3) Needs you. (4) Driver. | Sequence coding, 5 steps plus stale |

## B3. Generic UI/UX, settled from the design skills

The generic questions are settled in `.harness\units\P42b-design-system.md`, which is adopted whole as part of this plan:
- where finished setup steps go
- the navigation pattern
- empty, error, offline and loading states
- wording tone in English and Urdu
- money and deduction confirmations
- touch, text, contrast and motion
- delight and its limits
- the one token set, and the component looks

A Sonnet reader wrote that file from the written guidance of `impeccable` (SKILL.md, reference `shape.md`, `foundations.md`, `clarify.md`, `delight.md`, `android.md`, `harden.md`), `ux-designer`, `web-design-guidelines` and `ui-ux-pro-max` (look-up only). Each decision there cites `skill file:line`.

Facts from the record that bind it:
- English first and Urdu available, right-to-left.
- Low-cost phones (1-2 GB).
- Offline is normal; loading and offline show **neutral**, never a guessed state (DEF:248).
- The app decides nothing and never accuses: flags are evidence for the owner.

**Where the design-system file yields to this plan** (the user's rulings outrank the skills):
- Its Q1 says home shows 1-2 chain steps. UR-A2 and B2 rule instead: up to 3 available steps, with the progress line, which keeps the cap at 4.
- Finished steps go to `setup-all`, reached from the progress line and from `household`. That is this plan's last tab; the file calls it "More".
- There are 4 tabs (B2), within its "at most 5".

**Its three open choices, settled here as generic:**
- Sentence case, in both languages.
- Western digits, in both languages.
- 3-digit grouping ("Rs 125,000").

The token **names** are fixed in §B4.3. Their values are in that file's §2, which the shell piece copies into `css/tokens.css` byte for byte.

## B4. Prototype build split (UR-A5)

### B4.1 What is built
- **Folder:** `prototype\owner-ui\`.
- **Code:** plain HTML, CSS and JavaScript. No build step, no package, no network fetch, no CDN, no web fonts.
- **Scripts:** classic `<script>` tags with globals, not ES modules, so that the page opens from `file://`.
- **Frame:** a phone frame of 360 × 780 CSS px, centred on a desktop browser; full screen when the window is narrower.
- **Clickable:** every flow in B1 and B2.
- **State switcher:** a small control outside the phone frame with fresh install, mid-setup, ordinary day, urgent flag and payday. It swaps the stand-in data snapshot and re-renders home, so the chain and each X can be seen working.
- **Language switch:** English / Urdu in the switcher; Urdu sets `dir="rtl"` on the frame. The Urdu text is a draft, marked so.

### B4.2 Files and owners (no file has two owners)

| Piece | Brief | Owns (only these files) | Reads |
|---|---|---|---|
| `shell` | `.harness\briefs\P45-shell.md` | `prototype\owner-ui\index.html`, `css\tokens.css`, `css\base.css`, `js\shell.js`, `js\components.js` | UI-PLAN §B2, §B3, §B4; `P42b-design-system.md` §2-§3 |
| `data` | `.harness\briefs\P45-data.md` | `prototype\owner-ui\data\ffi-stub.js`, `data\stand-in.js` | UI-PLAN §B1, §B2, §B4; `P42b-backend-surface.md` Part A |
| `home` | `.harness\briefs\P45-home.md` | `prototype\owner-ui\js\pages\home.js` (pages `home`, `inbox`, `flag`, `evidence`, `decision`, `find`) | UI-PLAN §B1, §B2, §B4 |
| `setup` | `.harness\briefs\P45-setup.md` | `prototype\owner-ui\js\pages\setup.js` (`setup-signup`, `setup-invite`, `setup-face`, `setup-all`) | same |
| `day` | `.harness\briefs\P45-day.md` | `prototype\owner-ui\js\pages\day.js` (`day`, `month`, `trip`, `live`, `driving`, `face-checks`) | same |
| `money` | `.harness\briefs\P45-money.md` | `prototype\owner-ui\js\pages\money.js` (`money`, `payrun`, `payments`, `payment`, `record-payment`, `balances`, `loan`, `rewards`, `ledger`) | same |
| `household` | `.harness\briefs\P45-household.md` | `prototype\owner-ui\js\pages\household.js` (`household`, `hh-driver`, `hh-places`, `hh-car`, `hh-rules`, `edit-place`, `edit-shift`, `edit-checklist`, `edit-vehicle`, `edit-rule`, `delegates`, `export`, `recovery`, `end-employment`, `spot-check`) | same |
| `check` (after all land) | `.harness\briefs\P45-check.md` | `prototype\owner-ui\CHECK.md` only | all of the above |

All seven build pieces start together; they meet only at the contracts below. Every page piece may also add its own CSS, but only inside its JS file (an injected `<style data-piece="<piece>">`), and only with class names prefixed by its piece name (`.home-...`, `.money-...`). The `check` piece starts when all seven report done.

### B4.3 Contracts (fixed before any builder starts)

**Load order in `index.html`** (shell writes it exactly so):
1. `css/tokens.css`
2. `css/base.css`
3. `data/ffi-stub.js`
4. `data/stand-in.js`
5. `js/shell.js`
6. `js/components.js`
7. `js/pages/home.js`, `setup.js`, `day.js`, `money.js`, `household.js`
8. an inline `MD.start()`

**Shell API: `window.MD`** (shell implements; pages only call it)
- `MD.registerPage(id, { tab, title: {en, ur}, render(params, ctx) })`
  - `tab` is one of `home`, `day`, `money`, `household`, or `null` for setup pages.
  - `render` returns an `HTMLElement`.
  - `ctx = { data: MD_FFI, lang, state }`.
- `MD.go(id, params)`: push a page; `MD.back()`; `MD.tab(tab)` (back goes to the tree parent, B2).
- `MD.rerender()`: re-render the current page after a data change.
- `MD.t(dict)`: returns `dict[MD.lang] || dict.en`.
- `MD.lang`: `'en' | 'ur'`.
- `MD.confirm({ title, body, confirmLabel, money: bool })`: returns a `Promise<boolean>`. With `money: true` it shows the simulated authentication step.
- `MD.notice({ title, body })`: the notice sheet before a permission. Returns a `Promise<void>`.
- `MD.toast(text)`; `MD.push({ tier, text, go: [id, params] })` (the simulated push banner).
- `MD.ui` (in `components.js`): builders that return elements.
  - `card({ title, body, tone, onTap })` and `chainStep({ title, sub, state, onTap })`. `tone` is one of `none`, `urgent`, `daily`, `record`, `ok`, `neutral`. `state` is `available`, `waiting` or `done`.
  - `countBadge(n, tone)`, `statusMark(tone, label)`.
  - `listRow({ title, sub, mark, onTap })`, `timelineRow({ time, title, sub, mark })`.
  - `stepper(steps, current)`.
  - `button({ label, kind: 'primary' | 'secondary', onTap })`.
  - `emptyState({ title, body })`, `offlineBanner(lastSync)`, `section(title, children)`.

**Data API: `window.MD_FFI`** (data implements; the stand-in for the core)
- Names that exist in `md-ffi` today, copied from `P42b-backend-surface.md` Part A. Each is marked `// md-ffi: exists` with its file:line and is stubbed with the same name and arguments. Examples are `register_device` and `Session.write_duty_started`.
- Names that ADR-001 plans and the FFI does not yet have, each marked `// ADR-001 planned`:
  - `query(viewId, params)` returns a view-state object.
  - `handle(command)` returns `{ ok, error?, effects: [viewId...] }` and changes the in-memory snapshot.
  - `ingest(batch)` is a stub that does nothing.
- `MD_FFI.setState(name)` switches the snapshot. `name` is one of `fresh`, `midSetup`, `ordinaryDay`, `urgentFlag`, `payday`. This is prototype-only and marked so.
- **View ids:** one per page id in B2 (for example `query('home')`, `query('flag', {id})`), plus `query('setup')` for the chain. Each view-state object holds only what its page shows. The data piece documents every shape at the top of `stand-in.js`, and page pieces read them from there.
- **Fixed shapes** (pages rely on these; other fields are free):
  - `home`: `{ mode: 'setup'|'day', today: {state, place, verdict, lateMin, lastSyncMin, neutral}, needs: {urgent, daily, record, top: {kind, text, id, tier}|null}, emergency: {kind, time, place}|null, driver: {name, joined, whatsapp}, money: {waiting, worst: 'none'|'within'|'past'|'notReceived', payday: {step, steps}|null} }`
  - `setup`: `{ steps: [{id, title: {en, ur}, state: 'done'|'available'|'waiting'|'blocked', page}], done, total }`. The order is the B2 chain order; home shows the first 3 that are not done or blocked.
  - `inbox`: `{ urgent: [item], daily: [item], record: [item] }`, where `item = {id, kind, title: {en, ur}, time, status, go: [pageId, params]}`.
  - `flag`: `{ id, kind, title, grade: 'hard'|'soft', level: 'L-hardware'|'L-unlocked'|'L-software'|'L-none', eligible: bool, amount, rule: {en, ur}, status }`.
  - `payment`: `{ id, kind, method, amount, steps: [{at, label, state}], answer: 'pending'|'past'|'notReceived'|'received'|'handedOver'|'postedNoAck'|'voided' }`.
  - Money is in PKR as integers. Times are ISO strings in Pakistan time.

- **The other view shapes are fixed here too, so page pieces can build in parallel.**
  - Every field may be `null`, which means "not known yet". Pages render `null` as the neutral state, never as zero.
  - `t` means a `{en, ur}` pair.
  - `decision`: `{ id, type: 'profile'|'phone'|'errand'|'leave'|'waiver'|'driverItem'|'advance'|'expense'|'reward'|'presence', title: t, who, time, evidence: [{label: t, value, photo?}], level?, version?, acts: [{outcome, label: t, kind: 'primary'|'secondary'}] }`
  - `evidence`: `{ flagId, records: [{time, label: t, value}], proofs: {integrity: level, witnessed: bool, chainOk: bool}, photos: [{label: t, src?, hash}], readings: [{label: t, typed, read}], explanation: t, fuel?: {gapLitres, gapRs, baseline: 'provisional'|'established', intervals} }`
  - `find`: `{ mode: 'live'|'close'|'lowAccuracy'|'noFix'|'ended', bearingDeg, distanceMin, distanceMax, ownAccM, driverAccM, parked?: {photo?, level}, secondsLeft, whatsapp }`
  - `day`: `{ date, today: <home.today shape>, events: [{time, kind: 'duty'|'trip'|'stop'|'checklist'|'errand'|'fuel'|'face'|'flag'|'correction', title: t, sub, mark, go?}], evidenceCount }`
  - `month`: `{ month, days: [{date, cls: 'present'|'late'|'noShow'|'rest'|'holiday'|'leave'|'absent'|'half'|'presentLate'|'orderViolation'|null, lateData: bool}], counts: {<cls>: n}, archived: bool }`
  - `trip`: `{ id, start, end, stops: [{time, place, waitingMin}], km, partial: bool, method: {matched, interpolated, unmatched}, purpose, passengers }`
  - `live`: `{ onDuty: bool, point: {lat, lng}|null, accM, ageSec }`
  - `driving`: `{ week, score, prevScores: [..4], metrics: [{key, label: t, value, avg4w, unit}], biggest: key }`
  - `face-checks`: `{ today: {state: 'verified'|'verifiedByEmployer'|'flag'|null}, list: [{date, time, state}], gaps14: n }`
  - `money`: `{ period: {from, to, paySoFar}, payday: {step, steps: [t]}|null, waiting: [<payment summary>], balances: {advances, loans, float}, statement: 'notSent'|'confirmed'|'notConfirmed' }`
  - `payrun`: `{ period, step: 0-4, hours: {total, flags: [{kind, n}], openDuty: n}, lines: [{label: t, amount, source}], revision, stale: bool, outcome: 'pending'|'paid'|'partlyPaid'|'voided'|'held' }`
  - `payments`: `{ waiting: [<payment>], done: [<payment>] }`
  - `record-payment`: `{ kinds: [..9], methods: ['bank', 'raast', 'wallet', 'cash'], payTo: {iban, raast, ref}, proposal: {amount, date, ref}|null }`
  - `balances`: `{ advances: [{id, amount, state}], loans: [{id, amount, outstanding}], float: {balance, oldestUnexplainedDays} }`
  - `loan`: `{ id, amount, plan: {version, instalment, count}, instalments: [{period, amount, paid: bool}] }`
  - `rewards`: `{ budget, cap, locked: bool, rules: [t], goals: [{id, title: t, target, progress, state: 'proposed'|'accepted'}], pending: [{id, title: t, amount}] }`
  - `ledger`: `{ rows: [{id, date, label: t, amount, note, voided: bool, reason?, kind: 'deduction'|'other'}] }`
  - `household`: `{ driver: {name, licence: 'valid'|'expiring'|'expired'}, places: n, shifts: n, vehicles: n }`
  - `hh-driver`: `{ name, photo?, licence: {number, expiry, state}, phones: [{id, approved: bool, lastSyncMin}], consent: [{purpose: t, given: bool}], face: {mode: 'off'|'selfie'|'match', perShift, randomRechecks, keepPhotos}, whatsapp }`
  - `hh-places`: `{ places: [{id, name, kind: 'home'|'parking'|'office'|'school'|'frequent', radiusM, fuelStation: bool}], shift: {days: [7 × 'work'|'rest'], start, end, graceMin, capH, overnight, split}, checklists: [{id, title: t, pausePoint, steps: n}] }`
  - `hh-car`: `{ vehicles: [{id, name, plate, fuelType, tankL, kmPerL, driver, fence}], fuelPrices: [{type, rs, from}], driving: {toleranceKmh, maxKmh, marginKmh} }`
  - `hh-rules`: `{ pay: {period, cut, floor, ackHours, advances: bool}, tiers: {urgent: [kind], daily: [kind], record: [kind]}, delegates: n, mapStorageMb }`
  - Editor pages read their item by `id` from the parent `hh-*` view and save with `handle`.
  - `delegates`, `export`, `recovery`, `end-employment` and `spot-check` read `query(id)`, which returns the fields their B2 things list names.
- **Page params:**
  - `{id}`: `flag`, `evidence` (flag id), `decision`, `trip`, `payment`, `loan`, `edit-place`, `edit-shift`, `edit-checklist`, `edit-vehicle`
  - `{date}`: `day`. `{month: 'YYYY-MM'}`: `month`. `{period}`: `payrun`.
  - `{group: 'pay'|'face'|'driving'|'fuel'|'alerts'}`: `edit-rule`. `{setup: true}`: an editor opened from the chain, which returns to `home` on save.
  - No params: all other pages.
- **Start and switcher (shell):**
  - `MD.start()` calls `MD_FFI.setState('ordinaryDay')` and opens `home`.
  - The switcher calls `MD_FFI.setState(name)`, then opens `setup-signup` for `fresh` and `home` otherwise.
  - Setup pages register with `tab: null`, and the shell hides the tab bar on them.
  - A push's `go` is `[pageId, params]`, as for inbox items.
- **Commands** (`handle`), each changing the snapshot:
  - `confirm_deduction{flagId, amount}`, `dismiss_flag{flagId}`
  - `decide{id, outcome}`
  - `approve_hours{period}`, `run_pay{period}`, `release_pay{period, outcome}`
  - `record_payment{...}`, `withdraw_deduction{entryId}`
  - `invite_driver{}`, `accept_profile{}`
  - `save_place{...}`, `save_shift{...}`, `save_vehicle{...}`, `save_rule{group, values}`
  - `start_find{}`, `end_employment{...}`
- **Stand-in content:** one household, one driver and one car, with realistic Pakistani names and places (Lahore). The five snapshots match B2's home table. Every flag kind group in LR §1.4a appears at least once across the snapshots.

**Token names** (the values are copied from `P42b-design-system.md` §2):
- colour: `--c-bg`, `--c-surface`, `--c-surface-2`, `--c-text`, `--c-text-muted`, `--c-border`, `--c-primary`, `--c-on-primary`, `--c-urgent`, `--c-on-urgent`, `--c-warn`, `--c-ok`, `--c-info`, `--c-neutral`, `--c-focus`
- type: `--font-ui`, `--font-urdu`, `--fs-xs`, `--fs-s`, `--fs-m`, `--fs-l`, `--fs-xl`, `--fs-num`, `--fw-regular`, `--fw-strong`, `--lh-tight`, `--lh-body`
- space and shape: `--sp-1` to `--sp-6`, `--radius-s`, `--radius-m`, `--radius-l`, `--shadow-1`, `--shadow-2`, `--tap-min`
- motion: `--dur-fast`, `--dur-base`, `--dur-slow`, `--ease-out`, `--ease-in-out`

Pages use only these tokens, never raw colours or sizes.

**Strings.** Each page piece keeps its strings inside its own file as `{en, ur}` pairs and renders them with `MD.t`. No shared strings file.

**Done for a build piece:**
- `node --check` passes on its JS files.
- Its pages register under exactly the ids above, and every page it owns renders in all five states without a thrown error.
- Its flows click through once the shell is present. A piece built before the shell lands checks itself with a ten-line local test page under the scratchpad, never inside the folder.
- It reports its files and any contract question, and never edits another piece's file. A contract gap is reported as `BLOCKED:` to the orchestrator.

**Done for `check`:**
- It opens `index.html` in the built-in browser at 360 × 780.
- It clicks every page in B2 in each of the five states, and in Urdu once.
- It writes `CHECK.md`: pages reached per state, errors from the console, taps from home per feature against B2, and anything not clickable. It fixes nothing.

### B4.4 Limits
- Each build piece: `token limit 2 M (expected about 0.8 M, basis r58-0104)`, kind build, Sonnet, effort medium. The basis is a Sonnet builder of one small script at 0.20 M; a page module is a few such scripts.
- `check`: `token limit 2.6 M (expected about 1.4 M, basis hc1-0110)`, kind run (judged), Sonnet.
- Sum of the brief limits: 7 × 2 M + 2.6 M = **16.6 M**.
- Skills: the page and shell pieces load none. The token values come from the design-system file, so no design skill is loaded by builders.

## B5. Scenario check (estimates from a plan against hypothetical scenarios, not a test)

Two Sonnet readers checked §B0-§B2 against the scenario files of P43 and P44:
- `docs\design\scenarios\P42b-check-owner.md`: all 82 owner scenarios.
- `docs\design\scenarios\P42b-check-driver.md`: 79 of 80 driver scenarios, and the 44 of 55 problems tagged owner or both. The driver-only problems are out of scope until the driver side is designed.

| Check | Solved | Partly | Not solved | Outside the product |
|---|---|---|---|---|
| Owner (82) | 44 | 30 | 2 (S039 service history, S075 owner instructions) | 6 |
| Driver, owner side (79) | 44 | 28 | 2 (S022, S031) | 5 |

Summed counts: the file's counts without the app → the reader's estimate with the plan.

| Measure | Owner | Driver, owner side |
|---|---|---|
| Steps | 459 → 246 | 363 → 260 |
| People to reach | 145 → 73 | 121 → 75 |
| Things to remember | 225 → 68 | 222 → 95 |
| Waiting | 68 → 20 | 111 → 36 |
| Error / dispute points | 273 → 119 | 245 → 127 |

### B5.1 Amendments the check forces (all within R1 features of the record)

They bring the page count from 40 to **43**. The builders are already running, so these go to them as a follow-up. Each piece's brief stays valid, and the additions below join its contract.

- **home** (`js\pages\home.js`)
  - New page `errand`: the owner requests or cancels an errand (OW-40 "requests or cancels errands"). It holds the place and time, a time-stamped status timeline (sequence coding), and Cancel. X is 8 errand states.
  - The home Driver card gains a fourth button, "Send errand". It stays one thing.
  - This solves owner S075 / P69, P76.
- **day** (`js\pages\day.js`)
  - New page `checklist-run`: the steps answered, the photos, and the missing required steps. It is reached from a checklist row on `day`.
  - Fuel-fill rows on `day` go to `vehicle`.
  - This covers checklist results, faults and condition photos (owner P37 part; driver P18, P19).
- **household** (`js\pages\household.js`)
  - New page `vehicle`, reached from a vehicle row on `hh-car`, which stays at 4 things. It holds the profile, the fuel log (fills and odometer readings), the km/L baseline with its "provisional" mark, and the service history (FUEL-027). It solves owner S039 / P33 and driver P14-P17, P48. Document due dates stay later.
  - `edit-shift` and `edit-rule` gain a valid-from date and the list of earlier versions (OW-10 "versioned with valid_from"; the pay rate's effective date).
  - `delegates` gains a fourth thing: "Decisions taken", a list by delegate (driver P20).
  - `export` gains filters by vehicle and driver.
  - `edit-checklist`: the starter templates include a vehicle-condition photo step.
- **money** (`js\pages\money.js`): `record-payment` shows the payee's masked account and the mismatch warning (PAY-043; owner P50).
- **data** (`data\stand-in.js`): stand-in records for every addition above, in the five snapshots.

**Contract additions to §B4.3:**
- `errand` {id or none}: `{ id|null, places: [{id, name}], at, state: 'requested'|'accepted'|'en_route'|'at_place'|'waiting'|'done'|'abandoned'|'cancelled'|null, steps: [{at, state}] }`. Commands: `request_errand{placeId, at}` and `cancel_errand{id}`.
- `checklist-run` {id}: `{ id, title: t, pausePoint, state: 'done'|'done_with_gaps'|'missed'|'in_progress', steps: [{label: t, type, answer, photo?, required, missing}] }`
- `vehicle` {id}: `{ id, name, plate, baselineKmPerL, baseline: 'provisional'|'established', fills: [{date, litres, rs, odoKm, full, flag?}], odometer: [{date, km, kind: 'shiftStart'|'shiftEnd'|'fuel'|'spotCheck'}], service: [{date, label: t, km}] }`
- Valid-from: `hh-places.shift.validFrom` and `.history: [{validFrom, summary: t}]`, and the same for `hh-rules.pay`. `save_shift` and `save_rule` take `validFrom`.
- `delegates`: `{ people: [{id, name, types: [..]}], decisions: [{time, who, what: t}] }`
- `export` params `{vehicle?, driver?}`.
- `record-payment.payTo` gains `masked` and `mismatch: bool`.

### B5.2 Not solved by the plan (need a definition decision, not a page)
- **Owner file:** P12, P22, P24, P25, P35, P36, P38, P74. Also partly P37: the keys handover at the end of employment. And the trip expense and allowance lines.
- **Driver file:** P12, P27, P38, P39, P45, P46, P50.
- The family view of the school run is "later" in the definition.

Each problem is named, with the page or feature it would need, in the two check files. They go to the orchestrator for the user. The plan does not add features the definition lacks.

## Journal (decisions, ruled out, corrections)
- 2026-12-08: the classification is a first-match decision list over the record's fields, so that anyone gets the same placement. Quantities are not values for X; thresholds are.
- Ruled out: grouping by domain at the home spot (worked set 1). It keeps apart what the system treats the same there.

DONE 2026-12-08 00:32 +0500

# P51 method extraction

Files: U = `docs\design\UI-PLAN.md` (583 lines), L = `docs\learning\P42-ui-learning-record.md` (461 lines). Both read in full. Not read (named in U, outside brief): `.harness\units\P42b-design-system.md`, `P42b-backend-surface.md`.

## 1. The method

User's method as settled (U:7-16):
- U:10 — "At most 3 to 4 things per page; this replaces the parked EMS "three things per page" rule. Owner side first."
- U:11 — "Classify features by nature first. Then the techniques, in the user's order: chain, grouping, aggregation; where they do not apply, feature fusion / dimensionality reduction, sequence coding; then a tree (or variant, forest, graph) for pathfinding."
- U:12 — "Each technique is chosen by what the representation must preserve and what it must convey."
- U:13 — "X = how many distinct values the **system** must still tell apart after a technique is applied, for that use case; the technique chosen must keep X and do its own job. X is not a perception limit."
- U:14 — "If every original value must be recoverable, the representation is reversible."
- U:15 — "The techniques are carried from numbers to app features as concepts."
- U:16 — "Generic UI/UX questions are settled from skills, with the source recorded here, never asked."

Classification (U:20-34): "A decision list, applied in order; the first rule that matches places the feature" (U:22). Seven classes, first match wins (U:24-32):
1. Decision — "An item raised by the driver or by the system's checks (not by the owner's own act) waits in a named pending / open state, and the owner alone picks its outcome" (U:26)
2. Setup gate — "Done once (or once per instance: per join, per permission, per model change), and another feature names it as a prerequisite" (U:27)
3. Standing rule — "The owner sets values the system applies later; a default exists or the feature is optional; set or edited on wish, on change or per period" (U:28)
4. Money task — "The owner starts an act that writes a pay-ledger record" (U:29)
5. Alert — "The system raises it and delivers it to the owner (push, digest item, notice, report)" (U:30)
6. Watch — "The owner opens it to read recorded state; nothing is written" (U:31)
7. Tool — "The owner starts an action now (a session, a call, a photo, a file, a recovery); no pending state, no money" (U:32)
Mixed features: "keeps one class and lists that part as "secondary"" (U:22); UR-A4 "The six mixed features are split. Each part goes to its own class, and one primary class is kept for the counts." (U:183)

Techniques, as written (U:44-52; columns: carried over / applies when / preserves / conveys / reversible):
- **Chain** (U:46) — "Features as nodes of a prerequisite graph (edge A→B when B lists A as prerequisite); the page shows only the first unfinished node(s); a finished node leaves the page". Applies: "done-once (class 2), with a stated prerequisite order, and completion is a recorded state". Preserves "the order and each node's done / not done". Conveys "what to do next" and how far along. Reversible: "Yes, as to the steps: the full ordered list stays reachable (one "all steps" view); the page view alone is not".
- **Grouping** (U:47) — "Features or items that share a subject (driver, car, day, money) or a class sit under one entry that shows a summary; pushing it opens the members, not aggregated". Applies: "members share a key, and one summary line is meaningful for the group". Preserves "membership; every member still reachable". Conveys ""this area exists, and its state"". Reversible: "Yes: nothing is merged, the members are one level down".
- **Aggregation** (U:48) — "Many items become one value: a count, the worst state, the latest, a sum of money". Applies: "items are comparable on one measure (count, order of urgency, money, time)". Preserves "only the chosen statistic". Conveys "how much / how bad, at a glance". Reversible: "No by itself; reversible as a pair (the aggregate on the page plus the list behind it)".
- **Feature fusion** (U:49) — "Several different features about the same object at the same time become one new representation carrying information from each (for example attendance verdict + open flags + live duty state → one "today" status)". Applies: "the features describe one object at one time and the combination has a defined meaning". Preserves "the joint state, as far as the fused code keeps its parts". Conveys "one combined answer instead of several". Reversible: "only if the fused code is one-to-one on the parts' values (each part still readable, e.g. a status with marks per part)".
- **Dimensionality reduction** (U:50) — "One item with many attributes is shown by the few attributes that keep apart what matters (a trip's 9 driving metrics → the score and the one metric off its average; an evidence package → kind, grade, amount)". Applies: "items have many attributes and only some of them separate the values that matter at this spot". Preserves "the separations that matter". Conveys "the gist of one item". Reversible: "No as a projection; reversible only by keeping the full record one level down".
- **Sequence coding** (U:51) — "Order (time or a state machine) is encoded as position: a timeline, a step number, an ordered list; repeats may be run-length coded ("5 trips")". Applies: "order is part of the meaning (a day, a handshake, an errand, a chain)". Preserves "order and adjacency; with counts kept, the repeats". Conveys "what happened, in what order, where it stands now". Reversible: "Yes if not truncated (run-length coding is reversible when the counts are kept)".
- **Tree / forest / graph (pathfinding)** (U:52) — "The navigation structure: tree = each screen has one parent, a path home → area → item → detail; forest = several roots (for example one tree per tab, or per driver); graph = cross-links where one item belongs to several homes (a flag belongs to the day, the money and the flag list)". Applies: "tree when each feature has one natural home; graph when items have several; forest when the owner has separate top-level jobs". Preserves "every leaf is reachable; depth = taps". Conveys "where things are and how to get there". Reversible: "Navigation loses nothing; "reversible" here means every node has a path back (parent links)".
- Judgement (U:54): "(a) it keeps the X values of A3 apart at its spot; (b) it respects the page cap of 3-4 things. A technique that keeps apart values the system treats the same fails "doing its job" (it spends page room on no difference)."

Definition of X and its procedure (U:56-85):
- U:13 (above).
- Spot — U:59 "One place on the path where a representation shows a set S of features or items: the home page, an area page, a list, a detail. X is computed per spot, because what the system does next depends on what is offered at that spot." (UR-A1 U:182 "X is computed per spot, not once per set.")
- Value — U:60 "One state or kind an item of S can be in, as named in the record's "States / values" column ... Where states co-occur on one item ..., a value is the tuple. Quantities (how many, how much) are not values; a threshold on a quantity is".
- Tells apart — U:61-66: two values are kept apart if any differs: "T1 backend: the system does something different (a different call, state transition, record or delivery ...)" (U:62); "T2 rulings: a ruling requires them kept apart" (U:63); "T3 offered act: the acts the system offers at this spot differ (confirm vs wait vs nothing to do)" (U:64); "If none differs, the two values are equivalent at that spot." (U:66). UR-A3 U:184 "T3 ... is part of "the system tells apart"."
- Procedure (U:69-73): "1. Name the spot and the set S. 2. List every value of S from the record (tuples where states co-occur). 3. For each value write its **signature** at this spot: (T1 effect, T2 ruling key, T3 acts offered here). 4. Group values with identical signatures. **X = the number of distinct signatures.** 5. Check the bottom spot: if a ruling needs every original value recoverable ... the deepest spot on that path must have X = all values, so its representation must be reversible."
- Pass test (U:75-79): "(i) it never shows two signatures the same way (it keeps X); and (ii) it does not spend separate shows on values with the same signature where page room is short (it does its own job); and (iii) it fits the 3-4 cap."
- Capacity (U:81-85): "a plain count: 2 classes (zero / not zero)"; "a count per tier: one class per tier"; "a chain node: one class per step and sub-state"; "a status badge: one class per state".
- Worked sets: flags U:87-103 (home X 4; flag list X 5; detail "all values", reversible); setup chain U:105-127 (X 13); payment handshake U:129-147 (home 4; detail 7).
- Things-per-page counting (U:195) — "The page cap of 3-4 counts the content blocks. The top bar (title and back) and the tab bar are chrome, not things."
- Journal U:579-580 — "Quantities are not values for X; thresholds are."; "Ruled out: grouping by domain at the home spot".

## 2. Format of technique and X per spot (B1 table)

Header (U:199): `| Feature (part) | Class | Spot(s) (page id) | Technique there | X at the spot | Why it passes · nearest alternative fails |`
Rows verbatim (U:201, 204, 220, 237, 245):
- U:201 — `| OW-01 sign-up | Setup | `setup-signup` | Chain node 1: one page, role and passkey | 2: owner / driver (T1: the other role's functions are unreachable) | One gate per page keeps the cap. A single onboarding form with every gate fails the cap. |`
- U:204 — `| OW-04 accept profile | Decision | `home` chain; `decision` | Chain at home. Reduction at the decision: 5 documents become thumbnails plus the integrity level, each image full-size one tap away | `decision`: 4 integrity levels (T2 INT-04) × new / changed version (T1) = 8; acts accept / decline | Reduction keeps the level and the version on one page. Full-size images fail the cap. |`
- U:220 — `| OW-20 today (part) | Watch | `home` Today card | Fusion of duty state, place, day verdict and data freshness into one line with marks | 10: off duty / rest; on duty moving / stopped / waiting × present or late; not started past grace; open past the cap; unknown (offline, loading: neutral) | Fusion keeps the parts as marks on one line. A colour dot fails (capacity 4). |`
- U:237 — `| OW-33 flag and confirm deduction | Decision | `flag` → `evidence`; confirm sheet | Reduction on `flag` (kind, grade, integrity level, amount, a one-line rule). Full package on `evidence`, reversible | `flag`: deduction-eligible or not × grade × level; `evidence`: all values (RL-06, INT-13) | The reversible pair passes. The summary alone fails A3.2 step 5. |`
- U:245 — `| OW-41 pay run | Money task | `home` Money card (payday); `money`; `payrun` | Sequence coding: the stepper hours → run → release → pay → driver answer | 5 steps plus a stale revision (T1) | The stepper keeps the order. A single "Run pay" button fails: it hides the hours approval. |`
Also: part rows are marked "(part)" (U:196); "Every one of the 57 features has a spot: 63 rows, including 6 split parts." (U:265). Per-spot X table form in worked sets: `| Spot | Acts offered there (T3) | Signatures (T1 / T2) | X |` (U:90); page table form `| Tab / tree | Page id | Things (≤ 4) | Depth (taps from home) |` (U:278); home states table `| State | Home holds | Techniques and X |` (U:332).

## 3. DR-01..DR-34 (all are driver-side features of L §2; they all concern the driver by definition)

Id | feature | L line | UI-PLAN mention
- DR-01 Join a household (PROF-007, -009) — L:184 — U none
- DR-02 Profile — L:185 — none
- DR-03 Permissions and disclosures — L:186 — none
- DR-04 Consent and contract — L:187 — none
- DR-05 Face enrolment — L:188 — none (L:89 cites "DR-05" for contract acceptance; a cross-reference inside L)
- DR-06 New phone — L:189 — none
- DR-07 Payout details — L:190 — none
- DR-08 Duty on and off — L:196 — none
- DR-09 Trip prompts — L:197 — none
- DR-10 Arrival check — L:198 — none
- DR-11 Navigation hand-off (MOV-049) — L:199 — U:156 "Driver coverage: 1 full (DR-11), 3 partial, 30 none."
- DR-12 Errands — L:200 — none
- DR-13 Checklists — L:201 — none
- DR-14 Add items for review — L:202 — none
- DR-15 Leave request — L:203 — none
- DR-16 Fuel fill — L:204 — none
- DR-17 Odometer readings — L:205 — none
- DR-18 Photo quality check — L:206 — none
- DR-19 Face check — L:207 — none
- DR-20 Emergency — L:208 — none
- DR-21 Parking photo — L:209 — none
- DR-22 Find-session notification — L:210 — none
- DR-23 Traffic alerts — L:211 — none
- DR-24 Call or WhatsApp the owner — L:212 — none
- DR-25 Payment handshake — L:218 — none
- DR-26 Period statement — L:219 — none
- DR-27 Deduction notice — L:220 — none
- DR-28 Pay view — L:221 — none
- DR-29 Advance request — L:222 — none
- DR-30 Expenses — L:223 — none
- DR-31 Rewards and progress — L:224 — none
- DR-32 Own records and evidence — L:225 — none
- DR-33 Driving figures — L:226 — none
- DR-34 Self-export and archive — L:227 — none
Notes: the record has no "rule" per DR row; each row has the columns "what the driver does or sees / who acts / how often / prerequisites / data in / data shown / states". The DR rows are not numbered rulings. Driver counts: "34 R1 driver features (DR-01 to DR-34)" (L:241); "9 later, out or rejected items" (L:242, listed L:230-238). Rulings that bind driver behavior: L:302-306 (never block the driver; no driver free text or voice; no pause control; persistent notification), L:310 (RL-06), L:312 (RL-27), L:313 (RL-22/RWD-09).

## 4. UI-PLAN statements about the driver side

- U:3 — "Part A ... Part B ... follows the user's answer on A3." Feature ids "OW-nn / DR-nn are the record's" (U:5).
- U:155-156 — "Owner coverage: 1 full (OW-24), 1 partial (OW-05), 55 none. Driver coverage: 1 full (DR-11), 3 partial, 30 none."
- U:166 — "native Kotlin with Jetpack Compose (Android) and Swift with SwiftUI (iPhone owner app), through UniFFI, with thin shells ... The Android shell is parked (BUILD-PLAN:133)."
- U:204 — OW-04 "the driver's profile" chain; U:119-122 chain steps "waiting for the driver's profile (T3: no act)", "waiting for the driver's contract acceptance".
- U:35 (observation) classes 1 and 5 "raised by the driver" (U:26).
- U:53, 112 — "Driver" card at home: "(3) Driver: call · WhatsApp · find." (U:336); `find` page U:285; `hh-driver` U:306.
- U:136-142 — payment handshake values "Received", "Not received", "Handed over" are the driver's answers; "the driver gets reminders" (U:141).
- U:225-227 — OW-24 WhatsApp present/absent; OW-25 per-phone sync.
- U:241 — OW-37 driver emergency, owner side.
- U:439 — `home.driver: {name, joined, whatsapp}`.
- U:524 — "`docs\design\scenarios\P42b-check-driver.md`: 79 of 80 driver scenarios, and the 44 of 55 problems tagged owner or both. The driver-only problems are out of scope until the driver side is designed."
- U:529, 533-539 — "Driver, owner side (79)": 44 solved, 28 partly, 2 not solved (S022, S031), 5 outside; measures table "Driver, owner side" columns.
- U:554 — `vehicle` page "solves owner S039 / P33 and driver P14-P17, P48"; U:552 — checklist-run "(owner P37 part; driver P18, P19)"; U:558 — `delegates` "Decisions taken ... (driver P20)".
- U:573 — "Driver file: P12, P27, P38, P39, P45, P46, P50." (not solved, need a definition decision).
- U:186 — UR-A5 prototype is "at phone size ... It proves structure and flow; the real app stays Kotlin and Swift." (owner prototype `prototype\owner-ui\`, U:375).
- Pairing: no statement in U on a driver pairing screen. Pairing-related items: `setup-invite` page "Code / QR with countdown · New code" (U:287); OW-03 "3: live, expired, used (T1: refused after 10 min or after use)" (U:203); OW-05 approve new phone (U:205); `setup-face` code with countdown "What the driver does" (U:288). Record: DR-01 join with code/QR (L:184), DR-06 new phone (L:189), OW-03 (L:68), OW-05 (L:70), DR-05 face enrolment (L:188); L:425 gap "what the driver sees while waiting for profile acceptance or new-phone approval ... invite entry error messages".
- Driver screens named (L:374) — "driver: progress view, wizard". Driver gaps L:421-448.
- Driver device facts: L:270 "Driver app: Android only, on the driver's own phone. Owner app: Android (the same app, owner role) or a separate iPhone app."; L:279 driver alerts "over the duty connection while on duty, otherwise at the next sync"; L:275 low-cost phones "1-2 GB, 32-bit ... Base install under 40 MB, PSS under 90 MB, cold start under 5 s"; L:286 "Fuel stops are short, with the driver standing outside. A reading must never block saving."; L:287 reading targets; L:290 "Literacy, age and education of either user: not stated."
- L:3 — "Owner side first" and L:3 "learning only: no design proposal, layout, classification verdict or recommendation."

## 5. Layout and visual conventions

In U:
- Page cap: 3-4 content blocks; "top bar (title and back) and the tab bar are chrome, not things" (U:195). Each page "at most 4 things" (U:276).
- Navigation: "forest of 4 trees with cross-links" (U:269); 4 tabs `home`, `day`, `money`, `household` (U:194, 270); "Back always returns to the parent in the tree the page belongs to, after a cross-link too." (U:274); "deepest path is 3 taps from home" (U:323); setup pages `tab: null`, "the shell hides the tab bar on them" (U:481); tab bar "4 tabs (B2), within its "at most 5"" (U:363); "Finished steps go to `setup-all`" (U:362).
- Overlays: "the confirm sheet (money and deductions, with per-operation authentication simulated), the notice sheet (before a permission), the push banner and the toast." (U:321)
- Home states (U:330-338) and tone values: `none`, `urgent`, `daily`, `record`, `ok`, `neutral` (U:423); chain step state `available`, `waiting`, `done` (U:423).
- Neutral rule: "loading and offline show **neutral**, never a guessed state (DEF:248)" (U:357); "The app decides nothing and never accuses: flags are evidence for the owner." (U:358); "Pages render `null` as the neutral state, never as zero." (U:447).
- Phone frame: "a phone frame of 360 × 780 CSS px, centred on a desktop browser; full screen when the window is narrower." (U:378)
- Language: "English first and Urdu available, right-to-left." (U:355); "Urdu sets `dir="rtl"` on the frame. The Urdu text is a draft, marked so." (U:381); strings as `{en, ur}` pairs, `MD.t` (U:417, 501); "Sentence case, in both languages. Western digits, in both languages. 3-digit grouping ("Rs 125,000")." (U:366-368); "Money is in PKR as integers. Times are ISO strings in Pakistan time." (U:444).
- Devices: "Low-cost phones (1-2 GB)." (U:356); "Offline is normal" (U:357).
- Tokens (names only here; values in the unread `P42b-design-system.md` §2, U:370): colour `--c-bg`, `--c-surface`, `--c-surface-2`, `--c-text`, `--c-text-muted`, `--c-border`, `--c-primary`, `--c-on-primary`, `--c-urgent`, `--c-on-urgent`, `--c-warn`, `--c-ok`, `--c-info`, `--c-neutral`, `--c-focus`; type `--font-ui`, `--font-urdu`, `--fs-xs/s/m/l/xl`, `--fs-num`, `--fw-regular`, `--fw-strong`, `--lh-tight`, `--lh-body`; space/shape `--sp-1` to `--sp-6`, `--radius-s/m/l`, `--shadow-1/2`, `--tap-min`; motion `--dur-fast/base/slow`, `--ease-out`, `--ease-in-out` (U:494-497). "Pages use only these tokens, never raw colours or sizes." (U:499) No numeric touch size, type size or colour value appears in either file.
- Generic UX settled in `P42b-design-system.md` (U:342-350): finished setup steps, navigation, empty/error/offline/loading states, wording tone EN/UR, money and deduction confirmations, "touch, text, contrast and motion", delight, token set and component looks. Built with `impeccable`, `ux-designer`, `web-design-guidelines`, `ui-ux-pro-max` look-up only (U:352).
- Components (U:422-428): `card`, `chainStep`, `countBadge`, `statusMark`, `listRow`, `timelineRow`, `stepper`, `button` (`primary`|`secondary`), `emptyState`, `offlineBanner`, `section`.
- Prototype: "plain HTML, CSS and JavaScript. No build step, no package, no network fetch, no CDN, no web fonts." classic `<script>` globals (U:376-377).
- Yield rules vs design-system file: U:360-363.
In L:
- L:271 — "Pakistan; English is the primary language, Urdu available. Every driver-facing notice, explanation and evidence bundle exists in both."
- L:272 — "shells hold Urdu and English text; frozen bilingual bundles where text is hashed".
- L:273 — "Urdu map labels (Nastaliq) in MapLibre are not verified."
- L:274 — shells native, "render view-state records".
- L:278 — maps offline, "OSM attribution on every map view".
- L:281 — "A persistent notification shows whenever capture runs; no hidden mode".
- L:282 — per-operation authentication for money and flag confirmations.
- L:297-300 — "three things per page" parked at the time; PR-13/UR-21 "simple, specific", PR-12 English first Urdu available, PR-10 "efficient, fast, smooth, cheap to run".
- L:373-378 — gaps: no screens/navigation; Urdu choice/switching, right-to-left layout, numerals and date format, Roman Urdu, who writes Urdu "not stated"; screen sizes, minimum Android/iOS "not stated"; accessibility: "Text size, contrast, screen reader, touch targets: no requirement exists."

DONE

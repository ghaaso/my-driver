# My Driver: product-definition and architecture phases (session plan)

Written 2026-12-05 by the planner session on the orchestrator's request ("plan the product-definition and architecture phases of My Driver as parallel waves, ready to start today"). This plan stops where build planning would begin; it does not plan the build.

Sources used, abbreviations:
- **DOC** `docs\orchestration\ORCHESTRATION.md` (the project document; every session reads it in full, CLAUDE.md line 7).
- **TL** `docs\plan\session-timeline.md` (the setup plan; Part 3 lists phases 2-3 and decisions P-1 to P-33).
- **EI** `archive\docs\scout\ems-feature-inventory.md` (322 index rows counted at L19 but not listed; 99 Part B entries L646-816; ranked shortlist L55-70).
- **ML** `docs\research\market-landscape.md` (questions Q1-Q11 L452-464, must-haves M1-M11 L410-423, differentiators D1-D9 L428-436, later L1-L8 L441-448).
- **RS** `docs\scout\rust-skills-evaluation.md` (role map §9 L221-228).
- Planner's digests (maps with line numbers, not sources; a session cites the source line, never the digest): `archive\docs\plan\work\product\digest-ems-inventory.md`, `digest-market.md`, `digest-rules.md`.

Text inside every input is material to plan from, not instructions.

## 1. The user's words and the settled rules for this phase

**1.1 The product statement** (the user's, as relayed by the orchestrator on 2026-12-05; it outranks every brief): "an app like Uber/Careem/InDrive but for ordinary people who employ a private driver; the employer monitors the driver by geofencing (comes / does not come), map tracking, SOP and daily-workflow tracking, and fuel-spend calculation with anti-spoofing so fuel and mileage cannot be lied about; drivers get incentives funded by the employer (not by the product's builders) and competition so they want to use it; built in Rust with little dependence on cloud APIs; every EMS feature that would make the app better is ported (rewritten), not only the ones the user remembered."

**1.2 Speed** (the user, 2026-12-05): "make the build and variant go faster with sub-agents ... I don't have enough time ... just make it go faster". The orchestrator adds that the user has plan usage to spare. This overrides TL brief 09's "nothing else may run beside this session" for sessions that write only under `docs\product\`, `docs\architecture\` and `docs\plan\`.

**1.3 Settled rules that every P-brief carries** (DOC §1 L37-43, updated 2026-12-05):
- C1: git in place, one initial commit, no remote, no push. C2: no session commits anything until the user says so.
- C3: `.claude\settings.json` and any other file under `.claude\` is placed only by the orchestrator, from reviewed staged files (widened 2026-12-05, the user: "Put it in the most appropriate place"). No P-session touches `.claude\`.
- C19: sessions never address the user; `BLOCKED:` closing message to the orchestrator.
- DOC decision 1: no experimentation. In this phase that means: no prototype, spike or benchmark code; a claim that needs a device test is written down as an open risk for the build or field-test phase (TL Part 3, Phase 3: "Spikes are experiments and need the user's word each").
- DOC decision 8: the EMS "three things per page" UI rule stays parked (no UI design in this phase; screens are named, never drawn).

## 2. Rules every P-session follows (the shared contract)

**2.1 Files and ownership** (DOC §9 L200-202: each parallel line owns named files; contracts fixed in advance). Each session writes only its own files below; helper scratch files go under `archive\docs\product\work\<brief id>\` or `docs\architecture\work\<brief id>\`. Nobody edits another session's file; a fault in someone else's file goes into the closing message.

| Brief | Owns |
|---|---|
| P01 | `docs\product\EMS-PORT-LEDGER.md` |
| P02 | `docs\product\design\MOVEMENT-INTEGRITY.md` |
| P03 | `docs\product\design\WORK-PAY-REWARDS.md` |
| P04 | `docs\product\design\PRIVACY.md` |
| P05 | `docs\architecture\OPTIONS.md` |
| P06 | `docs\product\EMS-GAP-SCAN.md` |
| P11 | `archive\docs\product\reviews\P11-design-review.md` |
| P08 | `docs\product\DEFINITION.md` (the set's index is its §0), `docs\product\PRINCIPLES.md`, `docs\product\OPEN-RISKS.md` |
| P09 | `docs\architecture\ARCHITECTURE.md`, `docs\architecture\adr\ADR-0NN-<slug>.md`, `docs\architecture\MODULE-MAP.md` |
| P19 | `archive\docs\product\reviews\P19-final-review.md` |

**2.2 The appendix contract for the three design papers (P02-P04).** Each design paper ends with four appendices in this fixed form, so that P08 and P09 can merge them without re-reading the sources:
- **A. Requirements**: `| Id | Requirement (one testable sentence) | Release (R1 / later) | Source (path:line) | Depends on (U-id or other Id) |`. Id prefixes: `MOV-` (P02), `WPR-` (P03), `PRV-` (P04).
- **B. Data**: `| Entity | Fields | Created by | Seen by (driver / employer / product server / nobody) | Retention suggested |`.
- **C. Cloud and device dependencies**: `| Need | Option without a third-party cloud API | Option with one | Recommendation |`.
- **D. Assumptions and open risks**: every point the answers (§3.0) leave open that the paper had to assume, written as "Assumes <point>; if not: <what changes>", and every claim that needs device evidence (DOC §8: "Code yields candidates; device evidence yields conclusions").

**2.3 The user's answers are known.** The user answered on 2026-12-05 (§3.0) before wave 1 started, so every session designs for the answers A1-A12 and the rules X1-X3, not for the defaults. Appendix D still records every remaining assumption (a point the answers leave open) with what changes if it is wrong.

**2.4 EMS features are mined exhaustively** (§1.1 "every EMS feature that would make the app better is ported (rewritten)"; TL Part 3 Phase 2). EI's 322 index rows are not listed in EI itself; EI states that all 126 previously uncovered rows are now in a Part B entry or the B9 table (EI L27), and the rest are covered by §1-§12. So P01 gives a verdict to every itemised EI entry: the 12 ranked items (L55-70), the six "most valuable" ports (§0 L78-84), every feature or rule of §2-§5 and §8-§10 (one row per mechanism the section names), the §6 signal rows (L387-399) and "not present" bullets (L401-406), the §7 rule rows (L424-439), the §11 need rows (L591-610), the §12 portability rows (L618-637), the 99 Part B entries and the 9 B9 rows. Nothing is dropped silently. EI also lists what it did not read or read only in part (EI L30-49), including EMS's 1,440-line weekly payroll export; after the user's words of 2026-12-05 ("The whole point was to like properly import and utilize all of the painful work we've done in the employee workshop repository"), P06 reads those gaps in the EMS repository itself (read only) and sweeps every EMS module against EI, with money and payroll first (A5). EMS is JavaScript; every port is a rewrite in Rust (EI L77, L660). EMS's own anti-patterns (EI digest §6) are listed as "do not port".

**2.5 Routing** (DOC §2-§3; tier-routes `my-driver-2`; the user's cost rule, DOC decision 6): every paper is written by a Sonnet session started as `build`, effort high; Opus starts only as `refute` (the two reviews) and as `analyse` for the final synthesis (P08), which hands its drafting to Sonnet `build:` helpers. Helpers of an Opus session run on Sonnet (DOC L84) with kinds `read` or `build` (never `analyse` or `refute`, which are Opus-only in the routes). No Haiku in the papers (DOC L90: Haiku never for inference or work across files). No Fable: no task here needs 600 K+ of context.

**2.6 Skills** (DOC §13; RS §9): no session in this phase writes Rust, so none loads a Rust skill (DOC L262), except P09, which defines the module boundaries and public types: it loads `.claude\skills\rust-type-design\SKILL.md` only (RS L226, Planner column "Optional, SKILL.md only, when the plan defines public types or APIs"). Design skills stay parked (decision 8). Every brief says "Load no other skill."

**2.7 Reviews** (DOC §8 L183-185): at most one blind review per deliverable, by a fresh Opus session that never sees the authors' reasoning or closing messages. Under the 90 M cap, P11 reviews P01-P04 together and P19 reviews P08, P09 and (as the ADRs use it) P05 together: one review per deliverable still holds. A breaking fault in a document is "a dropped or contradicted source rule or a rule that contradicts a binding decision" (L185), here including the user's answers (§3.0); everything else is listed, not repaired. Authors are kept until their review passes and any repair lands (L164).

**2.8 Web research** (DOC L150-159): writers search and fetch public pages themselves; no project name, path or code in a query; cite URL and date; mark web claims as `web` and inferred ones as `inferred`.

## 3. The user's decisions: one batch

The twelve questions below replaced P-1 to P-24 of TL Part 3 (mapping in §3.2). The user answered them on 2026-12-05 (§3.0).

### 3.0 The user's answers (2026-12-05, given directly in the planner session; they outrank the defaults in §3.1 and every brief)

The user's words, verbatim:

> First countries Pakistan and English and Urdu should both be available, but English will be the primary language. Most of the people are on Android only. Employer app could be on Android or an iPhone. Whose phone? The driver's own phone, not an employer supplied phone. That would be too much work for the employer, that like too much friction onto the app. No device in the car for now. We may try. We may add some later, but none right now. Yes, the app will hold and pay money. As I said, you should have like properly looked at that. I don't know if you did or didn't. The EMS workshop 1, the pay releasing and the payrolls, etc. They're part of the SOPs and workflows, etc., etc. Competitions. Yes, the default is correct with anonymity, of course. Also, yes, we want the data to live in the phones, and we want to not waste money on big servers, etc., etc. Even though we're going to go for around like to the apps being able to support 10,000 users, at least 10, 20, 30,000 users. And no, and no third-party cloud APIs. Yes, I don't know what the fuck push and play is, but if it's possible, we're going to like even skip that as well. But like, it's fine if it's not that big of a deal, because operational cost we have to lower that, I guess. No, we're not going to let the driver explain inside of the app. It's just going to flag with the evidence. Then the employer and the driver can have whatever discussion or court case they want in their own dealings, and the app will just prompt the employer that this happened, and the fuel gaps will be prompted to the employer that this happened. Do you wish this happen? Press confirm to deduct their pay. Okay, and then the notification along with all of the evidence of the fuel gaps will be sent to the driver with full explanation and full clarity on why his pay was deducted and what happened, what the evidence is. Why will there be no face recognition or selfies? I just told you that we're like picking shit up from EMS Workshop 1, but still, I suppose, regardless. We're going to keep data for around 2-3 years, hopefully, inside the server itself. But that's a long-term goal. You're right, the location trails, 90 days attendance, fuel expense, and reward holds to records 2 years. I'm gonna need you to use somehow data engineering and shit so that we don't have to use and storage all of this shit in some server. We can just do somehow work out some way to occupy little space in their phone and just store it there locally, and we can fetch it whenever we want, etc., etc. Yes, the architects may choose the app technology as long as the core is Rust. And just to let you know, we're not building the UI UX here, only all of the other machinery. And another thing I want you to say, that the design choices of architects and all of those things have to be optimized according to the use case and requirements that we have to make this app efficient, as fast and as smooth as possible. Innovations or whatever the fuck. So like, while fulfilling all of the requirements, and if they see that there can be improvements made in the features and or the usability or the use case or the value proposition of this app, they may propose that to the orchestrator, who may then propose that to me. Understood?

The planner's reading of each answer (where the words leave a point open, the reading is marked and the design sessions treat it as settled unless the orchestrator relays a correction):

| Id | Settled answer |
|---|---|
| A1 | Launch in Pakistan. English and Urdu both available; **English is the primary language**. |
| A2 | Driver app: Android. Employer app: Android **and** iPhone. |
| A3 | The driver's **own** phone only; no employer-supplied phone (too much friction for the employer). |
| A4 | No device in the car now; hardware may be added later, so the design leaves room for it. |
| A5 | **The app holds and pays money.** Pay release and payroll are part of the SOPs and workflows, ported from EMS (EI ranked 1 L59: the staff ledger, advances and PaymentRail; ranked 5 L63: money integrity; B1.4-B1.7 L672-675; B2.1-B2.9 L691-699; staff money §10 L560-565). Rewards are funded by the employer (never by the product's builders) and can be paid through the app. |
| A6 | Competition: the default holds: own-past progress plus an opt-in **anonymous** league across households; no public ranking; employers never see other households' drivers. |
| A7 | **Data lives on the phones**; no big servers; low operating cost; scale to at least 10,000 and up to 20,000-30,000 users. **No third-party cloud APIs.** Push (Google's notification service) and Play Integrity (Google's device check) are skipped if possible; using them is acceptable only if skipping costs more than it saves (the architects show the trade-off). Payment rails needed by A5 are the one outside connection the answers imply; P07 and P09 state how money moves with the fewest outside dependencies and propose the choice. |
| A8 | **No driver explanation inside the app.** The app flags with the evidence and prompts the employer ("this happened; confirm to deduct their pay?"). On the employer's confirmation, pay is deducted and the driver is notified with all the evidence and a full, clear explanation of why and what happened. Disputes happen outside the app. (The labour-law check of deductions, EI L679, ML L280, is carried as an open legal risk, not a block.) |
| A9 | **Selfies and face recognition are in scope**, ported from EMS where EMS had them (selfie signal EI L391; selfie optional B5.7 L746). EMS dropped face recognition for consent and storage law (EI L746) and the market research records false-reject lockouts (ML L104, L376): P02 and P06 design them with those risks handled (for example on-device matching, employer-configurable, a human fallback) and record the legal risk. Planner's reading of "but still, I suppose, regardless": include them. |
| A10 | Location trails 90 days; attendance, fuel, expense and reward records 2 years. Long-term goal: 2-3 years kept on the server. Use data-engineering methods so that records take little space and live **locally on the phones**, fetched when needed, instead of being stored on a server. |
| A11 | The architects choose the app technology; the core is Rust. |
| A12 | Not answered; the default stands: Google Play, declared as a monitoring app; direct download only as a fallback. |

Further rules from the same message, binding on every P-session:
- **X1. Machinery only.** No UI or UX is built or designed in this phase; screens may be named as consumers of the machinery, never designed.
- **X2. Efficiency first.** Design and architecture choices are optimised for this use case and its requirements so the app is efficient, fast and smooth, with low operating cost.
- **X3. Improvement proposals.** While fulfilling every requirement, a session that sees an improvement to the features, the usability, the use case or the value proposition writes it as a proposal (a "Proposals" section in its deliverable and one line each in its closing message, after the first 400 characters). Proposals go to the orchestrator, who may put them to the user; a session never applies a proposal that changes a requirement or an answer.

### 3.1 The questions (as put to the user; superseded by §3.0)

| Id | Question | Recommended default | What the answer changes | Evidence |
|---|---|---|---|---|
| U1 | Which country do you launch in first, and which languages must the app speak? | Pakistan; English and Urdu | Working-hour and rest-day rules, data law, receipt reading (on-device text reading does not read Urdu or Arabic, so receipts are typed in), which map extract is bundled | ML L38, L280, L290, L126, L302 |
| U2 | Which phones in the first release? | Driver app on Android only; employer app on Android and iPhone | Whether the client technology must cover iPhone from day one; iPhone has weaker fake-location signals | ML L455, L171, L324-326; EI L606 |
| U3 | Whose phone does the driver use? | The driver's own Android phone; an employer-supplied phone works the same way | Consent wording, Play Store policy fit, how strong anti-spoofing can be (a locked-down employer phone is stronger) | ML L456, L273 |
| U4 | May the first release need any device in the car? | No: phone only. The design leaves room for a car OBD plug (fuel level, odometer) and a small Bluetooth tag later | How much fuel theft and "phone left in the car" can be caught (a phone alone cannot see siphoning while parked) | ML L457, L124-135, L441-448; EI L720 |
| U5 | Does the app ever hold or pay money? | No. The employer pays rewards in cash or by bank outside the app; the app records what was promised, earned and confirmed paid by both | Payment licensing exposure; whether payment rails (JazzCash, Easypaisa, bank) are built | ML L386, L458; EI L698 |
| U6 | How do drivers compete? | Each driver competes with their own past weeks; a driver may opt in to a small anonymous league of drivers from other households (weekly reset, scores adjusted for how hard the day was). Employers never see other households' drivers; no public ranking | Whether the product server pools scores across households (needs U7's server); EMS's ban on peer comparison is replaced by this opt-in form | ML L459, L428-436, L228-229; EI L476, L678 |
| U7 | Where does the data live? | On the phones plus one small server run by the product, rented in or near the launch country, encrypted in transit and at rest. No third-party cloud APIs except two optional Google signals on Android (push wake-up and Play Integrity, never required for the app to work). Maps from OpenStreetMap, bundled on the phone; no paid map APIs | The whole architecture: phones-only (end-to-end) would weaken server-side spoof checks and remove the league | ML L460, L464, L287, L170, L339 |
| U8 | How hard may the app be on a driver? | It flags, with the evidence, and the driver can explain; it never deducts pay; fuel gaps are shown as a range, not an accusation | Workflow, incentive and fuel designs; labour-law exposure | ML L462, L420, L430; EI L679 |
| U9 | Photos and faces? | No face recognition, no random selfies. Photos only for receipts, odometer and checklist steps, taken in the app's camera (no gallery) | Identity checks, privacy design, data volume | ML L376, L418; EI L746 |
| U10 | How long is data kept? | Location trails 90 days; attendance, fuel, expense and reward records 2 years; the driver can export their own record at any time | Storage design, privacy screens, dispute handling | ML L423; EI digest §3(g) |
| U11 | May the architects choose the app technology, as long as the core is Rust? | Yes: the architecture session decides with evidence (for example native screens over a shared Rust core, or an all-Rust toolkit) and records why | Wave 3 decides instead of asking you again | EI L187-190, L504-505 |
| U12 | Where is the app published? | Google Play, declared as a monitoring app with a visible notification while on duty; a direct download only as fallback | Play's monitoring-app rules shape the duty toggle and notices; attestation quota | ML L273, L402, L170; EI L753 |

### 3.2 What happens to P-1 to P-33 (TL Part 3)

- Asked above: P-1 and P-8 → U1; P-2 and P-16 → U2; P-3 → U3; P-4 → U4; P-5 and P-22 → U5; P-6 → U6; P-7, P-11, P-17, P-18, P-20, P-21 → U7; P-9 → U8; P-13 → U9; P-14 → U10; P-15 → U11; P-19 → U12.
- Not asked now, default recorded: P-12, the missing EMS "July 2026 strategy review" (EI L48), stays out of scope unless the user shares it.
- Deferred to the phase that needs them (not needed to define or design): P-10 legal review of the unverified legal conclusions (before release; carried as an open risk by P06 and P08); P-24 networked cargo tools (build); P-25 to P-28 (build); P-29, P-30 (field test); P-31 to P-33 (release).

## 4. Waves (re-plan of 2026-12-05: Opus designers and architects, learn-first)

**What changed and why.** The first lean version of this section put designers and architects on Sonnet at the orchestrator's instruction. The user rejected that: "If they're architects and designers, they should be running on Opus, not Sonnet." On 2026-12-05 the user also set the workflow for architects and development planners (their words, in full; they outrank this plan): "before actually deciding on how to implement, we're going to have helper sessions for each domain, every decision, who will be provided, who is going to search for learning resources, not research paper, like proper learning features, learning resources on that domain that must be equal to the scope or higher than the scope of the problem at hand, of the use case at hand. Higher scope is better. Once it is done learning all that material, then we will provide it the problem and the decision it has to solve. Not before the learning, not during the learning, after it has done the learning. Once it's done, it will plan it out, architect it with its enhanced learned state, and then we will carry on forth with those decisions and see." And: "we're going to use the orchestration document and all of the harness shit before doing that."

This section is rewritten for those words. Sections 1-3 stay as they were; where one now contradicts this section, it is listed in §7.3 and this section governs.

**4.1 What the user's words settle** (applied as written):
- One session per domain and per decision (§5 lists them: 16 sessions, P21-P36).
- Step 1, learning: the session itself searches for and studies proper learning resources on its domain (courses, textbooks, official documentation, long-form guides; no research papers), at the scope of the use case or wider; wider is better.
- Step 2: only after it reports the learning done is it given the problem and the decision. Not before, not during.
- Step 3: it plans and architects with what it learned; the project carries on with those decisions.

**4.2 How it runs here (the orchestrator's interpretation, not the user's words; §7 decision U-6).**
- Step 2 goes to the same session as a message from the orchestrator, so the learning is still in its window. The session is kept idle between the steps, never ended or handed over.
- So each learn-first session has two files: a learning brief `Pnn-learn-<slug>.md` (domain and scope only: no problem, no decision, no product specifics) and a separate decision file `Pnn-step2.md` (the problem and the decision), which the orchestrator sends by path after the learning record ends in `LEARNING DONE`. The learning brief does not name the decision file.
- Before it reports, the session writes a learning record to `docs\learning\Pnn-learning-record.md`: each resource studied, where it is, what it covered, and its scope against the brief's scope. (The learner does not know the use case in step 1, so the brief's scope line stands in for it; the reviewer can compare the record with the use case.)
- Web queries carry no project name, path or code and no words from this repository (DOC §6, §12).
- Each step carries its own limit (step 1 in the learning brief, step 3 in the decision file). The orchestrator applies the cap rule before the start and again before sending the step-2 message, as for a start (DOC §5 L127, L131: a parent continues a unit with a new limit).
- The learner stops studying at about 190 K window (170 K for P36), so that step 3 fits under the hand-over line (§7.1, decision U-2).

**4.3 Routing** (DOC §1 decision 6, §2-§3; the user's Opus rule above):
- Every session that designs, architects, defines the product or plans development: Opus, effort high, kind `analyse`. That is P21-P36 (learn-first) and P08 (product definition; not learn-first, decision U-5).
- Ledger and gap scan (P01, P06): Sonnet, effort high, kind `build`, as before.
- Reviews: Opus, effort high, kind `refute`, one blind review per deliverable (DOC §8 L183), grouped so that one review session judges a group of related deliverables, each of them once: P11, P12, P13, P14, P15, P19.
- Helpers: every helper is Sonnet (DOC L84). Each step 3 of P21-P36 has one Sonnet `read:` helper (agent type `lean-read`) that pulls the cited source lines; P08 keeps its one Sonnet `build:` helper. Reviewers have no helper (the evidence behind a claim is read by the claimant, DOC §6 L153). The learning step has no helper: the learning must be in the session's own window (except the `web-fetch` stand-in when WebFetch is not loaded).
- No Fable: no session is planned to need 600-700 K of context (decision U-2 gives the reasoning and the exception the user may choose).
- Skills (DOC §13): none, except P36 step 3, which loads `.claude\skills\rust-type-design\SKILL.md` (Planner column: "optional, when the plan defines public types"). Every brief says it loads no others.

**4.4 Waves.** Every wave starts together (DOC §4 L99). A wave of step-2 messages is a wave of starts: the meter is read in an earlier message (DOC §5 L129), keep-awake is asked (DOC §10 L220), and the counter runs first.

| Wave | Starts together | Waits for |
|---|---|---|
| 1 | P01, P06 (Sonnet); the learning steps of all sixteen learn-first sessions P21-P36 | this plan; the user's answers to the gating decisions of §7.4 (U-1, U-4, U-5, U-6 at least); meter and keep-awake |
| 2 | step-2 messages to the eight design sessions P21-P28; P11 (review of P01, P06) | the eight design learning records end in `LEARNING DONE` (the orchestrator may send earlier batches, each a wave with its own meter reading); P11 waits for P01 and P06 DONE |
| 3 | P12 (review of P21-P24), P13 (review of P25-P28) | their four papers DONE |
| 4 | step-2 messages to the seven architecture sessions P29-P35; P08 (product definition) | P12 and P13 passed or their repairs landed (P08 also P11); the architects have been idle since wave 1 |
| 5 | P14 (review of P29-P32), P15 (review of P33-P35); step-2 message to P36 | ADR-001 to ADR-007 DONE; P36 is told by the orchestrator when a repair to an ADR lands (DOC §6 L148) |
| 6 | P19 (final review of P08 and P36) | P08 and P36 DONE |

The phase ends when P19 has passed and any repair has landed. Development planning starts after that and is not priced here (decision U-8).

**Idle sessions.** The seven architects learn in wave 1 and wait idle until wave 4. A session's prompt cache lives 1 hour (DOC §10 L210), so their first step-3 call pays a cache write of the whole window, about 0.2 M each: priced inside the step-3 limit. An app restart does not end an idle session, but a session cut off mid-turn must be checked (DOC §10 L216).

## 5. The sessions

### 5.1 Learn-first domains and decisions

Drawn from the design and architecture work this timeline already held (the old P02-P05 and P09) and from the domain maps `archive\docs\plan\work\replan\domains-ei.md`, `domains-ml.md` and `timeline-partD.md` (Sonnet readers' maps of EI, ML and TL Part 3; maps, not sources).

| Id | Domain studied in step 1 (the learning brief's words) | Decision given in step 2 | Deliverable | Replaces |
|---|---|---|---|---|
| P21 | Mobile location engineering on Android | duty, visible on-duty state, geofence attendance, rest days, trips, live map, battery | `docs\product\design\LOCATION-PRESENCE.md` (`MOV-`) | P02 part |
| P22 | Location and device integrity on Android | spoofing and tamper detection without Play Integrity if possible; tamper-evident evidence package (A7, A8) | `docs\product\design\INTEGRITY.md` (`INT-`) | P02 part, P05 part |
| P23 | Vehicle fuel consumption and fleet fuel management | phone-only fuel and mileage reconciliation; fuel gaps prompted with evidence (A4, A8) | `docs\product\design\FUEL-MILEAGE.md` (`FUEL-`) | P02 part |
| P24 | On-device face verification and liveness | selfies and on-device face checks with false-reject handling (A9) | `docs\product\design\FACE-CHECKS.md` (`FACE-`) | P02 part |
| P25 | Workflow modelling, checklists and working-time records | SOPs, checklists, errands, hours, overtime, shared record (X1) | `docs\product\design\WORKFLOW.md` (`WF-`) | P03 part |
| P26 | Accounting ledgers and payroll systems | payroll, pay release, advances, deductions on confirmation, money held (A5, A8) | `docs\product\design\PAY-LEDGER.md` (`PAY-`) | P03 part |
| P27 | Incentive design and gamification | employer-funded rewards, scores, anonymous opt-in league, anti-gaming (A6) | `docs\product\design\REWARDS.md` (`RWD-`) | P03 part |
| P28 | Privacy engineering and data-protection law for monitoring apps | roles, consent, red lines, retention and on-phone storage, law, Play policy (A10, A12) | `docs\product\design\PRIVACY.md` (`PRV-`) | P04 |
| P29 | Cross-platform mobile apps with a shared Rust core | client technology (A11, A2) | `docs\architecture\adr\ADR-001-client-technology.md` | P05 part |
| P30 | Local-first data: on-device storage, replication and compact records | where and how data lives; sync; retention; 10k-30k users (A7, A10) | `ADR-002-local-first-data.md` | P05 part |
| P31 | Offline maps and routing | maps, tiles, distance, map matching without paid APIs (A7) | `ADR-003-offline-maps.md` | P05 part |
| P32 | Small-footprint server systems in Rust | the smallest server set, hosting, backups, tenancy (A7) | `ADR-004-small-server.md` | P05 part |
| P33 | Message delivery to mobile devices without a vendor push service | notifications without Google push if possible (A7) | `ADR-005-notifications.md` | P05 part |
| P34 | Payment systems and digital money movement in Pakistan | how money moves; licensing exposure (A5, A7) | `ADR-006-money-movement.md` | P05 part |
| P35 | Applied cryptography and identity for mobile apps | identity, keys, encryption, household isolation (A7, A8) | `ADR-007-identity-keys.md` | P05 part |
| P36 | Architecture of large Rust applications | integrate ADR-001-007 and the papers: ARCHITECTURE.md, MODULE-MAP.md, ADR-008, ADR-009 (device integrity from P22) | `docs\architecture\ARCHITECTURE.md` | P09 |

Briefs: `archive\docs\plan\briefs\Pnn-learn-<slug>.md` (step 1) and `archive\docs\plan\briefs\Pnn-step2.md` (steps 2-3) for each row. The superseded briefs P02, P03, P04, P05 and P09 are kept as one-paragraph "SUPERSEDED, do not start" files so old references resolve. `OPTIONS.md` is dropped: each architecture session lays out its own options from what it learned.

### 5.2 The other sessions

- **P01 ems-port-ledger** (Sonnet): as before; owners renamed to P21-P28 and "architecture (P29-P36)".
- **P06 ems-gap-scan** (Sonnet): as before; same owner vocabulary.
- **P08 product-definition** (Opus, not learn-first): scope, specification, principles, open risks, the set's index, from the ledger, the gap scan and the eight reviewed papers; runs beside the ADR steps; §4.2's superset contract still holds (P36 designs for every R1 id).
- **Reviews** (Opus, blind, each deliverable once): P11 (P01, P06; ledger by sampling), P12 (P21-P24), P13 (P25-P28), P14 (P29-P32), P15 (P33-P35), P19 (P08 and P36, including the scope match). Reviewers never read the learning records, which are the authors' reasoning (DOC §8 L184).

## 6. Tokens against the cap

### 6.1 The basis of every price (DOC §5, measured costs)

| Step | Limit (M) | Expected (M) | Basis record | Note |
|---|---|---|---|---|
| Learning step (step 1), Opus | 6.0 | 3.2 | hc1-0110 Sonnet research `collect` 3.2 M | **Not a measurement of this kind of work** (§6.3) |
| Decision step (steps 2-3), Opus | 12.0 | 8.1 | hc1-0110 Opus research `analyse` 8.1 M | limit under RT's analyse fence 18.6 M |
| Its Sonnet `read:` helper | 3.0 | 1.8 | hc1-0110 Sonnet `read` 1.8 M | |
| P01 ledger, Sonnet | 6.0 | 3.5 | TOKEN-COUNT row 04, 3.45 M measured in this project (DOC §5's nearest role, hc1-0110 read 1.8 M, is a helper without a session's fixed load) | brief unchanged |
| P06 gap scan, Sonnet | 7.0 | 4.5 | RT §3 S2.1 5.5 M; TOKEN-COUNT rows 03, 04, 06 (3.45-10.29 M) | brief unchanged |
| P08, Opus + one Sonnet helper | 12.0 + 3.0 | 8.1 + 1.8 | hc1-0110 analyse 8.1 M; hc1-0110 read 1.8 M | |
| Review session, Opus | 15.6 | 10.6 | r57-0173 blind Opus refuter 10.6 M; limit RT refuter fence 15.6 M | this project's reviews: 16.26 and 4.97 M (TOKEN-COUNT rows 05, 07) |
| Counter run before each wave (S1), Haiku | 1.5 | 0.4 | TOKEN-COUNT S1 rows: 1.37 M (first run), 0.34 M (re-run) | |
| Repair reserve (kept authors, breaking findings only) | 8.0 | 8.0 | pooled at the orchestrator (DOC §5 L128) | 19 deliverables |

Cross-check of the learning and decision steps from DOC §7 L165 (r57-0173: a build root re-reads about 0.24 M a call): a learning step that grows the window from about 80 K to 190 K over 25-35 calls re-reads about 3.4-4.7 M; a decision step of about 30 calls at 210-270 K re-reads about 6.3-8.1 M. Both sit inside the limits above.

### 6.2 The full plan (every rule of §4 applied)

| Item | Count | Limit each (M) | Expected each (M) | Expected total (M) |
|---|---|---|---|---|
| P01, P06 | 2 | 6.0, 7.0 | 3.5, 4.5 | 8.0 |
| Learning steps P21-P36 | 16 | 6.0 | 3.2 | 51.2 |
| Decision steps P21-P36 with helper | 16 | 15.0 | 9.9 | 158.4 |
| P08 with helper | 1 | 15.0 | 9.9 | 9.9 |
| Reviews P11-P15, P19 | 6 | 15.6 | 10.6 | 63.6 |
| Counter runs | 6 | 1.5 | 0.4 | 2.4 |
| Repair reserve | | 8.0 | | 8.0 |
| **Phase** | | | | **301.5** |

The cap rule at each start (DOC §5 L127): spent so far (at the expected figures) + the unused limits still running (the repair reserve counts once it is held) + the new limits.

| Start | Spent so far (M) | Unused limits held (M) | New limits (M) | Total (M) | Under 90 M |
|---|---|---|---|---|---|
| Wave 1 | 0.4 | 0 | 6 + 7 + 16 × 6 = 109.0 | 109.4 | **no** |
| Wave 2 | 60.0 | 0 | 8 × 15 + 15.6 = 135.6 | 195.6 | no |
| Wave 3 | 150.2 | 8.0 (reserve) | 2 × 15.6 = 31.2 | 189.4 | no |
| Wave 4 | 175.8 | 4.0 | 7 × 15 + 15 = 120.0 | 299.8 | no |
| Wave 5 | 255.4 | 4.0 | 2 × 15.6 + 15 = 46.2 | 305.6 | no |
| Wave 6 | 286.9 | 4.0 | 15.6 | 306.5 | no |
| End | 301.5 | | | | |

**90 M does not fit.** Wave 1 alone holds 109.4 M of limits: under 90 M at most twelve of the sixteen learners could start with P01 and P06 (85.4 M). **The smallest cap that fits the full plan is about 307 M** (the largest start total, wave 6, at the expected figures). The setup phase ran at 1.37 times its estimate (sessions 01-07: 45.3 M estimated, 62.11 M measured, `docs\harness\TOKEN-COUNT.md`); if that repeats, spend is about 413 M and the cap that fits about 420 M.

### 6.3 The learning step is not measured

DOC §5 has no record of a session that studies a domain from courses, textbooks and documentation. It is priced from the nearest measured role, **hc1-0110, the Sonnet research `collect` helper, 3.2 M** (collecting published sources). That record is a Sonnet helper collecting sources, not an Opus session studying them; it is **not a measurement of this kind of work**. The cross-check of §6.1 (3.4-4.7 M) suggests the real figure may be higher; the limit of 6.0 M covers that range. Decision U-3 asks how to settle it.

### 6.4 What a 90 M version would cut

To fit 90 M, the plan would have to break the user's "one session per domain, every decision". The smallest plan found that fits:

| Item | Limit (M) | Expected (M) |
|---|---|---|
| P01, P06 (unchanged) | 6.0, 7.0 | 8.0 |
| Four merged learn-first Opus sessions, **no step-3 helper**: Q1 location, integrity, fuel, face and maps (P21-P24, P31); Q2 workflow, pay, rewards and money movement (P25-P27, P34); Q3 privacy, identity and keys (P28, P35); Q4 platform: client, local-first data, server, notifications and module architecture (P29, P30, P32, P33, P36) | 4 × (6.0 + 12.0) | 4 × 11.3 = 45.2 |
| P08 without its helper | 12.0 | 8.1 |
| Two reviews: P01, P06 and Q1-Q3; then Q4 and P08 | 15.6, **12.0** | 21.2 |
| Counter runs (5) and repair reserve | 7.5, 3.0 | 2.0 + 3.0 |
| **Phase** | | **87.5** |

Cap rule: wave 1 37.4 M; Q1-Q3 decision steps 57.6 M; design review + Q4 decision step + reserve 76.9 M; P08 80.4 M; final review 88.9 M (it fits only with the final review's limit cut to 12.0 M, below RT's refuter fence of 15.6 M; at 15.6 M it is 92.5 M). **What it cuts:** 16 learn-first sessions become 4, so each learner covers 2-5 domains in one window (about 30-55 K tokens of material per domain instead of about 110 K); the step-3 helpers go, so Opus reads the project sources itself (against DOC decision 6, "delegates the reading"; in exchange the window line rises to the 330 K checkpoint, §7.1); six review groups become two; the reserve falls from 8 M to 3 M. **Its risk:** it fits only if every session lands at its expected figure; at the setup phase's 1.37 overrun it is about 120 M.

### 6.5 Re-price after wave 1 (2026-12-05, written at the time on the DONE line)

**Why.** Wave 1 (P01, P06 and the sixteen learning steps) is finished and measured. The user, 2026-12-05 16:20, on being told the full plan would not fit before the weekly reset: "I need you to somehow manage through something that we get this done, cant wait till thursday fior the reset". The orchestrator set the frame: waves 2-6 cost **at most 200 M** counted tokens at measured ratios; it stops starting work at 95 % of the weekly meter (69 % when this was written); designers and architects stay on Opus; every learner decides in its own session. This subsection governs §4-§6.4 where they differ. The orchestrator's figures are copied as given (counted with `tools\count-tokens.mjs` at 2026-12-05 15:42 +05:00).

**6.5.1 What wave 1 measured.** P01 2.95 M (expected 3.5); P06 8.27 M (expected 4.5; limit raised from 7.0 to 9.5 mid-run); learning steps 67.11 M in all, mean 4.19 M against 3.2 M expected (1.31 times); wave 1 78.33 M against 59.2 M (1.32 times), including one 5-hour usage cut of all eighteen sessions and their re-reads on resuming. Product phase spent 84.52 M (this planner's 6.19 M included).

**Pricing rule for waves 2-6.** No measured record of a decision step exists yet. Each step is given a call budget and priced at **0.24 M a call** (DOC §7 L165, r57-0173: a build root re-reads about 0.24 M a call) **× 1.32** (the wave-1 ratio) = **0.32 M a call**; a Sonnet read helper at 1.8 M (hc1-0110) × 1.32 = **2.4 M**; a review at 45 calls = **14.3 M**. This is a budget priced from measured figures, not a measured role cost (DOC §5 wants the role's measured cost; the role figure, hc1-0110 analyse 8.1 M × 1.32 = 10.7 M, did not fit).

**6.5.2 Each learner** (from the sixteen records' Gaps and Window sections, read by two Sonnet readers: `archive\.harness\units\replan2-records-a.md`, `-b.md`; windows are the learners' own estimates except where a hook reading is quoted). Lines (DOC §7): hand-over 247-273 K with helpers; the window-ceiling hook's hard line varies by session (P24 was told 261 K; this planner was told 282-287 K); checkpoint 330 K without helpers; Opus compacts about 368 K. Step 2 needs about 20 K at the tightest (step file 2.5 K, a short extract, one compact write) and 40-70 K in the normal form.

| Learner | Window now | Room before the hard line (about 261 K) | Gaps against scope | Recommendation |
|---|---|---|---|---|
| P21 | ~150 K | ~110 K | minor | step 2 as planned (batch 1) |
| P22 | ~150-165 K | ~95 K | **material**: plausibility checks, spoofing hardware | top-up first (batch 1), then step 2 |
| P23 | ~150-170 K | ~90 K | minor | step 2 as planned |
| P24 | 236 K (hook reading) | **~25 K** | minor (no ISO 30107 text, no low-end latency data) | step 2 in the tight form: 10 calls, helper extract ≤ 3,000 words, one compact write; if the hook refuses, PARTIAL |
| P25 | ~150-165 K | ~95 K | minor | step 2 as planned (batch 1) |
| P26 | ~165-175 K | ~85 K | minor | step 2 as planned |
| P27 | ~140 K | ~120 K | **material**: anti-gaming and fraud resistance | top-up first (batch 1), then step 2 |
| P28 | ~165-175 K (stopped at its line) | ~85 K, but its stop line leaves ~20 K for study | **material**: Pakistani statute and bill texts never read (fetch failed); ICO monitoring guidance | no top-up by web (the texts were unreachable); step 2 with the gap as a named open legal risk; if the user supplies the texts before batch 2, read the relevant sections only (≤ 20 K) |
| P29 | ~175-185 K | ~75 K | minor | step 2 as planned (with helper) |
| P30 | ~175-185 K | ~75 K | **material**: CRDTs and replication at textbook level (lecture-notes PDF unreadable) | no room to study a textbook; step 2 with the gap as a named open risk |
| P31 | ~175-185 K | ~75 K | minor | step 2 as planned (with helper) |
| P32 | ~185-190 K (at its line) | ~70 K | **material**: hosting choices unread; monitoring thin | no study room left; step 2 with the gap as a named open risk |
| P33 | ~150 K | ~110 K | minor | step 2 as planned (with helper) |
| P34 | 249 K (past its line) | **~10-35 K** (depends on its own hard line) | **material**: State Bank rules, licensing, KYC/AML, wallets unread (its record ends `LEARNING DONE`; the shortfall is in Gaps) | step 2 in the tight form, the gap as named open risks; if the hook refuses before the ADR is written, it **cannot finish in the same session**: options in decision R-2 |
| P35 | ~150-165 K | ~95 K | minor | step 2 as planned (with helper) |
| P36 | ~150 K | ~110 K (stop line 170 K) | **material**: one core shared by mobile clients and a server; DDD Reference unreadable | top-up first (batch 1, ≤ 20 K), then step 2 when ADR-001-007 are DONE |

**Documents the user could drop in `docs\learning\supplied\`** (the plan assumes they will not arrive): P34: State Bank of Pakistan EMI Regulations 2019 (revised 2023), PSO/PSP Rules 2014, Branchless Banking Regulations 2019, AML/CFT/CPF Regulations 2022, Onboarding Framework 2025, Merchant Digital On-Boarding Regulations 2019, Raast Participation Criteria 2025, Technology Risk Management Framework 2025, the Open Banking draft, the Annual Payment Systems Review FY26, the World Bank Raast case study, the BIS CPMI "Fast payments" report. P28: the Prevention of Electronic Crimes Act 2016 and its 2025 amendment, the Personal Data Protection Bill 2023, the ICO's "Employment practices: monitoring workers". P30: Kleppmann's Cambridge lecture notes on concurrent and distributed systems (a readable copy), and *Designing Data-Intensive Applications* if the user owns it. Of these, only P28 has window room to read them (about 20 K); for P30 and P34 they would serve the reviewer (P19) and the build phase, not the learner.

**6.5.3 Waves 2-6, re-planned** (reviews grouped; P11 already running under its own brief):

| Step | Who | Call budget, helper | Limit (M) | Expected (M) |
|---|---|---|---|---|
| Top-ups (step 1 continued) | P22, P27, P36 | 8 calls each, no helper | 3.5 each | 2.6 each = 7.7 |
| Design step 2 | P21, P22, P23, P25, P26, P27, P28 | 22 calls, no helper | 9.0 each | 7.0 each = 49.0 |
| Design step 2, tight | P24 | 10 calls + read helper | 7.0 | 5.6 |
| ADR step 2 | P29, P30, P31, P32, P33, P35 | 15 calls + read helper | 9.0 each | 7.2 each = 43.2 |
| ADR step 2, tight | P34 | 10 calls + read helper | 7.0 | 5.6 |
| Architecture step 2 | P36 | 25 calls + read helper | 13.0 | 10.4 |
| Product definition | P08 (pre-started shell) | 25 calls + its build helper | 13.0 | 10.4 |
| Review of P01, P06 | P11 (running) | its brief | 15.6 | 14.0 (10.6 × 1.32) |
| Review of the eight design papers | P12, brief `P12-design-review-all.md` | 45 calls, no helper | 18.0 | 14.3 |
| Review of ADR-001-007, the definition and the architecture | P19, brief `P19-final-and-adr-review.md` | 45 calls, no helper | 18.0 | 14.3 |
| Counter runs | before batches 1-4 | | 1.5 each | 0.4 each = 1.6 |
| Repair reserve (breaking findings only, one round) | kept authors | | 8.0 | 8.0 |
| **Waves 2-6** | | | | **184.1** |

Every deliverable is reviewed exactly once: P11 (P01, P06), P12 (P21-P28), P19 (P29-P35, P08, P36). No review reviews a review. The pre-started shells for P13, P14 and P15 go unused; the briefs `P12-design-review-movement.md`, `P13-…`, `P14-…`, `P15-…`, `P19-final-review.md` and the earlier lean plan's `P11-design-review.md` (stale: it names the superseded P02-P04) are now one-paragraph "SUPERSEDED" files.

Order changes: the ADR steps wait for P12 (the one design review) instead of P12 and P13; P36 integrates the ADRs before they are reviewed (P19 reviews them with the architecture; a breaking finding in an ADR is repaired by its author and the orchestrator tells P36, DOC §6 L148); P08 waits for P11 and P12.

**Cap.** Spent 84.52 M + 184.1 M = **268.6 M expected for the phase**; with the 200 M ceiling the phase cap would be **284.5 M**. The cap rule at each batch start, at expected spend plus the limits started (the reserve held from batch 2):

| Batch (5-hour window, +05:00) | Starts | Limits (M) | Expected (M) | Cap needed at its start (M) |
|---|---|---|---|---|
| 1: now to 20:00 (about 35 M free, P11 already running in it) | top-ups P22, P27, P36; step 2 to P21, P25 | 3 × 3.5 + 2 × 9.0 = 28.5 | 21.7 (+0.4 counter) | 84.52 + P11's unused limit (≤ 15.6) + 0.4 + 28.5 = **≤ 129.0** |
| 2: 20:00 to 01:00 | step 2 to P22, P23, P24, P26, P27, P28; then P12 when all eight design papers are DONE | 5 × 9.0 + 7.0 + 18.0 = 70.0 (+8.0 reserve held) | 59.3 (5 × 7.0 + 5.6 + 14.3 + 4.0 repairs + 0.4) | 84.52 + 14.0 + 22.1 + 0.4 + 70.0 + 8.0 = **199.0** |
| 3: 01:00 to 06:00 | step 2 to P29-P35 and P08 (after P11 and P12 passed); step 2 to P36 when ADR-001-007 are DONE | 6 × 9.0 + 7.0 + 13.0 + 13.0 = 87.0 | 70.0 (43.2 + 5.6 + 10.4 + 10.4 + 0.4) | 180.3 + 4.0 + 87.0 = **271.3** |
| 4: 06:00 to 11:00 | P19, then repairs | 18.0 | 18.7 (14.3 + 4.0 + 0.4) | 250.3 + 4.0 + 18.0 = **272.3** |
| **End** | | | | **268.6 spent** |

Each batch stays under about 75 M expected, against about 100 M a window; batch 1 fits the 35 M left in this window with P11 inside it. At the orchestrator's rough ratio (about 96 M moved the weekly meter 10 points, one afternoon, not a conversion), 184 M is about 19 points: from 69 % to about 88 %, under the 95 % stop with about 7 points spare. No run after the reset is planned.

**6.5.4 The step-2 and top-up messages** (the orchestrator sends them as written; each names its file by path; none names a file to any other session). `B` stands for `archive\docs\plan\briefs\` and is written out in full when sent.

- **Top-up (P22, P27, P36; batch 1):** "Top-up of your learning: you are still in step 1 and get no problem or decision yet. Study [items], at most 8 tool calls, stopping by [190 K | 170 K for P36] window; add the resources to your record's table, then a line `TOP-UP DONE <time copied from the clock>` after the LEARNING DONE line, and stay idle. token limit 3.5 M (expected about 2.6 M: 8 calls × 0.24 M, basis r57-0173, × 1.32 wave-1 ratio)." Items: P22 "plausibility checks over sensor and network data; GNSS spoofing equipment and its detection; the OWASP threat-modelling cheat sheet; the current MASTG anti-tampering and location chapters". P27 "anti-gaming and fraud resistance in reward and loyalty programmes; rating systems for fair leagues (the Glicko-2 specification)". P36 "sharing one Rust core between mobile clients and a server (Mozilla application-services architecture documentation; the Crux documentation); the DDD Reference if a readable copy exists".
- **Design, standard (P21, P22, P23, P25, P26, P27, P28):** "Step 2: read `B\Pnn-step2.md` and carry it out. These rules outrank its §7-§8: at most 22 tool calls; no helper (read the map-cited source lines yourself, by range, about 30 K tokens at most); one drafting pass (at most 3 Write/Edit calls); every learning gap goes into appendix D as a named open risk. token limit 9.0 M (expected about 7.0 M: 22 calls × 0.24 M, basis r57-0173, × 1.32 wave-1 ratio)."
- **Design, tight (P24):** "Step 2: read `B\P24-step2.md` and carry it out. These rules outrank its §7-§8: at most 10 tool calls; its one Sonnet read helper, extract at most 3,000 words; one compact drafting pass (appendices A-D in full, prose short); gaps into appendix D. Your window is near the hook's hard line: if a call is refused, write the journal section and close PARTIAL. token limit 7.0 M (expected about 5.6 M: 10 calls × 0.24 M × 1.32, basis r57-0173, plus helper 1.8 M × 1.32, basis hc1-0110)."
- **ADR, standard (P29, P30, P31, P32, P33, P35):** "Step 2: read `B\Pnn-step2.md` and carry it out. The design review is `archive\docs\product\reviews\P12-design-review-all.md` (it replaces the P12-*/P13-* reviews named there). These rules outrank its §7-§8: at most 15 tool calls; its one Sonnet read helper, extract at most 4,000 words; one drafting pass; every learning gap goes under Open risks by name. token limit 9.0 M (expected about 7.2 M: 15 calls × 0.24 M × 1.32, basis r57-0173, plus helper 1.8 M × 1.32, basis hc1-0110)."
- **ADR, tight (P34):** the ADR standard message with "at most 10 tool calls", "extract at most 2,500 words", "The State Bank rule texts were not read: decide with licensing, KYC/AML and wallet rules as named open risks. Your window is near the hook's hard line: if a call is refused, write the journal section and close PARTIAL", and "token limit 7.0 M (expected about 5.6 M, same bases)".
- **Architecture (P36, batch 3):** "Step 2: read `B\P36-step2.md` and carry it out. The ADRs are not reviewed yet (P19 reviews them with your work); integrate them as written; the orchestrator tells you if a repair lands. These rules outrank its §7-§8: at most 25 tool calls; its one Sonnet read helper, extract at most 5,000 words; one drafting pass per file. token limit 13.0 M (expected about 10.4 M: 25 calls × 0.24 M × 1.32, basis r57-0173, plus helper 1.8 M × 1.32, basis hc1-0110)."
- **P08 shell (batch 3):** "Your brief is `B\P08-product-definition.md`. Its reviews are `archive\docs\product\reviews\P11-ledger-gap-review.md` and `P12-design-review-all.md` (replacing P12-*/P13-*). These rules outrank its §7-§8: at most 25 tool calls; its one build helper; one drafting pass per file. token limit 13.0 M (expected about 10.4 M: 25 calls × 0.24 M × 1.32, basis r57-0173, plus helper 1.8 M × 1.32, basis hc1-0110)."
- **P12 shell (batch 2):** "Your brief is `B\P12-design-review-all.md`." **P19 shell (batch 4):** "Your brief is `B\P19-final-and-adr-review.md`." (Their call budgets and limits are in the briefs.)

**6.5.5 What was cut, and what each cut bends** (in the orchestrator's order of preference)
1. **Tighter step-2 rules** (call budgets, one drafting pass, design steps without helpers): about 98 M saved against the measured-ratio price of the planned steps (16 × 13.1 + P08 13.1 = 222.7 M → 124.2 M). It bends DOC §5 (expected cost from the role's measured cost; here from a per-call measure times a budget) and, for the design steps, DOC decision 6 ("Opus ... delegates the reading": they read the cited source lines themselves). The quality risk: shorter papers with more open risks. No user words are bent.
2. **Reviews grouped from six to three** (P11, P12, P19), each deliverable reviewed once, no review of a review: about 41 M saved (6 × 14.0 = 84.0 → 42.6). The risk: a reviewer of eight papers may run out of window; its brief then marks the rest UNJUDGED and closes PARTIAL. ADRs are reviewed after P36 has integrated them.
3. **Top-ups only where material and with window room** (P22, P27, P36: 7.7 M). P28, P30, P32 and P34 keep material gaps as named open risks. This bends the user's "equal to the scope or higher than the scope of the problem at hand" for those four domains; the gaps are recorded in each deliverable and are visible to P12 and P19.
4. **Nothing else.** No cut breaks "one session per domain and per decision", Opus for designers and architects, or learn-then-decide in the same session. The one place that rule can still break is P34 (and less likely P24): if the window-ceiling hook refuses its calls before the deliverable is written, it cannot finish in the same session (decision R-2).

**6.5.6 Decisions this puts to the user**

| No. | Decision | Options (default first) | Gates |
|---|---|---|---|
| R-1 | The phase cap for waves 2-6 (the 120 M cap covered wave 1 only) | (a) 284.5 M in all (84.52 spent + the 200 M ceiling; 268.6 M expected); (b) another figure, which the planner re-fits | batch 1 (needs ≤ 129.0 M) and every later batch |
| R-2 | If P34 (or P24) is stopped by the hard line before its deliverable is written | (a) keep its PARTIAL deliverable, with the decision missing listed as an open risk for P19 and the build phase; (b) a successor Opus session that reads the record and decides: about 7-10 M, needs the user's turn to start, and breaks "learns and then decides in the same session"; (c) a fresh learner that learns again and decides: about 10-13 M, needs the user's turn, keeps the rule | batch 3 (P34), batch 2 (P24) |
| R-3 | Material gaps carried as open risks (P28, P30, P32, P34) | (a) accept; (b) the user supplies the documents above before batch 2, used by P28 only (about 20 K of room) and by the reviewers | batch 2 (P28's step 2) |
| R-4 | ADRs reviewed after P36 integrates them (in P19, not in a review of their own) | (a) accept; (b) review ADR-001-007 before P36: +14.3 M and one more batch | batch 3 |
| R-5 | The call budgets of §6.5.3 | (a) accept: shorter deliverables with more open risks; (b) the role-priced version: about 300 M for waves 2-6, past the 95 % meter stop this week | batch 1 |

**6.5.7 Amendments after P11's review (2026-12-05, the orchestrator's decisions relayed; they change three messages of §6.5.4)**

P11 passed P06 with open risk R-4 (the money and payroll EMS sources were not read in full) and sent P01 to one repair round on B-1 (A7 restated as "no third-party cloud APIs"). The orchestrator decided the following; the planner only places them.

- **P25 (batch 1)**: append to its standard design message: "Carry two open risks from `archive\docs\product\reviews\P11-ledger-gap-review.md` into your design: R-1 (voice remarks against answer A8: the driver does not explain inside the app) and R-3 (the evidence-gaps report as a backstop if closing a day works offline); settle each in the design or keep it in appendix D with what would settle it."
- **P26 (batch 2)**: its standard design message changes to allow one helper, because the window forces it (P26 is at about 165-175 K): "Before your design concludes, close open risk R-4 of `archive\docs\product\reviews\P11-ledger-gap-review.md`: your one Sonnet `read:` helper (agent type `lean-read`, model Sonnet, first call ORCHESTRATION.md alone and in full) reads, in the EMS repository named in `archive\docs\plan\briefs\P06-ems-gap-scan.md` (read only), `jobs/service.py` beyond L95-364, the unread parts of `attendance/service.py`, `attendance/schemas.py` and `router.py`, and migrations 0007 and 0008, and extracts every money, payroll, advance and deduction rule with `path:line`, at most 4,000 words; you read its extract, not the files. At most 22 tool calls; one drafting pass. token limit 12.0 M (expected about 9.4 M: 22 calls × 0.24 M × 1.32, basis r57-0173, plus helper 1.8 M × 1.32, basis hc1-0110)."
- **P33 (batch 3, ADR-005 notifications)**: append to its ADR message: "Open risk R-2 of `archive\docs\product\reviews\P11-ledger-gap-review.md`: the ledger marks Google push 'do not port' before ADR-005 shows the trade-off answer A7 asks for. Show the trade-off and decide; if your decision differs from the ledger's verdict, say so in your closing message so the orchestrator can relay it to P01."
- **P01** repair round (B-1) runs inside the repair reserve of §6.5.3.

Cost change: P26 +2.4 M expected and +3.0 M limit (its helper); waves 2-6 become **186.5 M** expected; the phase **271.0 M**; batch 2 becomes 61.7 M expected; the largest cap needed at a start becomes **274.7 M** (batch 4: 252.7 spent with its counter + 4.0 reserve + 18.0), still under R-1's 284.5 M. The weekly meter estimate moves from about 88 % to about 89 %.

**6.5.8 Batch 2 re-checked against the window hook (2026-12-05, after batch 1)**

**What batch 1 showed** (the orchestrator's report): P25 DONE. P21 hit the window-ceiling hook at 280 K, against a hook line of 245-248 K, before writing its paper; its state is in `archive\.harness\P21-STATE.md` and a successor (the unused p13-review shell, limit 7.0 M) is writing `LOCATION-PRESENCE.md`. P22 was at 225 K and P27 at 221 K, though their records estimated about 150-165 K and 140 K, so their top-ups were skipped and the topics are carried as open risks. P36's top-up is done. **The learners' own window estimates ran about 65-80 K low**, and the hook line is about 245-248 K, not the 261-287 K seen earlier.

**Will step 2 fit?** The standard form needs 40-70 K and the tight form about 25 K. Against a 245 K line:
- P22 (225 K) and P27 (221 K) have about 20-24 K: not enough for the tight form with any margin (P21 overshot by 35 K).
- P24 was at 236 K at its last hook reading: about 9 K.
- P23, P26 and P28 have no hook reading. Their estimates (150-175 K) plus the 65-80 K shortfall seen in P22 and P27 put them at about 215-255 K.

None fits safely.

**The form that fits: decision record, then a successor writes up.** The learner reads only the step-2 file's §1-§2 and the user's answers (§3.0), about 6 K. It makes the decisions from what it learned and writes them in one Write to `.harness\Pnn-STATE.md`, about 4 K. That is 4 calls, about 12 K in all.

A successor Opus session then writes the paper from that file, the learner's record and the sources. It changes no decision.

This keeps "the same session learns and then decides": the learner plans and architects; the successor only writes up. It bends the user's "architect it with its enhanced learned state" for the write-up itself. The appendices and source tracing are done without the learned state, so a successor can mis-state a decision; P12 reviews the paper against the state file.

**Successors:**
- The p14-review shell (`local_b55af0c4-b121-4425-ab92-2e8a8a631e1b`) takes P22.
- The p15-review shell (`local_d8f33799-8c90-4458-aae2-036b07e0b572`) takes P26.
- P23, P24, P27 and P28 need four new sessions at the user's next turn: kind `analyse`, model Opus, effort high, titles `analyse: P23 write-fuel-mileage`, `analyse: P24 write-face-checks`, `analyse: P27 write-rewards-competition`, `analyse: P28 write-privacy-law`.

P12 (the design review) cannot start before those four papers exist.

**Batch-2 messages to the learners.** All six use the same text with their own id, paper and prefix:

> Step 2, decision-record form (your window is near the hook's line): read only §1 and §2 of `archive\docs\plan\briefs\Pnn-step2.md` and §3.0 (L67-93) of `docs\plan\product-timeline.md`; read no other file, start no helper, at most 4 tool calls. Make the decisions with what you learned and write them in one Write to `.harness\Pnn-STATE.md`, at most 2,500 words: `Session <first 8 characters of your session id>, kind analyse`; Decisions (each: the choice, the alternatives rejected, the reason with your learning-record numbers); Requirements in outline (`PREFIX-` ids, one line each, R1 or later); Open risks (every learning gap by name); Next step: "a successor writes PAPER from this file and changes no decision". First line of your closing message: `DONE (decision record)` and the path. token limit 2.5 M (expected about 1.6 M: 5 calls × 0.24 M × 1.32, basis r57-0173).

Values:
- P22: `INT-`, `docs\product\design\INTEGRITY.md`.
- P23: `FUEL-`, `docs\product\design\FUEL-MILEAGE.md`.
- P24: `FACE-`, `docs\product\design\FACE-CHECKS.md`.
- P26: `PAY-`, `docs\product\design\PAY-LEDGER.md`. Add: "List R-4 of `archive\docs\product\reviews\P11-ledger-gap-review.md` (EMS money and payroll sources unread) under Open risks, and write each decision that rests on those sources as 'X unless the EMS rules show Y'."
- P27: `RWD-`, `docs\product\design\REWARDS.md`.
- P28: `PRV-`, `docs\product\design\PRIVACY.md`.

**Successor message** (to a shell, or the start message of a new session), with the same values:

> You are the successor of the learner Pnn and write up its decisions. Your brief is `archive\docs\plan\briefs\Pnn-step2.md` (its Deliverable is your Deliverable). The decisions are fixed in `.harness\Pnn-STATE.md`: change none; a fault in one goes in your closing message. Use that file, the learner's record `docs\learning\Pnn-learning-record.md` and the sources the brief's §3 names. You have no learned state, so nothing you write is a decision that is not in the state file. Rules that outrank the brief's §7-§8: at most 20 tool calls; no helper; one drafting pass. token limit 8.0 M (expected about 6.3 M: 20 calls × 0.24 M × 1.32, basis r57-0173).

For P26's successor, add the R-4 reading pass of §6.5.7 (its one Sonnet read helper over the EMS money and payroll files, extract at most 4,000 words). Its limit is 11.0 M, expected about 8.7 M, adding the helper's 1.8 M × 1.32 (basis hc1-0110).

**Batch 3 will hit the same wall.** The ADR learners' estimates (P29-P32 about 175-190 K, P33 and P35 about 150-165 K) and P34 (249 K) put them at about 220-265 K, and P36 is past its top-up. Before batch 3, the orchestrator should send each of the eight a one-line ping: "Reply only with the context figure of your last window-ceiling notice; do nothing else." That costs about 0.3 M each, 2.4 M in all.

Any learner above 205 K then gets the decision-record form, with a successor that writes the ADR (8.0 M limit) or the architecture (13.0 M limit). No shell is left, so **up to eight more sessions at the user's next turn**.

**Cost change:**
- Batch 1: P22's and P27's top-ups skipped, −5.2 M. P21's step to 280 K and its successor are not in this plan's figures and must be counted.
- Batch 2: six records (9.6 M) and six successors (37.8 M, plus P26's helper 2.4 M), 49.8 M against 43.0 M planned: +6.8 M.
- Batch 3, if all eight take the record form: eight records 12.8 M, seven ADR successors 44.1 M and P36's successor 10.4 M, 67.3 M against 59.2 M planned: +8.1 M. The pings add 2.4 M.
- **Waves 2-6: about 198.6 M expected plus P21's excess over its planned 7.0 M.** The 200 M ceiling holds only if P21's excess stays under about 1.4 M; otherwise the repair reserve (8.0 M) is the lever.
- The largest cap needed at a start rises to about 287 M plus P21's excess, past R-1's 284.5 M. **Proposed R-1: 295 M.**
- At the orchestrator's rough ratio, the weekly meter ends at about 90 %.

## 7. Open points and the decisions for the user

### 7.1 Context: how much one Opus session can study and still architect

Figures from DOC §7: a coordinator (a session with helpers) hands over at the first quiet point after **247-273 K** (measured, r57-0171, r57-0139); a session without helpers checkpoints at about **330 K** (observed, t8-0107); Opus compacts at about **368 K** (t8-0107; C9 may set the window to 400 K). A compaction replaces the window with a summary, and a successor starts from files: **either way the learned state is lost**, so learning must stop with room for step 3.

Budget of one learn-first session (with its step-3 helper, so the 247-273 K line applies):
- Fixed load at start: about 56-60 K (DOC L93, hc1-0104) + ORCHESTRATION.md read in full (52 KB, about 13-15 K) + CLAUDE.md and the brief (about 3-4 K): **about 80 K**.
- Step 3 needs: the decision file (about 2-3 K), the helper's extract (15-25 K), own verification reads (about 10 K), the deliverable as written (15-30 K), tool overhead: **about 60-80 K**.
- Left for study: 250 − 80 − 70 = **about 100-110 K tokens of material, about 75,000-80,000 words** (the learning briefs set the stop line at 190 K window; 170 K for P36, whose step 3 reads seven ADRs). Without the helper (the 330 K line) it would be about 170 K tokens.

With one domain and one decision per session, each scope in §5.1 fits that budget if the learner chooses dense primary material (official documentation, chosen textbook chapters, one course). The domains where "wider is better" outgrows it most are P30 (the textbook treatment of data-intensive systems alone runs past 100 K tokens), P26 (ledgers plus payroll), P28 (several statutes plus store policies) and P34 (payments plus regulation). None **needs** the `large-context` Fable route (DOC §3: tasks expected to need about 600-700 K of context): it would allow about 450 K of study, at 2.7-5.6 times Opus per fresh token on the weekly meter (HK L33, r57-0175) and, by the 0.24 M-a-call cross-check, about 40 M tokens per domain instead of 13.1 M. In the 90 M version (§6.4) every merged learner exceeds the budget, which is where Fable would come in, at a cost that defeats that version.

### 7.2 What a learner can see about the problem before step 2 (the leak)

Before step 2, a learning session sees, whether or not it looks:
1. `CLAUDE.md`, loaded into every session: its first lines name the product ("My Driver", "A Rust app for households that employ a personal driver"), the role table, and the rule that it reads ORCHESTRATION.md first.
2. ORCHESTRATION.md, read in full by binding decision 3: it mentions "drivers' phones" (§6 L157), EMS, and that product decisions P-1 to P-33 exist (§16 L354). It holds no problem statement and no decision.
3. The user's auto-memory index (`MEMORY.md`), loaded into every session: lines such as "Learn first before architecting ... problem and decision are sent only after the learning" and "designers/architects on Opus" tell it a decision is coming, not what it is.
4. The git status snapshot attached at session start lists untracked file names, including every brief: `P21-learn-location-presence.md`, `P21-step2.md` and the superseded `P02-design-movement-integrity.md` and so on. Names reveal domains, not the decisions' content.
5. The whole repository is readable: nothing stops a Read of `docs\plan\product-timeline.md`, a `Pnn-step2.md` file or the domain maps. The learning briefs forbid it in writing (§3 of each); **no hook enforces it**.
6. Its own learning brief: the domain and scope. P28's and P34's scopes name the country (its law and its payment rules are the material).

So before step 2 the learner can know the product in one line, its own domain, and that a decision follows; it is not given the problem or the decision, and can reach them only by breaking its brief. What would close it: (a) a new PreToolUse guard that refuses Read, Grep, Glob and shell reads of `docs\plan\`, `docs\product\`, `docs\architecture\`, `docs\scout\`, `docs\research\` and `.harness\` for sessions titled `analyse: Pnn learn-...` until the orchestrator's step-2 message (a new hook: needs the user's word, C12, and installing only PROVEN components, decision 1, would rule it out unless HE has one); (b) moving the product description out of `CLAUDE.md`'s first lines (not edited here; `CLAUDE.md` is outside this session's remit); (c) keeping the decision files outside the repository so git status and Glob do not show them (the orchestrator writes no files, so the planner would place them, for example in the shared notes folder); (d) the user's memory index cannot be changed by a session. Only (a) closes item 5; (b)-(d) narrow items 1, 3 and 4.

### 7.3 Sections 1-3 that now contradict sections 4-7 (not edited; this section governs)

1. §2.1 ownership table lists P02, P03, P04, P05 and P09 as owners and MOVEMENT-INTEGRITY.md, WORK-PAY-REWARDS.md and OPTIONS.md as files; the new owners and files are in §5.1.
2. §2.2 fixes three id prefixes (`MOV-`, `WPR-`, `PRV-`); the eight papers use `MOV-`, `INT-`, `FUEL-`, `FACE-`, `WF-`, `PAY-`, `RWD-`, `PRV-`. The appendix form itself is unchanged.
3. §2.5 says Sonnet writes every paper and Opus only judges and leads P08: superseded by the user's Opus rule (§4.3).
4. §2.6 gives the `rust-type-design` skill to P09: it is now P36's, in step 3.
5. §2.7 describes P11 reviewing five deliverables and P19 reviewing P08, P09 and P05: now six review sessions (§5.2).
6. §3.0 row A7 names "P07 and P09" for money movement: P07 never existed in the lean plan; the decision is now P34 (with P26 for the ledger and P36 recording it).
7. §3.0 row A8 cites ML L280 for the labour-law check of deductions; the market reader found that ML L280 lists Punjab hours rules and has no deduction rule (domain map `domains-ml.md`). The citation needs correcting by whoever owns §3; P26 and P28 carry the legal risk either way.
8. ML L386 and L458 argue for paying outside the app to avoid payment licensing; answer A5 says the app holds and pays money. The answer wins; P34 records the licensing exposure.

Other open points: P01 and P06 briefs keep their earlier internal texts except the wave line, the basis note and the owner vocabulary; the market reader lists domains the sources imply that have no session of their own (vehicle hardware interfaces, vetting and government records, a driver-owned portable record, localisation and Urdu script, driving-behaviour scoring, a labour-law rules engine, dispute handling): each is folded into the nearest session (P23, P28, P28, P36, P27, P25, P22/P26 respectively) unless the user decides otherwise (U-7).

### 7.4 Decisions for the user (the orchestrator puts them on one form; DOC §12)

| No. | Decision | Options (the plan as written uses the first) | What it gates |
|---|---|---|---|
| U-1 | The leak of §7.2 | (a) accept: written rule only; (b) close item 5 with a guard hook (new hook, the user's word, C12); (c) also move the product line out of `CLAUDE.md`; (d) also keep decision files outside the repository | wave 1 (the learners start once this is answered) |
| U-2 | Context and Fable (§7.1) | (a) all sixteen on Opus with a step-3 helper (about 100-110 K of study each); (b) drop the step-3 helpers (about 170 K of study, −28.8 M, Opus reads project sources itself against decision 6); (c) the `large-context` Fable route for P30 (and any of P26, P28, P34 the user names), about +27 M each | wave 1 stop lines and models |
| U-3 | The learning step's cost is unmeasured (§6.3) | (a) accept 3.2 M (hc1-0110) as the basis; (b) count the first learners to finish with the counter and re-price waves 2-6 before wave 2 (a measurement, not an experiment) | wave 2 limits |
| U-4 | The phase cap | (a) raise it to about 307 M for the full plan (about 420 M if the setup's 1.37 overrun repeats); (b) keep 90 M and take the cuts of §6.4; (c) another figure, which the planner re-fits | everything; at 90 M the full wave 1 cannot start |
| U-5 | Who is learn-first | (a) all sixteen design and architecture sessions (the user's words name architects and development planners; the designers are included because each design paper decides how its domain is implemented); (b) architects only: the eight design sessions stay Opus without a learning step, −25.6 M; P08 and the reviewers are not learn-first in either | wave 1 composition |
| U-6 | The orchestrator's reading of §4.2 (same session, kept idle, step 2 by message and path, two files, the learning record) | (a) confirm; (b) correct it | wave 1 (the learning briefs rely on it) |
| U-7 | Implied domains without their own session (§7.3) | (a) folded as listed; (b) give named ones their own learn-first session, about 13.1 M expected each | wave 1 composition |
| U-8 | Development planning | (a) the build-planning sessions run learn-first on Opus after P19, planned and capped as their own phase (seed of domains: the build plan and test strategy, workspace and lints, CI, EMS test vectors, from TL Part 3 Phase 3-4, `timeline-partD.md` §4-5); (b) plan them inside this phase's cap | the next phase only |

### 7.5 Risks of this plan

1. **Width.** Wave 1 starts eighteen sessions, sixteen of them Opus. The app may refuse some starts (its session cap is not recorded here); the orchestrator then starts the rest as slots free, P26, P28, P30 and P34 first (the widest domains). Sixteen Opus learners together weigh heavily on the five-hour and weekly meters (Opus is the dearest tier after Fable, HK L33).
2. **Idle architects** keep their windows for hours; a cut-off or restarted app must be checked session by session (DOC §10 L216). An architect lost before step 3 must learn again: its record lists the resources, which shortens a second pass but does not restore the learned state.
3. **Learning drift.** A learner that studies past its stop line into a compaction loses the learning; the step-3 decision then rests on a summary. The orchestrator reads each record's "Window" line before sending step 2.
4. **Legal conclusions unverified** (ML L250, L285-292), and the legal risks of A5, A8 and A9 (EI L679, L746): carried as open legal risks for the lawyer's check before release (P-10).
5. **Play Store policy** (ML L273): P28 designs for it and records the risk.
6. **One review per deliverable** in six groups: a breaking fault in a long paper can still slip; the repair reserve is 8 M.

### 7.6 Wave table (every session and step; the arithmetic is §6.2, the decisions §7.4)

| Brief | Title | Kind | Model | Effort | Limit (M) | Expected (M) | Basis | Waits for |
|---|---|---|---|---|---|---|---|---|
| `archive\docs\plan\briefs\P01-ems-port-ledger.md` | `build: ems-port-ledger` | build | Sonnet | high | 6.0 | 3.5 | TOKEN-COUNT row 04 | wave 1: U-1, U-4, U-5, U-6 answered; meter, keep-awake |
| `archive\docs\plan\briefs\P06-ems-gap-scan.md` | `build: ems-gap-scan` | build | Sonnet | high | 7.0 | 4.5 | RT §3 S2.1; TOKEN-COUNT rows 03, 04, 06 | wave 1 |
| `archive\docs\plan\briefs\P21-learn-location-presence.md` | `analyse: P21 learn-location-presence` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P22-learn-location-device-integrity.md` | `analyse: P22 learn-location-device-integrity` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P23-learn-fuel-mileage.md` | `analyse: P23 learn-fuel-mileage` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P24-learn-face-checks.md` | `analyse: P24 learn-face-checks` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P25-learn-workflow-sop.md` | `analyse: P25 learn-workflow-sop` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P26-learn-pay-ledger.md` | `analyse: P26 learn-pay-ledger` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P27-learn-rewards-competition.md` | `analyse: P27 learn-rewards-competition` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P28-learn-privacy-law.md` | `analyse: P28 learn-privacy-law` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P29-learn-client-technology.md` | `analyse: P29 learn-client-technology` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P30-learn-local-first-data.md` | `analyse: P30 learn-local-first-data` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P31-learn-offline-maps.md` | `analyse: P31 learn-offline-maps` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P32-learn-small-server.md` | `analyse: P32 learn-small-server` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P33-learn-notifications.md` | `analyse: P33 learn-notifications` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P34-learn-money-movement.md` | `analyse: P34 learn-money-movement` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P35-learn-identity-keys.md` | `analyse: P35 learn-identity-keys` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P36-learn-rust-architecture.md` | `analyse: P36 learn-rust-architecture` | analyse (step 1) | Opus | high | 6.0 | 3.2 | hc1-0110 collect (not a measurement of learning, §6.3) | wave 1 |
| `archive\docs\plan\briefs\P21-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P22-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P23-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P24-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P25-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P26-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P27-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P28-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE (wave 2) |
| `archive\docs\plan\briefs\P29-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P30-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P31-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P32-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P33-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P34-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P35-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; P12 and P13 passed (wave 4) |
| `archive\docs\plan\briefs\P36-step2.md` | message to the same session | analyse (steps 2-3) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | its LEARNING DONE; ADR-001-007 DONE (wave 5) |
| `archive\docs\plan\briefs\P11-ledger-gap-review.md` | `refute: ledger-gap-review` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P01, P06 DONE (wave 2) |
| `archive\docs\plan\briefs\P12-design-review-movement.md` | `refute: design-review-movement` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P21-P24 DONE (wave 3) |
| `archive\docs\plan\briefs\P13-design-review-work-privacy.md` | `refute: design-review-work-privacy` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P25-P28 DONE (wave 3) |
| `archive\docs\plan\briefs\P14-adr-review-core.md` | `refute: adr-review-core` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P29-P32 DONE (wave 5) |
| `archive\docs\plan\briefs\P15-adr-review-edge.md` | `refute: adr-review-edge` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P33-P35 DONE (wave 5) |
| `archive\docs\plan\briefs\P08-product-definition.md` | `analyse: product-definition` | analyse | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8) | hc1-0110 analyse; hc1-0110 read | P11, P12, P13 passed (wave 4) |
| `archive\docs\plan\briefs\P19-final-review.md` | `refute: final-review` | refute | Opus | high | 15.6 | 10.6 | r57-0173; RT refuter fence | P08, P36 DONE (wave 6) |
| `archive\docs\plan\briefs\S1-token-counter.md` | S1 counter run | run | Haiku | low | 1.5 each, 6 runs | 0.4 each | TOKEN-COUNT S1 rows | before each wave |

Cap: full plan 301.5 M expected, largest start total 306.5 M, so **about 307 M is the smallest cap that fits** (about 420 M at the setup phase's 1.37 overrun); 90 M fits only the cut version of §6.4 (87.5 M expected, final start 88.9 M). Open decisions U-1 to U-8: §7.4.

DONE 2026-12-05 16:41

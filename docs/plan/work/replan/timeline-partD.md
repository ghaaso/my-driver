# replan-tl-partD: product decisions and Part 3 phases (read helper output)

Source: `docs\plan\session-timeline.md` (S = that file). Ranges read: L100-420 context, Part 0 D L104-106, Part 3 L413-480 (end). Orchestration document read in full first. Domain tags are the helper's reading of each quoted question; the source gives no domain tags.

## 0. What Part 0 D itself says (S:L104-106)

- S:L106: "Listed with the phase each blocks in Part 3: P-1 to P-14 before Phase 2, P-15 to P-22 before Phase 3, P-25 to P-28 before Phase 4, P-29/P-30 before Phase 5, P-31 to P-33 before Phase 6. (P-23 and P-24 moved to C16 and Part 3 Phase 3.)"
- Part 0 D has no list of its own: the P-id questions exist only in Part 3 (L426-480).
- P-23 has no line in Part 3. P-24 is listed under Phase 3 (S:L456), not before it (S:L106 says P-24 moved to Part 3 Phase 3).
- P-10 recurs as a Phase 5 gate (S:L472). P-19 recurs as a Phase 6 gate (S:L480).

## 1. Product decisions P-1 to P-33

Columns: id | question (short quote) | line | phase gated | domain(s)

| id | Question | Line | Gates | Domain |
|---|---|---|---|---|
| P-1 | "target country first" (ML Q1, L454) | S:L426 | Phase 2 | L08 (law/country); L11 |
| P-2 | "platforms, Android only or iOS too" (ML Q2; EI L178, L606 "decide early") | S:L427 | Phase 2 | L09 |
| P-3 | "who owns the phone, driver or employer" (ML Q3) | S:L428 | Phase 2 | L08; L02 |
| P-4 | "whether vehicle hardware is acceptable: BLE beacon, ELM327 dongle, fuel sensors" (EI B3.16 "name the first device") | S:L429 | Phase 2 | L03; L02; L01 |
| P-5 | "who buys, the reward budget norm, whether the app handles money" (ML Q5) | S:L430 | Phase 2 | L07; L14 |
| P-6 | "cross-household competition pool and consent; leaderboard framing, since EMS forbids peer comparison" | S:L431 | Phase 2 | L07; L08 |
| P-7 | "cloud posture: vendor server, self-host, device-local, end-to-end encryption" (ML Q7) | S:L432 | Phase 2 | L12; L10; L15 |
| P-8 | "languages and scripts" (ML Q8) | S:L433 | Phase 2 | L09 |
| P-9 | "how punitive flags may be; any pay deduction" (EI L679, labour-law check) | S:L434 | Phase 2 | L06; L08; L05 |
| P-10 | "legal counsel on the unverified legal conclusions" (ML Q10; appendix L471) | S:L435 (again as gate S:L472) | Phase 2; also Phase 5 | L08 |
| P-11 | "budget for commercial map APIs" (ML Q11) | S:L436 | Phase 2 | L11 |
| P-12 | "confirm the missing EMS 'July 2026 strategy review' stays out of scope" | S:L437 | Phase 2 | none of L01-L16 (scope) |
| P-13 | "selfie and biometrics policy" (EI L746; ML D4) | S:L438 | Phase 2 | L04; L08 |
| P-14 | "data retention period" (ML M11 L423, "period not stated") | S:L439 | Phase 2 | L08; L10 |
| P-15 | "client technology: Kotlin, Rust core via UniFFI, Flutter, Tauri-mobile" (EI L187-190, L504-505) | S:L448 | Phase 3 | L09; L16 |
| P-16 | "iOS now or later (follows P-2)" | S:L449 | Phase 3 | L09 |
| P-17 | "device attestation: Play Integrity is a Google cloud API with a 10,000/day quota (ML L170), against the low-cloud goal" | S:L450 | Phase 3 | L02 |
| P-18 | "hosting and data residency" (ML L287, L460; EI B8.17-B8.18) | S:L451 | Phase 3 | L12; L08 |
| P-19 | "distribution channel: Play Store with its monitoring-app policy, or an internal APK" (ML L273; EI L753) | S:L452 (again as gate S:L480) | Phase 3; also Phase 6 ("P-19 confirmed") | L08; release |
| P-20 | "push transport: FCM vs UnifiedPush/ntfy" (EI L568) | S:L453 | Phase 3 | L13 |
| P-21 | "map tiles and routing: self-hosted OSM or a commercial free tier (ML §7.5; follows P-11)" | S:L454 | Phase 3 | L11 |
| P-22 | "payment rails, if any" (EI B2.8 L698; ML L458) | S:L455 | Phase 3 | L14 |
| P-23 | no line in Part 3; "moved to C16 and Part 3 Phase 3" (S:L106) | S:L106 | not listed | not stated |
| P-24 | "whether the audit skill may run networked cargo tools (`cargo audit/deny/geiger`; RS item 3, L238)" | S:L456 | Phase 3 (listed there; S:L106 puts it in Phase 3, not before) | build planning (and L08 audit) |
| P-25 | "the build's token cap and widths" | S:L464 | Phase 4 | build planning |
| P-26 | "worktree-parallel units and where unit copies live (outside OneDrive, HI L1261)" | S:L464 | Phase 4 | build planning |
| P-27 | "commit and merge authority (SP §7.7 records such a delegation as a decision)" | S:L464 | Phase 4 | build planning |
| P-28 | "CI: local only, or a hosted CI (a cloud dependency)" | S:L464 | Phase 4 | build planning |
| P-29 | "which phone models form the test fleet" | S:L472 | Phase 5 | field test (L01, L02 device evidence per S:L471) |
| P-30 | "who carries the test phones and drives" | S:L472 | Phase 5 | field test |
| P-31 | "signing-key custody" | S:L480 | Phase 6 | release; L15 |
| P-32 | "pilot households and the support contact" | S:L480 | Phase 6 | release |
| P-33 | "pricing (ML Q5 covers the buyer; the product's own price is not stated in ML)" | S:L480 | Phase 6 | release; L14 |

Also named in the Phase 4 decision line: "part A3 (who builds invariant-sensitive code)" (S:L464). A3 is a Part 0 A row, not a P-id; it is the Part 0 A3 "build-invariant" routing decision (open; interim rule in ORCHESTRATION.md §16).

Counts: 32 P-ids carry a question line (P-23 has none). Phase 2: P-1 to P-14 (14). Phase 3: P-15 to P-22 plus P-24 (9). Phase 4: P-25 to P-28 (4). Phase 5: P-29, P-30 (2) plus P-10. Phase 6: P-31 to P-33 (3) plus P-19.

## 2. Part 3 common lines (S:L413-417)

- S:L415: "No product design here. Each phase lists the session types it needs (routing per Part 1 §1.1), what it must receive, and the user's decisions that must exist before it starts."
- S:L417: "Every phase runs under the harness from Phase 1 and the project document `docs\orchestration\ORCHESTRATION.md`; every session gets a brief file; every deliverable gets at most one blind review (HK §6; KR K5); the orchestrator only starts sessions and passes messages; a token cap per phase is agreed before its first wave (HK §3; KR K3)."

## 3. Phase 2, Product definition (S:L419-439)

Work items and sessions:
- W2-1 Product definition: goal "a written product definition (scope, features with priorities, explicit non-goals, red lines, principles), from the EMS inventory and the market research. Not an architecture." (S:L421). Session: "product planner (Opus lead; Sonnet helpers extract EI and ML sections with line refs)" (S:L423).
- W2-2 EMS port ledger: "an 'EMS port ledger' executor (Sonnet) mapping every one of the 322 EI index rows and 99 Part B rows to in / later / out with a reason (binding: EMS features mined exhaustively, nothing dropped silently)" (S:L423).
- W2-3 Reviews: "one blind review of the definition (Opus) and one of the ledger (Opus)" (S:L423).

Inputs (S:L422): Phase 1 done (smoke test passed); ML §8-§12 (L343-464); EI ranked shortlist L55-70, §11 L587-610, §12 L614-642, Part B L646-816; the answers to P-1 to P-14.

Output files (S:L424): `docs\product\DEFINITION.md`; `docs\product\EMS-PORT-LEDGER.md`; `docs\product\PRINCIPLES.md` (parked UI rule, EI L416-420 and L466-476, "is written down here when UI work starts"); "the open-risk list" (no path).

Gate: Phase 1 done / smoke test passed (S:L422); P-1 to P-14 answered (S:L425-439). Phase-3 receives "Phase 2 deliverables, reviewed" (S:L444).

## 4. Phase 3, Architecture and stack choice (S:L441-456)

Work items and sessions:
- W3-1 ADRs and chosen stack: goal "architecture decision records and the chosen stack, inside the binding constraint 'Rust, little cloud-API dependency'" (S:L443). Session: "architect (Opus lead; Sonnet `collect` helpers per option with sources)" (S:L445).
- W3-2 "one blind architecture review (Opus)" (S:L445).
- W3-3 Spikes: "Spikes are experiments and need the user's word each (KR K18; binding 'no experimentation')" (S:L445).

Inputs (S:L444): Phase 2 deliverables, reviewed; EI §1 (L89-124, cloud dependencies L105-113) and B8.16-B8.19 (L799-802); ML §7 (L296-339) and §9 (L371-389); RS §9 role map and §10 gaps ("no skill covers testing, workspace layout, performance").

Output files (S:L446): ADRs under `docs\architecture\` covering "client technology, Rust core boundary, sync and storage, maps and tiles, push, attestation, tenancy, hosting"; "module map, test strategy, build-plan seed (units, dependencies, file ownership), updated role-to-skill map". Only the directory `docs\architecture\` is named; no per-file names.

Gate: Phase 2 reviewed; P-15 to P-22 and P-24 (S:L447-456).

ADR topic list in S:L446 mapped to domains (helper's mapping): client technology = L09; Rust core boundary = L09, L16; sync and storage = L10; maps and tiles = L11; push = L13; attestation = L02; tenancy = L12, L15 (not stated); hosting = L12. Module map = L16. Test strategy and build-plan seed = build planning.

## 5. Phase 4, Build (S:L458-464): planning items for a later development-planning session

- S:L460 goal: "the product built in units, one session per unit, under the project document's routing, widths and token limits."
- S:L461 Receives: "Phase 3 ADRs and build plan, reviewed"; "the deferred PROVEN components installed first (plan-gate with a project `plan.json`; kit-queue; kit-unit with a cargo `kit.json`; Cargo `[workspace.lints]` and clippy `-D warnings` landing gate; one `CARGO_TARGET_DIR` per unit outside OneDrive) (Part 2 §2.1 'Deferred')"; "the EMS test vectors to port first (EI line 642)".
- S:L462 Session types: "build planner (Opus)"; "Sonnet build executors per unit, each in its own worktree cut by its parent, never by `isolation: "worktree"` (RT §9 row 3; HI 4.1-11)"; "Haiku sessions for builds, test runs and scripts"; "one blind Opus refuter per unit (RT §7 Reviews; HK §6)"; "Sonnet test writers".
- S:L463 Produces for Phase 5: "landed units with passing checks on the merged head (HK §5), per-unit result files, the open-risk list". No paths.
- S:L464 Decisions before start: P-25, P-26, P-27, P-28, "and part A3".

Planning items table (what Part 3 names for Phase 4; "not named" where Part 3 gives nothing):

| Item | Where named | Notes |
|---|---|---|
| Build plan (units, dependencies, file ownership) | S:L446 as Phase 3 "build-plan seed"; S:L461 "Phase 3 ADRs and build plan" | Phase 4 "build planner (Opus)" S:L462; no Phase 4 plan file path named |
| Test strategy | S:L446 (Phase 3 output) | RS §10 gap "no skill covers testing, workspace layout, performance" S:L444 |
| Test vectors | S:L461 | "EMS test vectors to port first (EI line 642)" |
| Test writers | S:L462 | "Sonnet test writers" |
| CI | S:L464 P-28 | "local only, or a hosted CI (a cloud dependency)"; no CI design item |
| Spikes | S:L445 (Phase 3) | each needs the user's word; none named for Phase 4 |
| Cargo rules | S:L461 | `[workspace.lints]`, clippy `-D warnings` landing gate, one `CARGO_TARGET_DIR` per unit outside OneDrive; offline rule: not named in Part 3 (`--offline --locked` is in S:L246 Part 1 §1.10 and S:L273-277 "UNPROVEN, not installed: cargo `--offline --locked` rule (L631)", outside this brief's range) |
| Deferred components to install first | S:L461, S:L273 | plan-gate with project `plan.json`, kit-queue, kit-unit with cargo `kit.json`; S:L273 also lists WIDTHS.md, pre-commit/commit-msg git hooks "cargo form not written", parallel test files, several-writers method |
| Worktrees and unit-copy location | S:L462, S:L464 P-26 | outside OneDrive, HI L1261 |
| Widths and token cap | S:L460, S:L464 P-25 | "under the project document's routing, widths and token limits" |
| Commit and merge authority | S:L464 P-27 | C2 currently: no commits |
| Who builds invariant-sensitive code | S:L464 "part A3" | |
| Per-unit review | S:L462 | "one blind Opus refuter per unit" |
| Landing check | S:L463 | "passing checks on the merged head" |

Domains for the development-planning session: Part 3 gives Phase 4 no domain list. The only domain-bearing text is the Phase 3 ADR list (S:L446, mapped in section 4 above) and the Phase 3 inputs. Phase 4 names units only as "per unit" without enumerating them (S:L460, L462).

## 6. Phase 5, Review and audit (S:L466-472)

- Goal (S:L468): "an independent check of the whole product against the definition, the ADRs and the security skill, by sessions separate from the build."
- Receives (S:L469): Phase 4 merged head; the definition; the ADRs; the open-risk list.
- Session types (S:L470): "security auditor (Opus lead; loads `rust-security-audit` in full per RS §9; Sonnet helpers per audit section)"; "privacy and consent reviewer (Opus)"; "field-test protocol planner (Opus) and field-test runners (Sonnet; the user or a driver holds the phone)"; "Haiku dependency and build scans". "One review per deliverable; repair only for breaking findings (HK §6)."
- Produces (S:L471): "audit verdicts, the fix list, device evidence per phone model (ED §10 ...; SP standing rule 2)". No paths.
- Gate (S:L472): P-29, P-30, "P-10 answered".

## 7. Phase 6, Release (S:L474-480)

- Goal (S:L476): "a signed release to the first households."
- Receives (S:L477): "Phase 5 verdicts with no open breaking finding; consent and data-use screens in the chosen languages (ML M11)."
- Session types (S:L478): "release planner (Opus); Haiku build-and-sign session; Sonnet store-listing and documentation executor; one blind release review (Opus)."
- Produces (S:L479): "the release artifact, the rollback plan, the support runbook." No paths.
- Gate (S:L480): "P-19 confirmed; P-31 signing-key custody; P-32 pilot households and the support contact; P-33 pricing".

## 8. Lines in Part 3 naming a model, effort or session count

Part 3 names models and roles only; it names no effort level and no session count or token limit (no "token limit" line, no number of sessions) anywhere in S:L413-480. Model mentions, quoted:
- Phase 2 S:L423: "product planner (Opus lead; Sonnet helpers extract EI and ML sections with line refs)"; "'EMS port ledger' executor (Sonnet)"; "one blind review of the definition (Opus) and one of the ledger (Opus)". Counts present: two reviews (definition, ledger); 322 EI index rows and 99 Part B rows (row counts, not sessions).
- Phase 3 S:L445: "architect (Opus lead; Sonnet `collect` helpers per option with sources)"; "one blind architecture review (Opus)".
- Phase 4 S:L462: "build planner (Opus)"; "Sonnet build executors per unit"; "Haiku sessions for builds, test runs and scripts"; "one blind Opus refuter per unit"; "Sonnet test writers".
- Phase 5 S:L470: "security auditor (Opus lead ...; Sonnet helpers per audit section)"; "privacy and consent reviewer (Opus)"; "field-test protocol planner (Opus) and field-test runners (Sonnet ...)"; "Haiku dependency and build scans".
- Phase 6 S:L478: "release planner (Opus); Haiku build-and-sign session; Sonnet store-listing and documentation executor; one blind release review (Opus)."
- Cap: S:L417 "a token cap per phase is agreed before its first wave" (no number); S:L464 P-25 leaves the build cap to the user.

## 9. Anything surprising

- Part 0 D (S:L104-106) is a pointer only; the P-questions live in Part 3.
- P-23 has no question text anywhere in the ranges read. P-24 sits in Phase 3's list although S:L106 sequences P-15 to P-22 "before Phase 3".
- Phase 2 lists P-10 (legal counsel) and Phase 5 repeats it; Phase 3 lists P-19 and Phase 6 repeats it.
- Phase 4 lists no domain breakdown, no unit list and no output file paths; Part 3 files named: `docs\product\DEFINITION.md`, `EMS-PORT-LEDGER.md`, `PRINCIPLES.md`, and the directory `docs\architecture\`.
- The Phase 4 gate cites "part A3" (a Part 0 A row), not a P-id.
- Session-timeline.md L366 (outside the brief's ranges, seen in context) says the job cap is now 93 M (user: "Raise to 93M"), while ORCHESTRATION.md §1 C11 and §5 still say 77 M.

DONE

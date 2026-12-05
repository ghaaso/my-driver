REPAIR

# Review of the project orchestration document (session 05, refute: orch-doc-review)

Deliverable reviewed: `docs\orchestration\ORCHESTRATION.md` (352 lines, "DOC") and `docs\orchestration\ORCHESTRATION-LEDGER.md` (1131 lines, "LEDGER"), against the sources under `docs\orchestration\source\` (tags as in DOC §0: HK, KR, BJ, RT, LA, ED, SP), the timeline's Part 0 and Part 1 §1.1, the scout's conflict list (OS §5.3) and the harness inventory (HI §4, §5.3; HI §3 also read for DOC §14). Blind review: session 01's reasoning and report were not read, nor `docs\orchestration\work\`.

Result: **3 breaking findings** (two of class 5, one of class 7; all three are low in reach: each touches one bullet and is repaired by a citation, a status tag or a §16 row, not by a change of method), **11 non-breaking findings**, 4 open claims. Hash check: 14 of 14 match.

## 1. Breaking findings

### B1. Class 5: a fallback rule for missing lean helper types where the sources are silent

- Sources: HK L12 "Give every helper a kind, use the lean helper type of that name, and pass the model on the call itself"; KR L9 (K1) "Use the type `lean-<kind>` where the project has it."; ED L626-627 "W1/W2 pass `agentType` only for agents whose definition file exists." No source says what to start when the type is missing.
- DOC L92: "Where a type is missing, start a general helper with the lean type's body pasted into its brief (session 01 did so; source silent)."
- LEDGER L19 lists the places where the sources are silent ("a role-naming scheme, a keep-or-destroy rule, or a way to record results without HE's journal"); this rule is not among them and no row or Part 0 row carries it.
- What the repair must achieve: the rule either cites a source or a decision of the user, or it leaves the rule text and becomes the interim rule of an open decision in §16 (it belongs with C14, the seven uninstalled lean types), so that no process rule stands on "source silent" alone.

### B2. Class 5: the 400-character closing-message rule has no source

- Source: HK L75 "A return under 2 K tokens; the work goes in the output file [hypothesis, r57-0421]." (KR L28, K14, the same). No source names a 400-character opening.
- DOC L142: "Closing messages put outcome, output path and blockers in the first 400 characters (orchestrator convention; HE silent on the 400)."
- The only place it comes from is the timeline's Part 1 §1.4 (L154: "orchestrator convention, from the task given to this planner"), which the brief rules a planning aid, not a source, and which is not a Part 0 row.
- What the repair must achieve: the rule rests on a citable decision (a user ruling recorded as such, or a Part 0 row), or it is listed in §16 as open with this text as its interim rule.

### B3. Class 7: a rule HK marks `[hypothesis]` is shown with only a `[measured]` status

- Source: HK L36 "A one-command job (one search, one file read) is done in your own session: a fresh helper carries about 56-60 K tokens before any work [measured, hc1-0104]; the rule itself [hypothesis, r57-0210]."
- DOC L93: "A one-command job (one search, one file read) is done in the session itself: a fresh helper carries about 56-60 K tokens before any work. HK L36 `[measured, hc1-0104]`; KR K12; HI 4.3 PROVEN."
- The figure is measured; the rule is HK's hypothesis (record r57-0210, which BJ L50-55 names as "Rules of the orchestration design with no record"). DOC drops `the rule itself [hypothesis, r57-0210]`, so the rule reads as measured. HI 4.3 rates it PROVEN ("measured fixed load"); HK, the source of truth, does not.
- What the repair must achieve: DOC L93 shows the rule's own HK status, `[hypothesis, r57-0210]`, beside the measured figure; HI's PROVEN may stay if it is marked as the inventory's rating of the measured load.

## 2. Non-breaking findings

1. DOC L79 narrows HK L29's `test` kind ("Haiku or Sonnet") to Haiku; LEDGER H1-18 (L42) says "each disagreement open", but §16 has no row for `test`. Binding decision 6 supports Haiku; the ledger reason overstates what §16 holds.
2. DOC L169 adds "or on the turn after one of the starting session's own sessions ends" to HK L87 / KR K17. It is supported by record r57-0109 as HI L1158 states it (PROVEN), but LEDGER H1-63 (L91) gives only "restated" as the reason; cite HI L1158 for the added clause.
3. RT L335 (LEDGER H4-117, `adapted`): "PC sleep: the root asks the app's keep-awake before each wave" and "a parent reads a silent child's transcript tail at its own wakes" are not in DOC; the row's reason names only what was kept, so these two parts are dropped without a word.
4. ED L217-219 (LEDGER E108, `adapted`, reason "no silent caps; dropped counts stated; scratchpad logs"): DOC L108 keeps the caps half; "command agents redirect output to logs and return tails + exit codes" survives only partly (DOC L156, L211).
5. ED L88-91 (LEDGER E47): "claims are batched per verifier" is not in DOC (EMS verifier mechanics; harmless after B2's supersession).
6. DOC L236-237 restate KR K19-K20 compactly and drop "not tuned to one repository" (K19) and "an open copy found past a sign-in" (K20).
7. DOC L102 "Not needed before Phase 4" has no source (a scheduling note, not a rule).
8. DOC L21 lists the inventory's statuses as PROVEN / UNPROVEN / KNOWN-BAD; DOC L235 also uses UNPROVEN-NO-EVIDENCE (HI's fourth status).
9. DOC L167 cites "HI 4.4" with no status (HI 4.4: PROVEN for the REPO form only).
10. DOC §7 L170 says HI 4.1 PROVEN for "write files early"; DOC §14 L282 says UNPROVEN for the same mitigation. Both are HI's (4.1 for the rule; §3 L1070-1072 for the mitigation), but the two sections read as a contradiction without saying which HI line each takes.
11. LEDGER rows E61-E64, E181 and E281 give ED line numbers one off from the source (the EMS helper matched them by range overlap); the dispositions are unaffected.

## 3. Open claims (not settled here)

1. The brief asked for helpers of type `lean-read`. That type is not available to this session (no project `.claude\agents\` file is loaded here), so both helpers ran as general helpers on Sonnet, with kind `extract`. Their tables are matches of headings to ledger rows only; the judgements above are mine from the sources. Settled by: installing `lean-read` (session 03) and rerunning, if the orchestrator wants the method followed exactly.
2. The 664 `omitted` rows were checked by sample (ED L99, L189, L271, L309; SP L1779; RT L53, L81, L147-150), not row by row. Each sampled reason holds (EMS program content, B13; Workflow machinery, B9; HE build data). Settled by: a row-by-row read of the omitted ED and SP rows against "is this a do/never for running sessions".
3. SP L117-1559 and L2122-2354 were covered by heading, through the EMS helper's table, as the brief allows; a process rule inside a product phase that neither the ledger's SP-flag rows nor the helper flagged would be missed. Settled by: a keyword read of those ranges for "session", "agent", "review", "never".
4. DOC §14 was checked against HI §3 (L1045-1147), which is outside the inventory ranges the brief names; every status there matches HI §3 or HI §4. Recorded so the check is not assumed absent.

## 4. Hash check

`Get-FileHash -Algorithm SHA256` on the 14 source files at 2026-12-05 01:26:19, compared with MANIFEST.md: **14 MATCH, 0 MISMATCH** (sizes also equal).

## 5. Coverage

- Read in full: HK (131 lines), KR (36), the 8 LA files, RT (428), ED (825), SP L1-116 and L1561-2120; BJ through the harness helper's table and the ledger's 18 BJ rows; DOC in full; LEDGER sections HK, KR, BJ and the tail in full, RT/ED/SP rows by targeted line range.
- Helper tables: `reviews\work\headings-harness.md` (304 rows, 0 "no row") and `reviews\work\headings-ems.md` (565 rows, 0 "no row"; 19 process-rule lines inside SP phase sections are covered by their phase-heading row; the flagged lines L324-325, L414-418, L704, L1522-1530 and L1556-1557 each have an SP-flag row in LEDGER, and I read SP L1520-1531 myself).
- Part 0: every row A1-A11, B1-B13, C1-C20 is in DOC §16; A11, C1, C2, C3, C10, C11 and C19 appear as settled and as rules in §1. DOC §3's table agrees with timeline Part 1 §1.1 row for row (DOC adds `orchestrate-deep`, under A1).
- Conflicts OS C1-C10: each EMS-side conflict has a `superseded` row (LEDGER L17 lists them; spot-checked E186, E191, E207, S93, S182, S191, S247, E161-E170).

DONE 2026-12-05 01:31:00


## Re-check after amendment 2 (2026-12-05)

A re-check of the repair recorded in LEDGER "Amendment 2", not a fresh full review. Read: DOC in full (354 lines), LEDGER Amendment 2 and the rows it changed, and the cited source lines (HK L36, RT L335 and L355, ED L88-91, L114-139 boundaries, L216-219, L537-539, L792-796, HI L1158).

**Overall verdict: PASS.** 3 of 3 breaking findings resolved; 10 of 10 non-breaking fixes present; finding 5's reason is sound; nothing new breaking.

### Breaking findings

| Finding | Verdict | Evidence |
|---|---|---|
| B1 (fallback for a missing lean type, unsourced) | RESOLVED | DOC L92 no longer states the rule; it says the question is open (§16 C14, with its interim rule). §16 C14 (L345) names the silent sources (HK L12, KR K1, ED L626-627) and carries the fallback as its interim rule. |
| B2 (400-character closing-message rule, unsourced) | RESOLVED | DOC L142 keeps only HK L75 / KR K14 ("under 2 K tokens") and points to §16 D-1. D-1 (L351) is marked "not a timeline row; raised by review finding B2", says no source or recorded decision gives the 400 characters, and carries the text as its interim rule. |
| B3 (hypothesis shown as measured) | RESOLVED | DOC L93: "HK L36: the figure `[measured, hc1-0104]`, the rule itself `[hypothesis, r57-0210]`"; HI 4.3's PROVEN is marked as its rating of the measured fixed load. Matches HK L36. |

### Non-breaking findings

| # | Verdict | Where |
|---|---|---|
| 1 | Fixed | DOC L79 gives HK's "Haiku or Sonnet" and the narrowing by decision 6; LEDGER H1-18 reason now says no §16 row and why. |
| 2 | Fixed | DOC L169 cites HI L1158 for the clause; HI L1158 says it (r57-0109, r57-0126, PROVEN); LEDGER H1-63 reason corrected. |
| 3 | Fixed | DOC L219-220 add the transcript-tail read, the 3x Q3 stuck rule and keep-awake before each wave; RT L335 says all three, RT L355 has "ask keep-awake". LEDGER H4-117 reason lists them. |
| 4 | Fixed | DOC L108 adds "a command run sends its output to a log file and returns the tail and the exit code"; ED L217-218 say it; LEDGER E108 reason names the dropped Workflow/schema limits. |
| 5 | Stands; reason sound | ED L91 "claims are batched per verifier" serves EMS's verifier stages, which HE's one blind review supersedes (B2, OS C2); LEDGER E47 now says so. A batching rule with no verifier stage to batch into would be a dead rule. |
| 6 | Fixed | DOC L237 "not tuned to one repository"; L238 "an open copy found past a sign-in". |
| 7 | Fixed | DOC L102 no longer has "Not needed before Phase 4". |
| 8 | Fixed | DOC L21 lists UNPROVEN-NO-EVIDENCE. |
| 9 | Fixed | DOC L167 "HI 4.4 PROVEN for the REPO form only". |
| 10 | Fixed | DOC L170 and §14 L283 each name their HI line (4.1 for the rule; §3 L1070-1072 for the mitigation). |
| 11 | Fixed | LEDGER E61 L114-117, E63 L121-125, E64 L126-134, E181 L537-539, E281 L792-796 match the ED text at those lines; E62 L119 unchanged and right. |

### Anything new

- No new breaking finding. The lines that changed are the ones the findings named: line numbers up to DOC L170 are unchanged from the reviewed version, one bullet was added in §10 (finding 3) and one row in §16 (D-1). Every added text above traces to a source line or is a §16 interim rule.
- Ledger: 1024 rows (42 kept verbatim, 265 adapted, 53 superseded, 664 omitted), counted by disposition; same as before and as Amendment 2 states.
- Hashes: `Get-FileHash -Algorithm SHA256` on the 14 source files at 2026-12-05 05:03:55 against MANIFEST.md: **14 MATCH, 0 MISMATCH.**
- Nit (non-breaking): §16 puts D-1 between C19 and C20, and its id sits close to Part 0's "D" product rows (L354); ordering and naming only.
- Open claim: no diff of the old and new DOC was available (git is barred to this session, the old text was not kept), so "nothing else reworded" rests on line alignment and reading the changed bullets, not on a byte diff.

DONE 2026-12-05 05:04:53

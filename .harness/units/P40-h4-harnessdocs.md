# P40-h4 harness docs: result

CLAUDE.md: HE and EMS named as sources with copies in `docs\orchestration\source\`; Read first starts with `README.md`; After a clear split (state file exists: read it, DONE check; absent: fresh orchestrator reads README and ORCHESTRATION). Skill table paths were already repo-relative. C19, routing, skills text unchanged.
BRIEF-TEMPLATE.md: `.harness\briefs\` no longer "HE's form, absent"; Deliverable repo-relative; limit example `r57-0173` (present in `.harness\journal\basis.jsonl`) and RECORD-INDEX pointer.
.claude\agents\*.md: no outside references; unchanged. .claude\skills: no hits; unchanged.
ENFORCEMENT-MATRIX.md: `library/journal` marked HE source, not in repo; two autoCompactWindow rows (§14.23, §16.C9) now say original PC vs clone.
HANDOVER-FEED.md: scratch-folder and `~\.claude\projects` paths replaced by neutral history wording.
HANDOVER-TEMPLATE.md: RULES.md given as in-repo path.
INSTALL-RECORD.md: HE source root neutral, history marked; kit-unit row points to `tools\kit-src\`; C9 sentence marked history.
LIVE-CHECK-BUILD-KIT.md: `C:\my-driver-work\` and `~\.claude` wording neutral/history.
TOKEN-COUNT.md: no change needed. TOOLS-INVENTORY.md: cargo path neutral; header marks it as original-PC snapshot.

Search (task 5), two hits, both in-repo paths `docs\orchestration\source\harness-engineering\...` (the `harness-engineering[\\/]` pattern), justified:
- HANDOVER-TEMPLATE.md:5
- INSTALL-RECORD.md:11
Zero hits for the other patterns.

Open points:
- `docs\plan\staged\handoff\` does not exist yet, so I could not check `modelSettings`; docs say the staged settings are to carry it, else the teammate sets it. P40: fix the wording once the file exists.
- Hook commands (`node "$CLAUDE_PROJECT_DIR/..."`) not restated in these docs; INSTALL-RECORD already quotes that form.
- Kept as history: `C:\my-driver-work\` (original PC) in LIVE-CHECK-BUILD-KIT; teammate needs own work folder outside OneDrive.
- ENFORCEMENT-MATRIX still says "user's own settings" for other items not matching the search.

DONE 2026-12-05

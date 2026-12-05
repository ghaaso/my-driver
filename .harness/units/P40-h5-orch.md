# P40-h5-orch result

ORCHESTRATION.md (line numbers after edit; before = old text replaced, all edits by exact string)
- L9 Sources: "...never edit them):" -> "...never edit them). The tags denote these in-repo copies; the original repositories (HE, EMS) are not needed and not in this repo:". Table tags and file names kept.
- L23 paths: `.harness\basis.json` -> `.harness\journal\basis.jsonl` (fanout-gate file; 18 records); "HE's `.harness\` is `.harness\`" -> "is this repo's `.harness\` (relative to the repo root)"; "session 03's install record" -> `docs\harness\INSTALL-RECORD.md`, plus kit-src note (source of kit-unit, kit-queue, built into `.harness\bin\`). Owner-name rule unchanged.
- L21: added "every record id cited ... indexed ... in `docs\orchestration\RECORD-INDEX.md`" (file does not exist yet; P40 to create).
- L38: new decision 12 (both statements verbatim, decision text, source line incl. UR-29).
- L41 C1: added history + clone anywhere fine.
- L45 C11: "(history of the harness-setup phase; build cap agreed by teammate with their orchestrator; BUILD-PLAN proposes one)".
- L115 (§5 first bullet): `.harness\basis.json` -> `.harness\journal\basis.jsonl` (consistency, not listed).
- L203 §9: "...hash-identical; its source is now `tools\kit-src\`,".
- L293 §14: "build output outside any synced folder (OneDrive or similar)".
- L343 C9: appended "For the teammate: the teammate sets it in their user settings or the project settings" (docs\plan\staged\handoff\ does not exist yet).

session-timeline.md: 2 changes. L254 `C:\Users\User\Documents\projects\harness-engineering` -> "the HE repository (not in this repo; copies in `docs\orchestration\source\`; ...)". L85 `C:\Users\User\.claude\settings.json` -> "the user settings file (`.claude\settings.json` in the user's home folder)". product-timeline.md: 0 (none found).

Search (Users[\\/]User\b, OneDrive[\\/]Documents, harness-engineering[\\/], EMS_workshop, projects[\\/]):
- ORCHESTRATION.md L13-17: `harness-engineering\harness-kit\...` are file names relative to `docs\orchestration\source\`, kept by instruction.
- session-timeline.md L16-20: same, with the in-repo `docs\orchestration\source\` prefix.
- product-timeline.md: zero. Other matches: none.

Open points: RECORD-INDEX.md, tools\kit-src\, staged\handoff\ not yet present. Decision 12 text says "UR-29 ... §1.2" unchecked.

DONE

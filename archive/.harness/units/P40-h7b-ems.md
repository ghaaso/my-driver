# P40-h7b-ems result

Files edited: docs\product\EMS-GAP-SCAN.md, docs\product\EMS-PORT-LEDGER.md.

Counts: EMS-GAP-SCAN 94 lines with `file:line` citations before, 0 after. About 52 entry-table cells, about 47 section-3 table cells, about 25 inline citations, section 1 (source list) and the header rewritten. EMS-PORT-LEDGER: 0 rewrites (it cites only EI line numbers, in-repo); note added under the title. Both files carry the note under the title.

Samples (before -> after):
1. G-01 col 2: `attendance/service.py:480-486`; `main.py:156-162`; `core/scheduler.py:56-68` -> EMS code (location dropped in P40; not needed to build)
2. 3.1 row "Export fires": `backend/app/main.py:156-162` (`PAYROLL_EXPORT_HOUR = 23`); `core/scheduler.py:56-68` (...) -> EMS code (location dropped...): "a restart within the hour still runs it"
3. D-2: confirmed in the runbook (`RUNBOOK-SELFHOST.md:2263-2265`) -> confirmed in the EMS self-host runbook (its late-sync audit section)
4. G-50 reason: (code has `require_manager`, `identity/deps.py:125-136`) -> (code has a `require_manager` check)
5. Line 3: Read-only scan of the EMS repository at `C:\Users\User\Documents\projects\EMS_workshop1\...\coord-main\` -> Read-only scan of the EMS repository (called `EMS:` below)

Searches (grep -cE per pattern; before = EMS-GAP-SCAN 94/1/1/1/0/12/0 lines, ledger 0 each; after = all 0 in both files).

DONE 21:14

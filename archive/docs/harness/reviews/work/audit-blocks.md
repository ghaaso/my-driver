# Audit blocks: side-by-side

Source = `C:\Users\User\Documents\projects\harness-engineering\.claude\` (inventory block text: `docs\scout\harness-inventory.md`). Destination = staged edited copy `docs\plan\staged\harness\.claude\hooks\` where one exists, otherwise `.claude\hooks\` or `.claude\agents\` in My Driver. Line numbers are those of each file.

## window-ceiling.mjs (I-2, inventory L210-220)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L218) | - status: PROVEN | - |
| to port (inventory L216) | - to port: copy file into `<project>/.claude/hooks/` and register with the new absolute path; delete the `SESSION_LINES` entry and r57-/r58- ids; replace `research-tree/build/` hand-over paths and the coordinator state-file lookup with the new project's STATE file names; add `modelSettings.<opus id>.autoCompactWindow` (kit's setup writes 400000 for `claude-opus-5-5`) or the Opus ceiling is never applied. Pick working copy or HEAD (HEAD lacks version 4 and the 2026-12-02 loosening). | - |
| L95 | const COMPACT_AT = 0.92;    // ORCHESTRATION.md section 5: the app compacts at 92 % of autoCompactWindow (368 K of 400 K) | const COMPACT_AT = 0.92;    // ORCHESTRATION.md section 5: the app compacts at 92 % of autoCompactWindow (368 K of 400 K) |
| L96 | const WINDOW_BY_FAMILY = { fable: 1_000_000, sonnet: 1_000_000 }; // ORCHESTRATION.md section 5: "near the 1M window" | const WINDOW_BY_FAMILY = { fable: 1_000_000, sonnet: 1_000_000 }; // ORCHESTRATION.md section 5: "near the 1M window" |
| L97 | const G_REC = 3_800;        // ORCHESTRATION.md section 5: the builders' Q3 growth, 3.8 K a call (t8-0106: between the median and Q3 of all Opus helpers here) | const G_REC = 3_800;        // ORCHESTRATION.md section 5: the builders' Q3 growth, 3.8 K a call (t8-0106: between the median and Q3 of all Opus helpers here) |
| L98 (edited) | const BUILD = process.env.WINDOW_CEILING_BUILD \|\| resolve(root, 'research-tree', 'build'); // where state files name a coordinator | const BUILD = process.env.WINDOW_CEILING_BUILD \|\| resolve(root, '.harness'); // where state files name a coordinator |
| L99 | // A Fable transcript: only the compaction cap holds it (version 3; version 2, r57-0098, had a fixed 500 K line). | same |
| L100 | const FABLE_ID = 'r58-0001'; | same |
| L101 | export const isFable = (model) => String(model \|\| '').toLowerCase().startsWith('claude-fable'); | same |
| L102 | // One session's own line (version 4, OWN_ID): a full Claude Code session id -> its hard line. Read on every call. | same |
| L103 (edited) | const OWN_ID = 'r58-0074'; | export const SESSION_LINES = Object.freeze({ |
| L104 (edited) | export const SESSION_LINES = Object.freeze({ | }); |
| L105 (edited) | // the designer of the session-tree round two: app session local_ff06297f-90c5-4ca6-a8d2-16fd842fc80c, "tree-designer" | export function ownLine(session) { |
| L106 (edited) | '9337d7a9-2c82-42d3-ad4f-f5f907964c6e': Object.freeze({ hard: 750_000, ruling: OWN_ID }), | const id = String(session \|\| '').toLowerCase(); |
| L107 (edited) | }); | return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(id) && Object.prototype.hasOwnProperty.call(SESSION_LINES, id) ? SESSION_LINES[id] : null; |
| L108 | export function ownLine(session) { | } |
| L109 | const id = String(session \|\| '').toLowerCase(); | (empty) |
| L110 | return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(id) && Object.prototype.hasOwnProperty.call(SESSION_LINES, id) ? SESSION_LINES[id] : null; | const kfmt = (x) => (Number.isFinite(x) ? `${Math.round(x / 1000)} K` : 'none'); |

Handover-path regex lines, source L268-281 and staged L268-281 (same line numbers in each file):

| Line | Source | Staged |
|---|---|---|
| L268 | const sd = norm(j.scratchpad_dir, j.cwd).replace(/\/+$/, '') + '/'; | if (/\/appdata\/local\/claude-data\/[^/]+\/side-session-notes\/./.test(x)) return true; |
| L269 | if (x.startsWith(sd)) return true; // the session's own scratchpad (a commit message file) | if (!x.startsWith(r)) return false; |
| L270 | } | const rel = x.slice(r.length); |
| L271 | if (/\/appdata\/local\/claude-data\/[^/]+\/side-session-notes\/./.test(x)) return true; | return /^\.harness\/[a-z0-9-]*state\.md$/.test(rel) |
| L272 | if (!x.startsWith(r)) return false; | \|\| /^\.harness\/briefs\/[^/]+\.md$/.test(rel) |
| L273 | const rel = x.slice(r.length); | \|\| /^\.harness\/units\/.+/.test(rel); |
| L274 (edited) | return /^research-tree\/build\/[a-z0-9-]*state\.md$/.test(rel) | } |
| L275 (edited) | \|\| /^research-tree\/build\/briefs\/[^/]+\.md$/.test(rel) | const SEG_OK = [ |
| L276 (edited) | \|\| /^research-tree\/build\/units\/.+/.test(rel); | /^cd(\s+.*)?$/, |
| L277 | } | /^git(\s+-c\s+\S+)*\s+(status\|add\|commit\|rev-parse\|log)(\s.*)?$/, |
| L278 | const SEG_OK = [ | /^node\s+("?)(\S*[\\/])?tools[\\/]journal\.mjs\1(\s.*)?$/, |
| L279 | /^cd(\s+.*)?$/, | /^date(\s.*)?$/, |
| L280 | /^git(\s+-c\s+\S+)*\s+(status\|add\|commit\|rev-parse\|log)(\s.*)?$/, | /^node\s+("?)(\S*[\\/])?\.claude[\\/]hooks[\\/]window-ceiling\.mjs\1\s+(--test-off\|--show\s.*)$/, // ends a live check |
| L281 | /^node\s+("?)(\S*[\\/])?tools[\\/]journal\.mjs\1(\s.*)?$/, | /^(head\|tail)(\s+-\S+)*$/, // only behind a pipe: no file argument |

Note (from the two files above, not from the install record): the three handover-path regexes sit at source L274-276 and at staged L271-273. Staged L274-281 are the `}`, `SEG_OK` and following lines.

## tier-hook.mjs (I-3, inventory L222-232)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L230) | - status: PROVEN | - |
| to port (inventory L228) | - to port: copy `tier-hook.mjs` + `tier-routes.json`, wire with the new path, edit routes (data only); keep or drop the r57-0026 folder check; tool names `Agent`/`Task`/`*start_session` depend on the app version. | - |
| edited lines (install record) | none ("installed unedited") | none |
| file hash | 289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE | 289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE (`.claude\hooks\tier-hook.mjs`) |

## tier-routes.json (I-4, inventory L234-243 and L975-998)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L241) | - status: PROVEN | - |
| to port (inventory L239) | - to port: rewrite kinds/models for the models the user has; compare the user memory rule (Fable only for ~600k+ context). | - |
| edited lines (install record) | none (data rewritten, no line numbers recorded) | none |
| file hash (SHA-256) | 7C157CC115837E2C08AA0AF10D38D401D8BF849DDBB3889B3F2F39A587C3D615 (`.claude\hooks\tier-routes.json` in source, version 1, 2026-11-26) | F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A (staged, `my-driver-1`, 2026-12-05) |

## count-gate.mjs (I-5, inventory L245-255)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L253) | - status: PROVEN | - |
| to port (inventory L251) | - to port: copy; `root` follows the file; WIDTHS.md location can stay or move (no file = only the app limit); the constants (10.8 min, 0.1 s, 16.7 s) are measured on this PC and may be kept. | - |
| L47 (edited) | const WIDTHS = resolve(root, 'research-tree', 'build', 'WIDTHS.md'); | const WIDTHS = resolve(root, '.harness', 'WIDTHS.md'); |

## creep-gate.mjs (I-6, inventory L270-280)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L278) | - status: PROVEN | - |
| to port (inventory L276) | - to port: copy; owner escape needs `library/journal` and `r57-` ids; "CLAUDE.md rule 8" text is REPO's; the `Deliverable:` convention must be adopted; review words are a heuristic. | - |
| edited lines (install record) | none ("installed unedited") | none |
| file hash | 02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493 | 02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493 (`.claude\hooks\creep-gate.mjs`) |

## lean-read.md (I-7, inventory L648-657)

| Ref | Source | Destination |
|---|---|---|
| status (inventory L656) | - status: PROVEN | - |
| to port (inventory L654) | - to port: copy as is to `<new>/.claude/agents/`; the kit's setup does not copy it. | - |
| edited lines (install record) | none ("installed as is (final)") | none |
| file hash | 421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD | 421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD (`.claude\agents\lean-read.md`) |

## record-guard.mjs (I-8, inventory L282-292; left behind, not copied)

| Ref | Source (`harness-engineering\.claude\hooks\record-guard.mjs`) | Destination |
|---|---|---|
| status (inventory L290) | - status: PROVEN | - |
| to port (inventory L288) | - to port: REPO-specific (journal append-only + manifests + owner-question rule). The path-normalisation and shell-write-detection core is generic as a "protect these paths" guard; replace the protected list, drop journal and question clauses, re-point settings. | - |
| L25 | //   3. No design questions to the owner (r57-0001, CLAUDE.md rule 7): every question of AskUserQuestion | not copied (`.claude\hooks\record-guard.mjs` does not exist) |
| L26 | //      starts with the kind of word it asks for and a colon: "approve:" (his go for a run, install, | not copied |
| L27 | //      download, spend, publish or commit), "cap:" (a token cap, CLAUDE.md rule 5) or "fact:" (a fact | not copied |
| L1071 | if (tool === 'AskUserQuestion') checkQuestions(); | not copied |
| L1092 | '("approve: ..."), a token cap ("cap: ...") or a fact only he can read ("fact: ..."): start each question with that kind and a colon. ' + | not copied |

DONE 2026-12-05 05:09

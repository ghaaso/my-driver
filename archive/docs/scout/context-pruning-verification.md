# Context pruning verification

Date: 2026-12-05. Session: a fresh session started after `My Driver\.claude\settings.json` was placed.

Method: step 1 (the inventory below) was written from this session's starting context before any file was read. The settings file was then compared with `docs\scout\context-pruning.md`, sections 3 (what was pruned) and 7 (how to verify). Nothing was changed except this file.

Correction: my first written inventory omitted `ListAgents`, which is loaded (top-level tool). It is listed correctly below. No verdict depends on it.

---

## Step 1: starting context (recorded before reading files)

### MCP servers

Tool groups visible (MCP servers): `mcp__ccd_connectors`, `mcp__ccd_directory`, `mcp__ccd_host`, `mcp__ccd_pr`, `mcp__ccd_session`, `mcp__ccd_session_mgmt`, `mcp__ccd_settings`, `mcp__ccd_sidebar`, `mcp__ccd_turn`, `mcp__ccd_view`, `mcp__ccd_window`, `mcp__terminal`.

Announced as still connecting at start (26):
- `plugin:data:` bigquery, databricks, definite, hex, snowflake
- `plugin:engineering:` datadog, github, gmail, google calendar, pagerduty
- `plugin:product-management:` amplitude, amplitude-eu, asana, atlassian, clickup, figma, fireflies, gmail, google calendar, intercom, linear, monday, notion, pendo, similarweb, slack

Needing authentication or failed to connect at start: none announced at start (see the post-start notices below).

`computer-use`: its instruction block is present, but no `mcp__computer-use__*` tools are visible.

### Tools, loaded (no ToolSearch needed)

`Agent`, `Artifact`, `AskUserQuestion`, `Bash`, `Edit`, `Glob`, `Grep`, `ListAgents`, `PowerShell`, `Read`, `ReportFindings`, `SendUserFile`, `Skill`, `ToolSearch`, `Workflow`, `Write`, `mcp__ccd_session__dismiss_task`, `mcp__ccd_session__hand_off_to_session`, `mcp__ccd_session__mark_chapter`, `mcp__ccd_session__read_widget_context`, `mcp__ccd_turn__update_plan`, `mcp__ccd_turn__wrap_up`, `mcp__terminal__read_terminal`.

### Tools, deferred (names only; loadable via ToolSearch)

- `ArtifactComments`, `ArtifactData`, `EnterPlanMode`, `EnterWorktree`, `ExitPlanMode`, `ExitWorktree`, `Monitor`, `SendMessage`, `SendToProject`, `SendToProjectContext`, `TaskStop`, `WebSearch`
- `mcp__ccd_connectors__`: reconnect_session_connector, session_connectors_status, set_session_connector_enabled
- `mcp__ccd_directory__`: change_directory, request_directory
- `mcp__ccd_host__`: clean_up_worktrees, discard_kept_worktree, get_storage_usage, open_in_editor, request_keep_awake, reveal_path
- `mcp__ccd_pr__`: bind_pr, get_status, set_auto_merge, set_monitor, unbind_pr
- `mcp__ccd_session__`: list_start_targets, move_to_cloud, start_session
- `mcp__ccd_session_mgmt__` (20): archive_session, clear_session, delete_session, detach_session, export_transcript, get_session, get_usage, list_events, list_sessions, search_session_transcripts, send_message, set_remote_control, set_session_effort, set_session_fast_mode, set_session_model, set_session_output_style, set_session_permission_mode, set_session_title, stop_session, unarchive_session
- `mcp__ccd_settings__`: get_settings, set_setting
- `mcp__ccd_sidebar__` (13): create_group, create_section, delete_group, delete_section, list_groups, list_sections, mark_completed, move_sessions, rename_group, rename_section, set_pinned, set_unread, set_view
- `mcp__ccd_view__`: close_pane, get_layout, set_transcript_view, show_pane
- `mcp__ccd_window__`: close_split, get_window_layout, open_session_in, set_sidebar_collapsed
- `mcp__terminal__`: list_terminal_tabs, open_terminal_tab, run_in_terminal, stop_terminal_tab

Not in my context at all: `WebFetch`; any `mcp__claude-in-chrome__*`, `mcp__Claude_Browser__*`, `mcp__computer-use__*`, `mcp__claude-artifacts__*`, `mcp__mcp-registry__*`, `mcp__scheduled-tasks__*`, `mcp__visualize__*` tools; any `mcp__<uuid>` connector tools; `NotebookEdit`, `DesignSync`, `CronCreate`, `CronDelete`, `CronList`, `RemoteTrigger`, `PushNotification`, `ScheduleWakeup`, `McpTaskCheck`, `ListPlugins`, `SearchPlugins`, `SuggestPluginInstall`, `SuggestSkills`, `ListSkills`, `SearchSkills`.

### MCP server instruction blocks

One: `computer-use`.

### Agent types (7)

`claude`, `claude-code-guide`, `Explore`, `general-purpose`, `Plan`, `statusline-setup`, `web-fetch`. No `onrecord:*` agent.

### Skills (72 listed)

Every entry shows the stub description `…` (one character). None shows a real description.

1. design-review
2. ui-ux-pro-max
3. ux-audit
4. ux-designer
5. web-design-guidelines
6. product-management:brainstorm
7. anthropic-skills:built-in-browser
8. anthropic-skills:chrome-browser
9. anthropic-skills:computer-use
10. anthropic-skills:consolidate-memory
11. anthropic-skills:deep-research
12. anthropic-skills:docs
13. anthropic-skills:docx
14. anthropic-skills:explain-usage
15. anthropic-skills:google-workspace
16. anthropic-skills:import-memory
17. anthropic-skills:morning
18. anthropic-skills:pdf
19. anthropic-skills:pptx
20. anthropic-skills:setup-claude
21. anthropic-skills:skill-creator
22. anthropic-skills:xlsx
23. cowork-plugin-management:cowork-plugin-customizer
24. cowork-plugin-management:create-cowork-plugin
25. product-management:competitive-brief
26. product-management:metrics-review
27. product-management:product-brainstorming
28. product-management:roadmap-update
29. product-management:sprint-planning
30. product-management:stakeholder-update
31. product-management:synthesize-research
32. product-management:write-spec
33. engineering:architecture
34. engineering:code-review
35. engineering:debug
36. engineering:deploy-checklist
37. engineering:documentation
38. engineering:incident-response
39. engineering:standup
40. engineering:system-design
41. engineering:tech-debt
42. engineering:testing-strategy
43. data:analyze
44. data:build-dashboard
45. data:create-viz
46. data:data-context-extractor
47. data:data-visualization
48. data:explore-data
49. data:sql-queries
50. data:statistical-analysis
51. data:validate-data
52. data:write-query
53. dataviz
54. artifact-design
55. artifact-diagramming
56. artifact-capabilities
57. update-config
58. keybindings-help
59. code-review
60. simplify
61. ship-local (shown as `ship`)
62. steward
63. fewer-permission-prompts
64. claude-approvals
65. loop
66. schedule
67. claude-api
68. workflow-authoring
69. run
70. plugin-authoring
71. init
72. security-review

No `onrecord:*` skill. No `rust-*` skill.

---

## Post-start notices (arrived after the first tool call; not part of the starting context)

- Needing authentication (19): `plugin:data:bigquery`, `plugin:data:hex`, `plugin:engineering:datadog`, `plugin:engineering:github`, `plugin:engineering:pagerduty`, `plugin:product-management:amplitude`, `plugin:product-management:amplitude-eu`, `plugin:product-management:asana`, `plugin:product-management:atlassian`, `plugin:product-management:clickup`, `plugin:product-management:figma`, `plugin:product-management:fireflies`, `plugin:product-management:intercom`, `plugin:product-management:linear`, `plugin:product-management:monday`, `plugin:product-management:notion`, `plugin:product-management:pendo`, `plugin:product-management:similarweb`, `plugin:product-management:slack`
- Failed to connect (1): `plugin:data:definite` (ENDPOINT_NOT_FOUND)

---

## Step 2: settings file (`My Driver\.claude\settings.json`)

Five top-level keys, as the doc describes:
- `enabledPlugins`: nine keys, all `false`: `engineering`, `product-management`, `data`, `cowork-plugin-management` each as `@knowledge-work-plugins` and `@synced`, plus `onrecord@skills-dir`
- `disableClaudeAiConnectors: true`
- `deniedMcpServers`: seven entries (`claude-in-chrome`, `computer-use`, `scheduled-tasks`, `mcp-registry`, `visualize`, `claude-artifacts`, `Claude_Browser`)
- `skillListingMaxDescChars: 1`
- `permissions.deny`: 25 rules (three `mcp__<uuid>` connector rules, six `mcp__` server rules, and 16 built-in tool names)

The doc's "what was pruned" and "how to verify" sections match this file.

---

## Step 3: verdicts for each item the settings target

GONE = not present in my context. STILL PRESENT = present in my context. CANNOT TELL = the evidence in my context does not settle it.

| # | Item | Verdict | Evidence |
|---|---|---|---|
| P1 | `engineering` plugin skills | STILL PRESENT | 10 `engineering:*` skills listed (items 33–42) |
| P2 | `engineering` plugin MCP servers | STILL PRESENT | `plugin:engineering:datadog`, `github`, `gmail`, `google calendar`, `pagerduty` announced as connecting at start; the first three later listed as needing auth |
| P3 | `product-management` plugin skills | STILL PRESENT | 9 `product-management:*` skills listed (items 6, 25–32) |
| P4 | `product-management` plugin MCP servers | STILL PRESENT | 16 `plugin:product-management:*` servers announced as connecting at start; 14 later listed as needing auth |
| P5 | `data` plugin skills | STILL PRESENT | 10 `data:*` skills listed (items 43–52) |
| P6 | `data` plugin MCP servers | STILL PRESENT | 5 `plugin:data:*` servers announced as connecting at start; 2 later listed as needing auth; `plugin:data:definite` failed to connect |
| P7 | `cowork-plugin-management` plugin skills | STILL PRESENT | 2 `cowork-plugin-management:*` skills listed (items 23–24). No cowork MCP server appears in my context |
| P8 | `onrecord` agents (`onrecord:*`, doc says 7) | GONE | None among the 7 agent types |
| P9 | `onrecord` skills (`onrecord:*`, doc says 10) | GONE | None among the 72 listed skills |
| P10 | `onrecord` hooks | CANNOT TELL | Hooks are not visible in my context |
| P11a | Gmail connector tools (`mcp__113b1719-…`) | GONE | No `mcp__<uuid>` tool in the deferred list |
| P11b | Google Drive connector tools (`mcp__697b328d-…`) | GONE | Same |
| P11c | Docs connector tools (`mcp__1a59c906-…`) | GONE | Same |
| P12 | `disableClaudeAiConnectors` mechanism | CANNOT TELL | P11a–c are absent, but the doc says this key does not reach the desktop app, so I cannot attribute the absence to it |
| P13 | `claude-artifacts` MCP server | GONE | No `mcp__claude-artifacts__*` tool, no instruction block. The built-in `Artifact`, `ArtifactData` and `ArtifactComments` are still present (they are not in the deny list) |
| P14 | `claude-in-chrome` tools and instruction block | GONE | No `mcp__claude-in-chrome__*` tool and no instruction block. Caveat: the system prompt's prose still mentions Chrome tools |
| P15 | `computer-use` tools | GONE | No `mcp__computer-use__*` tool |
| P16 | `computer-use` instruction block | STILL PRESENT | The `computer-use` block is in the MCP Server Instructions section |
| P17 | `mcp-registry` | GONE | No tools, no instruction block |
| P18 | `scheduled-tasks` | GONE | No `mcp__scheduled-tasks__*` tool |
| P19 | `visualize` | GONE | No `mcp__visualize__*` tool |
| P20 | `Claude_Browser` tools | GONE | No `mcp__Claude_Browser__*` tool. Caveats: the system prompt's prose still describes the built-in browser, and the `anthropic-skills:built-in-browser` stub is listed |
| P21 | `NotebookEdit` | GONE | Not in deferred or loaded tools |
| P22 | `DesignSync` | GONE | Same |
| P23 | `CronCreate` | GONE | Same |
| P24 | `CronDelete` | GONE | Same |
| P25 | `CronList` | GONE | Same |
| P26 | `RemoteTrigger` | GONE | Same |
| P27 | `PushNotification` | GONE | Same |
| P28 | `ScheduleWakeup` | GONE | Same |
| P29 | `McpTaskCheck` | GONE | Same |
| P30 | `ListPlugins` | GONE | Same |
| P31 | `SearchPlugins` | GONE | Same |
| P32 | `SuggestPluginInstall` | GONE | Same |
| P33 | `SuggestSkills` | GONE | Same |
| P34 | `ListSkills` | GONE | Same |
| P35 | `SearchSkills` | GONE | Same |
| P36 | `skillListingMaxDescChars: 1` | GONE | All 72 skill entries show only `…`, which matches a one-character cap. The token saving is not measured |
| P37 | Plugin MCP "needs authentication" and "failed to connect" notices (doc item 30) | STILL PRESENT | Arrived after start: 19 auth-needed, 1 failed (see the post-start notices) |

Totals: 28 GONE, 9 STILL PRESENT (P1–P7, P16, P37), 2 CANNOT TELL (P10, P12).

Caveat on GONE: my context shows only what is loaded now. I have no pre-change baseline, so these verdicts show absence, not the cause of it.

---

## Step 4: what must be kept

| Item | Verdict | Evidence |
|---|---|---|
| File, search and shell tools: `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `PowerShell` | PRESENT | Loaded |
| Subagent tooling: `Agent`, `ListAgents`, `SendMessage`, `TaskStop`, `Monitor` | PRESENT | Loaded or deferred |
| Subagent types: `Explore`, `Plan`, `general-purpose`, `claude`, `claude-code-guide`, `web-fetch`, `statusline-setup` | PRESENT | 7 agent types listed |
| `WebSearch` | PRESENT | Deferred |
| Web fetch via the `web-fetch` agent | PRESENT | Agent type listed |
| `WebFetch` (direct tool) | NOT PRESENT in my context | Not in the settings deny list, so the settings file does not explain it. Cause unknown; the `web-fetch` agent's description says to use it when no direct WebFetch exists |
| `ToolSearch`, plan-mode and worktree tools, `ReportFindings`, `SendUserFile`, `SendToProject(+Context)` | PRESENT | Loaded or deferred |
| `Workflow` (user-enabled) | PRESENT | Loaded |
| `ccd_session`, `ccd_session_mgmt`, `ccd_turn` (incl. `SendMessage`) | PRESENT | Listed in step 1 |
| Other `ccd_*` groups and `terminal` | PRESENT | Listed in step 1 |
| Six `rust-*` project skills under `.claude\skills\` | PRESENT ON DISK, not listed in my context (expected) | Glob finds all six `SKILL.md` files: `rust-ownership`, `rust-error-handling`, `rust-async-concurrency`, `rust-type-design`, `rust-unsafe-ffi`, `rust-security-audit`. Each has `disable-model-invocation: true`, so they are kept out of the listing by design. The sibling handover note says the same. I did not invoke them |

Everything that must be kept is present, with one exception: `WebFetch` is absent from my context, and no settings entry explains that.

---

## Step 5: exact names still present (for a future corrected file; no fix proposed here)

- Plugin skill prefixes, exactly as shown: `engineering:`, `product-management:`, `data:`, `cowork-plugin-management:`
- Plugin MCP server names, exactly as shown (`plugin:` prefix, then plugin, then server):
  - `plugin:data:bigquery`, `plugin:data:databricks`, `plugin:data:definite`, `plugin:data:hex`, `plugin:data:snowflake`
  - `plugin:engineering:datadog`, `plugin:engineering:github`, `plugin:engineering:gmail`, `plugin:engineering:google calendar`, `plugin:engineering:pagerduty`
  - `plugin:product-management:amplitude`, `plugin:product-management:amplitude-eu`, `plugin:product-management:asana`, `plugin:product-management:atlassian`, `plugin:product-management:clickup`, `plugin:product-management:figma`, `plugin:product-management:fireflies`, `plugin:product-management:gmail`, `plugin:product-management:google calendar`, `plugin:product-management:intercom`, `plugin:product-management:linear`, `plugin:product-management:monday`, `plugin:product-management:notion`, `plugin:product-management:pendo`, `plugin:product-management:similarweb`, `plugin:product-management:slack`
- Marketplace suffixes are not visible anywhere in my context. The settings keys use `@knowledge-work-plugins` and `@synced`. I cannot tell whether those ids match the app's ids or whether the app ignores `enabledPlugins`.
- `computer-use` instruction block: the server name is `computer-use`.

---

## Caveats

1. GONE verdicts show absence from this session's context only. There is no pre-change baseline in my context; the doc's pre-state is the only one available.
2. `deniedMcpServers` and `permissions.deny` cannot be separated by what I can see. The verdicts above are attributed to the item, not to a specific key.
3. `WebFetch` is absent, but no settings entry targets it. This needs checking outside the settings file.
4. The system prompt's prose still mentions Chrome and the built-in browser. The tools are absent; the prose is not removed by any settings key.
5. The `ccd_session_mgmt` group has 20 names, not the 17 the doc gives.
6. The six `rust-*` skills are absent from the listing by design (`disable-model-invocation: true`), not because they were pruned.

---

## Re-check after corrected settings

Date: 2026-12-05. Session: a brand-new session started after the corrected `My Driver\.claude\settings.json` was placed (SHA-256 F2B1195B7F514628456CE4C80E946748BD39144837E8E28E7BA1541B76D6DA1B). Nothing was changed except this file. No commit made.

### Step 1: starting context (written before reading any file)

**MCP servers**
- Announced as still connecting at start (7): `plugin:data:amplitude`, `plugin:data:amplitude-eu`, `plugin:engineering:asana`, `plugin:engineering:atlassian`, `plugin:engineering:linear`, `plugin:engineering:notion`, `plugin:engineering:slack`.
- No `plugin:product-management:*` and no other `plugin:data:*` or `plugin:engineering:*` server (datadog, github, gmail, google calendar, pagerduty, bigquery, databricks, definite, hex, snowflake) was announced.
- Notices that arrived after the first tool call (not in the starting context):
  - Needing authentication (6): `plugin:data:amplitude`, `plugin:data:amplitude-eu`, `plugin:engineering:atlassian`, `plugin:engineering:linear`, `plugin:engineering:notion`, `plugin:engineering:slack`.
  - Failed to connect (1): `plugin:engineering:asana` ("Incompatible auth server: does not support dynamic client registration").
- MCP server instruction blocks: one, `computer-use`.

**Tools loaded directly:** `Agent`, `Artifact`, `AskUserQuestion`, `Bash`, `Edit`, `Glob`, `Grep`, `ListAgents`, `PowerShell`, `Read`, `ReportFindings`, `SendUserFile`, `Skill`, `ToolSearch`, `Workflow`, `Write`, `mcp__ccd_session__dismiss_task`, `mcp__ccd_session__hand_off_to_session`, `mcp__ccd_session__mark_chapter`, `mcp__ccd_session__read_widget_context`, `mcp__ccd_turn__update_plan`, `mcp__ccd_turn__wrap_up`, `mcp__terminal__read_terminal`.

**Tools deferred (names only):** `ArtifactComments`, `ArtifactData`, `EnterPlanMode`, `EnterWorktree`, `ExitPlanMode`, `ExitWorktree`, `Monitor`, `SendMessage`, `SendToProject`, `SendToProjectContext`, `TaskStop`, `WebSearch`; prefixes `mcp__ccd_connectors__`, `mcp__ccd_directory__`, `mcp__ccd_host__`, `mcp__ccd_pr__`, `mcp__ccd_session__` (`list_start_targets`, `move_to_cloud`, `start_session`), `mcp__ccd_session_mgmt__`, `mcp__ccd_settings__`, `mcp__ccd_sidebar__`, `mcp__ccd_view__`, `mcp__ccd_window__`, `mcp__terminal__` (`list_terminal_tabs`, `open_terminal_tab`, `run_in_terminal`, `stop_terminal_tab`).

**Direct WebFetch tool:** not present.

**Agent types (7):** `claude`, `claude-code-guide`, `Explore`, `general-purpose`, `Plan`, `statusline-setup`, `web-fetch`.

**Skills listed (72):** every entry shows the one-character stub `…`.
- Non-plugin: `design-review`, `ui-ux-pro-max`, `ux-audit`, `ux-designer`, `web-design-guidelines`, `dataviz`, `artifact-design`, `artifact-diagramming`, `artifact-capabilities`, `update-config`, `keybindings-help`, `code-review`, `simplify`, `ship-local` (shown as `ship`), `steward`, `fewer-permission-prompts`, `claude-approvals`, `loop`, `schedule`, `claude-api`, `workflow-authoring`, `run`, `plugin-authoring`, `init`, `security-review`.
- `anthropic-skills:` (16): built-in-browser, chrome-browser, computer-use, consolidate-memory, deep-research, docs, docx, explain-usage, google-workspace, import-memory, morning, pdf, pptx, setup-claude, skill-creator, xlsx.
- `product-management:` (9): brainstorm, competitive-brief, metrics-review, product-brainstorming, roadmap-update, sprint-planning, stakeholder-update, synthesize-research, write-spec.
- `engineering:` (10): architecture, code-review, debug, deploy-checklist, documentation, incident-response, standup, system-design, tech-debt, testing-strategy.
- `data:` (10): analyze, build-dashboard, create-viz, data-context-extractor, data-visualization, explore-data, sql-queries, statistical-analysis, validate-data, write-query.
- `cowork-plugin-management:` (2): cowork-plugin-customizer, create-cowork-plugin.
- No `onrecord:*` skill. No `rust-*` skill.

### Step 2: what was read

- `.claude\settings.json`: five top-level keys, all as described. `enabledPlugins` has four `@claude_ai` ids set to `false` (`plugin_0155zZ…`, `plugin_01AYHY…`, `plugin_01FTLa…`, `plugin_01VTbv…`) and `onrecord@skills-dir: false`. `deniedMcpServers` has 33 entries: seven top-level servers, and 26 `plugin:*` names (5 data, 5 engineering, 16 product-management). `permissions.deny` has 25 rules.
- The earlier report (above this section) is unchanged.

### Step 3: verdicts for each item that survived the first check

| # | Item | Verdict | Evidence in this session's context |
|---|---|---|---|
| P1 | `engineering` plugin skills | STILL PRESENT | 10 `engineering:*` skills listed: `architecture`, `code-review`, `debug`, `deploy-checklist`, `documentation`, `incident-response`, `standup`, `system-design`, `tech-debt`, `testing-strategy` |
| P2 | `engineering` plugin MCP servers | STILL PRESENT (partly) | `plugin:engineering:asana`, `atlassian`, `linear`, `notion`, `slack` are present, and none is in `deniedMcpServers`. `datadog`, `github`, `gmail`, `google calendar` and `pagerduty` are GONE, as the earlier report recorded them |
| P3 | `product-management` plugin skills | STILL PRESENT | 9 `product-management:*` skills listed: `brainstorm`, `competitive-brief`, `metrics-review`, `product-brainstorming`, `roadmap-update`, `sprint-planning`, `stakeholder-update`, `synthesize-research`, `write-spec` |
| P4 | `product-management` plugin MCP servers | GONE | No `plugin:product-management:*` server is announced, connecting, authenticating or failed |
| P5 | `data` plugin skills | STILL PRESENT | 10 `data:*` skills listed. `dataviz` is a separate, non-plugin skill |
| P6 | `data` plugin MCP servers | STILL PRESENT (partly) | `plugin:data:amplitude` and `plugin:data:amplitude-eu` are present and need authentication. `bigquery`, `databricks`, `definite`, `hex` and `snowflake` are GONE |
| P7 | `cowork-plugin-management` plugin skills | STILL PRESENT | 2 skills listed: `cowork-plugin-customizer` and `create-cowork-plugin` |
| P8 | `onrecord` agents | GONE | None among the 7 agent types |
| P9 | `onrecord` skills | GONE | None among the 72 listed skills |
| P10 | `onrecord` hooks | CANNOT TELL | Hooks are not visible in my context |
| P11a–c | Gmail, Google Drive and Docs connector tools (`mcp__<uuid>`) | GONE | No `mcp__<uuid>` tool in the deferred list |
| P12 | `disableClaudeAiConnectors` mechanism | CANNOT TELL | P11a–c are absent, but my context cannot attribute that to this key |
| P13 | `claude-artifacts` MCP server | GONE | No tool, no instruction block |
| P14 | `claude-in-chrome` tools and block | GONE | No tool, no instruction block. The system prompt's prose still mentions Chrome |
| P15 | `computer-use` tools | GONE | No `mcp__computer-use__*` tool |
| P16 | `computer-use` instruction block | STILL PRESENT | `## computer-use` is in the MCP Server Instructions section |
| P17 | `mcp-registry` | GONE | No tool, no instruction block |
| P18 | `scheduled-tasks` | GONE | No tool |
| P19 | `visualize` | GONE | No tool |
| P20 | `Claude_Browser` tools | GONE | No `mcp__Claude_Browser__*` tool |
| P21–P35 | `NotebookEdit`, `DesignSync`, `CronCreate`, `CronDelete`, `CronList`, `RemoteTrigger`, `PushNotification`, `ScheduleWakeup`, `McpTaskCheck`, `ListPlugins`, `SearchPlugins`, `SuggestPluginInstall`, `SuggestSkills`, `ListSkills`, `SearchSkills` | GONE | None in loaded or deferred tools |
| P36 | `skillListingMaxDescChars: 1` | GONE (effect confirmed) | All 72 entries show `…`. The token saving is not measured |
| P37 | Plugin MCP "needs authentication" and "failed to connect" notices | STILL PRESENT under different names | The earlier 19 auth and 1 failed notices (product-management, data, most engineering, and `plugin:data:definite`) are GONE. The new notices are 6 auth (`plugin:data:amplitude`, `plugin:data:amplitude-eu`, `plugin:engineering:atlassian`, `plugin:engineering:linear`, `plugin:engineering:notion`, `plugin:engineering:slack`) and 1 failed (`plugin:engineering:asana`) |

Totals: GONE 22 (P4, P8, P9, P11a–c, P13–P15, P17–P21, P21–P35 as listed, P36). STILL PRESENT 6 (P1, P2, P3, P5, P6, P7, P16, P37 — P2, P6 and P37 partly). CANNOT TELL 2 (P10, P12).

### Step 4: nothing that was GONE has come back; what must be kept

- No item marked GONE in the earlier report has reappeared in this session's context.
- Kept and present: `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `PowerShell`; `Agent`, `ListAgents`, `SendMessage`, `TaskStop`, `Monitor`; the 7 agent types; `WebSearch`; the `web-fetch` agent; `ToolSearch`, plan-mode and worktree tools; `ReportFindings`, `SendUserFile`; `Workflow`; `mcp__ccd_session__*`, `mcp__ccd_session_mgmt__*`, `mcp__ccd_turn__*`; other `ccd_*` groups; `mcp__terminal__*`.
- Still absent: direct `WebFetch`. No settings entry targets it, so this is not explained by the settings file. The earlier report recorded the same absence.

### Step 5: exact names still present

- Skill prefixes: `engineering:`, `product-management:`, `data:`, `cowork-plugin-management:`, `anthropic-skills:`.
- Plugin MCP servers still present (none is in `deniedMcpServers`): `plugin:data:amplitude`, `plugin:data:amplitude-eu`, `plugin:engineering:asana`, `plugin:engineering:atlassian`, `plugin:engineering:linear`, `plugin:engineering:notion`, `plugin:engineering:slack`.
- `computer-use` instruction block (server name `computer-use`).

### Caveats

1. Verdicts describe this session's context only. There is no pre-change baseline in my context.
2. Step 1 differs from the earlier report's step 1. The earlier report lists 26 plugin servers as announced at start, and my context announced 7. I cannot verify either listing.
3. Plugin MCP server names in `deniedMcpServers` for `plugin:data:*` and `plugin:engineering:*` do not match the names now present. `amplitude`, `amplitude-eu`, `asana`, `atlassian`, `linear`, `notion` and `slack` are present under `plugin:data:` or `plugin:engineering:`, but the deny list only names their `plugin:product-management:` forms.
4. `onrecord` hooks and the `disableClaudeAiConnectors` mechanism remain CANNOT TELL.

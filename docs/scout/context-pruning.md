# Context pruning for helper sessions in My Driver

Date: 2026-12-05. Author: context-pruning scout session.

## Status (read first)

- v1 of the settings file was copied in by the orchestrator and verified in a fresh session (`context-pruning-verification.md`): 28 of 39 items gone, but the four account plugins (skills and MCP servers) and the computer-use instruction block were still present. **Section 8 below corrects this.** Sections 1-7 describe v1; where they conflict with section 8, section 8 wins (in particular the plugin ids in sections 3 and 5, and the saving in section 6).
- A corrected file, v2, is staged at `docs\plan\staged\settings.pruning-v2.json` with a merge note `settings.pruning-v2.md`. It is not yet tested in a fresh session.
- All token figures are estimates (characters / 4, counted from this session's own context lists), not measurements.

## 1. Audit: what a session in this folder loads

Sample: this helper session's own context. "App" = the Claude desktop app injects it per session. "User" = the user set it up. "Project" = `My Driver\.claude`.

| # | Item | Source | Verdict |
|---|---|---|---|
| **MCP servers and tools** | | | |
| 1 | Gmail connector, 29 deferred tools (`mcp__113b1719-...`) | claude.ai connector via app | PRUNE |
| 2 | Google Drive connector, 15 deferred tools (`mcp__697b328d-...`) | claude.ai connector via app | PRUNE |
| 3 | Docs connector, 3 loaded + 5 deferred (`mcp__1a59c906-...`) | claude.ai connector via app | PRUNE |
| 4 | `claude-artifacts`, 7 loaded + 37 deferred, plus a ~900-token instruction block (replaced the old `Artifact` tool) | app built-in | PRUNE |
| 5 | `claude-in-chrome`, 19 deferred + instruction block | app / Chrome extension | PRUNE |
| 6 | `computer-use`, 24 deferred + long instruction block | app built-in | PRUNE |
| 7 | `mcp-registry`, 3 deferred | app built-in | PRUNE |
| 8 | `scheduled-tasks`, 6 deferred | app built-in | PRUNE |
| 9 | `visualize` (`read_me`, `show_widget`), 2 loaded | app built-in | PRUNE |
| 10 | `Claude_Browser` (built-in browser pane), 20 loaded schemas (largest single block) | app built-in | PRUNE (restore for UI testing) |
| 11 | 19 plugin MCP servers needing auth (slack, linear, asana, notion, figma, datadog, github, pagerduty, bigquery, hex, amplitude, atlassian, ...) and `plugin:data:definite` (fails to connect) | plugins 12-14 below | PRUNE (with the plugins) |
| 12 | `ccd_session` (start_session, hand_off, mark_chapter, dismiss_task, list_start_targets, move_to_cloud), `ccd_session_mgmt` (17), `ccd_turn` (update_plan, wrap_up) | app built-in | KEEP: orchestrator depends on them |
| 13 | `ccd_pr`, `ccd_host`, `ccd_directory`, `ccd_connectors`, `ccd_settings`, `ccd_sidebar`, `ccd_view`, `ccd_window`, `terminal` (~50 names, mostly deferred) | app built-in | KEEP (names only, ~700 tokens; denying risks breaking the orchestrator; user's call) |
| **Built-in tools** | | | |
| 14 | Read, Write, Edit, Glob, Grep, Bash, PowerShell, Agent, Skill, ToolSearch, AskUserQuestion, SendMessage, ListAgents, TaskStop, Monitor, WebSearch, EnterPlanMode/ExitPlanMode, EnterWorktree/ExitWorktree, ReportFindings, SendUserFile, SendToProject(+Context) | Claude Code | KEEP |
| 15 | Workflow | Claude Code, enabled by user (`enableWorkflows: true` in `~/.claude/settings.json`) | KEEP (user's call) |
| 16 | CronCreate/Delete/List, RemoteTrigger, PushNotification, ScheduleWakeup, McpTaskCheck, NotebookEdit, DesignSync | Claude Code / app | PRUNE |
| 17 | ListPlugins, SearchPlugins, SuggestPluginInstall, SuggestSkills, ListSkills, SearchSkills | Claude Code / app | PRUNE |
| **Plugins** | | | |
| 18 | `engineering`, `product-management`, `data`, `cowork-plugin-management` (`@knowledge-work-plugins`): ~35 skills, 19 MCP servers | app account plugin sync (`plugin-list\ab1d9430\...\plugins.json`); not in `~/.claude/settings.json`, not in `~/.claude/plugins/installed_plugins.json` | PRUNE |
| 19 | `onrecord` plugin: 7 `onrecord:*` agents, 10 `onrecord:*` skills, hooks | user's own project `projects\onrecord\onrecord`, symlinked at `~/.claude/skills/onrecord` and loaded as a skills-dir plugin (`plugins\data\onrecord-skills-dir`) | PRUNE, because the task background names it explicitly. It is the user's own work, so it is also listed in section 5 |
| 20 | `anthropic-skills:*` (16 skills: built-in-browser, chrome-browser, computer-use, docs, docx, pdf, pptx, xlsx, google-workspace, deep-research, ...) | app "skills-plugin" | NEEDS-USER (plugin id unknown, see section 5); descriptions shrunk by `skillListingMaxDescChars` |
| 21 | `code-audit@My Uploads` | the user's other account (`8ce190ca`), not loaded in this account | n/a |
| 22 | `cc-plugin-*@builtin` (plugin-authoring, agents-md, diff, privacy, verbs) | Claude Code builtin | KEEP (negligible; shrunk by the description cap) |
| 23 | `relay-probe@relay-probe-market` | user, scoped to `C:\rust-work\probe\relay` only | not loaded here |
| **Skills** | | | |
| 24 | Project skills `rust-*` (6) | `My Driver\.claude\skills` | KEEP. All have `disable-model-invocation: true`, so they cost nothing in the listing and the description cap does not affect them |
| 25 | User skills `design-review`, `impeccable`, `ui-ux-pro-max`, `ux-audit`, `ux-designer`, `web-design-guidelines` | `~/.claude/skills` (user) | KEEP (user's call; descriptions are shrunk by the cap) |
| 26 | Bundled skills: `init`, `loop`, `schedule`, `claude-api`, `code-review`, `simplify`, `ship-local`, `steward`, `run`, `update-config`, `keybindings-help`, `security-review`, `fewer-permission-prompts`, `claude-approvals`, `workflow-authoring`, `plugin-authoring` | Claude Code | KEEP (shrunk by the cap) |
| 27 | `artifact-design`, `artifact-diagramming`, `artifact-capabilities`, `dataviz` | app (belong to the artifact/connector stack) | shrunk by the cap; names remain. Only `disableBundledSkills` would remove them (rejected, see section 3) |
| **Agents** | | | |
| 28 | `Explore`, `Plan`, `general-purpose`, `claude`, `claude-code-guide`, `web-fetch`, `statusline-setup` | Claude Code | KEEP (`statusline-setup` is irrelevant but only ~50 tokens) |
| 29 | `onrecord:*` (7) | item 19 | PRUNE (via plugin disable) |
| **Other** | | | |
| 30 | MCP "needs authentication" and "failed to connect" notices | app, generated from items 11 | disappear with the plugins |
| 31 | Auto-memory block + `MEMORY.md` index (2 user rules) | Claude Code, project memory dir | KEEP (the user's rules) |
| 32 | Git/commit/PR instructions | Claude Code | KEEP (helpers may commit later) |

## 2. Mechanisms and documentation sources

All from the official docs under `https://code.claude.com/docs/en/` (settings-reference, permissions, mcp, managed-mcp, plugins/loading, skills, sub-agents, env-vars, prompt-caching, desktop), fetched 2026-12-05 by a claude-code-guide subagent, and cross-checked with `harness-engineering` (`research-tree\build\top9\out\S1-skills.md`, `docs\scout\harness-inventory.md` section 2.1).

| Mechanism | Documented behaviour | Confidence |
|---|---|---|
| `enabledPlugins: {"name@marketplace": false}` | Project `false` beats a user `true`; merges per key, highest scope wins (settings-reference, plugins/loading). Account-synced plugins use `<name>@synced`; skills-dir plugins use `<name>@skills-dir`. Applies at next session start. | Syntax and precedence documented. That it removes the plugin's skills, agents, MCP servers and hooks from context is inferred. |
| `permissions.deny` with a bare tool name, `mcp__<server>`, `mcp__<server>__*` | "A bare tool name ... removes the tool from Claude's context entirely, so Claude never sees it"; a scoped rule like `Bash(rm *)` only blocks the call (permissions). Deny cannot be undone from another scope. | Documented for bare names and `mcp__` patterns. Whether server **instructions** also go: not documented. |
| `permissions.deny: Agent(name)` | Only blocks at call time per the docs' scoped-rule logic. The harness reports the app announced such types unavailable at once and helpers did not see them (hc1-0105, n=1, PROVEN in practice). I did not use it. | Context removal not documented |
| `deniedMcpServers: [{serverName}]` (any settings file) | "Claude Code refuses to load a matching server wherever it's defined", except in-process `sdk` servers, which is how the desktop app delivers connectors | Documented. Whether it reaches the desktop built-ins: not documented. Added only as a free extra. |
| `disableClaudeAiConnectors: true` | Documented, any-true wins. **Docs state it does not reach the desktop app's local sessions**: connectors arrive as in-process servers and "no MCP setting reaches them"; the user disconnects them at claude.ai/customize/connectors. | Documented limit. Kept only for terminal runs. |
| `skillListingMaxDescChars` | Positive integer, default 1536, cuts each listing entry. `skillOverrides` does **not** apply to plugin skills. PROVEN in `harness-engineering`: first call 57,133 -> 50,846 tokens (-6,287, n=1). | Documented and measured elsewhere |
| `disable-model-invocation: true` (skill frontmatter) | Removes the skill's description from context. The 6 rust-* skills already use it. | Documented |
| Hooks | **Cannot remove anything from context.** SessionStart can only add (`additionalContext`); `InstructionsLoaded` "can't block or modify instruction loading". Hooks can rewrite one tool result or block one call, nothing more. | Documented |
| Tool search / deferral | Deferred MCP tools cost only their names and server instructions at session start. Server instructions of a *connected* deferred server stay in context every turn. Denying `ToolSearch` would load everything upfront, so it is not used. | Documented |
| Desktop built-ins (computer-use, Browser tools, scheduled tasks, connectors) | Controlled by UI toggles (Settings > Code/Capabilities), not by any project settings key. | "Not documented" for settings keys |

## 3. What was pruned (in the staged settings file) and how to restore each

| Staged key | Effect | Restore |
|---|---|---|
| `enabledPlugins` four `@knowledge-work-plugins` ids = false | drops engineering, product-management, data, cowork-plugin-management: ~35 skills, 19 plugin MCP servers, their auth notices | delete the key or set `true` |
| same four with `@synced` = false | documented id pattern for account-synced plugins, a fallback in case the app injects them under that id | after the first test, delete whichever id did not matter |
| `onrecord@skills-dir` = false | drops 7 `onrecord:*` agents, 10 skills, hooks. Id derived from `plugins\data\onrecord-skills-dir`; not confirmed | delete the key |
| `disableClaudeAiConnectors` | no effect in the desktop app per docs; protects terminal runs | delete |
| `deniedMcpServers` (7 server names) | may stop built-in servers connecting, which would also drop their instruction blocks. Names guessed from tool prefixes. | delete the entry |
| `skillListingMaxDescChars: 1` | every listed skill keeps its name, description cut to 1 character | delete, or set e.g. 200 |
| `permissions.deny` `mcp__113b1719-...` (Gmail), `mcp__697b328d-...` (Drive), `mcp__1a59c906-...` (Docs) | removes those connectors' tools. These ids are the app's connector ids and may change if the connector is reconnected. | delete the rule |
| `permissions.deny` `mcp__claude-artifacts`, `mcp__claude-in-chrome`, `mcp__computer-use`, `mcp__mcp-registry`, `mcp__scheduled-tasks`, `mcp__visualize` | removes those tools | delete the rule |
| `permissions.deny` `mcp__Claude_Browser` | removes the built-in browser (20 tool schemas). **Restore if a UI/dev-server preview is ever needed**: delete this rule and the `Claude_Browser` entry in `deniedMcpServers`. | as stated |
| `permissions.deny` NotebookEdit, DesignSync, CronCreate/Delete/List, RemoteTrigger, PushNotification, ScheduleWakeup, McpTaskCheck | unneeded built-ins. ScheduleWakeup is the `/loop` pacing tool; the harness forbids polling anyway. | delete the rule |
| `permissions.deny` ListPlugins, SearchPlugins, SuggestPluginInstall, SuggestSkills, ListSkills, SearchSkills | plugin/skill discovery tools, 3 of them loaded with long schemas | delete the rule |

Only pruning keys are present: no hooks, no `model`, no `env`, no permission mode or `allow` rules. The harness installer can merge its own `hooks`, `env`, `skillOverrides` and further `deny` entries (lists merge; keys do not collide).

Rejected: `disableBundledSkills` (also removes workflows the user enabled); `ENABLE_TOOL_SEARCH`/`ToolSearch` deny (opposite effect); `autoMemoryEnabled: false` and `includeGitInstructions: false` (save ~300-600 tokens but drop the user's memory rules and git guidance, so the user's call); `Agent(...)` denies (no documented effect, tiny gain).

## 4. Kept, and why

- Core tools, subagents, WebSearch, ToolSearch, Monitor, worktree and plan-mode tools: needed to build.
- `ccd_session`, `ccd_session_mgmt`, `ccd_turn`, SendMessage, ListAgents, TaskStop: the orchestrator's session-start, session-management, task-list and wrap-up tools.
- Remaining `ccd_*` and `terminal` servers: cheap (names only) and denying them could break orchestration; the user's call.
- Project `rust-*` skills: the project's own, free in the listing.
- Everything in section 5: not mine to disable.

## 5. Needs the user's own action (cannot be set from project settings)

| What | Where | Est. saving per session |
|---|---|---|
| Disconnect Gmail, Google Drive, Docs connectors (the project deny hides their tools, but connector delivery and any instruction text are app-side; docs say no MCP setting reaches them) | claude.ai/customize/connectors | 0 to 0.3K beyond the deny rules (names) |
| Turn off **Browser tools** | Desktop app: Settings > Code (or Claude Code) > Browser tools | only if `Claude_Browser` is not removed by the deny rule (~6K) |
| Turn off computer use | Settings > Capabilities > Enable computer use (or This computer > System) | ~1K incl. instruction block |
| Turn off scheduled tasks | Settings > Code; app key `ccdScheduledTasksEnabled` in `Claude-Data\...\claude_desktop_config.json` (do not hand-edit) | ~0.2K |
| Disable the knowledge-work plugins at account level if the project key proves ineffective | claude.ai Customize > Plugins | ~9K |
| `anthropic-skills:*` plugin (16 skills): plugin id unknown to me | Customize > Plugins, or give me the id for `enabledPlugins` | ~2K beyond the description cap |
| `onrecord` plugin: pruned here because the background named it, but it is the user's own project. If wanted in other projects it is unaffected; only this project drops it. | remove the `onrecord@skills-dir` key | n/a |
| User skills `design-review`, `impeccable`, `ui-ux-pro-max`, `ux-audit`, `ux-designer`, `web-design-guidelines` (user installed, probably not Rust-relevant) | `skillOverrides` set to `"off"` in the project file, or delete from `~/.claude/skills` | ~1K at full descriptions; ~0.2K once capped |
| `Workflow` tool (long description, ~2K; user enabled `enableWorkflows`) | `~/.claude/settings.json` or `disableWorkflows: true` | ~2K |
| Auto-memory and git instructions | `autoMemoryEnabled`, `includeGitInstructions` | ~0.3-0.9K |

## 6. Estimated saving per session (estimates, unmeasured; chars / 4)

| Item | Tokens |
|---|---|
| Skill listing: ~40 plugin skills removed (~3.5K) plus description cut on the ~55 left (~4.5K); harness measured -6.3K from the cap alone | ~8,000 |
| Loaded tool schemas: Claude_Browser 20 (~6K), claude-artifacts 7 (~3.5K), docs connector 3 (~0.5K), visualize 2 (~0.6K), ScheduleWakeup (~0.7K), SearchPlugins/SuggestPluginInstall/SuggestSkills (~1.2K) | ~12,500 |
| Deferred tool names removed: ~150 names (Gmail 29, Drive 15, artifacts 37, chrome 19, computer-use 24, registry 3, scheduled 6, docs 5, misc built-ins 11) | ~2,500 |
| MCP instruction blocks (chrome, computer-use, artifacts) - only if the deny or `deniedMcpServers` stops them; not documented | 0 to 2,000 |
| 19 "needs authentication" servers and "failed to connect" notices | ~700 |
| `onrecord:*` agent list in the Agent tool | ~700 |
| **Total** | **~24,000 (range 20,000 to 27,000)** |

This sits against a fixed load of about 56-60K for a helper (hc1-0104 in the harness inventory), so roughly 35-40% of the starting context, re-read on every turn from cache.

## 7. How a fresh session verifies the result

After the settings file is copied in and a **new** session is started in `My Driver`:

1. The deferred-tool list has no `mcp__claude-in-chrome__*`, `mcp__computer-use__*`, `mcp__scheduled-tasks__*`, `mcp__mcp-registry__*`, `mcp__claude-artifacts__*`, `mcp__visualize__*`, `mcp__Claude_Browser__*`, Gmail, Drive or docs-connector names, and no `CronCreate`, `NotebookEdit`, `SearchPlugins` etc.
2. No "MCP servers require authentication" block and no `plugin:data:*`, `plugin:product-management:*`, `plugin:engineering:*` names.
3. The agent list has no `onrecord:*`.
4. The skill list shows no `product-management:`, `engineering:`, `data:`, `onrecord:` skills, and remaining entries have 1-character descriptions.
5. `ccd_session`, `ccd_session_mgmt`, `ccd_turn` and SendMessage are still present.
6. `/context` (or `/doctor`) shows the skills and tools categories smaller; compare the first-call total against about 57K for a Sonnet helper.

Likely failure points to check, with the fix:
- If plugin skills or agents are still listed: the app injects them under an id I did not guess. Read the listed prefix, or use the account-level toggle in section 5.
- If `mcp__...` tools still appear: the `mcp__` deny did not apply to desktop-delivered servers. Use the UI toggles in section 5.
- If instruction blocks still appear: no project key can remove them (documented gap).
- If a legitimate tool is missing: delete the matching deny rule (section 3).

## 8. Correction after the first fresh-session check (v2)

### What the fresh session showed
GONE (28): `onrecord` agents and skills, all connector tools (Gmail, Drive, docs), all `mcp__` servers I denied, the 16 denied built-in tools, the 1-character skill descriptions (72 skills listed, all stubs). STILL PRESENT: the four account plugins' skills (31 listed: 9 product-management, 10 engineering, 10 data, 2 cowork-plugin-management), the 26 `plugin:*` MCP servers (19 "needs authentication" notices and 1 failed connection after start), and the `computer-use` instruction block.

### Real identifiers (read-only inspection)
- `~/.claude/plugins/installed_plugins.json` and `known_marketplaces.json` hold only `relay-probe` (project-scoped elsewhere). The four plugins are not registered there or in any user settings file.
- The desktop app's own list (`Claude-Data\...\plugin-list\ab1d9430\e879f786\plugins.json`) calls them `engineering@knowledge-work-plugins` etc., installed under `...\rpm\ab1d9430\e879f786\plugin_01...`. Those names are the app's, and a fresh session proved they are not what `enabledPlugins` matches.
- The running session records the same plugins as `AccountPluginEnabled` events with ids `plugin_<opaque>@claude_ai` (transcript line 11): engineering `plugin_01FTLa86dhbVJ3HB1LdHdhN7`, product-management `plugin_01AYHYqVLaZRH2Vi6aHgDwEw`, data `plugin_01VTbvGZYaCVU2CNSvhDCnkg`, cowork-plugin-management `plugin_0155zZVATbJU3jHUmPP9NvMC`. This is the only id the runtime itself shows for them.
- `onrecord@skills-dir` is confirmed correct (derived from `plugins\data\onrecord-skills-dir`): its agents and skills are gone.

### Documentation, and what it does not say
Source: https://code.claude.com/docs/en/plugins/loading.md, plugins/install.md, plugins/org.md, settings.md, mcp.md, managed-mcp.md, permissions.md, skills.md, desktop.md, computer-use.md.
- Documented key for account-synced plugins: `"<name>@synced": false`, valid in project `.claude/settings.json`. This was in v1 and did **not** work in the desktop app. `plugin_...@claude_ai` appears nowhere in the docs. So v2's `@claude_ai` keys are an evidence-based but undocumented attempt.
- Documented reasons a project `false` may lose: the plugin is marked required by the organisation, a higher scope (local, `--settings`, managed) sets `true`, the folder is untrusted, or the desktop app injects the plugin outside this path (desktop behaviour not documented).
- `syncClaudeAiPlugins: false` and `syncClaudeAiSkills: false` are honoured only in user, local or managed settings; a `false` in `.claude/settings.json` is ignored. The project-folder option is `My Driver\.claude\settings.local.json` (offered in the v2 note, unverified for the desktop Code tab).
- Plugin MCP servers register as `plugin:<plugin>:<server>`. `deniedMcpServers` is documented as covering plugin-added servers, "other than in-process `type: sdk` entries", and desktop-delivered connectors are in-process. Whether it stops the startup "needs authentication" notice is not documented. `permissions.deny` for them would be `mcp__plugin_<plugin>_<server>__*` (spaces become `_`), but unauthenticated servers expose no tools, so it gains nothing. `disabledMcpServers` lives in `~/.claude.json` (user level), so it is out of bounds.
- Plugin skills: `skillOverrides` explicitly ignores them; `Skill(name)` deny blocks calls and is not documented to hide the listing; a bare `Skill` deny would also kill the project's own skills.
- Hooks still cannot remove anything from context.

### What v2 does (staged, not yet applied)
Replaces the eight wrong plugin keys with the four `@claude_ai` ids, keeps `onrecord@skills-dir`, adds the 26 exact `plugin:*` server names to `deniedMcpServers`. Everything else is identical to v1. SHA-256 `F2B1195B7F514628456CE4C80E946748BD39144837E8E28E7BA1541B76D6DA1B`.

### What no project setting can fix (the user's own action)

| Item | Where to switch it off | Tokens at stake |
|---|---|---|
| The four plugins' 31 skill entries and 26 plugin servers, if v2 fails too | claude.ai Customize > Plugins: turn off engineering, product-management, data, cowork-plugin-management (the desktop app syncs them from the account). Terminal equivalent, user level: `claude plugin disable <name>@synced`. Folder-level alternative to try first: `syncClaudeAiPlugins: false` in `My Driver\.claude\settings.local.json` | skill names ~0.4K + server announcements and notices ~0.6K = **~1K** per session (descriptions are already cut to 1 character by the cap, so the plugin skills now cost little) |
| `computer-use` instruction block | Desktop app Settings > Capabilities (or This computer > System) > turn off "Enable computer use". No project key reaches it (docs: not documented) | **~0.9K** (estimate: the block is about 3,500 characters) |
| Anthropic synced skills (`anthropic-skills:*`, 16 entries) | `syncClaudeAiSkills: false` in `settings.local.json` (honoured there; desktop effect unverified), or claude.ai skills settings | ~0.3K |
| Chrome/built-in browser prose in the system prompt | Desktop app: Settings > Code > Browser tools | ~0.2K, no project key |
| `WebFetch` absent from the verification session, no entry in my settings targets it | unknown cause, outside this task | n/a |

### Corrected saving estimate
Realised after the first check (v1): about **22,000 tokens per session** (range 19-25K). Largest parts: skill description cap ~8K (this is what removed the plugin descriptions), loaded tool schemas ~12.5K (Claude_Browser, artifacts, docs connector, visualize, discovery tools), deferred names ~2.5K. Still unsaved: ~2K (plugin skill names and plugin server notices ~1K, computer-use block ~0.9K). The earlier ~24K figure overstated the plugin skill part, because the cap had already removed most of those descriptions. If v2 works, ~1K more is saved; the computer-use block needs the app toggle.

### How to verify v2 in a fresh session
No `engineering:`, `product-management:`, `data:`, `cowork-plugin-management:` skill; no `plugin:*` entries in the connecting list, the authentication notice or the failure notice; `onrecord` still absent; `ccd_session`, `ccd_session_mgmt`, `ccd_turn`, SendMessage still present. If plugins remain: try `settings.local.json` (above), then the account toggle. Remove `@claude_ai` keys later if they prove inert.

## 9. Second correction (v3): missed plugin servers, plugin skills, computer-use

### Re-check of v2 (fresh session, per the orchestrator)
GONE: `plugin:product-management:*`, the 26 denied plugin servers, `onrecord` agents and skills, the denied built-in tools, connector, computer-use and browser tools; no regression. STILL PRESENT: seven plugin servers I had not listed (`plugin:engineering:asana|atlassian|linear|notion|slack`, `plugin:data:amplitude|amplitude-eu`), the four plugins' skills, the computer-use instruction block.
This proves `deniedMcpServers` works on plugin servers in the desktop app. It does not prove the plugin ids: the skills remain.

### v3 (staged): `docs\plan\staged\settings.pruning-v3.json`
SHA-256 `4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E`. v2 plus 8 `deniedMcpServers` entries, bringing the plugin names to all 34 declared by the plugin manifests (engineering 10, product-management 16, data 8; cowork-plugin-management declares none). The eight: `plugin:engineering:` asana, atlassian, linear, notion, slack; `plugin:data:` amplitude, amplitude-eu, atlassian. Cause of the miss in v2: I listed only the servers named in the verification's start notice and did not cross-check each plugin's `.mcp.json`. Fixed by enumerating from disk; the staged note records the check. Section 8's "26 plugin servers" is superseded by 34.

### (b) Plugin skills: what can still work at project scope
- Not confirmed: that the `plugin_...@claude_ai` ids are correct. They are recorded by the app but not documented as `enabledPlugins` keys, and the plugins still load, so they are either wrong or ignored. I leave them as they are.
- One documented candidate remains: `<name>@inline: false`. `@inline` is the origin of plugins passed by `--plugin-dir`, `CLAUDE_CODE_PLUGIN_DIRS` or the Agent SDK `plugins` option, and the docs say a `false` in any settings file switches such a plugin off (plugins/loading.md, "Keep a session-only plugin from loading"). The desktop app runs on the Agent SDK and holds these plugins as local folders, so it fits. It is not confirmed for the desktop app. Staged as the optional `settings.pruning-v3b-inline.json` (SHA-256 `69C8E986AB6DEDD20E4D3E1E17A38EF0E90C030A1654307F27E850C2829091BE`) so one fresh session can test it. This is the last id I would try.
- No other project-scope route: `skillOverrides` ignores plugin skills, `Skill(...)` denies block calls without being documented to hide the listing, a bare `Skill` deny removes the project's skills too, `syncClaudeAiPlugins` is ignored in `.claude/settings.json`, and its honoured scopes (`settings.local.json`) are documented for terminal, Cowork and cloud sessions rather than the desktop Code tab. If the plugin ids are final, `settings.local.json` with `{"syncClaudeAiPlugins": false}` is the only other folder-level attempt.

### Where the user switches each off, and what is still at stake
With descriptions capped to one character:
| Item | Place | Tokens still at stake |
|---|---|---|
| Plugin skills (31 entries: product-management 9, engineering 10, data 10, cowork-plugin-management 2) | claude.ai Customize > Plugins: turn off the four plugins (account-level; applies to all projects) | about 0.4K (name plus the one-character stub, roughly 12 tokens each) |
| Plugin server announcements and notices, if v3 does not stop them | same toggle | v3 should leave about 0; before v3 about 0.2K for the seven missed servers |
| Computer-use instruction block | Desktop app Settings > Capabilities (or This computer > System) > "Enable computer use" off. No project key reaches it: it is delivered in-process, and `deniedMcpServers` and a tool deny did not remove it | about 0.9K (estimate, roughly 3,500 characters) |
| `anthropic-skills:*` (16 entries) | claude.ai skills sync, or `syncClaudeAiSkills: false` in `settings.local.json` (desktop effect unverified) | about 0.3K |

Total still unsaved after v3: about 1.6K per session, less than 3% of a 57K helper start. The realised saving stays about 22K; with v3 it should be about 22.5K.

### Verifying v3
No `plugin:*` entry in the connecting list, the authentication notice or the failure notice. Plugin skills present or absent tells whether v3b is needed.

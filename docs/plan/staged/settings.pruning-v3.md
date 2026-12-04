# Merge note: settings.pruning-v3.json (and optional v3b)

## v3 (the requested file)

`settings.pruning-v3.json`, SHA-256 `4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E`. It is the live `.claude\settings.json` (byte-identical to v2, checked) plus 8 new `deniedMcpServers` entries. All five top-level keys, the five `enabledPlugins` entries and the 25 `permissions.deny` rules are unchanged (checked by script).

Added `deniedMcpServers` entries (exact names, `plugin:<plugin>:<server>`):

- `plugin:engineering:asana`
- `plugin:engineering:atlassian`
- `plugin:engineering:linear`
- `plugin:engineering:notion`
- `plugin:engineering:slack`
- `plugin:data:amplitude`
- `plugin:data:amplitude-eu`
- `plugin:data:atlassian`

The first seven are the ones the re-check found still present. `plugin:data:atlassian` is the eighth, found by enumeration though it was not reported present.

### Enumeration (so nothing else is missed)
Source: each plugin's `.mcp.json` under `Claude-Data\claude_pzs8sxrjxfjjc\rpm\ab1d9430\e879f786\plugin_*`, with the plugin name from its `.claude-plugin\plugin.json`:
- engineering (10): slack, linear, asana, atlassian, notion, github, pagerduty, datadog, google calendar, gmail
- product-management (16): slack, linear, asana, monday, clickup, atlassian, notion, figma, amplitude, amplitude-eu, pendo, intercom, fireflies, google calendar, gmail, similarweb
- data (8): snowflake, databricks, bigquery, hex, amplitude, amplitude-eu, atlassian, definite
- cowork-plugin-management: declares no server (its `customized-mcp.json` is an example file inside a skill, not a registration).

That is 34 names; a script confirmed all 34 are in v3 and none is missing. Servers appear only under their own plugin's prefix; the same server (slack, linear, ...) is a separate entry in each plugin that declares it. The only other source would be claude.ai connectors (`claude.ai <Name>`), which are not in plugin manifests and are in-process, outside `deniedMcpServers`.

## v3b (optional, not requested): `settings.pruning-v3b-inline.json`

SHA-256 `69C8E986AB6DEDD20E4D3E1E17A38EF0E90C030A1654307F27E850C2829091BE`. v3 plus four `enabledPlugins` keys: `engineering@inline`, `product-management@inline`, `data@inline`, `cowork-plugin-management@inline` = false. Nothing else differs.

Why: the plugin skills stay listed although the `@claude_ai` ids are false, and the `@claude_ai` ids are not documented, only observed in telemetry. The documented origin `@inline` is produced by `--plugin-dir`, `CLAUDE_CODE_PLUGIN_DIRS` and the Agent SDK `plugins` option (https://code.claude.com/docs/en/plugins/loading.md, "Keep a session-only plugin from loading": `"hello-plugin@inline": false` in any settings file). The desktop app runs sessions through the Agent SDK and keeps these plugins as local folders (`rpm\...\plugin_...` install paths), so `@inline` is the most plausible remaining id. It is a documented form, not confirmed for the desktop app. If the fresh check shows the plugin skills gone, delete the `@claude_ai` keys; if not, stop guessing ids and use the account-level toggle in the report (section 9).

To read the id instead of guessing: `claude plugin list --json` prints each plugin's exact id, but only the terminal's view (inline plugins appear only with the same flag before the subcommand), so it cannot show the desktop app's id. Not run here.

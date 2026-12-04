# Merge note: settings.pruning-v2.json

Replaces `My Driver\.claude\settings.json` wholesale (it is a complete file; all five top-level keys of the live file are kept and `permissions.deny` is byte-for-byte the same 25 rules). SHA-256 of the staged file: `F2B1195B7F514628456CE4C80E946748BD39144837E8E28E7BA1541B76D6DA1B`.

## What changed

1. `enabledPlugins`
   - Removed the eight keys `engineering|product-management|data|cowork-plugin-management` with `@knowledge-work-plugins` and `@synced`. A fresh session after v1 still loaded all four plugins, so those ids do not match what the desktop app registers (verification report P1-P7).
   - Added four keys with the ids the desktop session itself records for these plugins (`AccountPluginEnabled` events in this session's transcript, `plugin_<opaque>@claude_ai`), matched to the plugin folders in `Claude-Data\...\rpm\ab1d9430\e879f786\`:
     - `plugin_01FTLa86dhbVJ3HB1LdHdhN7@claude_ai` = engineering
     - `plugin_01AYHYqVLaZRH2Vi6aHgDwEw@claude_ai` = product-management
     - `plugin_01VTbvGZYaCVU2CNSvhDCnkg@claude_ai` = data
     - `plugin_0155zZVATbJU3jHUmPP9NvMC@claude_ai` = cowork-plugin-management
   - Kept `onrecord@skills-dir`: confirmed working (no `onrecord:*` agents or skills in the fresh session).
   - Honest status: the `@claude_ai` ids are observed in the app's own records but **not documented** as an `enabledPlugins` key. The docs name only `<name>@synced`, which has just been shown not to work here. A fresh session must confirm this.
2. `deniedMcpServers`: kept the seven existing entries and added 26 exact plugin server names (`plugin:<plugin>:<server>`, copied from the fresh session's own notices, including `google calendar` with its space). Documented as applying to plugin-added servers, but docs say it skips in-process `sdk` servers, which is how the desktop app may deliver them. If it fails, the notices stay.
3. Nothing else changed: no hooks, env, model or permission-mode keys; no `permissions.deny` changes. I did not add per-server `mcp__plugin_...` deny rules: unauthenticated servers expose no tools to remove.

## Not fixable from the project settings file

- **Plugin skills** (`engineering:`, `product-management:`, `data:`, `cowork-plugin-management:`): `skillOverrides` ignores plugin skills (docs); a `Skill(...)` deny only blocks calls and is not documented to hide the listing; a bare `Skill` deny would also remove the project's skills. Left alone.
- **`computer-use` instruction block**: the desktop app delivers it in-process; no documented project key reaches it.

## Optional second file (not staged, orchestrator's call)

`My Driver\.claude\settings.local.json` is the only other project-folder scope where these two documented keys are honoured (a `false` in `.claude/settings.json` is ignored):

```json
{ "syncClaudeAiPlugins": false, "syncClaudeAiSkills": false }
```

They stop Claude Code loading the account's synced plugins and skills (`anthropic-skills:*`). The docs name terminal, Cowork and cloud sessions, not the desktop Code tab, so the effect there is unverified. Try only if v2 fails to remove the plugins; it also hides account skills for every session in this folder.

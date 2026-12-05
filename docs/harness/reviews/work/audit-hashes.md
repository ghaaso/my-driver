# Audit hashes

## Main table

| relative path | destination SHA-256 | source SHA-256 | equal (yes/no) | record source hash | record staged hash |
|---|---|---|---|---|---|
| agents\lean-read.md | 421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD | 421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD | yes | 421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD | installed as is (no staged file) |
| hooks\count-gate.mjs | 25A07BF7AFC2845268778FC47D0E8AF76A42436C9AF59A024B129FB48AE04F44 | 627B98923BC6F48440042D149D39FCC058836849F5CFD143535C58DA0CBBC8BE | no | 627B98923BC6F48440042D149D39FCC058836849F5CFD143535C58DA0CBBC8BE | 25A07BF7AFC2845268778FC47D0E8AF76A42436C9AF59A024B129FB48AE04F44 |
| hooks\count-gate.test.mjs | B20AD19B3794380E7CF8E51AF312DE09FC256322C1030E91DA64EABA95893A8F | 2885905FEAD3C7988FCF4571092D246E5C50AEAB794BE32FAEC1B0AE502BF5FD | no | 2885905FEAD3C7988FCF4571092D246E5C50AEAB794BE32FAEC1B0AE502BF5FD | B20AD19B3794380E7CF8E51AF312DE09FC256322C1030E91DA64EABA95893A8F |
| hooks\creep-gate.mjs | 02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493 | 02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493 | yes | 02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493 | installed unedited (no staged file) |
| hooks\creep-gate.test.mjs | 7FDF5400FF9C2D76B12465A781DB4D2D40B9BDA90D142379DC6B9EA396021AAF | 7FDF5400FF9C2D76B12465A781DB4D2D40B9BDA90D142379DC6B9EA396021AAF | yes | 7FDF5400FF9C2D76B12465A781DB4D2D40B9BDA90D142379DC6B9EA396021AAF | installed unedited (no staged file) |
| hooks\tier-hook.mjs | 289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE | 289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE | yes | 289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE | installed unedited (no staged file) |
| hooks\tier-hook.test.mjs | 800D6318C0E3862B34F6A354965E5C5F6301186BDC38EBD321B18F31FE9805A1 | 800D6318C0E3862B34F6A354965E5C5F6301186BDC38EBD321B18F31FE9805A1 | yes | 800D6318C0E3862B34F6A354965E5C5F6301186BDC38EBD321B18F31FE9805A1 | installed unedited (no staged file) |
| hooks\tier-routes.json | F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A | 7C157CC115837E2C08AA0AF10D38D401D8BF849DDBB3889B3F2F39A587C3D615 | no | n/a (data rewritten) | F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A |
| hooks\window-ceiling.mjs | CD0D4164BD7334B258DB2298C19FFA926BA5E2E45E57E56B4BC7EA93A211C609 | 6F9DA587E5FC8071023C6B2B0291414962BAE00B68F72370F6F40E885B7F6D48 | no | 6F9DA587E5FC8071023C6B2B0291414962BAE00B68F72370F6F40E885B7F6D48 | CD0D4164BD7334B258DB2298C19FFA926BA5E2E45E57E56B4BC7EA93A211C609 |
| hooks\window-ceiling.test.mjs | EC3407FD32A93A258C0E3787064D6F25CCB2B2DED1414B485A0F61FBBF3A405E | 089E75EB14E86FBF65976C66A9ED3DCD4BF7C5E26E29EAA0ED01E9B2128C666D | no | 089E75EB14E86FBF65976C66A9ED3DCD4BF7C5E26E29EAA0ED01E9B2128C666D | EC3407FD32A93A258C0E3787064D6F25CCB2B2DED1414B485A0F61FBBF3A405E |
| settings.json | 79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF | 3C938D7D5845768C5C83119D3E94557000CDC095AEB98EB76235AED941255E18 | no | 4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E (live, at start) | 79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF (docs\plan\staged\settings.proposed.json) |

## Diffs for unequal pairs (git diff --no-index --unified=0, source then destination)

### hooks\count-gate.mjs

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\count-gate.mjs', LF will be replaced by CRLF the 
next time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\count-gate.mjs', LF will be 
replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\count-gate.mjs" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\count-gate.mjs"
index 5378394..748e211 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\count-gate.mjs"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\count-gate.mjs"	
@@ -47 +47 @@ const root = resolve(here, '..', '..');
-const WIDTHS = resolve(root, 'research-tree', 'build', 'WIDTHS.md');
+const WIDTHS = resolve(root, '.harness', 'WIDTHS.md');
```

### hooks\count-gate.test.mjs

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\count-gate.test.mjs', LF will be replaced by CRLF 
the next time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\count-gate.test.mjs', LF 
will be replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\count-gate.test.mjs" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\count-gate.test.mjs"
index 0575e08..ec478f6 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\count-gate.test.mjs"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\count-gate.test.mjs"	
@@ -33,2 +33,2 @@ function fixture(widths) {
-  mkdirSync(join(r, 'research-tree', 'build'), { recursive: true });
-  if (widths != null) writeFileSync(join(r, 'research-tree', 'build', 'WIDTHS.md'), widths);
+  mkdirSync(join(r, '.harness'), { recursive: true });
+  if (widths != null) writeFileSync(join(r, '.harness', 'WIDTHS.md'), widths);
@@ -186 +186 @@ test('2026-11-23 replayed: 13 running and a batch of 16 at once: 7 pass, 9 are r
-const PLAN = resolve(repo, 'research-tree', 'build', 'plan.json'), REAL_WIDTHS = resolve(repo, 'research-tree', 'build', 'WIDTHS.md');
+const PLAN = resolve(repo, 'research-tree', 'build', 'plan.json'), REAL_WIDTHS = resolve(repo, '.harness', 'WIDTHS.md');
@@ -188 +188 @@ const noPlan = !existsSync(PLAN) && 'research-tree/build/plan.json (the owner\'s
-const noWidths = !existsSync(REAL_WIDTHS) && 'research-tree/build/WIDTHS.md (the owner\'s widths) is not in this clone';
+const noWidths = !existsSync(REAL_WIDTHS) && '.harness/WIDTHS.md (the owner\'s widths) is not in this clone';
```

### hooks\tier-routes.json

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\tier-routes.json', LF will be replaced by CRLF the 
next time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\tier-routes.json', LF will 
be replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\tier-routes.json" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\tier-routes.json"
index 273f777..2ad1faf 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\tier-routes.json"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\tier-routes.json"	
@@ -2,3 +2,3 @@
-  "version": 1,
-  "date": "2026-11-26",
-  "source": "docs/ORCHESTRATION-DESIGN-2026-10.md section 3 (tier guide), whose tier rows ran and worked on 2026-11-01 (library record r57-0201); the owner's rulings r57-0005 and r57-0021; version 1 adds orchestrate-deep for r57-0035 (Fable orchestrates children that have children of their own) and removes fable from never (task r57-0517). 2026-11-26: each kind carries the efforts its models allow, from the design of record r57-0207 (Haiku low or medium, Sonnet medium or high, Opus high or xhigh, Fable as Opus; a kind on two models allows both sets); only kit-tier-hook in kit mode checks them, as a trial; the JavaScript hook does not. 2026-11-24: adds design (UI/UX research and prototypes) on Fable, on the owner's approve: of that day. 2026-12-01: analyse also on Fable, on the owner approve: of that day (Yes, allow Fable), for a session that must hold several fields and their teaching texts in one window (the kit pipeline design; research-tree/build/KIT-SPEED-STATE.md).",
+  "version": "my-driver-1",
+  "date": "2026-12-05",
+  "source": "docs/plan/session-timeline.md Part 1 ┬º1.1 (interim; finalised by session 06). Shape copied from harness-engineering .claude/hooks/tier-routes.json; efforts are data only, the JavaScript hook does not check them.",
@@ -6,9 +6,2 @@
-    "locate": { "models": ["haiku"], "efforts": ["low", "medium"], "for": "where is X: paths and lines, no judgment" },
-    "extract": { "models": ["haiku"], "efforts": ["low", "medium"], "for": "extraction from one file into a fixed schema, no inference, nothing across files" },
-    "read": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "reading with light reasoning across files: maps, cross-references, citation checks" },
-    "collect": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "collecting published sources and quoting them" },
-    "run": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "running commands or checks and reporting what happened" },
-    "build": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "straightforward implementation, not invariant-sensitive code" },
-    "build-invariant": { "models": ["opus"], "efforts": ["high", "xhigh"], "for": "invariant-sensitive code: fence, claim, lock, ledger, planner, hook" },
-    "analyse": { "models": ["opus", "fable"], "efforts": ["high", "xhigh"], "for": "deep analysis and design; on Fable where one session must hold several fields in one window" },
-    "design": { "models": ["fable"], "efforts": ["high", "xhigh"], "for": "UI/UX research and prototypes, at high effort (the owner, 2026-11-24, docs/program/monitor/NEXT-ROUND-8.md (l))" },
+    "orchestrate": { "models": ["opus"], "efforts": ["high"], "for": "a session or helper that coordinates helpers" },
+    "analyse": { "models": ["opus"], "efforts": ["high", "xhigh"], "for": "deep analysis and design" },
@@ -16,3 +9,9 @@
-    "orchestrate": { "models": ["opus"], "efforts": ["high", "xhigh"], "for": "a helper or child session that coordinates helpers which have no helpers of their own" },
-    "orchestrate-deep": { "models": ["fable"], "efforts": ["high", "xhigh"], "for": "a helper or session that orchestrates children which have children of their own (r57-0035)" },
-    "test": { "models": ["haiku", "sonnet"], "efforts": ["low", "medium", "high"], "for": "a dummy session or helper that only tests something" }
+    "build": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "straightforward implementation" },
+    "build-invariant": { "models": ["sonnet"], "efforts": ["high"], "for": "invariant-sensitive implementation" },
+    "read": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "reading with light reasoning across files" },
+    "collect": { "models": ["sonnet"], "efforts": ["medium", "high"], "for": "collecting published sources and quoting them" },
+    "locate": { "models": ["haiku", "sonnet"], "efforts": ["low", "medium"], "for": "where is X: paths and lines, no judgment" },
+    "extract": { "models": ["haiku", "sonnet"], "efforts": ["low", "medium"], "for": "extraction from one file into a fixed schema, no inference" },
+    "run": { "models": ["haiku", "sonnet"], "efforts": ["low", "medium", "high"], "for": "running commands or checks and reporting what happened" },
+    "test": { "models": ["haiku", "sonnet"], "efforts": ["low", "medium", "high"], "for": "a dummy session or helper that only tests something" },
+    "large-context": { "models": ["fable"], "efforts": ["high"], "for": "work that needs about 600k tokens or more of context in one window" }
```

### hooks\window-ceiling.mjs

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\window-ceiling.mjs', LF will be replaced by CRLF 
the next time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\window-ceiling.mjs', LF will 
be replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\window-ceiling.mjs" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\window-ceiling.mjs"
index 8dc8ac6..d424397 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\window-ceiling.mjs"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\window-ceiling.mjs"	
@@ -98 +98 @@ const G_REC = 3_800;        // ORCHESTRATION.md section 5: the builders' Q3 grow
-const BUILD = process.env.WINDOW_CEILING_BUILD || resolve(root, 'research-tree', 'build'); // where state files name a coordinator
+const BUILD = process.env.WINDOW_CEILING_BUILD || resolve(root, '.harness'); // where state files name a coordinator
@@ -103 +102,0 @@ export const isFable = (model) => String(model || '').toLowerCase().startsWith('
-const OWN_ID = 'r58-0074';
@@ -105,2 +103,0 @@ export const SESSION_LINES = Object.freeze({
-  // the designer of the session-tree round two: app session local_ff06297f-90c5-4ca6-a8d2-16fd842fc80c, "tree-designer"
-  '9337d7a9-2c82-42d3-ad4f-f5f907964c6e': Object.freeze({ hard: 750_000, ruling: OWN_ID }),
@@ -274,3 +271,3 @@ function handoverPath(p, j) {
-  return /^research-tree\/build\/[a-z0-9-]*state\.md$/.test(rel)
-    || /^research-tree\/build\/briefs\/[^/]+\.md$/.test(rel)
-    || /^research-tree\/build\/units\/.+/.test(rel);
+  return /^\.harness\/[a-z0-9-]*state\.md$/.test(rel)
+    || /^\.harness\/briefs\/[^/]+\.md$/.test(rel)
+    || /^\.harness\/units\/.+/.test(rel);
```

### hooks\window-ceiling.test.mjs

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\window-ceiling.test.mjs', LF will be replaced by 
CRLF the next time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\window-ceiling.test.mjs', LF 
will be replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\window-ceiling.test.mjs" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\window-ceiling.test.mjs"
index 935ea18..fbe3b51 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\window-ceiling.test.mjs"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\hooks\\window-ceiling.test.mjs"	
@@ -119,5 +119,5 @@ const allowed = [
-  ['Write', { file_path: 'research-tree/build/TOP-STATE.md', content: 'x' }],
-  ['Write', { file_path: ROOT.replace(/\//g, '\\') + '\\research-tree\\build\\STATE.md', content: 'x' }],
-  ['Edit', { file_path: ROOT + '/research-tree/build/TOP8-STATE.md', old_string: 'a', new_string: 'b' }],
-  ['Write', { file_path: ROOT + '/research-tree/build/briefs/TOP9.md', content: 'x' }],
-  ['Write', { file_path: ROOT + '/research-tree/build/units/T8-CEIL/result.md', content: 'x' }],
+  ['Write', { file_path: '.harness/TOP-STATE.md', content: 'x' }],
+  ['Write', { file_path: ROOT.replace(/\//g, '\\') + '\\.harness\\STATE.md', content: 'x' }],
+  ['Edit', { file_path: ROOT + '/.harness/TOP8-STATE.md', old_string: 'a', new_string: 'b' }],
+  ['Write', { file_path: ROOT + '/.harness/briefs/TOP9.md', content: 'x' }],
+  ['Write', { file_path: ROOT + '/.harness/units/T8-CEIL/result.md', content: 'x' }],
@@ -126 +126 @@ const allowed = [
-  ['Read', { file_path: ROOT + '/research-tree/build/TOP-STATE.md' }],
+  ['Read', { file_path: ROOT + '/.harness/TOP-STATE.md' }],
@@ -128 +128 @@ const allowed = [
-  ['Bash', { command: `cd ${ROOT} && git add research-tree/build/TOP-STATE.md && git commit -F msg.txt` }],
+  ['Bash', { command: `cd ${ROOT} && git add .harness/TOP-STATE.md && git commit -F msg.txt` }],
@@ -159,2 +159,2 @@ const refused = [
-  ['Write', { file_path: ROOT + '/research-tree/build/NEXT-STEP.md', content: 'x' }],
-  ['Write', { file_path: ROOT + '/research-tree/build/briefs/sub/x.md', content: 'x' }],
+  ['Write', { file_path: ROOT + '/.harness/NEXT-STEP.md', content: 'x' }],
+  ['Write', { file_path: ROOT + '/.harness/briefs/sub/x.md', content: 'x' }],
@@ -166,2 +166,2 @@ const refused = [
-  ['Bash', { command: 'cat foo > research-tree/build/STATE.md' }],
-  ['Bash', { command: "cat <<'EOF' > research-tree/build/STATE.md\nx\nEOF" }],
+  ['Bash', { command: 'cat foo > .harness/STATE.md' }],
+  ['Bash', { command: "cat <<'EOF' > .harness/STATE.md\nx\nEOF" }],
@@ -192 +192 @@ ok(r.code === 2 && /helper's line of 330 K/.test(r.err), 'helper above its own l
-r = run(pre(parentSmall, 'Write', { file_path: ROOT + '/research-tree/build/units/X/result.md', content: 'x' }, { agent_id: AG }));
+r = run(pre(parentSmall, 'Write', { file_path: ROOT + '/.harness/units/X/result.md', content: 'x' }, { agent_id: AG }));
@@ -329 +329 @@ ok(lastLog().form === 'fable' && lastLog().decision === 'deny' && near(lastLog()
-for (const [tool, input] of [['Write', { file_path: ROOT + '/research-tree/build/TOP-STATE.md', content: 'x' }], ['Bash', { command: 'git status' }], ['mcp__ccd_session__start_session', { title: 'x' }]]) {
+for (const [tool, input] of [['Write', { file_path: ROOT + '/.harness/TOP-STATE.md', content: 'x' }], ['Bash', { command: 'git status' }], ['mcp__ccd_session__start_session', { title: 'x' }]]) {
@@ -396 +395,0 @@ if (!RUST) {
-  ok(s.form === 'fable' && s.own === OID && near(s.hard, 750000, 1) && near(s.warn, 450000, 1), 'v4: the designer at 30 K a call: hard line 750 K (not the cap line 620 K), warning 10 calls before it (450 K)', `${s.hardK} ${s.warnK} ${s.own}`);
@@ -399,2 +397,0 @@ if (!RUST) {
-  ok(r.code === 0 && new RegExp(`checkpoint 450 K, hard line 750 K \\(Fable: this session's own line, at least 750 K, ${OID}\\)`).test(ctxNote), 'v4: the designer at 710 K passes with the usual notice, naming its own line and the ruling', `${r.code} ${r.err} ${r.out}`);
-  ok(lastLog().own === OID && lastLog().line === 750000 && lastLog().decision === 'notice', 'v4: the log marks its call with "own" and the line 750 K', JSON.stringify(lastLog()));
@@ -406 +402,0 @@ if (!RUST) {
-  ok(r.code === 2 && /line of 620 K/.test(r.err), "v4: the designer's id on a transcript that is not <its id>.jsonl gets no own line", `${r.code} ${r.err}`);
@@ -413 +408,0 @@ if (!RUST) {
-  ok(r.code === 2 && new RegExp(`line of 750 K \\(Fable: this session's own line, at least 750 K, ${OID}\\)`).test(r.err) && new RegExp(`\\(r57-0008, r57-0056, r58-0001, ${OID}\\)`).test(r.err) && r.err.trim().split('\n').length === 1, 'v4: the designer past 750 K: an ordinary call is refused in one line naming its line and the ruling', r.err);
@@ -415 +409,0 @@ if (!RUST) {
-  ok(r.code === 0, 'v4: the designer past 750 K: its hand-over passes', r.err);
@@ -419 +412,0 @@ if (!RUST) {
-  ok(r.code === 0 && r.out === '' && lastLog().line === 897000 && lastLog().own === OID, 'v4: at small steps the higher cap line (897 K) holds: the own line never lowers it', `${r.code} ${r.err} ${JSON.stringify(lastLog())}`);
@@ -423 +415,0 @@ if (!RUST) {
-  ok(r.code === 2 && /line of 345 K/.test(r.err) && lastLog().own === undefined, "v4: the designer's id on Opus: Opus's own rule (345 K), no own line", `${r.code} ${r.err}`);
@@ -429 +420,0 @@ if (!RUST) {
-  ok(r.code === 2 && /line of 436 K \(Fable: the compaction cap only/.test(r.err), 'v4: with the compaction point (736 K) below 750 K the own line is skipped: the cap line holds', `${r.code} ${r.err}`);
@@ -470 +461 @@ if (RUST) {
-    ['Write', { file_path: ROOT + '/research-tree/build/TOP-STATE.md', content: 'x' }],
+    ['Write', { file_path: ROOT + '/.harness/TOP-STATE.md', content: 'x' }],
```

### settings.json

```diff
git.exe : warning: in the working copy of 
'C:\Users\User\Documents\projects\harness-engineering\.claude\settings.json', LF will be replaced by CRLF the next 
time Git touches it
At C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50 char:10
+     $h = & git diff --no-index --unified=0 -- "$s" "$d" 2>&1 | Out-St ...
+          ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (warning: in the... Git touches it:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
warning: in the working copy of 'C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json', LF will be 
replaced by CRLF the next time Git touches it
diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\settings.json" "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\settings.json"
index b63d904..3a931af 100644
--- "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\settings.json"
+++ "b/C:\\Users\\User\\OneDrive\\Documents\\My Driver\\.claude\\settings.json"	
@@ -2,2 +2,6 @@
-  "env": {
-    "CLAUDE_CODE_FORK_SUBAGENT": "0"
+  "enabledPlugins": {
+    "plugin_0155zZVATbJU3jHUmPP9NvMC@claude_ai": false,
+    "plugin_01AYHYqVLaZRH2Vi6aHgDwEw@claude_ai": false,
+    "plugin_01FTLa86dhbVJ3HB1LdHdhN7@claude_ai": false,
+    "plugin_01VTbvGZYaCVU2CNSvhDCnkg@claude_ai": false,
+    "onrecord@skills-dir": false
@@ -4,0 +9,44 @@
+  "disableClaudeAiConnectors": true,
+  "deniedMcpServers": [
+    { "serverName": "claude-in-chrome" },
+    { "serverName": "computer-use" },
+    { "serverName": "scheduled-tasks" },
+    { "serverName": "mcp-registry" },
+    { "serverName": "visualize" },
+    { "serverName": "claude-artifacts" },
+    { "serverName": "Claude_Browser" },
+    { "serverName": "plugin:data:bigquery" },
+    { "serverName": "plugin:data:databricks" },
+    { "serverName": "plugin:data:definite" },
+    { "serverName": "plugin:data:hex" },
+    { "serverName": "plugin:data:snowflake" },
+    { "serverName": "plugin:engineering:datadog" },
+    { "serverName": "plugin:engineering:github" },
+    { "serverName": "plugin:engineering:gmail" },
+    { "serverName": "plugin:engineering:google calendar" },
+    { "serverName": "plugin:engineering:pagerduty" },
+    { "serverName": "plugin:product-management:amplitude" },
+    { "serverName": "plugin:product-management:amplitude-eu" },
+    { "serverName": "plugin:product-management:asana" },
+    { "serverName": "plugin:product-management:atlassian" },
+    { "serverName": "plugin:product-management:clickup" },
+    { "serverName": "plugin:product-management:figma" },
+    { "serverName": "plugin:product-management:fireflies" },
+    { "serverName": "plugin:product-management:gmail" },
+    { "serverName": "plugin:product-management:google calendar" },
+    { "serverName": "plugin:product-management:intercom" },
+    { "serverName": "plugin:product-management:linear" },
+    { "serverName": "plugin:product-management:monday" },
+    { "serverName": "plugin:product-management:notion" },
+    { "serverName": "plugin:product-management:pendo" },
+    { "serverName": "plugin:product-management:similarweb" },
+    { "serverName": "plugin:product-management:slack" },
+    { "serverName": "plugin:engineering:asana" },
+    { "serverName": "plugin:engineering:atlassian" },
+    { "serverName": "plugin:engineering:linear" },
+    { "serverName": "plugin:engineering:notion" },
+    { "serverName": "plugin:engineering:slack" },
+    { "serverName": "plugin:data:amplitude" },
+    { "serverName": "plugin:data:amplitude-eu" },
+    { "serverName": "plugin:data:atlassian" }
+  ],
@@ -6,15 +53,0 @@
-  "skillOverrides": {
-    "android-background-execution": "off",
-    "android-field-debugging": "off",
-    "appsec-review-asvs": "off",
-    "eas-expo-release": "off",
-    "fastapi-alembic-safety": "off",
-    "fixflow-orchestration": "off",
-    "fixflow-repo-conventions": "off",
-    "maestro-device-e2e": "off",
-    "odoo-accounting-import": "off",
-    "offline-sync-review": "off",
-    "pakistan-accounting-context": "off",
-    "selfhost-homelab-ops": "off",
-    "supabase-railway-r2-recovery": "off"
-  },
@@ -23,12 +56,25 @@
-      "Agent(fixflow-android-background-analyst)",
-      "Agent(fixflow-appsec-reviewer)",
-      "Agent(fixflow-device-debugger)",
-      "Agent(fixflow-device-smoke-runner)",
-      "Agent(fixflow-eas-release-operator)",
-      "Agent(fixflow-explorer)",
-      "Agent(fixflow-migration-reviewer)",
-      "Agent(fixflow-odoo-analyst)",
-      "Agent(fixflow-offline-sync-reviewer)",
-      "Agent(fixflow-pr-reviewer)",
-      "Agent(fixflow-recovery-operator)",
-      "Agent(fixflow-selfhost-architect)"
+      "mcp__113b1719-e6d5-4a5b-8fb2-5fa3ff110abe",
+      "mcp__697b328d-dc3d-4d7c-a908-3d1d5f24d9c2",
+      "mcp__1a59c906-04da-521d-bda7-7f71b9f9e01c",
+      "mcp__claude-artifacts",
+      "mcp__claude-in-chrome",
+      "mcp__computer-use",
+      "mcp__mcp-registry",
+      "mcp__scheduled-tasks",
+      "mcp__visualize",
+      "mcp__Claude_Browser",
+      "NotebookEdit",
+      "DesignSync",
+      "CronCreate",
+      "CronDelete",
+      "CronList",
+      "RemoteTrigger",
+      "PushNotification",
+      "ScheduleWakeup",
+      "McpTaskCheck",
+      "ListPlugins",
+      "SearchPlugins",
+      "SuggestPluginInstall",
+      "SuggestSkills",
+      "ListSkills",
+      "SearchSkills"
@@ -38,19 +83,0 @@
-    "SessionStart": [
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/library-start.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "compact",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/migration-gate.mjs\""
-          }
-        ]
-      }
-    ],
@@ -61,4 +88 @@
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/window-ceiling.mjs\""
-          }
+          { "type": "command", "command": "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/window-ceiling.mjs\"" }
@@ -70,31 +94 @@
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/tier-hook.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/record-guard.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/owner-guard.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task|SendMessage",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/plan-gate.mjs\""
-          }
+          { "type": "command", "command": "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/tier-hook.mjs\"" }
@@ -106,4 +100 @@
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/count-gate.mjs\""
-          }
+          { "type": "command", "command": "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/count-gate.mjs\"" }
@@ -115,162 +106 @@
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/fanout-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/creep-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "mcp__ccd_turn__wrap_up|Artifact",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/owner-report.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Artifact|SendUserFile|mcp__Claude_Browser__preview_start|mcp__Claude_Browser__navigate|mcp__Claude_Browser__browser_batch|mcp__visualize__show_widget|mcp__ccd_view__show_pane|Agent|Task|mcp__ccd_session__start_session",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/design-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task|mcp__ccd_session__start_session|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/migration-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell|Agent|Task|mcp__ccd_session__start_session",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/hypothesis-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/unit-gate.mjs\""
-          }
-        ]
-      }
-    ],
-    "UserPromptSubmit": [
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/got-reminder.mjs\""
-          }
-        ]
-      }
-    ],
-    "Stop": [
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/owner-report.mjs\""
-          }
-        ]
-      },
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/floor-gate.mjs\"",
-            "timeout": 30
-          }
-        ]
-      }
-    ],
-    "PostToolUse": [
-      {
-        "matcher": "Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/journal-watch.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "mcp__ccd_turn__wrap_up",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/owner-report.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task|SendMessage",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/plan-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Bash|PowerShell",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/migration-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "matcher": "Agent|Task",
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/unit-gate.mjs\""
-          }
-        ]
-      }
-    ],
-    "SubagentStart": [
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/plan-gate.mjs\""
-          }
-        ]
-      },
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/migration-gate.mjs\""
-          }
-        ]
-      }
-    ],
-    "SubagentStop": [
-      {
-        "hooks": [
-          {
-            "type": "command",
-            "command": "node \"C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/plan-gate.mjs\""
-          }
+          { "type": "command", "command": "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/creep-gate.mjs\"" }
```

## Skills (path relative to .claude)

| relative path | SHA-256 |
|---|---|
| skills\rust-async-concurrency\references\async-patterns.md | 667EACEF8218AD295E41FEA14948196295631281D23C4B8CC78034E10AE46526 |
| skills\rust-async-concurrency\references\common-errors.md | 54C435B256DF0917FD495AB722619A629E07BBDAF0E4B0069A04FF69925ABF2B |
| skills\rust-async-concurrency\SKILL.md | 8EE958E89E46606A6EF6D883FC3B5A50CDA31591F71007D7C8A69B2967DFB11E |
| skills\rust-error-handling\references\error-patterns.md | 591903D5041A8E1FCA2F3DBBFC16FB639B2676172C474601347000C0A06EE02B |
| skills\rust-error-handling\SKILL.md | 2E0C6D6D000DDEEECA184DD96E61BECE40BB943481BDF515B258CE328E84BE70 |
| skills\rust-ownership\references\common-errors.md | 9C9EF700BC8C366ECCA7BF3E64FB414D2A16150EC5FB13252E2F95D9810C839E |
| skills\rust-ownership\references\lifetime-patterns.md | CAD57EEFD7140F783C805C48A339E4072A7D67D1011ADDBE3063F72CC235CEEA |
| skills\rust-ownership\references\mutability.md | 9E9CF835A9B1AEAEDAF10D64B70F4669A642A4AE5CFBAE6BE2A7ECC6ED68B563 |
| skills\rust-ownership\references\smart-pointers.md | 7EDAC7A832EF62E9C72CF0D988252830475578015CDDBA53E1D3E72046E5AD7A |
| skills\rust-ownership\SKILL.md | 9DB79E6DEF80AE7FF2510A21FEB56F7A332BBBAF112F15CE52BFAC56F4A115B0 |
| skills\rust-security-audit\references\LICENSE-rust-in-peace-Apache-2.0.txt | 20F21757E5B39C50B331CDFB8610CA9CA8A3151F790228E5063BA7F5959B2272 |
| skills\rust-security-audit\SKILL.md | 9C56B81DE15D66ABD9CF475D324BD1878786E0321B8A0596106CEF4A390D5C0E |
| skills\rust-type-design\references\traits-generics.md | 781B30398165DFD56E8770A8570D31C0C5DB7530F85A60363782C8726F2F5D47 |
| skills\rust-type-design\SKILL.md | 7013B2227AF769CF5DA6AF615FF30E428660068E94EFAF4F290295586CD9313F |
| skills\rust-unsafe-ffi\references\before-unsafe.md | B5F0625435A966A076B8C5C395436E7964907248AD0AB15CD089E9D1E4658F60 |
| skills\rust-unsafe-ffi\references\common-pitfalls.md | 334B17384081A58807BD60C3E60F45ED6230F0E5A868334BC8D7B229B257FC56 |
| skills\rust-unsafe-ffi\references\review-unsafe.md | 8D1B919D65E832081D0228C70CBFAA4D44D770D0F4F9F11E21B4E48FCBF503D2 |
| skills\rust-unsafe-ffi\SKILL.md | 2FF3EA9937C43D830A921FB40298612EF8FD3FC066E49440FB3A1FC992035BAC |

## Staged harness .claude (docs\plan\staged\harness\.claude)

| relative path | SHA-256 |
|---|---|
| hooks\count-gate.mjs | 25A07BF7AFC2845268778FC47D0E8AF76A42436C9AF59A024B129FB48AE04F44 |
| hooks\count-gate.test.mjs | B20AD19B3794380E7CF8E51AF312DE09FC256322C1030E91DA64EABA95893A8F |
| hooks\tier-routes.json | F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A |
| hooks\window-ceiling.mjs | CD0D4164BD7334B258DB2298C19FFA926BA5E2E45E57E56B4BC7EA93A211C609 |
| hooks\window-ceiling.test.mjs | EC3407FD32A93A258C0E3787064D6F25CCB2B2DED1414B485A0F61FBBF3A405E |

DONE 2026-12-05 05:08

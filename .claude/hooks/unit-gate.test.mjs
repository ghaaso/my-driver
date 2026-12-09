// My Driver port (2026-12-05, C5): the builds list the cases copy is HE's, kept as builds.he-fixture.json (the project's own builds.json is a different file); skill names follow SKILL in unit-gate.mjs.
// Tests of unit-gate.mjs (2026-11-30, piece A-gate of the Rust move; owner: r58-0038). Run: node --test .claude/hooks/unit-gate.test.mjs
// Each case copies the hook into a temporary folder with its own rust-plan rows, RUST-TOP-STATE.md, .harness/kit.json
// (copies in the temporary folder), landings.jsonl and a session folder shaped as the app writes it (as
// count-gate.test.mjs does), feeds the hook an input on stdin and checks the exit code (0 pass, 2 refuse) and the line.
// Every rule has a case each way. Nothing in the repository is written.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, realpathSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, existsSync, utimesSync, appendFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runHook } from './hook-under-test.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const made = [];
after(() => { for (const d of made) rmSync(d, { recursive: true, force: true }); });
const MIN = 60000;
const SID = 'd6598278-1111-2222-3333-444455556666';
const OTHER = 'aaaabbbb-1111-2222-3333-444455556666';
const fwd = (p) => p.replace(/\\/g, '/');

const ROWS = {
  'A-gate': { unit: 'A-gate', phase: 'A', level: 'A', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 5, limit_M: 6.5, calls: 80, skills: [] },
  'A-lanes': { unit: 'A-lanes', phase: 'A', level: 'A', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 5, limit_M: 6.5, calls: 80, skills: [] },
  base: { unit: 'base', phase: 'B', level: 1, kind: 'run', model: 'sonnet', needs: [], expected_M: 1, limit_M: 1.3, calls: 20, skills: [] },
  relay: { unit: 'relay', phase: 'B', level: 1, kind: 'build-invariant', model: 'opus', needs: ['base', 'probe'], expected_M: 5.2, limit_M: 6.8, calls: 80,
    skills: ['R', 'M'], plan_rows: ['1.3'], files: ['docs/program/monitor/round9/rust/'], lane: 'Rust L1' },
  pic: { unit: 'pic', phase: 'B', level: 2, kind: 'build', model: 'sonnet', needs: ['A-lanes'], expected_M: 3, limit_M: 3.9, calls: 60, skills: ['R', 'N'] },
};

function fixture({ session = 'd6598278', rows = ROWS, plan = true } = {}) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'unit-gate-'))) /* real path: macOS tmpdir is a symlink */;
  made.push(dir);
  const r = join(dir, 'repo');
  mkdirSync(join(r, '.claude', 'hooks'), { recursive: true });
  copyFileSync(resolve(here, 'unit-gate.mjs'), join(r, '.claude', 'hooks', 'unit-gate.mjs'));
  copyFileSync(resolve(here, 'builds.he-fixture.json'), join(r, '.claude', 'hooks', 'builds.json')); // the builds list (mb-G0)
  const b = join(r, 'research-tree', 'build');
  mkdirSync(join(b, 'rust-handback'), { recursive: true });
  if (plan) {
    mkdirSync(join(b, 'rust-plan'), { recursive: true });
    for (const [u, row] of Object.entries(rows)) writeFileSync(join(b, 'rust-plan', `${u}.json`), JSON.stringify(row, null, 1));
  }
  writeFileSync(join(b, 'RUST-TOP-STATE.md'), `# Top state\n\nSession ${session}, kind orchestrate\n\n- Session 5fad4d6f at its window line\n`);
  const units = join(dir, 'rust-work', 'units');
  mkdirSync(units, { recursive: true });
  mkdirSync(join(r, '.harness'), { recursive: true });
  writeFileSync(join(r, '.harness', 'kit.json'), JSON.stringify({ copies_dir: fwd(units), landing_branch: 'build', unit_prefix: 'u/' }));
  const proj = join(dir, 'proj');
  const sub = join(proj, SID, 'subagents');
  mkdirSync(sub, { recursive: true });
  writeFileSync(join(proj, `${SID}.jsonl`), '{}\n');
  return { dir, r, b, units, proj, sub, hook: join(r, '.claude', 'hooks', 'unit-gate.mjs'), log: join(r, '.claude', 'logs', 'unit-gate.jsonl'), seq: 0 };
}
function helper(fx, id, { desc, finished = false, parent = null, ago = 0.2 } = {}) {
  const now = Date.now();
  const meta = { agentType: 'general-purpose', description: desc, toolUseId: `toolu_h_${id}`, ...(parent ? { parentAgentId: parent } : {}),
    spawnDepth: parent ? 2 : 1, model: 'opus', ...(finished ? { finished: true } : {}) };
  const mp = join(fx.sub, `agent-${id}.meta.json`), tp = join(fx.sub, `agent-${id}.jsonl`);
  writeFileSync(mp, JSON.stringify(meta));
  writeFileSync(tp, JSON.stringify({ agentId: id, type: 'user' }) + '\n');
  const tT = (now - ago * MIN) / 1000;
  const mT = finished ? tT : tT - 60;
  utimesSync(tp, tT, tT);
  utimesSync(mp, mT, mT);
}
function land(fx, unit, exit = 0, extra = {}) {
  appendFileSync(join(fx.r, '.harness', 'landings.jsonl'), JSON.stringify({ t: Date.now(), unit, branch: `u/${unit}`, kind: 'land', exit, undone: false, ...extra }) + '\n');
}
function base(fx, extra = {}) {
  return { session_id: SID, transcript_path: join(fx.proj, `${SID}.jsonl`), cwd: fx.r, permission_mode: 'default', hook_event_name: 'PreToolUse', ...extra };
}
function start(fx, description, prompt = 'x', model = 'opus', extra = {}) {
  return base(fx, { tool_name: 'Agent', tool_use_id: `toolu_t${++fx.seq}_${Date.now()}`,
    tool_input: { description, prompt, subagent_type: 'general-purpose', model, run_in_background: true }, ...extra });
}
function run(fx, input) {
  const p = runHook(fx.hook, [], { input: JSON.stringify(input), encoding: 'utf8', timeout: 30000 });
  return { code: p.status, err: String(p.stderr || '').trim() };
}
const allow = (r) => assert.equal(r.code, 0, `expected a pass, got ${r.code}: ${r.err}`);
const deny = (r, re) => { assert.equal(r.code, 2, `expected a refusal, got ${r.code}`); if (re) assert.match(r.err, re); };
const relayPrompt = (fx, o = {}) => [
  `Deliverable: ${o.copy ?? fwd(join(fx.units, 'relay'))}/ (unit relay)`,
  o.skills ?? 'Skills: R, M (rust-ownership; rust-error-handling)',
  o.limit ?? 'token limit 6.8 M (expected 5.2 M, basis hc1-0110). Call budget 80.',
].join('\n');
function ready(fx) { land(fx, 'base'); writeFileSync(join(fx.b, 'rust-handback', 'probe.md'), 'ready'); }

// ---- scope ------------------------------------------------------------------------------------------------------------
test('scope: the named session is held, another session and a run with no rust-plan pass', () => {
  const fx = fixture();
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /U1/);
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus', { session_id: OTHER })));
  const fy = fixture({ plan: false });
  allow(run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')));
  const fz = fixture({ session: '12345678' });
  allow(run(fz, start(fz, 'build-invariant: Rust relay', relayPrompt(fz), 'opus')));
});

test('scope: an internal error passes and is logged', () => {
  const fx = fixture();
  rmSync(join(fx.b, 'RUST-TOP-STATE.md'));
  mkdirSync(join(fx.b, 'RUST-TOP-STATE.md')); // a folder where the file should be: reading it fails
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')));
  assert.match(readFileSync(fx.log, 'utf8'), /"ev":"error"/);
});

// ---- U1 ---------------------------------------------------------------------------------------------------------------
test('U1: kind and model as the row', () => {
  const fx = fixture(); ready(fx);
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')));
  const fy = fixture(); ready(fy);
  deny(run(fy, start(fy, 'build: Rust relay', relayPrompt(fy), 'opus')), /started as build on opus; its row says build-invariant on opus/);
  deny(run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'claude-sonnet-4-6')), /on sonnet/);
});

test('U1: needs landed (landings.jsonl), a piece that does not land by its hand-back', () => {
  const fx = fixture();
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /waits: base, probe have not landed/);
  land(fx, 'base', 1, { undone: true });
  writeFileSync(join(fx.b, 'rust-handback', 'base.md'), 'a phase B unit must land, a hand-back is not enough');
  writeFileSync(join(fx.b, 'rust-handback', 'probe.md'), 'ready');
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /waits: base has not landed/);
  land(fx, 'base', 0);
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')));
  const fy = fixture(); ready(fy);
  land(fy, 'base', 4, { kind: 'recheck', undone: true }); // a failed re-check takes it back out
  deny(run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')), /base has not landed/);
});

test('U1: no second helper for a unit; a fresh one after the first finished', () => {
  const fx = fixture(); ready(fx);
  helper(fx, 'a111', { desc: 'build-invariant: Rust relay' });
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /a helper for relay runs already \(a111/);
  const fy = fixture(); ready(fy);
  helper(fy, 'a111', { desc: 'build-invariant: Rust relay', finished: true });
  allow(run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')));
  // admitted a moment ago, its meta not shown yet: the twin in the same message is refused
  deny(run(fy, start(fy, 'build-invariant: Rust relay', relayPrompt(fy), 'opus')), /admitted \d+ s ago/);
});

test('U1: an admission another hook refused is not pending', () => {
  const fx = fixture(); ready(fx);
  const first = start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus');
  allow(run(fx, first));
  appendFileSync(join(fx.proj, `${SID}.jsonl`), JSON.stringify({ type: 'user', timestamp: new Date().toISOString(),
    message: { content: [{ type: 'tool_result', tool_use_id: first.tool_use_id, is_error: true, content: 'refused' }] } }) + '\n');
  // the line must carry "type":"tool_result" and "is_error":true next to the id, as the app writes it
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')));
});

test('U1: a phase B prompt names its copy as Deliverable, its skills and no other, its limit', () => {
  const fx = fixture(); ready(fx);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: 'C:/Users/someone/projects/other-repo' }), 'opus')), /no "Deliverable:" line naming its copy/);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: fwd(join(fx.units, 'relay2')) }), 'opus')), /Deliverable/);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { skills: 'Read rust-ownership SKILL.md.' }), 'opus')), /missing M/);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { skills: 'Skills: R, M; also rust-async-concurrency' }), 'opus')), /not its own: P/);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { limit: 'token limit 6.5 M' }), 'opus')), /limit 6.8 M/);
  // Git Bash spelling of the copy and skills by file name only
  allow(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, {
    copy: fwd(join(fx.units, 'relay')).replace(/^([A-Za-z]):/, (_, d) => '/' + d.toLowerCase()),
    skills: 'Read .claude/skills/rust-ownership/SKILL.md and .claude/skills/rust-error-handling/SKILL.md.' }), 'opus')));
});

test('U1: a phase A piece is checked for kind, model and needs only', () => {
  const fx = fixture();
  allow(run(fx, start(fx, 'build-invariant: Rust A-gate', 'Deliverable: .claude/hooks/unit-gate.mjs', 'opus')));
  deny(run(fx, start(fx, 'build: Rust A-lanes', 'Deliverable: x', 'sonnet')), /U1/);
  const fy = fixture(); land(fy, 'base');
  deny(run(fy, start(fy, 'build: Rust pic', `Deliverable: ${fwd(join(fy.units, 'pic'))}\nSkills: R, N\ntoken limit 3.9 M`, 'sonnet')), /A-lanes has not landed/);
  writeFileSync(join(fy.b, 'rust-handback', 'A-lanes.md'), 'done');
  allow(run(fy, start(fy, 'build: Rust pic', `Deliverable: ${fwd(join(fy.units, 'pic'))}\nSkills: R, N\ntoken limit 3.9 M`, 'sonnet')));
});

test('U1: a building "<kind>: Rust <unit>" with no row is refused; a review naming no unit passes', () => {
  const fx = fixture();
  deny(run(fx, start(fx, 'build: Rust ghost', 'x', 'sonnet')), /no row research-tree\/build\/rust-plan\/ghost\.json/);
  allow(run(fx, start(fx, 'refute: Rust level 1', 'read docs/program/monitor/round9/rust/crates', 'opus')));
});

// ---- U2 ---------------------------------------------------------------------------------------------------------------
test('U2: no building of the Rust folders outside a unit', () => {
  const fx = fixture();
  deny(run(fx, start(fx, 'build: fix the relay', 'Edit docs/program/monitor/round9/rust/crates/relay/src/lib.rs', 'sonnet')), /U2.*round9\/rust/);
  deny(run(fx, start(fx, 'fix it', `work in ${join(fx.units, 'relay')}\\src`, 'sonnet')), /U2/);
  deny(run(fx, start(fx, 'build: x', 'see C:\\x\\docs\\program\\monitor\\round9\\rust\\Cargo.toml', 'sonnet')), /U2/);
  allow(run(fx, start(fx, 'read: the relay', 'Read docs/program/monitor/round9/rust/crates/relay/src/lib.rs', 'sonnet')));
  allow(run(fx, start(fx, 'build: the lander', 'Deliverable: research-tree/build/tools/lander.mjs (reads docs/program/monitor/round9/rust-notes)', 'sonnet')));
});

// ---- U3 ---------------------------------------------------------------------------------------------------------------
function write(fx, agent, path, tool = 'Write') {
  return base(fx, { transcript_path: join(fx.sub, `agent-${agent}.jsonl`), agent_id: agent, agent_type: 'general-purpose',
    tool_name: tool, tool_use_id: `toolu_w${++fx.seq}`, tool_input: tool === 'Write' ? { file_path: path, content: 'x' } : { file_path: path, old_string: 'a', new_string: 'b' } });
}
test('U3: a unit helper writes only in its copy, build folder, ready file and hand-back', () => {
  const fx = fixture();
  helper(fx, 'b222', { desc: 'build-invariant: Rust relay' });
  helper(fx, 'c333', { desc: 'read: a part of relay', parent: 'b222' });
  allow(run(fx, write(fx, 'b222', join(fx.units, 'relay', 'src', 'lib.rs'))));
  allow(run(fx, write(fx, 'b222', join(fx.dir, 'rust-work', 'target-relay', 'x.txt'))));
  allow(run(fx, write(fx, 'b222', join(fx.units, '_ready', 'relay'))));
  allow(run(fx, write(fx, 'b222', join(fx.b, 'rust-handback', 'relay.md'))));
  deny(run(fx, write(fx, 'b222', join(fx.r, 'docs', 'program', 'monitor', 'round9', 'rust', 'src', 'lib.rs'), 'Edit')), /U3.*writes only in its copy/);
  deny(run(fx, write(fx, 'b222', join(fx.units, 'relay2', 'a.rs'))), /U3/);
  deny(run(fx, write(fx, 'b222', join(fx.b, 'rust-handback', 'pic.md'))), /U3/);
  deny(run(fx, write(fx, 'c333', join(fx.r, 'notes.md'))), /U3\): the helper of unit relay/);
  // a phase A piece and a helper of no unit are not held to a copy
  helper(fx, 'd444', { desc: 'build-invariant: Rust A-gate' });
  allow(run(fx, write(fx, 'd444', join(fx.r, '.claude', 'hooks', 'unit-gate.mjs'))));
  helper(fx, 'e555', { desc: 'read: something' });
  allow(run(fx, write(fx, 'e555', join(fx.r, 'notes.md'))));
});

test('U3: with no meta, the start lines of the gate map the helper to its unit', () => {
  const fx = fixture();
  allow(run(fx, base(fx, { hook_event_name: 'PostToolUse', tool_name: 'Agent', tool_use_id: 'toolu_s1',
    tool_input: { description: 'build-invariant: Rust relay', prompt: 'x' }, tool_response: { status: 'async_launched', agentId: 'f666' } })));
  deny(run(fx, write(fx, 'f666', join(fx.r, 'x.md'))), /U3/);
  allow(run(fx, write(fx, 'f666', join(fx.units, 'relay', 'x.md'))));
});

// ---- U4 ---------------------------------------------------------------------------------------------------------------
function gitRepo(fx, name, branch) {
  const g = join(fx.dir, name);
  mkdirSync(g);
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'core.hooksPath=/dev/null', ...a], { cwd: g, stdio: 'ignore' });
  git('init', '-q', '-b', 'main'); writeFileSync(join(g, 'a'), 'a'); git('add', 'a'); git('commit', '-q', '-m', 'a');
  if (branch !== 'main') git('checkout', '-q', '-b', branch);
  return g;
}
const sh = (fx, command, cwd, tool = 'Bash') => base(fx, { cwd: cwd || fx.r, tool_name: tool, tool_use_id: `toolu_b${++fx.seq}`, tool_input: { command } });
test('U4: commits, merges and resets on the landing branch are refused; kit-unit land passes', () => {
  const fx = fixture();
  const L = gitRepo(fx, 'landing', 'build'), U = gitRepo(fx, 'unit', 'u/relay');
  deny(run(fx, sh(fx, 'git commit -m x', L)), /U4.*on build/);
  deny(run(fx, sh(fx, `cd "${fwd(L)}" && git merge u/relay`)), /U4/);
  deny(run(fx, sh(fx, `git -C ${fwd(L)} reset --hard HEAD~1`)), /U4/);
  deny(run(fx, sh(fx, `Set-Location ${L}; git rebase main`, fx.r, 'PowerShell')), /U4/);
  deny(run(fx, sh(fx, 'git checkout build && git commit -m x', U)), /U4/);
  deny(run(fx, sh(fx, 'git branch -f build HEAD', U)), /U4.*git branch/);
  deny(run(fx, sh(fx, 'git update-ref refs/heads/build HEAD', U)), /U4/);
  deny(run(fx, sh(fx, 'git push . HEAD:build', U)), /U4/);
  deny(run(fx, sh(fx, 'git checkout -B build', U)), /U4/);
  allow(run(fx, sh(fx, 'git commit -m x', U)));
  allow(run(fx, sh(fx, `cd ${fwd(L)} && git merge --abort`)));
  allow(run(fx, sh(fx, `kit-unit land relay crates/relay/tests/a.rs`, L)));
  allow(run(fx, sh(fx, 'git log --oneline -3 && git status', L)));
  allow(run(fx, sh(fx, 'git branch --list build', U)));
  allow(run(fx, sh(fx, 'git checkout -b u/pic && git commit -m y', L)));
  // another session passes
  allow(run(fx, { ...sh(fx, 'git commit -m x', L), session_id: OTHER }));
});

// ---- U6 ---------------------------------------------------------------------------------------------------------------
test('U6: a finished helper is not revived; a running one gets the message', () => {
  const fx = fixture();
  helper(fx, 'g777', { desc: 'build: Rust pic', finished: true });
  helper(fx, 'h888', { desc: 'build: Rust relay' });
  const send = (to) => base(fx, { tool_name: 'SendMessage', tool_use_id: `toolu_m${++fx.seq}`, tool_input: { to, message: 'fix it' } });
  deny(run(fx, send('g777')), /U6.*has finished/);
  deny(run(fx, start(fx, 'build: Rust pic', 'x', 'sonnet', { tool_input: { description: 'build: Rust pic', prompt: 'x', resume: 'g777', model: 'sonnet' } })), /U6/);
  allow(run(fx, send('h888')));
  allow(run(fx, send('main')));
});

test('PostToolUse logs the start with its agent and unit', () => {
  const fx = fixture();
  allow(run(fx, base(fx, { hook_event_name: 'PostToolUse', tool_name: 'Agent', tool_use_id: 'toolu_s2',
    tool_input: { description: 'build: Rust pic', prompt: 'x' }, tool_response: { agentId: 'i999' } })));
  const l = readFileSync(fx.log, 'utf8').trim().split('\n').map((x) => JSON.parse(x)).find((o) => o.ev === 'start');
  assert.equal(l.agent, 'i999'); assert.equal(l.unit, 'pic');
  assert.ok(existsSync(fx.log));
});

// ---- the first-page build (2026-12-01, helper W1; owner: fp1-0013) ----------------------------------------------------
const FP_ROWS = { ...ROWS,
  'fp-F0': { unit: 'fp-F0', phase: 'B', level: 'fp', kind: 'build-invariant', model: 'opus', needs: [], expected_M: 4.8, limit_M: 7.2, skills: ['R', 'M'] },
  'fp-F3': { unit: 'fp-F3', phase: 'B', level: 'fp', kind: 'build', model: 'sonnet', needs: ['fp-F0'], expected_M: 17.4, limit_M: 26.1, skills: ['R', 'N'] } };
function fpFixture(state = 'Session d6598278\n') {
  const fx = fixture({ session: 'ffffffff', rows: FP_ROWS }); // RUST-TOP-STATE.md names another session
  writeFileSync(join(fx.b, 'FIRST-PAGE-BUILD-STATE.md'), `# First page: the build (state)\n\n${state}`);
  return fx;
}
const f3 = (fx) => [`Deliverable: ${fwd(join(fx.units, 'fp-F3'))}/ (unit fp-F3)`, 'Skills: R, N (rust-ownership; wasm-note)', 'token limit 26.1 M (expected 17.4 M).'].join('\n');
test('first page: a wrong model is refused, build raised to build-invariant on Opus is refused, the row\'s kind and model pass', () => {
  const fx = fpFixture(); land(fx, 'fp-F0');
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')), /row says build on sonnet/);
  deny(run(fx, start(fx, 'build-invariant: Rust fp-F3', f3(fx), 'opus')), /row says build on sonnet/);
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')));
});
test('first page: a unit whose needs have not landed is refused; once landed it passes', () => {
  const fx = fpFixture();
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')), /waits: fp-F0 has not landed/);
  land(fx, 'fp-F0');
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')));
});
test('first page: a second helper for one unit is refused, also when the first runs under another named session', () => {
  const fx = fpFixture('Session d6598278\nSession 77778888\n'); land(fx, 'fp-F0');
  helper(fx, 'h1', { desc: 'build: Rust fp-F3' });
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')), /runs already/);
  const fx2 = fpFixture('Session d6598278\nSession 77778888\n'); land(fx2, 'fp-F0');
  const od = join(fx2.proj, '77778888-0000-0000-0000-000000000000', 'subagents'); mkdirSync(od, { recursive: true });
  writeFileSync(join(od, 'agent-h2.meta.json'), JSON.stringify({ description: 'build: Rust fp-F3', toolUseId: 'toolu_h2' }));
  writeFileSync(join(od, 'agent-h2.jsonl'), '{}\n');
  deny(run(fx2, start(fx2, 'build: Rust fp-F3', f3(fx2), 'sonnet')), /runs already/);
});
test('first page: an old Rust row is never this build\'s; the Rust top and another session are as before', () => {
  const fx = fpFixture(); ready(fx);
  deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus')), /not a unit of the first-page build/);
  const T = 'ffffffff-0000-0000-0000-000000000000';
  allow(run(fx, { ...start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'), session_id: T, transcript_path: join(fx.proj, `${T}.jsonl`) }));
  allow(run(fx, { ...start(fx, 'build: Rust fp-F3', 'x', 'opus'), session_id: OTHER }));
});
test('first page: every named session is held; without FIRST-PAGE-BUILD-STATE.md it passes untouched', () => {
  const fx = fpFixture('Session 12345678\nSession d6598278\n');
  deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')), /row says/);
  rmSync(join(fx.b, 'FIRST-PAGE-BUILD-STATE.md'));
  allow(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')));
});

// ---- the model build (2026-12-02, mb-G0; owner: r58-0071) -----------------------------------------------------------
// A hand-written skills table of the form of research-tree/build/worker-skills/worker-skills.json.
const TABLE = { cases: {
  build: { skills: ['verification-before-completion', 'writing-good-tests'], by_unit: { 'mb-RETR mb-READ': ['train-sentence-transformers'] } },
  'build-invariant': { skills: ['verification-before-completion', 'property-based-testing'], by_unit: { 'mb-GMODEL mb-GCOL': ['torch-geometric'] } },
  run: { skills: ['diagnosing-bugs'], by_unit: { 'mb-POD': ['runpodctl'] } },
  refute: { skills: ['code-review-and-quality'], by_unit: 'the unit skills of the builder it reviews' } } };
const MB_ROWS = {
  'mb-DATA': { unit: 'mb-DATA', phase: 'B', level: 'mb', kind: 'build', model: 'sonnet', needs: [], expected_M: 2, limit_M: 2.6, skills: [] },
  'mb-GMODEL': { unit: 'mb-GMODEL', phase: 'B', level: 'mb', kind: 'build-invariant', model: 'opus', needs: ['mb-DATA'], expected_M: 6, limit_M: 7.8, skills: [] } };
function mbFixture({ state = 'Session d6598278\n', table = TABLE, project = 'mproj', kit = true } = {}) {
  const fx = fpFixture('Session 77778888\n'); // the first-page build names another session
  writeFileSync(join(fx.b, 'MODEL-BUILD-STATE.md'), `# The model build (state)\n\n${state}`);
  mkdirSync(join(fx.b, 'model-plan'), { recursive: true });
  for (const [u, row] of Object.entries(MB_ROWS)) writeFileSync(join(fx.b, 'model-plan', `${u}.json`), JSON.stringify(row));
  mkdirSync(join(fx.b, 'worker-skills'), { recursive: true });
  if (table) writeFileSync(join(fx.b, 'worker-skills', 'worker-skills.json'), typeof table === 'string' ? table : JSON.stringify(table));
  fx.munits = join(fx.dir, 'model-work', 'units');
  mkdirSync(join(fx.r, project, '.harness'), { recursive: true });
  if (kit) writeFileSync(join(fx.r, project, '.harness', 'kit.json'), JSON.stringify({ copies_dir: fwd(fx.munits), landing_branch: 'mb-line', unit_prefix: 'mb/' }));
  const builds = JSON.parse(readFileSync(join(fx.r, '.claude', 'hooks', 'builds.json'), 'utf8'));
  for (const e of builds.builds) if (e.prefix === 'mb-') e.project = project;
  writeFileSync(join(fx.r, '.claude', 'hooks', 'builds.json'), JSON.stringify(builds));
  return fx;
}
const mbLand = (fx, unit) => appendFileSync(join(fx.r, 'mproj', '.harness', 'landings.jsonl'), JSON.stringify({ t: Date.now(), unit, kind: 'land', exit: 0, undone: false }) + '\n');
const SK = 'research-tree/build/worker-skills';
const gPrompt = (fx, o = {}) => [
  `Deliverable: ${fwd(join(fx.munits, 'mb-GMODEL'))}/ (unit mb-GMODEL)`,
  o.overrides ?? `Read ${SK}/OVERRIDES.md first.`,
  o.skills ?? `Skills, in ${SK}/copies/: verification-before-completion/SKILL.md, property-based-testing/SKILL.md, torch-geometric/SKILL.md`,
  'token limit 7.8 M (expected 6 M).'].join('\n');
test('model build: a builder with its row, needs, copy, limit, the overrides file and its skills passes; the same start without the overrides file or one skill is refused', () => {
  const fx = mbFixture(); mbLand(fx, 'mb-DATA');
  allow(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')));
  const fy = mbFixture(); mbLand(fy, 'mb-DATA');
  deny(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', gPrompt(fy, { overrides: 'no overrides here' }), 'opus')), /unit gate \(skills\).*Missing: research-tree\/build\/worker-skills\/OVERRIDES\.md$/);
  deny(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', gPrompt(fy, { skills: `Skills in ${SK}/copies/: verification-before-completion/, property-based-testing/` }), 'opus')),
    /Missing: research-tree\/build\/worker-skills\/copies\/torch-geometric\/$/);
  deny(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', gPrompt(fy, { skills: 'verification-before-completion/ property-based-testing/ torch-geometric/' }), 'opus')),
    /Missing: .*copies\/verification-before-completion\/, .*copies\/property-based-testing\/, .*copies\/torch-geometric\//);
});
test('model build: the overrides file and skills may be named in the one brief file the prompt names', () => {
  const fx = mbFixture(); mbLand(fx, 'mb-DATA');
  mkdirSync(join(fx.b, 'briefs'), { recursive: true });
  writeFileSync(join(fx.b, 'briefs', 'MB-G.md'), `Read ${SK}/OVERRIDES.md, then ${SK}/copies/verification-before-completion/SKILL.md, ${SK}/copies/property-based-testing/SKILL.md and ${SK}/copies/torch-geometric/SKILL.md.\n`);
  const p = [`Deliverable: ${fwd(join(fx.munits, 'mb-GMODEL'))}/`, 'Your brief: research-tree/build/briefs/MB-G.md', 'token limit 7.8 M'].join('\n');
  allow(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', p, 'opus')));
  const fy = mbFixture(); mbLand(fy, 'mb-DATA');
  mkdirSync(join(fy.b, 'briefs'), { recursive: true });
  writeFileSync(join(fy.b, 'briefs', 'MB-G.md'), `Read ${SK}/OVERRIDES.md.\n`);
  deny(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', p.replace(fwd(fx.munits), fwd(fy.munits)), 'opus')), /Missing: .*verification-before-completion/);
});
test('model build: a reviewer needs its kind\'s skills and the unit skills of the builder it reviews; a run start its kind\'s', () => {
  const fx = mbFixture();
  const rp = (extra) => `Read ${SK}/OVERRIDES.md. Skills in ${SK}/copies/: code-review-and-quality/ ${extra}`;
  deny(run(fx, start(fx, 'refute: review of mb-GMODEL', rp(''), 'opus')), /Missing: research-tree\/build\/worker-skills\/copies\/torch-geometric\/$/);
  allow(run(fx, start(fx, 'refute: review of mb-GMODEL', rp('torch-geometric/'), 'opus')));
  allow(run(fx, start(fx, 'refute: review of mb-DATA', rp(''), 'opus')));
  deny(run(fx, start(fx, 'run: the image list', 'no skills', 'sonnet')), /Missing: research-tree\/build\/worker-skills\/OVERRIDES\.md, research-tree\/build\/worker-skills\/copies\/diagnosing-bugs\//);
  allow(run(fx, start(fx, 'run: the image list', `${SK}/OVERRIDES.md and ${SK}/copies/diagnosing-bugs`, 'sonnet')));
  allow(run(fx, start(fx, 'read: the specification', 'no skills', 'sonnet'))); // a kind the table has no case for
});
test('model build: a start naming no mb- row, a second helper and a unit whose needs have not landed are refused', () => {
  const fx = mbFixture();
  const named = `${SK}/OVERRIDES.md; ${SK}/copies/verification-before-completion ${SK}/copies/property-based-testing ${SK}/copies/writing-good-tests`;
  deny(run(fx, start(fx, 'build-invariant: Model relay', named, 'opus')), /not a unit of the model build; its builders are the mb- rows of research-tree\/build\/model-plan\//);
  deny(run(fx, start(fx, 'build-invariant: Model mb-NOROW', named, 'opus')), /has no row research-tree\/build\/model-plan\/mb-NOROW\.json/);
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')), /waits: mb-DATA has not landed/);
  land(fx, 'mb-DATA'); // a landing on this repository's own line is not the model build's
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')), /waits: mb-DATA has not landed/);
  mbLand(fx, 'mb-DATA');
  helper(fx, 'g1', { desc: 'build-invariant: Model mb-GMODEL' });
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')), /runs already/);
});
test('model build: every Session line is held; a session on no state file, the first-page and the Rust sessions pass as before', () => {
  const fx = mbFixture({ state: 'Session 12345678\nSession d6598278\n' });
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', 'x', 'opus')), /unit gate \(skills\)/);
  allow(run(fx, { ...start(fx, 'build-invariant: Model mb-GMODEL', 'x', 'opus'), session_id: OTHER }));
  const F = '77778888-0000-0000-0000-000000000000';
  land(fx, 'fp-F0');
  allow(run(fx, { ...start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet'), session_id: F, transcript_path: join(fx.proj, `${F}.jsonl`) }));
  const T = 'ffffffff-0000-0000-0000-000000000000';
  ready(fx);
  allow(run(fx, { ...start(fx, 'build-invariant: Rust relay', relayPrompt(fx), 'opus'), session_id: T, transcript_path: join(fx.proj, `${T}.jsonl`) }));
  rmSync(join(fx.b, 'model-plan'), { recursive: true });
  allow(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', 'x', 'opus')));
});
test('model build: a project with no kit.json refuses its builders; an unreadable skills table refuses its starts', () => {
  const fx = mbFixture({ kit: false }); mbLand(fx, 'mb-DATA');
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')), /has no \.harness\/kit\.json/);
  const fy = mbFixture({ table: '{ not json' });
  deny(run(fy, start(fy, 'read: anything', 'x', 'sonnet')), /skills table .* cannot be read/);
});
test('model build: U3, its helper writes only in its copy of the model build', () => {
  const fx = mbFixture(); mbLand(fx, 'mb-DATA');
  helper(fx, 'w1', { desc: 'build-invariant: Model mb-GMODEL' });
  const w = (p) => run(fx, base(fx, { tool_name: 'Write', agent_id: 'w1', tool_input: { file_path: p, content: 'x' } }));
  allow(w(join(fx.munits, 'mb-GMODEL', 'm.py')));
  deny(w(join(fx.r, 'research-tree', 'x.md')), /U3/);
  deny(w(join(fx.units, 'mb-GMODEL', 'm.py')), /U3/); // the first-page build's copies are not its copy
});

// ---- the mb-G0 repair (2026-12-02; research-tree/build/model-build/G0-REPAIR-NOTES.md) ------------------------------
// 1. The list of builds can never release a held session.
const LIST_FAULT = /^unit gate \(list\): \.claude\/hooks\/builds\.json cannot be used: /;
const listPath = (fx) => join(fx.r, '.claude', 'hooks', 'builds.json');
const editList = (fn) => (p) => { const o = JSON.parse(readFileSync(p, 'utf8')); fn(o); writeFileSync(p, JSON.stringify(o)); };
const SPOIL = {
  'cannot be read': (p) => rmSync(p),
  'is not JSON': (p) => writeFileSync(p, '{ "builds": [ '),
  'no non-empty "builds" list': (p) => writeFileSync(p, JSON.stringify({ builds: [] })),
  'entry 1 \\(first-page\\) lacks word': editList((o) => { delete o.builds[0].word; }),
  'entry 2 \\(model\\) lacks code': editList((o) => { delete o.builds[1].code; }),
  'entry 2 \\(model\\) lacks handback': editList((o) => { delete o.builds[1].handback; }),
  'entry 1 \\(first-page\\) lacks project': editList((o) => { o.builds[0].project = null; }),
  'entry 1 is not an object': editList((o) => { o.builds[0] = 'first-page'; }),
};
const TOPSID = 'ffffffff-0000-0000-0000-000000000000';
test('repair 1: a list that cannot be used refuses every start of a held session and of the Rust top, naming the fault; other sessions, writes and shell calls pass', () => {
  for (const [fault, spoil] of Object.entries(SPOIL)) {
    const fx = fpFixture(); land(fx, 'fp-F0');
    allow(run(fx, start(fx, 'read: the plan', 'x', 'sonnet'))); // a usable list, seen and kept as the last usable one
    spoil(listPath(fx));
    const re = new RegExp(LIST_FAULT.source + '.*' + fault);
    deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'sonnet')), re); // the start the usable list lets through
    deny(run(fx, start(fx, 'build: Rust fp-F3', f3(fx), 'opus')), re); // and the one it refuses
    deny(run(fx, start(fx, 'read: the plan', 'x', 'sonnet')), re);
    deny(run(fx, { ...start(fx, 'read: the plan', 'x', 'sonnet'), session_id: TOPSID, transcript_path: join(fx.proj, `${TOPSID}.jsonl`) }), re); // the Rust top
    allow(run(fx, { ...start(fx, 'read: the plan', 'x', 'sonnet'), session_id: OTHER })); // held by no entry of the last usable list
    allow(run(fx, base(fx, { tool_name: 'Write', tool_input: { file_path: listPath(fx), content: '{}' } }))); // the list can be repaired
    allow(run(fx, base(fx, { tool_name: 'Bash', tool_use_id: 'toolu_lb', tool_input: { command: 'git status' } })));
  }
});
test('repair 1: with no usable list seen before every session counts as held; the model build\'s sessions are held by the last usable list', () => {
  const fx = fpFixture();
  writeFileSync(listPath(fx), '{ not json');
  deny(run(fx, start(fx, 'read: the plan', 'x', 'sonnet')), /is not JSON/);
  deny(run(fx, { ...start(fx, 'read: the plan', 'x', 'sonnet'), session_id: OTHER }), LIST_FAULT);
  const fm = mbFixture(); mbLand(fm, 'mb-DATA');
  allow(run(fm, start(fm, 'read: the specification', 'no skills', 'sonnet')));
  editList((o) => { delete o.builds[1].state; })(listPath(fm));
  deny(run(fm, start(fm, 'build-invariant: Model mb-GMODEL', gPrompt(fm), 'opus')), /entry 2 \(model\) lacks state/);
  writeFileSync(listPath(fm), readFileSync(join(fm.r, '.claude', 'logs', 'builds-last-good.json'), 'utf8')); // repaired
  allow(run(fm, start(fm, 'build-invariant: Model mb-GMODEL', gPrompt(fm), 'opus')));
});

// 2a. A description that names a unit of the entry is judged by its row whatever its other words.
const mbSkills = `${SK}/OVERRIDES.md; ${SK}/copies/verification-before-completion ${SK}/copies/writing-good-tests`;
test('repair 2a: a description naming an mb- unit without the word is judged by its row, kind, model, needs and the one-helper rule; a reading kind stays a reader', () => {
  const fx = mbFixture();
  const both = gPrompt(fx, { skills: `Skills, in ${SK}/copies/: verification-before-completion/SKILL.md, property-based-testing/SKILL.md, torch-geometric/SKILL.md, writing-good-tests/SKILL.md` });
  deny(run(fx, start(fx, 'build: mb-GMODEL', both, 'sonnet')), /started as build on sonnet; its row says build-invariant on opus/);
  deny(run(fx, start(fx, 'build-invariant: graph model mb-GMODEL', gPrompt(fx), 'opus')), /waits: mb-DATA has not landed/);
  deny(run(fx, start(fx, 'general: start on mb-GMODEL', gPrompt(fx), 'opus')), /started as general on opus; its row says build-invariant/);
  deny(run(fx, start(fx, 'carry on with mb-GMODEL', gPrompt(fx), 'opus')), /started as  ?on opus|started as on opus|its row says build-invariant/);
  deny(run(fx, start(fx, 'build: mb-NOROW parser', mbSkills, 'sonnet')), /has no row research-tree\/build\/model-plan\/mb-NOROW\.json/);
  mbLand(fx, 'mb-DATA');
  allow(run(fx, start(fx, 'build-invariant: graph model mb-GMODEL', gPrompt(fx), 'opus'))); // its row's kind and model, needs landed
  deny(run(fx, start(fx, 'build-invariant: Model mb-GMODEL', gPrompt(fx), 'opus')), /was admitted/); // one helper a unit across both forms
  allow(run(fx, start(fx, 'refute: review of mb-GMODEL', `${SK}/OVERRIDES.md. Skills in ${SK}/copies/: code-review-and-quality/ torch-geometric/`, 'opus')));
  const fy = mbFixture(); mbLand(fy, 'mb-DATA');
  helper(fy, 'g1', { desc: 'build-invariant: graph mb-GMODEL' });
  deny(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', gPrompt(fy), 'opus')), /runs already/);
});
// 2b. The places where the build's code is written belong to its entry.
test('repair 2b: a start that is not a unit and names the clone, the copies or the model root is refused; a reading start, or one naming none, passes', () => {
  const fx = mbFixture();
  const proj = fwd(join(fx.r, 'mproj'));
  deny(run(fx, start(fx, 'general: train the graph model', `write the code under ${proj}/src/`, 'opus')), /unit gate \(U2\).*code" of its entry/);
  deny(run(fx, start(fx, 'general: train the graph model', `write the code under ${proj.replace(/\//g, '\\')}\\src`, 'opus')), /unit gate \(U2\)/);
  deny(run(fx, start(fx, 'general: train the graph model', `write into ${fwd(fx.munits)}/x/`, 'opus')), /unit gate \(U2\)/);
  deny(run(fx, start(fx, 'general: train the graph model', 'write it under research-tree/build/model2/train.py', 'opus')), /names research-tree\/build\/model2, where the model build/);
  deny(run(fx, start(fx, 'general: train the graph model', 'write it under research-tree\\build\\model2', 'opus')), /unit gate \(U2\)/);
  deny(run(fx, start(fx, 'train the graph model', `${fwd(fx.r)}/research-tree/build/model2/x.py`, 'opus')), /unit gate \(U2\)/);
  allow(run(fx, start(fx, 'general: tidy the notes', 'write research-tree/build/model-build/notes.md and research-tree/build/model2x/', 'opus')));
  allow(run(fx, start(fx, 'read: the clone', `read ${proj}/src and research-tree/build/model2/`, 'sonnet')));
  const fp = fpFixture(); // the first-page entry's places are the Rust workspace and its copies, as before
  deny(run(fp, start(fp, 'general: fix it', 'edit docs/program/monitor/round9/rust/src/x.rs', 'opus')), /names docs\/program\/monitor\/round9\/rust;|names docs\/program\/monitor\/round9\/rust,/);
  deny(run(fp, start(fp, 'general: fix it', `edit ${fwd(fp.units)}/fp-F3/x.rs`, 'opus')), /unit gate \(U2\)/);
  allow(run(fp, start(fp, 'general: fix it', 'edit docs/program/x.md', 'opus')));
});

// 3. One name, one unit.
test('repair 3: a change of letter case is the same unit: second helper, pending start and needs', () => {
  const fx = mbFixture(); mbLand(fx, 'mb-DATA');
  helper(fx, 'g1', { desc: 'build-invariant: Model mb-GMODEL' });
  deny(run(fx, start(fx, 'build-invariant: Model mb-gmodel', gPrompt(fx), 'opus')), /runs already/);
  const fy = mbFixture(); mbLand(fy, 'mb-DATA');
  allow(run(fy, start(fy, 'build-invariant: Model mb-GMODEL', gPrompt(fy), 'opus')));
  deny(run(fy, start(fy, 'build-invariant: Model MB-gmodel', gPrompt(fy), 'opus')), /was admitted/);
  const fz = mbFixture(); mbLand(fz, 'MB-data'); // the need landed under another case
  allow(run(fz, start(fz, 'build-invariant: Model mb-GMODEL', gPrompt(fz), 'opus')));
  const fr = fixture(); ready(fr); // the Rust top: the same rule
  helper(fr, 'r1', { desc: 'build-invariant: Rust relay' });
  deny(run(fr, start(fr, 'build-invariant: Rust RELAY', relayPrompt(fr), 'opus')), /runs already/);
});

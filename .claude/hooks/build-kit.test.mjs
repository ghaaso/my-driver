// Tests of this project's build-kit DATA (NEW CODE, 2026-12-05): the real builds.json and kit.json, and the real
// basis.jsonl, read by the ported unit-gate, floor-gate and fan-out gate in a temporary project. Run: node --test .claude/hooks/build-kit.test.mjs
// (run from a folder where .claude/hooks/ holds unit-gate.mjs, floor-gate.mjs, fanout-gate.mjs, count-gate.mjs, builds.json,
// and .harness/ holds kit.json and journal/basis.jsonl: the project after placement, or the staging folder plus count-gate.mjs).
// Nothing outside a temporary folder is written.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const top = resolve(here, '..', '..');
const SID = 'abcd1234-1111-2222-3333-444455556666', OTHER = 'ffff0000-1111-2222-3333-444455556666';
const made = [];
after(() => { for (const d of made) rmSync(d, { recursive: true, force: true }); });
const fwd = (p) => p.replace(/\\/g, '/');

test('the data files parse and have the fields the programs need', () => {
  const b = JSON.parse(readFileSync(join(here, 'builds.json'), 'utf8')).builds;
  assert.equal(b.length, 1);
  for (const k of ['name', 'state', 'prefix', 'rows', 'word', 'handback']) assert.ok(typeof b[0][k] === 'string' && b[0][k], k);
  assert.equal(typeof b[0].project, 'string'); assert.ok(Array.isArray(b[0].code) && b[0].code.length);
  const k = JSON.parse(readFileSync(join(top, '.harness', 'kit.json'), 'utf8'));
  for (const f of ['check_one', 'check_all']) assert.ok(Array.isArray(k[f]) && k[f].length && k[f].every((w) => typeof w === 'string'), f);
  assert.equal(k.landing_branch, 'build'); assert.ok(k.queue_slots >= 1 && k.queue_slots <= 4);
  assert.ok(!/onedrive/i.test(k.copies_dir) && /^(?:[A-Za-z]:)?\//.test(k.copies_dir), 'copies outside OneDrive');
  const rows = readFileSync(join(top, '.harness', 'journal', 'basis.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  assert.equal(rows.length, 18);
  assert.ok(rows.every((r) => ['measured', 'observed'].includes(r.status) && /^[a-z][a-z0-9]*-\d{4}$/.test(r.id)));
  assert.ok(rows.some((r) => r.id === 'r57-0173'));
});

// A project: the three gates, the project's count-gate, the real builds.json, a kit.json with copies in the temp folder,
// the build state file, the rows, and the app's session folders under a temporary home.
function project({ state = `# Build state\n\nSession ${SID.slice(0, 8)}, kind orchestrate\n`, rows = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'build-kit-')); made.push(dir);
  const r = join(dir, 'repo'), hooks = join(r, '.claude', 'hooks');
  mkdirSync(hooks, { recursive: true }); mkdirSync(join(r, '.harness', 'journal'), { recursive: true });
  for (const f of ['unit-gate.mjs', 'floor-gate.mjs', 'fanout-gate.mjs', 'count-gate.mjs', 'builds.json']) copyFileSync(join(here, f), join(hooks, f));
  copyFileSync(join(top, '.harness', 'journal', 'basis.jsonl'), join(r, '.harness', 'journal', 'basis.jsonl'));
  const units = join(dir, 'work', 'units'); mkdirSync(units, { recursive: true });
  const kit = JSON.parse(readFileSync(join(top, '.harness', 'kit.json'), 'utf8')); kit.copies_dir = fwd(units);
  writeFileSync(join(r, '.harness', 'kit.json'), JSON.stringify(kit));
  if (state) writeFileSync(join(r, '.harness', 'BUILD-STATE.md'), state);
  if (rows) {
    mkdirSync(join(r, '.harness', 'build-plan'), { recursive: true });
    writeFileSync(join(r, '.harness', 'build-plan', 'md-core.json'), JSON.stringify({ unit: 'md-core', phase: 'B', kind: 'build', model: 'sonnet', needs: [], expected_M: 1, limit_M: 1.3, skills: ['M'], lane: 'core' }));
  }
  const home = join(dir, 'home'), proj = join(home, '.claude', 'projects', r.replace(/[^A-Za-z0-9]/g, '-'));
  mkdirSync(proj, { recursive: true });
  return { dir, r, units, home, proj };
}
const env = (p) => { const e = { ...process.env, USERPROFILE: p.home, HOME: p.home }; delete e.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS; return e; };
function hook(p, file, input) {
  const x = spawnSync(process.execPath, [join(p.r, '.claude', 'hooks', file)], { input: JSON.stringify({ cwd: p.r, transcript_path: join(p.proj, `${input.session_id}.jsonl`), ...input }), encoding: 'utf8', env: env(p), timeout: 30000 });
  return { code: x.status, err: x.stderr.trim(), out: x.stdout.trim() };
}
let seq = 0;
const start = (sid, description, prompt, model = 'sonnet') => ({ session_id: sid, hook_event_name: 'PreToolUse', tool_name: 'Agent', tool_use_id: `toolu_${++seq}`, tool_input: { description, prompt, model, subagent_type: 'general-purpose' } });
const prompt = (p, o = {}) => [`Deliverable: ${fwd(join(p.units, 'md-core'))}/ (unit md-core)`, o.skills ?? 'Skills: M (.claude/skills/rust-error-handling/SKILL.md)', o.limit ?? 'token limit 1.3 M (expected about 1 M, basis r58-0104)'].join('\n');

test('unit-gate: a session no state file names is untouched', () => {
  const p = project();
  assert.equal(hook(p, 'unit-gate.mjs', start(OTHER, 'build: Rust md-nothing', 'x')).code, 0);
});
test('unit-gate: without the rows folder the named session is untouched too (the gates are dormant until the orchestrator makes it)', () => {
  const p = project({ rows: false });
  assert.equal(hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-nothing', 'x')).code, 0);
});
test('unit-gate U1: a named session\'s builder with no row, the wrong model, no Deliverable, wrong skills, no limit line is refused; the right one passes', () => {
  const p = project();
  let r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-nothing', prompt(p)));
  assert.equal(r.code, 2); assert.match(r.err, /has no row/);
  r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p), 'opus'));
  assert.equal(r.code, 2); assert.match(r.err, /row says build on sonnet/);
  r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p).replace(/^Deliverable.*\n/, '')));
  assert.equal(r.code, 2); assert.match(r.err, /Deliverable/);
  r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p, { skills: 'Skills: M, S (rust-error-handling; rust-security-audit)' })));
  assert.equal(r.code, 2); assert.match(r.err, /not its own: S/);
  r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p, { skills: 'Skills: none' })));
  assert.equal(r.code, 2); assert.match(r.err, /missing M/);
  r = hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p, { limit: 'token limit 9 M' })));
  assert.equal(r.code, 2); assert.match(r.err, /limit 1\.3 M/);
  assert.equal(hook(p, 'unit-gate.mjs', start(SID, 'build: Rust md-core', prompt(p))).code, 0);
});
test('unit-gate U2: a named session\'s start that is not a unit and names the copies folder is refused; a reader passes', () => {
  const p = project();
  assert.equal(hook(p, 'unit-gate.mjs', start(SID, 'build: tidy up', `Write into ${fwd(p.units)}/md-core/src`)).code, 2);
  assert.equal(hook(p, 'unit-gate.mjs', start(SID, 'read: look', `Read ${fwd(p.units)}/md-core/src`)).code, 0);
});
test('unit-gate U3: a unit\'s helper writes only in its copy, its target folder and its hand-back', () => {
  const p = project();
  const sub = join(p.proj, SID, 'subagents'); mkdirSync(sub, { recursive: true });
  writeFileSync(join(sub, 'agent-h1.jsonl'), '{"type":"user"}\n');
  writeFileSync(join(sub, 'agent-h1.meta.json'), JSON.stringify({ description: 'build: Rust md-core', toolUseId: 'toolu_h1' }));
  const w = (path) => hook(p, 'unit-gate.mjs', { session_id: SID, agent_id: 'h1', hook_event_name: 'PreToolUse', tool_name: 'Write', tool_use_id: `toolu_w${++seq}`, tool_input: { file_path: path, content: 'x' } });
  assert.equal(w(join(p.units, 'md-core', 'src', 'lib.rs')).code, 0);
  assert.equal(w(join(p.dir, 'work', 'target-md-core', 'x')).code, 0);
  const r = w(join(p.r, 'docs', 'x.md'));
  assert.equal(r.code, 2); assert.match(r.err, /U3/);
});
test('floor-gate: the last named session cannot stop while a unit is ready and a slot is free; others and a missing state file pass', () => {
  const p = project();
  const stop = (sid) => hook(p, 'floor-gate.mjs', { session_id: sid, hook_event_name: 'Stop', stop_hook_active: false });
  let r = stop(SID);
  assert.equal(r.code, 0); assert.equal(JSON.parse(r.out).decision, 'block'); assert.match(JSON.parse(r.out).reason, /md-core/);
  assert.equal(stop(OTHER).out, '');
  writeFileSync(join(p.r, '.harness', 'BUILD-STATE.md'), `# s\nSession ${SID.slice(0, 8)}\nHold md-core: waiting for 2 decisions\n`);
  assert.equal(stop(SID).out, '', 'a Hold with a number holds the unit');
  rmSync(join(p.r, '.harness', 'BUILD-STATE.md'));
  assert.equal(stop(SID).out, '');
});
test('fanout-gate: the project\'s basis.jsonl is the record book (a known measured id passes the limit rules; an unknown one is refused)', () => {
  const p = project();
  writeFileSync(join(p.proj, `${SID}.jsonl`), '{}\n'); // a transcript with no meter reading in it
  const lim = (id) => `token limit 12 M (expected about 8 M, basis ${id})`;
  const run = (id) => hook(p, 'fanout-gate.mjs', { ...start(SID, 'build: x', lim(id)), tool_use_id: 'toolu_f' + (++seq) });
  let r = run('r57-0173');
  assert.equal(r.code, 2); assert.match(r.err, /read the meter/, 'the limit rules passed; the meter rule refused (no reading in this fake transcript)');
  r = run('r57-9999');
  assert.equal(r.code, 2); assert.match(r.err, /not in \.harness\/journal/);
  r = run('own-0001');
  assert.match(r.err, /not in \.harness\/journal/);
  r = hook(p, 'fanout-gate.mjs', start(SID, 'build: x', 'token limit 12 M (expected about 8 M, basis docs/harness/PARALLEL-AUDIT.md)'));
  assert.equal(r.code, 2); assert.match(r.err, /cites no record/, 'a document path is not a record id');
});

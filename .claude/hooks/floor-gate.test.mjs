// My Driver port (2026-12-05, C5): the builds list the cases copy is HE's (builds.he-fixture.json); WIDTHS.md is written to .harness/ where this project's count-gate.mjs reads it.
// Tests of floor-gate.mjs (2026-11-30, piece A-floor of the Rust move; rule U5 of HE's RUST-RUN.md, not in this repo).
// Run: node --test .claude/hooks/floor-gate.test.mjs
// Each case copies the floor gate and the count gate into a temporary repository (its own rust-plan rows, state file,
// WIDTHS.md, landings and logs) and a temporary home whose project folder holds the session's helpers as the app
// writes them (<project>/<session>.jsonl, <project>/<session>/subagents/agent-<id>.meta.json and .jsonl), feeds a Stop
// input on stdin and checks whether the stop is blocked. Nothing in the repository is written.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, existsSync, utimesSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const made = [];
after(() => { for (const d of made) rmSync(d, { recursive: true, force: true }); });
const SID = 'd6598278-aaaa-bbbb-cccc-000000000001';
const OTHER = '11112222-aaaa-bbbb-cccc-000000000002';
const STATE = '# state\n\nSession d6598278, kind orchestrate\nCap 205 M tokens\n';
const WIDTHS = '# Widths\n\n## Declarations in force\n\n- width "build-invariant: Rust L1*" 2: RUST-RUN.md section 3, level 1 has 2 units\n';

function row(unit, needs = [], lane = 'Rust L1', extra = {}) {
  return { unit, phase: 'B', level: 1, kind: 'build-invariant', model: 'opus', needs, expected_M: 1, limit_M: 1.3, basis: 'hc1-0110', calls: 40, lane, ...extra };
}

function fixture({ rows = [row('relay')], state = STATE, widths = WIDTHS, landings = [], handbacks = [], unitLog = [], plan = true, countGate = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'floor-gate-'));
  made.push(dir);
  const repo = join(dir, 'repo');
  const hooks = join(repo, '.claude', 'hooks');
  mkdirSync(hooks, { recursive: true });
  copyFileSync(join(here, 'floor-gate.mjs'), join(hooks, 'floor-gate.mjs'));
  copyFileSync(join(here, 'builds.he-fixture.json'), join(hooks, 'builds.json')); // the builds list (mb-G0)
  if (countGate) copyFileSync(join(here, 'count-gate.mjs'), join(hooks, 'count-gate.mjs'));
  const b = join(repo, 'research-tree', 'build');
  mkdirSync(join(b, 'rust-handback'), { recursive: true });
  if (plan) {
    mkdirSync(join(b, 'rust-plan'), { recursive: true });
    for (const r of rows) writeFileSync(join(b, 'rust-plan', `${r.unit}.json`), JSON.stringify(r, null, 1));
  }
  writeFileSync(join(b, 'RUST-TOP-STATE.md'), state);
  mkdirSync(join(repo, '.harness'), { recursive: true }); writeFileSync(join(repo, '.harness', 'WIDTHS.md'), widths);
  for (const h of handbacks) writeFileSync(join(b, 'rust-handback', `${h}.md`), 'done\n');
  mkdirSync(join(repo, '.harness'), { recursive: true });
  writeFileSync(join(repo, '.harness', 'landings.jsonl'), landings.map((l) => JSON.stringify(l) + '\n').join(''));
  if (unitLog.length) {
    mkdirSync(join(repo, '.claude', 'logs'), { recursive: true });
    writeFileSync(join(repo, '.claude', 'logs', 'unit-gate.jsonl'), unitLog.map((l) => JSON.stringify(l) + '\n').join(''));
  }
  const home = join(dir, 'home');
  const proj = join(home, '.claude', 'projects', repo.replace(/[^A-Za-z0-9]/g, '-'));
  mkdirSync(proj, { recursive: true });
  return { dir, repo, home, proj };
}

let n = 0;
// A helper of the session: running (no "finished", written now) or finished.
function helper(f, desc, { finished = false, sid = SID } = {}) {
  const d = join(f.proj, sid, 'subagents');
  mkdirSync(d, { recursive: true });
  const id = `a${(++n).toString(16).padStart(16, '0')}`;
  writeFileSync(join(d, `agent-${id}.jsonl`), '{"type":"user"}\n');
  writeFileSync(join(d, `agent-${id}.meta.json`), JSON.stringify({ description: desc, toolUseId: `toolu_${id}`, spawnDepth: 1, ...(finished ? { finished: true } : {}) }));
  if (finished) { const t = new Date(Date.now() - 60000); utimesSync(join(d, `agent-${id}.jsonl`), t, t); }
  return id;
}

function stop(f, { sid = SID, active = false } = {}) {
  const env = { ...process.env, USERPROFILE: f.home, HOME: f.home };
  delete env.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS;
  const input = { session_id: sid, transcript_path: join(f.proj, `${sid}.jsonl`), cwd: f.repo, hook_event_name: 'Stop', stop_hook_active: active };
  const r = spawnSync(process.execPath, [join(f.repo, '.claude', 'hooks', 'floor-gate.mjs')], { input: JSON.stringify(input), encoding: 'utf8', env, timeout: 30000 });
  assert.equal(r.status, 0, r.stderr);
  const out = r.stdout.trim();
  return out ? JSON.parse(out) : null;
}
const logOf = (f) => { const p = join(f.repo, '.claude', 'logs', 'floor-gate', 'log.jsonl'); return existsSync(p) ? readFileSync(p, 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : []; };
const blocked = (o, unit) => { assert.ok(o, 'expected a block'); assert.equal(o.decision, 'block'); if (unit) assert.match(o.reason, new RegExp(`\\b${unit}\\b`)); assert.ok(!o.reason.includes('\n')); };

// ---- scope ----------------------------------------------------------------------------------------------------------
test('scope: the top named on the Session line, a unit ready, no helpers yet: blocked, naming it', () => {
  const f = fixture();
  const o = stop(f);
  blocked(o, 'relay');
  assert.match(o.reason, /Block 1 of 8/);
});
test('scope: another session passes', () => {
  const f = fixture();
  assert.equal(stop(f, { sid: OTHER }), null);
  assert.equal(logOf(f).length, 0);
});
test('scope: without rust-plan/ the top passes', () => {
  assert.equal(stop(fixture({ plan: false })), null);
});
test('scope: a state file without a Session line passes', () => {
  assert.equal(stop(fixture({ state: '# state\n' })), null);
});

// ---- ready: needs -----------------------------------------------------------------------------------------------------
test('needs: a need not landed: passes; landed (exit 0): blocked', () => {
  const rows = [row('relay', ['base'])];
  assert.equal(stop(fixture({ rows })), null);
  blocked(stop(fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 0, undone: false }] })), 'relay');
});
test('needs: a landing undone by its re-check is not landed: passes', () => {
  const rows = [row('relay', ['base'])];
  const landings = [{ t: 1, unit: 'base', kind: 'land', exit: 0, undone: false }, { t: 2, unit: 'base', kind: 'recheck', exit: 4, undone: true }];
  assert.equal(stop(fixture({ rows, landings })), null);
});
test('needs: a failed landing (exit 1, undone): passes; already in the line (exit 6): blocked', () => {
  const rows = [row('relay', ['base'])];
  assert.equal(stop(fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 1, undone: true }] })), null);
  blocked(stop(fixture({ rows, landings: [{ t: 1, unit: 'base', kind: 'land', exit: 6 }] })), 'relay');
});
test('needs: a phase A piece handed back is met: blocked; not handed back: passes', () => {
  const rows = [row('l1-gate', ['A-lanes', 'A-scope'])];
  blocked(stop(fixture({ rows, handbacks: ['A-lanes', 'A-scope'] })), 'l1-gate');
  assert.equal(stop(fixture({ rows, handbacks: ['A-lanes'] })), null);
});

// ---- ready: not started, not done ------------------------------------------------------------------------------------
test('started: a line for the unit in the unit gate log: passes; a refused one: blocked', () => {
  assert.equal(stop(fixture({ unitLog: [{ t: 1, sess: SID, ev: 'allow', unit: 'relay' }] })), null);
  blocked(stop(fixture({ unitLog: [{ t: 1, sess: SID, ev: 'deny', unit: 'relay' }] })), 'relay');
});
test('started: a unit gate line of another session does not count: blocked', () => {
  blocked(stop(fixture({ unitLog: [{ t: 1, sess: OTHER, ev: 'allow', unit: 'relay' }] })), 'relay');
});
test('started: a finished helper of this session named "<kind>: Rust <unit>": passes; a helper for another unit: blocked', () => {
  const f = fixture();
  helper(f, 'build-invariant: Rust relay', { finished: true });
  assert.equal(stop(f), null);
  const g = fixture();
  helper(g, 'build-invariant: Rust relay-2', { finished: true });
  blocked(stop(g), 'relay');
});
test('done: a unit landed or handed back itself is not ready: passes', () => {
  assert.equal(stop(fixture({ landings: [{ t: 1, unit: 'relay', kind: 'land', exit: 0, undone: false }] })), null);
  assert.equal(stop(fixture({ handbacks: ['relay'] })), null);
});

// ---- holds ------------------------------------------------------------------------------------------------------------
test('hold: "Hold relay: <reason with a number>" passes; a hold without a number does not hold: blocked', () => {
  assert.equal(stop(fixture({ state: STATE + '- Hold relay: meter at 61 %, line 70 %\n' })), null);
  blocked(stop(fixture({ state: STATE + 'Hold relay: waiting\n' })), 'relay');
});
test('hold: "Hold all" holds every unit; a hold of another unit leaves this one: blocked', () => {
  assert.equal(stop(fixture({ state: STATE + 'Hold all: QUIET held by A-time, 10 min\n' })), null);
  blocked(stop(fixture({ state: STATE + 'Hold l1-gate: needs his click, 1 relay\n' })), 'relay');
});

// ---- slots ------------------------------------------------------------------------------------------------------------
test('slot: 20 helpers running: passes; 19: blocked', () => {
  const f = fixture({ rows: [row('relay', [], 'Rust L2')] });
  for (let k = 0; k < 19; k++) helper(f, `read: other ${k}`);
  blocked(stop(f), 'relay');
  helper(f, 'read: other 19');
  assert.equal(stop(f), null);
  assert.equal(logOf(f).at(-1).why, 'no free slot');
});
test('slot: the lane at its width (2 running in Rust L1): passes for L1; a unit of another lane: blocked', () => {
  const f = fixture({ rows: [row('relay'), row('l1-gate'), row('layout', [], 'Rust L2')] });
  helper(f, 'build-invariant: Rust L1 one');
  helper(f, 'build-invariant: Rust L1 two');
  const o = stop(f);
  blocked(o, 'layout');
  assert.doesNotMatch(o.reason, /\brelay\b|\bl1-gate\b/);
});
test('slot: lane counted by the row of a running unit as well; one of two: blocked', () => {
  const f = fixture({ rows: [row('relay'), row('l1-gate', [], 'Rust L1', { kind: 'run' })] });
  helper(f, 'run: Rust l1-gate');
  const o = stop(f);
  blocked(o, 'relay');
  assert.match(o.reason, /Rust L1 1 of 2/);
  helper(f, 'build-invariant: Rust L1 extra');
  assert.equal(stop(f), null);
});
test('slot: a WIDTHS.md line that does not parse (the count gate refuses every start): passes', () => {
  assert.equal(stop(fixture({ widths: WIDTHS + 'width "x" two: no number here\n' })), null);
});

// ---- at most 8 in a row ---------------------------------------------------------------------------------------------
test('eight blocks in a row, the ninth stop is let through and logged; a new chain starts again', () => {
  const f = fixture();
  for (let k = 1; k <= 8; k++) { const o = stop(f, { active: k > 1 }); blocked(o, 'relay'); assert.match(o.reason, new RegExp(`Block ${k} of 8`)); }
  assert.equal(stop(f, { active: true }), null);
  assert.equal(logOf(f).at(-1).ev, 'gave-up');
  assert.match(stop(f, { active: false }).reason, /Block 1 of 8/);
});
test('a stop not continued from a block (stop_hook_active false) starts the count again', () => {
  const f = fixture();
  stop(f); stop(f, { active: true });
  assert.match(stop(f, { active: false }).reason, /Block 1 of 8/);
});

// ---- failure ----------------------------------------------------------------------------------------------------------
test('an internal error (the count gate missing) passes and is logged', () => {
  const f = fixture({ countGate: false });
  assert.equal(stop(f), null);
  assert.equal(logOf(f).at(-1).ev, 'error');
});
test('unreadable input and other events pass', () => {
  const f = fixture();
  const hook = join(f.repo, '.claude', 'hooks', 'floor-gate.mjs');
  assert.equal(spawnSync(process.execPath, [hook], { input: 'not json', encoding: 'utf8' }).status, 0);
  const r = spawnSync(process.execPath, [hook], { input: JSON.stringify({ session_id: SID, hook_event_name: 'PreToolUse' }), encoding: 'utf8' });
  assert.equal(r.status, 0); assert.equal(r.stdout, '');
});

// ---- the first-page build (2026-12-01, helper W1; owner: fp1-0013) ----------------------------------------------------
const TOP_ELSE = '# state\n\nSession 99990000, kind orchestrate\n';
const FPS = (extra = '') => `# First page: the build (state)\n\nSession 12345678\nSession d6598278\n${extra}`;
function fpFix(o = {}) {
  const f = fixture({ state: TOP_ELSE, ...o });
  writeFileSync(join(f.repo, 'research-tree', 'build', 'FIRST-PAGE-BUILD-STATE.md'), o.fp ?? FPS());
  return f;
}
const fpRow = (unit, needs = [], extra = {}) => row(unit, needs, 'Rust FP cargo', extra);
test('first page: the last named session cannot stop while an fp- unit is ready and a slot free; with none ready it passes', () => {
  const o = stop(fpFix({ rows: [fpRow('fp-F0'), fpRow('fp-F3', ['fp-F0'])] }));
  blocked(o, 'fp-F0'); assert.match(o.reason, /FIRST-PAGE-BUILD-STATE\.md/); assert.doesNotMatch(o.reason, /fp-F3/);
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0'), fpRow('fp-F3', ['fp-F0'])], landings: [{ unit: 'fp-F0', kind: 'land', exit: 0 }],
    unitLog: [{ ev: 'allow', unit: 'fp-F3', sess: 'd6598278' }] })), null);
});
test('first page: an old Rust row that is ready is never demanded of it, nor an F9 row (on_finding)', () => {
  assert.equal(stop(fpFix({ rows: [row('relay'), fpRow('fp-F9-F3', [], { on_finding: true })] })), null);
});
test('first page: the Rust top never sees the fp- rows; its own ready row still blocks it', () => {
  assert.equal(stop(fpFix({ state: STATE, rows: [fpRow('fp-F0')] })), null);
  blocked(stop(fpFix({ state: STATE, rows: [fpRow('fp-F0'), row('relay')] })), 'relay');
});
test('first page: an earlier named session (handed over) and another session pass', () => {
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], fp: 'Session d6598278\nSession 55556666\n' })), null);
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')] }), { sid: OTHER }), null);
});
test('first page: a start logged by an earlier named session counts, another session\'s does not; a Hold in its state file holds', () => {
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], unitLog: [{ ev: 'allow', unit: 'fp-F0', sess: '12345678' }] })), null);
  blocked(stop(fpFix({ rows: [fpRow('fp-F0')], unitLog: [{ ev: 'allow', unit: 'fp-F0', sess: '99990000' }] })), 'fp-F0');
  assert.equal(stop(fpFix({ rows: [fpRow('fp-F0')], fp: FPS('- Hold fp-F0: waits for 1 measurement\n') })), null);
});

// ---- the model build (2026-12-02, mb-G0; owner: r58-0071) -----------------------------------------------------------
const MBS = (extra = '') => `# The model build (state)\n\nSession 12345678\nSession d6598278\n${extra}`;
const mbRow = (unit, needs = [], extra = {}) => row(unit, needs, 'Model CPU', extra);
// rows: the Rust plan's rows (rust-plan/); mb: the model build's rows (model-plan/); mbLandings: its project's landings.
function mbFix({ mb = [], mbState = MBS(), mbLandings = [], fp = null, ...o } = {}) {
  const f = fixture({ state: TOP_ELSE, ...o });
  const b = join(f.repo, 'research-tree', 'build');
  if (fp) writeFileSync(join(b, 'FIRST-PAGE-BUILD-STATE.md'), fp);
  writeFileSync(join(b, 'MODEL-BUILD-STATE.md'), mbState);
  mkdirSync(join(b, 'model-plan'), { recursive: true });
  for (const r of mb) writeFileSync(join(b, 'model-plan', `${r.unit}.json`), JSON.stringify(r));
  mkdirSync(join(f.repo, 'mproj', '.harness'), { recursive: true });
  writeFileSync(join(f.repo, 'mproj', '.harness', 'landings.jsonl'), mbLandings.map((l) => JSON.stringify(l) + '\n').join(''));
  const hooks = join(f.repo, '.claude', 'hooks');
  const builds = JSON.parse(readFileSync(join(hooks, 'builds.json'), 'utf8'));
  for (const e of builds.builds) if (e.prefix === 'mb-') e.project = 'mproj';
  writeFileSync(join(hooks, 'builds.json'), JSON.stringify(builds));
  return f;
}
test('model build: the last named session cannot stop while an mb- unit is ready and a slot free; its needs land in its own project', () => {
  const o = stop(mbFix({ mb: [mbRow('mb-DATA'), mbRow('mb-GMODEL', ['mb-DATA'])] }));
  blocked(o, 'mb-DATA'); assert.match(o.reason, /MODEL-BUILD-STATE\.md/); assert.doesNotMatch(o.reason, /mb-GMODEL/);
  blocked(stop(mbFix({ mb: [mbRow('mb-DATA'), mbRow('mb-GMODEL', ['mb-DATA'])], mbLandings: [{ unit: 'mb-DATA', kind: 'land', exit: 0 }] })), 'mb-GMODEL');
  // a landing on this repository's own line is not the model build's
  const g = stop(mbFix({ mb: [mbRow('mb-DATA'), mbRow('mb-GMODEL', ['mb-DATA'])], landings: [{ unit: 'mb-DATA', kind: 'land', exit: 0 }] }));
  blocked(g, 'mb-DATA'); assert.doesNotMatch(g.reason, /mb-GMODEL/);
});
test('model build: a start of an earlier named session counts, a helper "<kind>: Model <unit>" counts, a Hold in its state file holds, an on_finding row is never demanded', () => {
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], unitLog: [{ ev: 'allow', unit: 'mb-DATA', sess: '12345678' }] })), null);
  blocked(stop(mbFix({ mb: [mbRow('mb-DATA')], unitLog: [{ ev: 'allow', unit: 'mb-DATA', sess: '99990000' }] })), 'mb-DATA');
  const f = mbFix({ mb: [mbRow('mb-DATA')] });
  helper(f, 'build: Model mb-DATA', { finished: true });
  assert.equal(stop(f), null);
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], mbState: MBS('- Hold mb-DATA: waits for 1 approve\n') })), null);
  assert.equal(stop(mbFix({ mb: [mbRow('mb-FIX', [], { on_finding: true })] })), null);
});
test('model build: only its mb- rows; an earlier named session, another session, the Rust top and the first-page coordinator are as before', () => {
  assert.equal(stop(mbFix({ mb: [mbRow('relay2')], rows: [row('relay')] })), null); // a row without the prefix, and the Rust plan's rows, are not its
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], mbState: MBS('Session 55556666\n') })), null);
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')] }), { sid: OTHER }), null);
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], state: STATE, rows: [] })), null); // the Rust top never sees mb- rows
  const fpF = mbFix({ mb: [mbRow('mb-DATA')], fp: '# fp\n\nSession d6598278\n', mbState: MBS().replace('d6598278', 'abababab'), rows: [fpRow('fp-F0')] });
  blocked(stop(fpF), 'fp-F0'); // held by the first-page entry: its own row, not the model build's
  const none = mbFix({ mb: [mbRow('mb-DATA')] });
  rmSync(join(none.repo, 'research-tree', 'build', 'model-plan'), { recursive: true });
  assert.equal(stop(none), null); // without its rows folder the model build holds nobody
});

// ---- the mb-G0 repair (2026-12-02; research-tree/build/model-build/G0-REPAIR-NOTES.md) ------------------------------
// 1. The list of builds can never release a held session, nor give the Rust top another build's rows.
const listOf = (f) => join(f.repo, '.claude', 'hooks', 'builds.json');
const editL = (fn) => (p) => { const o = JSON.parse(readFileSync(p, 'utf8')); fn(o); writeFileSync(p, JSON.stringify(o)); };
const SPOILS = {
  'cannot be read': (p) => rmSync(p),
  'is not JSON': (p) => writeFileSync(p, '{ "builds": [ '),
  'no non-empty "builds" list': (p) => writeFileSync(p, JSON.stringify({ builds: [] })),
  'entry 2 \\(model\\) lacks word': editL((o) => { delete o.builds[1].word; }),
  'entry 1 \\(first-page\\) lacks code': editL((o) => { delete o.builds[0].code; }),
  'entry 2 \\(model\\) lacks rows, handback': editL((o) => { delete o.builds[1].rows; o.builds[1].handback = ' '; }),
};
const listBlocked = (o, fault) => { blocked(o); assert.match(o.reason, new RegExp('^floor \\(list\\): \\.claude/hooks/builds\\.json cannot be used: .*' + fault)); };
test('repair 1: a list that cannot be used blocks the stop of the held sessions and of the Rust top, naming the fault; another session passes', () => {
  for (const [fault, spoil] of Object.entries(SPOILS)) {
    const m = mbFix({ mb: [mbRow('mb-DATA')] });
    blocked(stop(m), 'mb-DATA'); // the usable list, seen and kept as the last usable one
    spoil(listOf(m));
    listBlocked(stop(m), fault);
    assert.equal(stop(m, { sid: OTHER }), null);
    const m0 = mbFix({ mb: [] }); // nothing ready: the stop is still held while the list cannot be used
    assert.equal(stop(m0), null);
    spoil(listOf(m0));
    listBlocked(stop(m0), fault);
    const p = fpFix({ rows: [fpRow('fp-F0')] });
    blocked(stop(p), 'fp-F0');
    spoil(listOf(p));
    listBlocked(stop(p), fault);
    const t = fixture({ rows: [fpRow('fp-F0')] }); // the Rust top: never the fp- rows, the list's fault instead
    assert.equal(stop(t), null);
    spoil(listOf(t));
    const o = stop(t); listBlocked(o, fault); assert.doesNotMatch(o.reason, /fp-F0/);
  }
});
test('repair 1: with no usable list seen before every session is held; the count of 8 in a row still ends a chain', () => {
  const f = mbFix({ mb: [mbRow('mb-DATA')] });
  writeFileSync(listOf(f), '{ not json');
  listBlocked(stop(f, { sid: OTHER }), 'is not JSON');
  for (let i = 2; i <= 8; i++) assert.match(stop(f, { sid: OTHER, active: true }).reason, new RegExp(`Block ${i} of 8`));
  assert.equal(stop(f, { sid: OTHER, active: true }), null);
});
// 3. One name, one unit.
test('repair 3: a change of letter case is the same unit in starts, landings, needs and holds', () => {
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], unitLog: [{ ev: 'allow', unit: 'MB-data', sess: '12345678' }] })), null);
  const g = stop(mbFix({ mb: [mbRow('mb-DATA'), mbRow('mb-GMODEL', ['mb-DATA'])], mbLandings: [{ unit: 'MB-DATA', kind: 'land', exit: 0 }] }));
  blocked(g, 'mb-GMODEL'); assert.doesNotMatch(g.reason, /mb-DATA/);
  assert.equal(stop(mbFix({ mb: [mbRow('mb-DATA')], mbState: MBS('- Hold MB-data: waits for 1 approve\n') })), null);
  assert.equal(stop(fixture({ rows: [row('relay')], unitLog: [{ ev: 'allow', unit: 'RELAY', sess: 'd6598278' }] })), null); // the Rust top: the same rule
});

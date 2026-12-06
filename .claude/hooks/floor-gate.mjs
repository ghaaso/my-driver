// Floor gate (2026-11-30, piece A-floor of the Rust move; owner: r58-0038). Rule U5 of HE's RUST-RUN.md (HE original, not in this repo)
// section 4: the top cannot end a turn while a unit is ready and a slot is free. A Stop hook.
//
// Acts only while research-tree/build/rust-plan/ exists, and only on the session that research-tree/build/
// RUST-TOP-STATE.md names on its `Session <first 8 characters>` line; every other session, and any event but Stop,
// passes untouched. An internal error passes and is logged.
//
// A unit is ready when
//   - its row exists: research-tree/build/rust-plan/<unit>.json (the format of HE's RUST-PHASE-A.md, not in this repo; "unit" or the
//     file name), and it has neither landed nor handed back (research-tree/build/rust-handback/<unit>.md);
//   - every unit in its "needs" is met: landed (the last line for it in .harness/landings.jsonl, the file kit-unit
//     writes, kind land or recheck, has exit 0 or 6 and is not undone), or handed back (rust-handback/<need>.md: the
//     phase A pieces and the probe never land through kit-unit). A need with neither keeps the unit waiting;
//   - no helper for it has started: no line for it in the unit gate's log (.claude/logs/unit-gate.jsonl; a line whose
//     "unit" is the unit and whose ev or decision is not a refusal; lines of another session, by "sess" or
//     "session", are skipped) and no helper of this session, running or finished, whose description is
//     `<kind>: Rust ... <unit>` (the app's meta files, <session>/subagents/agent-<id>.meta.json, the folder found from
//     transcript_path as count-gate.mjs finds it);
//   - no line `Hold <unit or all>: <reason with a number>` in RUST-TOP-STATE.md holds it (a "- " before it is
//     allowed; several units may be named, separated by commas or spaces; a reason without a digit holds nothing).
// A slot is free for it when
//   - the helpers running and pending in this session are under the app's limit, counted by the count gate itself
//     (`node count-gate.mjs --status <session id>`, the same count it refuses the 21st start with); and
//   - its lane (the row's "lane", e.g. "Rust L1") is under its width: the smallest n of the count gate's width
//     declarations (research-tree/build/WIDTHS.md, as --status prints them) whose pattern names the lane as a whole
//     word; the helpers in the lane are the running ones whose description matches such a pattern or names a unit of
//     that lane. A lane with no declaration has only the app's limit. A WIDTHS.md line the count gate cannot parse
//     refuses every start, so then no slot is free.
// Then the stop is blocked ({"decision":"block"} on stdout) with one line naming the ready units. At most 8 blocks in
// a row (the count per session in .claude/logs/floor-gate/count-<session>.json; a chain ends at any stop let
// through, and a Stop input with stop_hook_active false starts a new chain); the 9th is let through and logged.
// Log: .claude/logs/floor-gate/log.jsonl (git ignores .claude/logs).
// The first-page build (2026-12-01, helper W1):
// owner: fp1-0013
// The session on the LAST "Session <first 8 characters>" line of research-tree/build/FIRST-PAGE-BUILD-STATE.md is held
// the same way. That is the coordinator running the waves now; an earlier one has handed over. It is held against the fp-
// rows only, and its Hold lines are read from that file. A unit gate line of any session that file names counts as a
// start. A row with "on_finding": true (a repair, F9) is never demanded. The Rust top never sees the fp- rows.
// The builds as a list (2026-12-02, mb-G0; owner: r58-0071): the first-page build and the model build are entries of
// .claude/hooks/builds.json (state file, prefix, rows folder, description word, project, hand-back folder), read at
// each call. The session on the LAST Session line of an entry's state file (the first entry naming it that way wins) is
// held as said above with the entry's values, while the entry's rows folder exists: its rows only (prefix, folder),
// "on_finding" rows never, landings from <project>/.harness/landings.jsonl (empty project: this repository), hand-backs
// from its folder, a helper "<kind>: <word> ... <unit>", Holds from its state file. The Rust top needs rust-plan/ as
// before and never sees a row of an entry whose rows folder is rust-plan/ (by prefix).
// A list that cannot be used (mb-G0 repair, 2026-12-02): builds.json missing, unreadable, not a non-empty "builds" list,
// or an entry lacking a field the gates need (the same reading as unit-gate.mjs) never releases a held session: who is
// held is read from the last usable list (.claude/logs/builds-last-good.json; with none, every session), and the stop of
// a held session and of the Rust top is blocked naming the fault (the same count of 8 in a row). Unit names are
// compared lower-cased everywhere (one name, one unit).
// Cannot see: a hold written without cause (every hold is in the run report), a unit whose row is wrong, a need met
// in a way not written down (neither landed nor handed back).
import { readFileSync, existsSync, appendFileSync, mkdirSync, readdirSync, writeFileSync, renameSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, join, basename } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
let PLAN = resolve(root, 'research-tree', 'build', 'rust-plan');
const STATE = resolve(root, 'research-tree', 'build', 'RUST-TOP-STATE.md');
let HANDBACK = resolve(root, 'research-tree', 'build', 'rust-handback');
let LANDINGS = resolve(root, '.harness', 'landings.jsonl');
const BUILDS = resolve(here, 'builds.json'); // the builds held besides the Rust move (mb-G0)
const LAST_GOOD = resolve(root, '.claude', 'logs', 'builds-last-good.json'); // the last usable builds.json (mb-G0 repair)
const UNIT_LOG = resolve(root, '.claude', 'logs', 'unit-gate.jsonl');
const LOGDIR = resolve(root, '.claude', 'logs', 'floor-gate');
const LOG = join(LOGDIR, 'log.jsonl');
const COUNT_GATE = resolve(here, 'count-gate.mjs');
const MAX_BLOCKS = 8; // HE original RUST-RUN.md section 4, U5 (not in this repo): "at most 8 in a row"

const short = (e) => String((e && e.message) || e).replace(/\s+/g, ' ').slice(0, 160);
const norm = (s) => String(s ?? '').toLowerCase().replace(/\s+/g, ' ').trim();
function log(o) { try { mkdirSync(LOGDIR, { recursive: true }); appendFileSync(LOG, JSON.stringify({ t: Date.now(), ...o }) + '\n'); } catch {} }

let j;
try { j = JSON.parse(readFileSync(0, 'utf8')); } catch { process.exit(0); }
if (!j || typeof j !== 'object' || j.hook_event_name !== 'Stop') process.exit(0);
const sess = typeof j.session_id === 'string' ? j.session_id : '';
let top = null, fps = [];
const hasPlan = existsSync(PLAN);
if (hasPlan) {
  try {
    const m = /^Session ([0-9a-f]{8})\b/im.exec(readFileSync(STATE, 'utf8'));
    top = m ? m[1].toLowerCase() : null;
  } catch (e) { log({ sess, ev: 'error', why: 'state file: ' + short(e) }); }
}
const isTop = !!top && sess.toLowerCase().startsWith(top);
const LIST = buildsList();
const countFile = join(LOGDIR, `count-${sess.replace(/[^A-Za-z0-9_-]/g, '')}.json`);
if (LIST.fault) {
  // The list cannot be used: a held session (by the last usable list; with none, every session) and the Rust top do
  // not stop until it is repaired.
  const held = isTop || (LIST.last ? LIST.last.some((b) => heldBy(b)) : true);
  if (!held) process.exit(0);
  const prev = j.stop_hook_active === true ? readCount() : 0;
  if (prev >= MAX_BLOCKS) { writeCount(0); log({ sess, ev: 'gave-up', blocks: prev, fault: LIST.fault }); process.exit(0); }
  writeCount(prev + 1);
  log({ sess, ev: 'block', n: prev + 1, fault: LIST.fault });
  process.stdout.write(JSON.stringify({ decision: 'block', reason: `floor (list): .claude/hooks/builds.json cannot be used: ${LIST.fault}. A held session does not stop until it is repaired. Block ${prev + 1} of ${MAX_BLOCKS} in a row.` }) + '\n');
  process.exit(0);
}
const ALL = LIST.builds;
// The build entry holding this session (FP below means "held as an entry of builds.json").
let B = null;
if (!isTop) {
  for (const b of ALL) {
    const ss = heldBy(b);
    if (ss) { B = b; fps = ss; break; }
  }
}
const FP = !isTop && !!B;
if (!isTop && !FP) process.exit(0);
const HOLDS = FP ? B.stateAbs : STATE;
const WORD = FP ? B.word : 'Rust';
if (FP) { PLAN = B.rowsAbs; HANDBACK = B.handbackAbs; LANDINGS = join(B.projectAbs, '.harness', 'landings.jsonl'); }
// Prefixes the Rust top never sees: those of the entries whose rows live in rust-plan/.
const FOREIGN = ALL.filter((b) => b.rowsAbs.toLowerCase() === PLAN.toLowerCase()).map((b) => b.prefix);

// The sessions of an entry while its rows folder exists, when this session is on its LAST Session line (else null).
function heldBy(b) {
  if (!existsSync(b.rowsAbs)) return null;
  let ss = [];
  try { if (existsSync(b.stateAbs)) ss = [...readFileSync(b.stateAbs, 'utf8').matchAll(/^Session\s+([0-9a-f]{8})\b/gim)].map((m) => m[1].toLowerCase()); }
  catch (e) { log({ sess, ev: 'error', why: `${b.name} state file: ` + short(e) }); return null; }
  return ss.length > 0 && sess.toLowerCase().startsWith(ss[ss.length - 1]) ? ss : null;
}

// The list of builds (the same reading as unit-gate.mjs): { builds } when every entry is usable; else { fault, last }.
function listFault(o) {
  if (!o || typeof o !== 'object' || !Array.isArray(o.builds) || !o.builds.length) return 'it has no non-empty "builds" list';
  const need = ['name', 'state', 'prefix', 'rows', 'word', 'handback'];
  for (const [i, b] of o.builds.entries()) {
    const at = `entry ${i + 1}${b && typeof b === 'object' && typeof b.name === 'string' ? ` (${b.name})` : ''}`;
    if (!b || typeof b !== 'object' || Array.isArray(b)) return `${at} is not an object`;
    const bad = need.filter((k) => typeof b[k] !== 'string' || !b[k].trim());
    if (typeof b.project !== 'string') bad.push('project');
    if (!Array.isArray(b.code) || !b.code.length || b.code.some((c) => typeof c !== 'string' || !c.trim())) bad.push('code');
    for (const k of ['skills', 'overrides', 'skills_dir']) if (k in b && (typeof b[k] !== 'string' || !b[k].trim())) bad.push(k);
    if (bad.length) return `${at} lacks ${bad.join(', ')}`;
  }
  return null;
}
function entries(o) {
  return o.builds.map((b) => ({ name: b.name.trim(), prefix: b.prefix.trim().toLowerCase(), word: b.word.trim(), stateAbs: resolve(root, b.state.trim()),
    rowsAbs: resolve(root, b.rows.trim()), projectAbs: b.project.trim() ? resolve(root, b.project.trim()) : root, handbackAbs: resolve(root, b.handback.trim()) }));
}
function buildsList() {
  let text = null, o = null, fault = null;
  try { text = readFileSync(BUILDS, 'utf8').replace(/^\uFEFF/, ''); } catch (e) { fault = `it cannot be read (${short(e)})`; }
  if (!fault) { try { o = JSON.parse(text); } catch (e) { fault = `it is not JSON (${short(e)})`; } }
  if (!fault) fault = listFault(o);
  if (!fault) {
    try { if (!existsSync(LAST_GOOD) || readFileSync(LAST_GOOD, 'utf8') !== text) { mkdirSync(dirname(LAST_GOOD), { recursive: true }); const tmp = `${LAST_GOOD}.${process.pid}.tmp`; writeFileSync(tmp, text); renameSync(tmp, LAST_GOOD); } } catch {}
    return { builds: entries(o) };
  }
  let last = null;
  try { const p = JSON.parse(readFileSync(LAST_GOOD, 'utf8')); if (!listFault(p)) last = entries(p); } catch {}
  log({ sess, ev: 'error', why: 'builds.json: ' + fault + (last ? '' : '; no last usable list: every session counts as held') });
  return { fault, last };
}

function unitKey(u) { return String(u ?? '').trim().toLowerCase(); } // one name, one unit (mb-G0 repair)
function readCount() { try { return Number(JSON.parse(readFileSync(countFile, 'utf8')).n) || 0; } catch { return 0; } }
function writeCount(n) { try { mkdirSync(LOGDIR, { recursive: true }); writeFileSync(countFile, JSON.stringify({ n, t: Date.now() })); } catch {} }

try {
  const r = decide();
  if (!r.ready.length) {
    writeCount(0);
    log({ sess, ev: 'allow', why: r.why, running: r.running, limit: r.limit });
    process.exit(0);
  }
  const prev = j.stop_hook_active === true ? readCount() : 0;
  if (prev >= MAX_BLOCKS) {
    writeCount(0);
    log({ sess, ev: 'gave-up', blocks: prev, ready: r.ready.map((u) => u.unit), running: r.running, limit: r.limit });
    process.exit(0);
  }
  const n = prev + 1;
  writeCount(n);
  const lanes = [...new Set(r.ready.map((u) => u.laneText).filter(Boolean))];
  const reason = `floor (docs/plan/staged/build-kit/merge-note.md section 6, floor-gate): ${r.ready.length} unit${r.ready.length > 1 ? 's' : ''} ready with a free slot: ` +
    `${r.ready.map((u) => u.unit).join(', ')} (helpers running ${r.running} of ${r.limit}${lanes.length ? '; ' + lanes.join('; ') : ''}). ` +
    `Start them, or write "Hold <unit or all>: <reason with a number>" in ${FP ? basename(B.stateAbs) : 'RUST-TOP-STATE.md'}. Block ${n} of ${MAX_BLOCKS} in a row.`;
  log({ sess, ev: 'block', n, ready: r.ready.map((u) => u.unit), running: r.running, limit: r.limit });
  process.stdout.write(JSON.stringify({ decision: 'block', reason }) + '\n');
  process.exit(0);
} catch (e) {
  log({ sess, ev: 'error', why: short(e) });
  process.exit(0);
}

// ---- the decision ---------------------------------------------------------------------------------------------------
function decide() {
  const rows = readRows();
  if (!rows.length) return { ready: [], why: 'no rows', running: null, limit: null };
  const landed = readLanded();
  const done = (u) => landed.has(unitKey(u)) || existsSync(join(HANDBACK, `${u}.md`));
  const started = startedUnits(rows.map((r) => r.unit));
  const holds = readHolds();
  const cand = rows.filter((r) => !done(r.unit) && !started.has(unitKey(r.unit)) && !holds.has(unitKey(r.unit)) && !holds.has('all') &&
    r.needs.every((n) => done(n)));
  if (!cand.length) return { ready: [], why: holds.has('all') ? 'hold all' : 'no unit ready', running: null, limit: null };

  const c = countNow();
  const total = c.running.length + c.pending;
  if (c.bad) return { ready: [], why: 'a WIDTHS.md line does not parse: the count gate refuses every start', running: total, limit: c.limit };
  if (total >= c.limit) return { ready: [], why: 'no free slot', running: total, limit: c.limit, cand: cand.map((r) => r.unit) };
  const laneOf = new Map(rows.map((r) => [r.unit, r.lane]));
  const ready = [];
  for (const r of cand) {
    if (!r.lane) { ready.push({ unit: r.unit }); continue; }
    const re = new RegExp(`(^|[^a-z0-9])${esc(norm(r.lane))}([^a-z0-9]|$)`);
    const ws = c.widths.filter((w) => re.test(w.pattern));
    if (!ws.length) { ready.push({ unit: r.unit }); continue; }
    const width = Math.min(...ws.map((w) => w.n));
    const inLane = c.running.filter((h) => ws.some((w) => glob(w.pattern, norm(h.desc))) ||
      (unitOfDesc(h.desc, laneOf) && norm(laneOf.get(unitOfDesc(h.desc, laneOf))) === norm(r.lane))).length;
    if (inLane < width) ready.push({ unit: r.unit, laneText: `${r.lane} ${inLane} of ${width}` });
  }
  return { ready, why: ready.length ? 'ready' : 'lanes full', running: total, limit: c.limit };
}

function readRows() {
  const out = [];
  for (const f of readdirSync(PLAN)) {
    if (!/\.json$/i.test(f)) continue;
    let o;
    try { o = JSON.parse(readFileSync(join(PLAN, f), 'utf8')); } catch (e) { log({ sess, ev: 'bad-row', file: f, why: short(e) }); continue; }
    if (!o || typeof o !== 'object') continue;
    const unit = String(o.unit || basename(f, '.json')).trim();
    if (!unit) continue;
    if (FP ? !unit.toLowerCase().startsWith(B.prefix) : FOREIGN.some((p) => unit.toLowerCase().startsWith(p))) continue; // the Rust top never sees a build's rows; a build's coordinator sees only its own
    if (FP && o.on_finding === true) continue; // a repair (F9) starts on a finding, never on the floor
    out.push({ unit, needs: Array.isArray(o.needs) ? o.needs.map((n) => String(n).trim()).filter(Boolean) : [],
      lane: typeof o.lane === 'string' && o.lane.trim() ? o.lane.trim() : null });
  }
  return out;
}

// Units whose last landing line says landed (kit-unit's list reads the branch; its line is the record here).
function readLanded() {
  const last = new Map();
  let text = '';
  try { text = readFileSync(LANDINGS, 'utf8'); } catch (e) { if (e.code !== 'ENOENT') throw e; }
  for (const l of text.split('\n')) {
    if (!l.trim()) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (!o || typeof o.unit !== 'string') continue;
    if (o.kind !== undefined && o.kind !== 'land' && o.kind !== 'recheck') continue;
    last.set(unitKey(o.unit), o);
  }
  const out = new Set();
  for (const [u, o] of last) if ((o.exit === 0 || o.exit === 6) && o.undone !== true) out.add(u);
  return out;
}

// The unit a description `<kind>: Rust ... <unit>` names (a whole word after "Rust"), among the known units.
function unitOfDesc(desc, units) {
  const m = new RegExp(`:\\s*${esc(WORD.toLowerCase())}\\s+(.*)$`, 'i').exec(String(desc || ''));
  if (!m) return null;
  const words = m[1].trim().toLowerCase().split(/\s+/);
  for (const u of (units instanceof Map ? [...units.keys()] : units)) if (words.includes(String(u).toLowerCase())) return u;
  return null;
}

function startedUnits(units) {
  const out = new Set();
  const set = new Set(units.map(unitKey));
  // The unit gate's log.
  let text = '';
  try { text = readFileSync(UNIT_LOG, 'utf8'); } catch (e) { if (e.code !== 'ENOENT') throw e; }
  for (const l of text.split('\n')) {
    if (!l.trim()) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (!o || typeof o.unit !== 'string' || !set.has(unitKey(o.unit))) continue;
    const s = o.sess ?? o.session;
    if (typeof s === 'string' && s && !(s.startsWith(sess) || sess.startsWith(s)) &&
      !(FP && fps.some((f) => s.toLowerCase().startsWith(f) || f.startsWith(s.toLowerCase())))) continue;
    if (/deny|refus|block/i.test(String(o.ev ?? o.decision ?? ''))) continue;
    out.add(unitKey(o.unit));
  }
  // The app's meta files of this session's helpers, running or finished.
  const d = sessionDir(j);
  let names = [];
  if (d) { try { names = readdirSync(d); } catch (e) { if (e.code !== 'ENOENT') throw e; } }
  for (const n of names) {
    if (!/^agent-[A-Za-z0-9_-]{1,80}\.meta\.json$/.test(n)) continue;
    let m; try { m = JSON.parse(readFileSync(join(d, n), 'utf8')); } catch { continue; }
    const u = unitOfDesc(m && m.description, units);
    if (u) out.add(unitKey(u));
  }
  return out;
}

// As count-gate.mjs finds the folder of this session's helpers.
function sessionDir(x) {
  const tp = typeof x.transcript_path === 'string' ? x.transcript_path.trim() : '';
  if (!tp || !/\.jsonl$/i.test(tp)) return null;
  if (/[\\/]subagents[\\/][^\\/]+\.jsonl$/i.test(tp)) return dirname(tp);
  return join(dirname(tp), basename(tp).replace(/\.jsonl$/i, ''), 'subagents');
}

function readHolds() {
  const out = new Set();
  let text = '';
  try { text = readFileSync(HOLDS, 'utf8'); } catch { return out; }
  for (const s of text.split(/\r?\n/)) {
    const m = /^\s*(?:[-*]\s+)?Hold\s+([^:]+):\s*(.*)$/.exec(s);
    if (!m || !/\d/.test(m[2])) continue;
    for (const u of m[1].split(/[,\s]+/)) if (u.trim()) out.add(unitKey(u));
  }
  return out;
}

// The count gate's own count: its --status output.
// The session's folder of helpers is made by the app at its first helper: before that nothing runs, and the count gate
// is pointed at an empty folder of this hook's own so it still prints the width declarations.
function countNow() {
  const status = (arg) => spawnSync(process.execPath, [COUNT_GATE, '--status', arg], { encoding: 'utf8', timeout: 15000, env: process.env });
  const d = sessionDir(j);
  let r;
  if (d && existsSync(d)) {
    r = status(sess); // by id: the count gate then also counts this session's admitted starts not shown yet
    if (r.status !== 0) r = status(dirname(d));
  } else {
    const empty = join(LOGDIR, 'empty');
    mkdirSync(join(empty, 'subagents'), { recursive: true });
    r = status(empty);
  }
  if (r.status !== 0) throw new Error(`count gate --status exited ${r.status}: ${short(r.stderr || r.error)}`);
  const ls = String(r.stdout).split(/\r?\n/);
  const head = /: (\d+) helpers running, (\d+) pending, .*; limit (\d+)/.exec(ls[0] || '');
  if (!head) throw new Error('count gate --status: unreadable first line: ' + (ls[0] || '').slice(0, 100));
  const running = [], widths = [];
  let bad = false;
  for (const l of ls.slice(1)) {
    let m;
    if ((m = /^  (?!pending )(\S+) depth \S+ silent \S+ min: (.*)$/.exec(l))) running.push({ id: m[1], desc: m[2] });
    else if ((m = /^  width "(.*)" (\d+) \(WIDTHS\.md line \d+\)$/.exec(l))) widths.push({ pattern: m[1], n: Number(m[2]) });
    else if (/^  BAD /.test(l)) bad = true;
  }
  if (running.length !== Number(head[1])) throw new Error(`count gate --status: ${head[1]} running but ${running.length} lines`);
  return { running, pending: Number(head[2]), limit: Number(head[3]), widths, bad };
}

function esc(s) { return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'); }
// count-gate.mjs's wildcard match: * and ?, whole string.
function glob(p, s) {
  let i = 0, k = 0, star = -1, mark = 0;
  while (k < s.length) {
    if (i < p.length && (p[i] === '?' || p[i] === s[k])) { i++; k++; }
    else if (i < p.length && p[i] === '*') { star = i++; mark = k; }
    else if (star >= 0) { i = star + 1; k = ++mark; }
    else return false;
  }
  while (i < p.length && p[i] === '*') i++;
  return i === p.length;
}

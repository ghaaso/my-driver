// Self-tests of handover-feed.mjs, version 2 (2026-12-05). Version 2 adds the section "the armed-write key" (third identity key,
// source startup only: the last recorded hand-over write is not yet fed, is less than 30 minutes old, and the input's cwd is the
// project root; matched_by "armed-write"; checks 1-5 then run unchanged). The 75 cases of version 1 are unchanged.
// Version 1 was written for the repair round after the blind check docs/harness/reviews/handover-check.md.
// The hook-under-test technique (inventory line 98): feed JSON to the hook on stdin, check the exit code, stdout, stderr and the logs.
// Version 1 changes asserted here: the feed acts on source clear OR startup (resume, compact, fork, no source: silent skip);
// every SessionStart log line carries input_keys (sorted key names, never values); startup: a stranger is a silent skip, a
// matched session is fed or loud, "already fed" is a silent logged skip; on a clear, a session that cannot be identified (no file,
// no title on either side) is LOUD (blind check B1), only a title present on both sides and different gives the quiet notice;
// unreadable input gives a systemMessage and one stderr line and no hookSpecificOutput.
// Run: node .claude/hooks/handover-feed.test.mjs [hook file in this folder, default handover-feed.mjs]
// Needs nothing outside this folder: the hook is copied into a temporary folder shaped as a project
// (<tmp>/cN/.claude/hooks/), so the hook's own root, its .harness file and its logs are all there and the real
// project is never touched. Node standard library only.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, realpathSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, existsSync, rmSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const SRC = resolve(here, process.argv[2] || 'handover-feed.mjs');
const T = realpathSync(mkdtempSync(join(tmpdir(), 'handover-feed-'))) /* real path: macOS tmpdir is a symlink */;
let n = 0, pass = 0, fail = 0;

function fresh() {
  const C = join(T, 'c' + (++n));
  mkdirSync(join(C, '.claude', 'hooks'), { recursive: true });
  mkdirSync(join(C, '.harness'), { recursive: true });
  copyFileSync(SRC, join(C, '.claude', 'hooks', 'handover-feed.mjs'));
  return { C, hook: join(C, '.claude', 'hooks', 'handover-feed.mjs'), HO: join(C, '.harness', 'ORCHESTRATOR-STATE.md'), logs: join(C, '.claude', 'logs') };
}
function run(c, input) {
  const r = spawnSync(process.execPath, [c.hook], { input: typeof input === 'string' ? input : JSON.stringify(input), encoding: 'utf8' });
  let json = null;
  try { json = JSON.parse(r.stdout); } catch {}
  return { code: r.status, out: r.stdout || '', err: r.stderr || '', json };
}
const jsonl = (c, name) => {
  try { return readFileSync(join(c.logs, name), 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)); } catch { return []; }
};
const sha = (s) => createHash('sha256').update(s).digest('hex');
function check(name, cond, detail = '') {
  cond ? pass++ : fail++;
  console.log(`${cond ? 'ok  ' : 'FAIL'} ${name}${cond ? '' : `  (${String(detail).slice(0, 300)})`}`);
}

const TITLE = 'orchestrator: My Driver';
const ORCH = 'aaaaaaaa-1111-4000-8000-000000000001';
const OTHER = 'bbbbbbbb-2222-4000-8000-000000000002';
const doc = (title = TITLE, filler = 0) =>
  `# Orchestrator hand-over\nOrchestrator title: ${title}\nSession aaaaaaaa, kind orchestrate\nCap 77 M tokens\nLast meter reading: 12 percent\n${'x'.repeat(filler)}\nNext step: start session 10\nDONE 2026-12-05 10:00\n`;
// Pad a hand-over to an exact length (the DONE line stays last).
function docOfLength(len) {
  const base = doc(TITLE, 0);
  const pad = len - base.length;
  return doc(TITLE, pad); // 'x' * pad plus the newline already in the template
}
const start = (o = {}) => ({ hook_event_name: 'SessionStart', session_id: ORCH, session_title: TITLE, source: 'clear', cwd: 'C:/x', ...o });
const post = (c, tool, path, o = {}) => ({ hook_event_name: 'PostToolUse', tool_name: tool, tool_input: { file_path: path }, session_id: ORCH, session_title: TITLE, cwd: c.C, ...o });
// Write the hand-over and let the hook's own recorder record it, as the app does after a Write.
function writeHandover(c, text, o = {}) {
  writeFileSync(c.HO, text);
  const r = run(c, post(c, 'Write', c.HO, o));
  if (r.code !== 0) throw new Error('recorder failed: ' + r.err);
  return r;
}
const NOFILE = (r) => !r.out.includes('Session aaaaaaaa') && !r.out.includes('Cap 77 M');

function expectFed(name, r, c, text) {
  const ctx = r.json && r.json.hookSpecificOutput && r.json.hookSpecificOutput.additionalContext;
  const last = jsonl(c, 'handover-feed.jsonl').at(-1) || {};
  const s = sha(text);
  const first = ctx ? ctx.split('\n')[0] : '';
  check(name, r.code === 0 && r.err === '' && typeof ctx === 'string' && ctx.endsWith(text)
    && r.json.hookSpecificOutput.hookEventName === 'SessionStart'
    && first.includes(c.HO) && first.includes(s) && /\d{4}-\d{2}-\d{2}T/.test(first)
    && last.decision === 'fed' && last.sha256 === s && !('systemMessage' in r.json && /NOT LOADED/.test(r.json.systemMessage)),
  `exit ${r.code}; err ${r.err}; first line ${first}; last log ${JSON.stringify(last)}`);
}
function expectLoud(name, r, c, re) {
  const ctx = r.json && r.json.hookSpecificOutput && r.json.hookSpecificOutput.additionalContext;
  const lines = r.err.split('\n').filter(Boolean);
  check(name, r.code === 0 && r.json && /^HAND-OVER NOT LOADED: /.test(r.json.systemMessage) && re.test(r.json.systemMessage)
    && typeof ctx === 'string' && ctx.startsWith(r.json.systemMessage) && ctx.endsWith("Do not continue the orchestrator's work; tell the user and wait for them.")
    && NOFILE(r) && lines.length === 1 && lines[0].startsWith('HAND-OVER NOT LOADED: ')
    && (jsonl(c, 'handover-feed.jsonl').at(-1) || { decision: 'not-loaded' }).decision === 'not-loaded',
  `exit ${r.code}; out ${r.out.slice(0, 200)}; err ${r.err}`);
}
// Silent: exit 0, empty stdout and stderr, nothing fed, exactly `lines` lines in the feed log and the last one a skip.
function expectSilent(name, r, c, lines = 1) {
  const log = jsonl(c, 'handover-feed.jsonl');
  check(name, r.code === 0 && r.out === '' && r.err === '' && !log.some((l) => l.decision === 'fed' || l.decision === 'not-loaded') && log.length === lines && log.at(-1) && log.at(-1).decision === 'skip',
    `exit ${r.code}; out ${r.out}; err ${r.err}; log ${JSON.stringify(log)}`);
}

// ================================================================== a correct feed
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('correct feed (title key and id key match)', run(c, start()), c, t);
  const last = jsonl(c, 'handover-feed.jsonl').at(-1);
  check('  the feed is logged with time, session_id, session_title, source, decision, reason',
    last.time && last.session_id === ORCH && last.session_title === TITLE && last.source === 'clear' && last.decision === 'fed' && last.reason, JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('feed by the title key alone (session_id differs from the last writer)', run(c, start({ session_id: OTHER })), c, t);
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('feed by the id key alone (no session_title in the input)', run(c, start({ session_title: undefined })), c, t);
}
{
  const c = fresh(); const t = doc('some other title'); writeHandover(c, t);
  expectFed('feed by the id key alone (session_title differs from the file title)', run(c, start({ session_title: 'renamed' })), c, t);
}
{
  const c = fresh(); const t = docOfLength(6500); writeHandover(c, t);
  const r = run(c, start());
  expectFed('feed of 6,500 characters passes', r, c, t);
  const last = jsonl(c, 'handover-feed.jsonl').at(-1);
  check('  over 6,000 characters: a warning in the record and in systemMessage', t.length === 6500 && /6500/.test(last.warn || '') && /warning/.test(r.json.systemMessage), JSON.stringify(last));
}
{
  const c = fresh(); const t = docOfLength(6000); writeHandover(c, t);
  const last = (run(c, start()), jsonl(c, 'handover-feed.jsonl').at(-1));
  check('feed of exactly 6,000 characters: no warning', t.length === 6000 && last.decision === 'fed' && !last.warn, JSON.stringify(last));
}
{
  const c = fresh(); const t = docOfLength(9000); writeHandover(c, t);
  expectFed('feed of exactly 9,000 characters passes', run(c, start()), c, t);
}
{
  const c = fresh(); const t = doc().replace(/\n/g, '\r\n'); writeHandover(c, t);
  expectFed('feed of a CRLF file (title and DONE line found)', run(c, start()), c, t);
}

// ================================================================== each failure: no file content, loud
{
  const c = fresh(); // a recorded writer exists (id key) but the file is gone
  const t = doc(); writeHandover(c, t); rmSync(c.HO);
  expectLoud('failure: file missing', run(c, start()), c, /does not exist/);
}
{
  const c = fresh(); writeHandover(c, '');
  expectLoud('failure: file empty', run(c, start()), c, /empty/);
}
{
  const c = fresh(); writeHandover(c, '  \n\n \n');
  expectLoud('failure: file only whitespace', run(c, start()), c, /empty/);
}
{
  const c = fresh(); writeHandover(c, doc().replace(/DONE .*\n$/, 'Next: later\n'));
  expectLoud('failure: no DONE line last', run(c, start()), c, /DONE/);
}
{
  const c = fresh(); writeHandover(c, doc().replace(/DONE .*\n$/, 'DONE\n'));
  expectLoud('failure: DONE line without a time', run(c, start()), c, /DONE/);
}
{
  const c = fresh(); writeHandover(c, doc() + 'trailing line after DONE\n');
  expectLoud('failure: DONE is not the last line', run(c, start()), c, /DONE/);
}
{
  const c = fresh(); writeHandover(c, doc()); writeFileSync(c.HO, doc() + '\n'.repeat(0) + ''); writeFileSync(c.HO, doc().replace('12 percent', '13 percent'));
  expectLoud('failure: hash mismatch (file changed after the recorded write)', run(c, start()), c, /does not match the last recorded write/);
}
{
  const c = fresh(); writeFileSync(c.HO, doc()); // never recorded
  expectLoud('failure: no recorded write at all (title key identifies the session)', run(c, start({ session_id: OTHER })), c, /no hand-over write is recorded/);
}
{
  const c = fresh(); writeHandover(c, doc());
  const t2 = doc().replace('12 percent', '30 percent'); // an older write was recorded; the file now holds newer, unrecorded text
  writeFileSync(c.HO, t2);
  expectLoud('failure: file newer than the last recorded write', run(c, start()), c, /does not match the last recorded write/);
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('already fed: the first /clear feeds', run(c, start()), c, t);
  expectLoud('already fed: a second /clear with no new write fails', run(c, start()), c, /already fed/);
  const t2 = doc().replace('12 percent', '14 percent'); writeHandover(c, t2);
  expectFed('  after a new recorded write the next /clear feeds again', run(c, start()), c, t2);
  writeHandover(c, t2); // the same bytes written again is a new recorded write
  expectFed('  the same text written again is a new recorded write and feeds', run(c, start()), c, t2);
  expectLoud('  and then a /clear with no new write fails again', run(c, start()), c, /already fed/);
}
{
  const c = fresh(); writeHandover(c, docOfLength(9001));
  expectLoud('failure: over 9,000 characters', run(c, start()), c, /9001 characters/);
}
{
  const c = fresh(); writeHandover(c, doc()); // the feed log exists but cannot be read (a directory in its place)
  mkdirSync(join(c.logs, 'handover-feed.jsonl'), { recursive: true });
  expectLoud('failure: the feed log is unreadable', run(c, start()), c, /internal error|EISDIR|decision log/);
}
{
  const c = fresh(); writeHandover(c, doc()); // the writes log is unreadable
  rmSync(join(c.logs, 'handover-writes.jsonl')); mkdirSync(join(c.logs, 'handover-writes.jsonl'));
  expectLoud('failure: the writes log is unreadable', run(c, start()), c, /internal error/);
}
{
  const c = fresh(); writeHandover(c, doc()); // a broken line in the writes log
  writeFileSync(join(c.logs, 'handover-writes.jsonl'), '{"time":"x"\n');
  expectLoud('failure: the writes log has a line that is not JSON', run(c, start()), c, /not JSON/);
}
{
  const c = fresh(); writeHandover(c, doc());
  writeFileSync(join(c.logs, 'handover-feed.jsonl'), 'garbage\n');
  expectLoud('failure: the feed log has a line that is not JSON', run(c, start()), c, /not JSON/);
}
// Unreadable input: the event is unknown, so a systemMessage and one stderr line, and no hookSpecificOutput at all.
function expectUnreadable(name, r) {
  const lines = r.err.split('\n').filter(Boolean);
  check(name, r.code === 0 && r.json && /^HAND-OVER NOT LOADED: hook input unreadable/.test(r.json.systemMessage)
    && lines.length === 1 && /^HAND-OVER NOT LOADED: hook input unreadable/.test(lines[0]) && lines[0] === r.json.systemMessage
    && !('hookSpecificOutput' in r.json), JSON.stringify([r.code, r.out, r.err]));
}
{
  const c = fresh(); expectUnreadable('failure: unreadable input is loud (systemMessage and one stderr line), no hookSpecificOutput', run(c, 'this is not json'));
}
{
  const c = fresh(); expectUnreadable('failure: empty input is loud (systemMessage and one stderr line), no hookSpecificOutput', run(c, ''));
}

// ================================================================== not the orchestrator: nothing fed
for (const source of ['resume', 'compact', 'fork']) {
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, start({ source }));
  expectSilent(`source ${source}: nothing fed, no message, one skip line (title and id would match)`, r, c);
  const last = jsonl(c, 'handover-feed.jsonl').at(-1) || {};
  check(`  source ${source}: the skip line names the source`, last.source === source && /not clear or startup/.test(last.reason || ''), JSON.stringify(last));
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('source missing: nothing fed, one skip line', run(c, start({ source: undefined })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('subagent input (agent_id): nothing fed even with source clear and matching keys', run(c, start({ agent_id: 'agent-abc123' })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('subagent input (agent_type): nothing fed', run(c, start({ agent_type: 'Explore' })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('subagent input (agent_id) with source startup: silent, nothing fed', run(c, start({ source: 'startup', agent_id: 'agent-abc123' })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('subagent input (agent_type) with source startup: silent, nothing fed', run(c, start({ source: 'startup', agent_type: 'Explore' })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, start({ session_id: OTHER, session_title: 'build: something else' }));
  const last = jsonl(c, 'handover-feed.jsonl').at(-1);
  check('title and id both mismatch: nothing fed, one short systemMessage, skip logged',
    r.code === 0 && r.json && r.json.systemMessage === 'hand-over not loaded here: this session is not the orchestrator'
    && !r.json.hookSpecificOutput && NOFILE(r) && last.decision === 'skip' && /neither key matches/.test(last.reason), JSON.stringify([r.out, last]));
}
// Blind check B1 (source clear): when no key can be checked the failure is LOUD, never the bare notice.
{
  const c = fresh(); // nothing recorded, no file, the input has a title
  expectLoud('B1: no file and no record (input has a title): loud, not the notice', run(c, start({ session_id: OTHER, session_title: 'x' })), c, /(?=.*does not exist)(?=.*no hand-over write is recorded)/);
}
{
  const c = fresh(); writeHandover(c, doc()); // file has a title line, the input has no session_title, the id differs
  expectLoud('B1: no session_title in the input and a different id: loud', run(c, start({ session_id: OTHER, session_title: undefined })), c, /no session_title/);
}
{
  const c = fresh(); writeHandover(c, doc().replace(/^Orchestrator title:.*\n/m, '')); // no title line in the file, the input has a title, the id differs
  expectLoud('B1: the file has no "Orchestrator title:" line, the input has a title, a different id: loud', run(c, start({ session_id: OTHER, session_title: 'x' })), c, /no "Orchestrator title:" line/);
}
{
  const c = fresh(); writeHandover(c, doc()); // a title on both sides that differs, a different id: the quiet notice
  const r = run(c, start({ session_id: OTHER, session_title: 'build: another' }));
  const log = jsonl(c, 'handover-feed.jsonl');
  check('a clear whose title is present in input and file and differs, with a different id: the quiet notice, one skip line',
    r.code === 0 && r.err === '' && r.json && r.json.systemMessage === 'hand-over not loaded here: this session is not the orchestrator'
    && !('hookSpecificOutput' in r.json) && NOFILE(r) && log.length === 1 && log[0].decision === 'skip', JSON.stringify([r.out, r.err, log]));
}
{
  const c = fresh(); writeHandover(c, doc(TITLE), { session_id: OTHER, session_title: 'someone else' });
  const r = run(c, start({ session_id: ORCH, session_title: 'unrelated' }));
  const log = jsonl(c, 'handover-feed.jsonl');
  check('a helper session that is neither writer nor titled: nothing fed, the quiet notice, one skip line',
    r.code === 0 && r.err === '' && r.json && r.json.systemMessage === 'hand-over not loaded here: this session is not the orchestrator'
    && !('hookSpecificOutput' in r.json) && NOFILE(r) && log.length === 1 && log[0].decision === 'skip', JSON.stringify([r.out, r.err, log]));
}
{
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, { ...start(), hook_event_name: 'PreToolUse' });
  check('another event name: ignored, nothing fed', r.code === 0 && r.out === '' && jsonl(c, 'handover-feed.jsonl').at(-1).decision === 'ignored', JSON.stringify([r.out, r.err]));
}

// ================================================================== source startup (every helper session starts this way)
const startup = (o = {}) => start({ source: 'startup', ...o });
{
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, startup({ session_id: OTHER, session_title: 'build: some helper' }));
  const last = jsonl(c, 'handover-feed.jsonl').at(-1) || {};
  expectSilent('startup: a stranger (no key matches): silent, nothing fed', r, c);
  check('  startup stranger: the skip line says neither key matches', last.source === 'startup' && /neither key matches/.test(last.reason || ''), JSON.stringify(last));
}
{
  const c = fresh(); // no hand-over file, no records
  expectSilent('startup: no hand-over file and no records: silent skip', run(c, startup()), c);
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  const r = run(c, startup({ session_id: OTHER }));
  expectFed('startup: the orchestrator by the title key is fed', r, c, t);
  const last = jsonl(c, 'handover-feed.jsonl').at(-1);
  check('  startup feed by title: logged with source startup and matched_by title', last.source === 'startup' && last.matched_by === 'title', JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  const r = run(c, startup({ session_title: undefined }));
  expectFed('startup: the orchestrator by the id key is fed', r, c, t);
  const last = jsonl(c, 'handover-feed.jsonl').at(-1);
  check('  startup feed by id: logged with source startup and matched_by id', last.source === 'startup' && last.matched_by === 'id', JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('startup: the first startup feeds', run(c, startup()), c, t);
  const r = run(c, startup());
  const log = jsonl(c, 'handover-feed.jsonl');
  check('startup: a second startup with the same hand-over is a silent logged skip (already fed), not loud',
    r.code === 0 && r.out === '' && r.err === '' && log.length === 2 && log[1].decision === 'skip' && /already fed/.test(log[1].reason || '')
    && log.filter((l) => l.decision === 'fed').length === 1, JSON.stringify([r, log]));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('startup then clear: the startup feeds', run(c, startup()), c, t);
  expectLoud('startup then clear: a clear after a startup feed with no new write is still loud (already fed)', run(c, start()), c, /already fed/);
}
{
  const c = fresh(); writeHandover(c, doc().replace(/DONE .*\n$/, 'Next: later\n'));
  expectLoud('startup: matched but a check fails (no DONE line): loud', run(c, startup()), c, /DONE/);
}
{
  const c = fresh(); writeHandover(c, doc()); // matched, and the feed log cannot be read (a directory in its place)
  mkdirSync(join(c.logs, 'handover-feed.jsonl'), { recursive: true });
  expectLoud('startup: matched and the feed log is unreadable: loud with the context line', run(c, startup()), c, /internal error|EISDIR|decision log/);
}
{
  const c = fresh(); writeHandover(c, doc()); // a stranger, and the writes log is unreadable: an internal error before any key matched
  rmSync(join(c.logs, 'handover-writes.jsonl')); mkdirSync(join(c.logs, 'handover-writes.jsonl'));
  const r = run(c, startup({ session_id: OTHER, session_title: 'build: some helper' }));
  const lines = r.err.split('\n').filter(Boolean);
  check('startup: a stranger with an unreadable writes log: exit 0, one stderr line, systemMessage only, no hookSpecificOutput',
    r.code === 0 && r.json && /^HAND-OVER NOT LOADED: /.test(r.json.systemMessage) && lines.length === 1 && lines[0].startsWith('HAND-OVER NOT LOADED: ')
    && !('hookSpecificOutput' in r.json) && NOFILE(r), JSON.stringify([r.code, r.out, r.err]));
}

// ================================================================== version 2: the armed-write key (source startup only)
// The app's real input after a desktop /clear: source startup, a NEW session id, no session_title, cwd = the project root.
const armedStart = (c, o = {}) => startup({ session_id: OTHER, session_title: undefined, cwd: c.C, ...o });
// An old write: write the hand-over file, then replace the writes log by one line whose time is `minutes` before now
// (the hook has no clock input, so the age is made real by dating the record).
function writeOld(c, text, minutes) {
  writeFileSync(c.HO, text);
  mkdirSync(c.logs, { recursive: true });
  writeFileSync(join(c.logs, 'handover-writes.jsonl'),
    JSON.stringify({ time: new Date(Date.now() - minutes * 60000).toISOString(), session_id: ORCH, session_title: null, sha256: sha(text), bytes: Buffer.byteLength(text) }) + '\n');
}
const lastFeed = (c) => jsonl(c, 'handover-feed.jsonl').at(-1) || {};
{
  const c = fresh(); const t = doc(); writeHandover(c, t, { session_id: ORCH });
  expectFed('armed: a fresh write, a new session id, no title, cwd = root: fed', run(c, armedStart(c)), c, t);
  const last = lastFeed(c);
  check('  armed feed: logged with matched_by armed-write, source startup and a small armed_age_s',
    last.matched_by === 'armed-write' && last.source === 'startup' && typeof last.armed_age_s === 'number' && last.armed_age_s >= 0 && last.armed_age_s < 60, JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeOld(c, t, 29);
  expectFed('armed: a 29-minute-old write is still armed: fed', run(c, armedStart(c)), c, t);
  const last = lastFeed(c);
  check('  29-minute-old feed: matched_by armed-write and armed_age_s about 29 minutes', last.matched_by === 'armed-write' && last.armed_age_s >= 29 * 60 - 5 && last.armed_age_s < 30 * 60, JSON.stringify(last));
}
{
  const c = fresh(); writeOld(c, doc(), 31);
  expectSilent('armed: a 31-minute-old write is not armed: silent skip, nothing fed', run(c, armedStart(c)), c);
  const last = lastFeed(c);
  check('  31-minute-old skip: the reason says older than 30 minutes', last.source === 'startup' && /older than 30 minutes/.test(last.reason || '') && !last.matched_by, JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('armed, already fed: the first startup feeds (armed-write)', run(c, armedStart(c)), c, t);
  const r = run(c, armedStart(c, { session_id: 'cccccccc-3333-4000-8000-000000000003' }));
  const log = jsonl(c, 'handover-feed.jsonl'); // expectSilent cannot be used here: the first startup's fed line is in the log
  check('armed, already fed: a second armed-looking startup (new session id, same cwd) is a silent skip, reason already fed, one fed line only',
    r.code === 0 && r.out === '' && r.err === '' && log.length === 2 && log[1].decision === 'skip' && /already fed/.test(log[1].reason || '')
    && !log[1].matched_by && log.filter((l) => l.decision === 'fed').length === 1, JSON.stringify([r, log]));
}
{
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, armedStart(c, { cwd: 'C:/elsewhere' }));
  expectSilent('not armed: cwd is a different folder: silent skip, nothing fed', r, c);
  check('  different cwd: the reason says the cwd is not the project root', /cwd is not the project root/.test(lastFeed(c).reason || ''), JSON.stringify(lastFeed(c)));
}
{
  const c = fresh(); writeHandover(c, doc());
  const r = run(c, armedStart(c, { cwd: undefined }));
  expectSilent('not armed: the input has no cwd: silent skip, nothing fed', r, c);
  check('  no cwd: the reason says the cwd is not the project root', /cwd is not the project root/.test(lastFeed(c).reason || ''), JSON.stringify(lastFeed(c)));
}
{
  const c = fresh(); writeHandover(c, doc().replace(/DONE .*\n$/, 'Next: later\n'));
  expectLoud('armed but the hand-over has no DONE line: loud', run(c, armedStart(c)), c, /DONE/);
}
{
  const c = fresh(); writeHandover(c, doc()); writeFileSync(c.HO, doc().replace('12 percent', '13 percent'));
  expectLoud('armed but the file changed after the recorded write (hash mismatch): loud', run(c, armedStart(c)), c, /does not match the last recorded write/);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('armed write but a subagent input (agent_id): silent skip, nothing fed', run(c, armedStart(c, { agent_id: 'agent-abc123' })), c);
}
{
  const c = fresh(); writeHandover(c, doc());
  expectSilent('armed write but a subagent input (agent_type): silent skip, nothing fed', run(c, armedStart(c, { agent_type: 'Explore' })), c);
}
{
  const c = fresh(); writeFileSync(c.HO, doc()); // the file exists but no write was ever recorded
  const r = run(c, armedStart(c));
  expectSilent('not armed: no recorded write at all, cwd = root: silent skip, nothing fed', r, c);
  check('  no recorded write: the reason says no hand-over write is recorded', /no hand-over write is recorded/.test(lastFeed(c).reason || ''), JSON.stringify(lastFeed(c)));
}
{
  const c = fresh(); writeHandover(c, doc());
  expectLoud('source clear with an armed-looking input does not use the armed key: the loud B1 failure, not a feed',
    run(c, start({ session_id: OTHER, session_title: undefined, cwd: c.C })), c, /cannot be matched/);
  check('  clear: nothing fed', !jsonl(c, 'handover-feed.jsonl').some((l) => l.decision === 'fed'));
}
for (const source of ['resume', 'compact', 'fork']) {
  const c = fresh(); writeHandover(c, doc());
  expectSilent(`armed write but source ${source}: silent skip, nothing fed`, run(c, armedStart(c, { source })), c);
  check(`  source ${source}: the skip line names the source and has no matched_by`, /not clear or startup/.test(lastFeed(c).reason || '') && !lastFeed(c).matched_by, JSON.stringify(lastFeed(c)));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t); // the input would also be armed (fresh write, cwd = root), the title key still wins
  expectFed('armed key not used when the title matches: fed', run(c, startup({ session_id: OTHER, cwd: c.C })), c, t);
  const last = lastFeed(c);
  check('  title wins: matched_by title and no armed_age_s', last.matched_by === 'title' && !('armed_age_s' in last), JSON.stringify(last));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  expectFed('armed key not used when the id matches the last writer: fed', run(c, startup({ session_id: ORCH, session_title: undefined, cwd: c.C })), c, t);
  const last = lastFeed(c);
  check('  id wins: matched_by id and no armed_age_s', last.matched_by === 'id' && !('armed_age_s' in last), JSON.stringify(last));
}

// ================================================================== input_keys in every SessionStart decision line
{
  const c = fresh(); const t = doc(); writeHandover(c, t);
  const inSkip = start({ source: 'resume', transcript_path: 'C:/secret/transcript-xyz.jsonl' });
  run(c, inSkip);
  const skipLine = jsonl(c, 'handover-feed.jsonl').at(-1) || {};
  const inFed = start({ transcript_path: 'C:/secret/transcript-xyz.jsonl' });
  run(c, inFed);
  const fedLine = jsonl(c, 'handover-feed.jsonl').at(-1) || {};
  const noValues = (keys, input) => {
    const s = JSON.stringify(keys);
    return [TITLE, ORCH, input.cwd, input.transcript_path, 'transcript-xyz'].every((v) => !s.includes(v));
  };
  check('input_keys: a skip line carries the sorted key names of the input',
    skipLine.decision === 'skip' && JSON.stringify(skipLine.input_keys) === JSON.stringify(Object.keys(inSkip).sort()), JSON.stringify(skipLine));
  check('input_keys: a fed line carries the sorted key names of the input',
    fedLine.decision === 'fed' && JSON.stringify(fedLine.input_keys) === JSON.stringify(Object.keys(inFed).sort()), JSON.stringify(fedLine));
  check('input_keys: never a value (no title, session id, cwd or path in the serialized input_keys, skip or fed)',
    Array.isArray(skipLine.input_keys) && Array.isArray(fedLine.input_keys) && noValues(skipLine.input_keys, inSkip) && noValues(fedLine.input_keys, inFed), JSON.stringify([skipLine.input_keys, fedLine.input_keys]));
}

// ================================================================== the recorder
{
  const c = fresh(); const t = doc(); writeFileSync(c.HO, t);
  const r = run(c, post(c, 'Write', c.HO));
  const w = jsonl(c, 'handover-writes.jsonl');
  check('recorder: a Write of the hand-over path is recorded {time, session_id, session_title, sha256, bytes}',
    r.code === 0 && r.out === '' && r.err === '' && w.length === 1 && w[0].session_id === ORCH && w[0].session_title === TITLE && w[0].sha256 === sha(t)
    && w[0].bytes === Buffer.byteLength(t) && /^\d{4}-\d{2}-\d{2}T/.test(w[0].time) && Object.keys(w[0]).length === 5, JSON.stringify([r, w]));
}
{
  const c = fresh(); writeFileSync(c.HO, doc());
  const r = run(c, post(c, 'Edit', c.HO));
  check('recorder: an Edit of the hand-over path is recorded', r.code === 0 && jsonl(c, 'handover-writes.jsonl').length === 1);
}
{
  const c = fresh(); writeFileSync(c.HO, doc());
  const r = run(c, post(c, 'Write', '.harness/ORCHESTRATOR-STATE.md'));
  check('recorder: a relative path is resolved against cwd and recorded', r.code === 0 && jsonl(c, 'handover-writes.jsonl').length === 1, JSON.stringify(r));
}
if (process.platform === 'win32') {
  const c = fresh(); writeFileSync(c.HO, doc());
  const alt = c.HO.replace(/\\/g, '/').replace('ORCHESTRATOR-STATE', 'orchestrator-state');
  const r = run(c, post(c, 'Write', alt));
  check('recorder: forward slashes and different letter case are the same path on Windows', r.code === 0 && jsonl(c, 'handover-writes.jsonl').length === 1, JSON.stringify(r));
}
{
  const c = fresh(); writeFileSync(c.HO, doc());
  const other = join(c.C, 'docs', 'notes.md'); mkdirSync(dirname(other), { recursive: true }); writeFileSync(other, 'x');
  const rs = [run(c, post(c, 'Write', other)), run(c, post(c, 'Edit', join(c.C, '.harness', 'OTHER-STATE.md'))), run(c, post(c, 'Write', c.HO + '.bak')), run(c, post(c, 'Write', join(c.C, 'ORCHESTRATOR-STATE.md')))];
  check('recorder: every other path is ignored, nothing written, exit 0, no output', rs.every((r) => r.code === 0 && r.out === '' && r.err === '') && !existsSync(join(c.logs, 'handover-writes.jsonl')) && !existsSync(join(c.logs, 'handover-feed.jsonl')), JSON.stringify(rs));
}
{
  const c = fresh(); writeFileSync(c.HO, doc());
  const rs = ['Read', 'Bash', 'NotebookEdit'].map((tool) => run(c, post(c, tool, c.HO)));
  check('recorder: other tools on the hand-over path are ignored', rs.every((r) => r.code === 0 && r.out === '') && !existsSync(join(c.logs, 'handover-writes.jsonl')));
}
{
  const c = fresh(); // the path matches but the file cannot be read: reported on stderr, nothing blocked
  const r = run(c, post(c, 'Write', c.HO));
  check('recorder: a failed record is reported on stderr and still exits 0', r.code === 0 && /could not record/.test(r.err) && !existsSync(join(c.logs, 'handover-writes.jsonl')), JSON.stringify(r));
}
{
  const c = fresh(); writeFileSync(c.HO, doc()); mkdirSync(join(c.logs, 'handover-writes.jsonl'), { recursive: true });
  const r = run(c, post(c, 'Write', c.HO));
  check('recorder: an unwritable writes log is reported and still exits 0 (the next feed then fails loudly)', r.code === 0 && /could not record/.test(r.err), JSON.stringify(r));
}
{
  const c = fresh(); const t = doc(); writeHandover(c, t, { session_id: OTHER, session_title: undefined });
  const w = jsonl(c, 'handover-writes.jsonl')[0];
  check('recorder: a missing session_title is recorded as null', w.session_title === null && w.session_id === OTHER, JSON.stringify(w));
}

console.log(`\n${pass} passed, ${fail} failed`);
rmSync(T, { recursive: true, force: true });
process.exit(fail ? 1 : 0);

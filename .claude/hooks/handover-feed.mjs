// Version 2 (2026-12-05): a third identity key, "armed-write", on source startup only (see the comment in feed()).
// Handover feed (version 1, 2026-12-05, repair round after the blind check docs/harness/reviews/handover-check.md).
// One script, registered twice (docs/harness/HANDOVER-FEED.md has the design):
//   PostToolUse  matcher Write|Edit : recorder. When the written path is .harness/ORCHESTRATOR-STATE.md it appends
//                                     {time, session_id, session_title, sha256, bytes} to .claude/logs/handover-writes.jsonl.
//                                     Every other path is ignored. It refuses nothing (always exit 0).
//   SessionStart, every source      : feed. Registered with no `clear` matcher, because in the desktop app a clear starts a
//                                     NEW Claude Code session and the `clear` matcher never ran (blind check F1, 2 of 2).
//                                     It logs every SessionStart (source, names of the input keys) and acts only on
//                                     source "clear" or "startup", never on resume, compact or fork, never when the input has
//                                     agent_type / agent_id. It feeds the hand-over file as hookSpecificOutput.additionalContext,
//                                     and only if the file is complete and fresh.
// The session is the orchestrator only if its session_title equals the file's "Orchestrator title: <title>" line, or its
// session_id equals the session_id of the last recorded write. No third key (a fallback is the user's decision C18; a key from
// the transcript's derived-from line was left out, see the record).
// Loudness by source. clear: every failed check, an internal error, and a session that cannot be identified because there is
// no title to compare, are LOUD: no file content, systemMessage + additionalContext "HAND-OVER NOT LOADED: <reason>" + one
// stderr line. Only a title that is present on both sides and differs gives the quiet "not the orchestrator" notice.
// startup: every helper session starts this way, so a session that no key matches is skipped silently (log only); one that a
// key matches gets the same checks, loud on failure, except "already fed", which is a silent logged skip.
// Exit 0 always (SessionStart cannot block). This differs on purpose from the installed hooks, which fail open.
// Every decision goes to .claude/logs/handover-feed.jsonl. Node standard library only.
import { readFileSync, appendFileSync, mkdirSync, realpathSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, isAbsolute } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
const HANDOVER = resolve(root, '.harness', 'ORCHESTRATOR-STATE.md');
const LOGDIR = resolve(root, '.claude', 'logs');
const WRITES = resolve(LOGDIR, 'handover-writes.jsonl');
const FEEDS = resolve(LOGDIR, 'handover-feed.jsonl');
const MAX_CHARS = 9000;   // hard stop: the docs cap additionalContext at 10,000 characters
const WARN_CHARS = 6000;  // warn in the record above this
const ARMED_MINUTES = 30; // a hand-over write is "armed" for the startup key for this long (version 2)
const ARMED_MS = ARMED_MINUTES * 60000;
const NOT_ORCHESTRATOR = 'hand-over not loaded here: this session is not the orchestrator';

const msg = (e) => String((e && e.message) || e).slice(0, 200);
const str = (v) => (typeof v === 'string' && v !== '' ? v : null);
const sha256 = (buf) => createHash('sha256').update(buf).digest('hex');

function appendLine(file, obj) {
  mkdirSync(LOGDIR, { recursive: true });
  appendFileSync(file, JSON.stringify(obj) + '\n');
}
// Every line must be a JSON object; an unreadable log or a broken line throws (the caller reports it as a failure).
function readJsonl(file) {
  let raw;
  try { raw = readFileSync(file, 'utf8'); } catch (e) { if (e && e.code === 'ENOENT') return []; throw e; }
  const out = [];
  raw.split(/\r?\n/).forEach((line, i) => {
    if (!line.trim()) return;
    let o;
    try { o = JSON.parse(line); } catch { throw new Error(`${file} line ${i + 1} is not JSON`); }
    if (!o || typeof o !== 'object' || Array.isArray(o)) throw new Error(`${file} line ${i + 1} is not a JSON object`);
    out.push(o);
  });
  return out;
}
function emit(obj) { process.stdout.write(JSON.stringify(obj)); process.exitCode = 0; }

// The loud failure: no file content, systemMessage + additionalContext + one stderr line, exit 0, logged.
// withContext false (unreadable input, or an error on a startup before the session was identified): systemMessage only, so a
// helper session is never told to stop and wait for the user, and no output is shaped for an event that may not be SessionStart.
function failLoud(rec, reason, withContext = true) {
  try { appendLine(FEEDS, { ...rec, decision: 'not-loaded', reason }); } catch (e) { reason += ` (the decision log could not be written: ${msg(e)})`; }
  const line = `HAND-OVER NOT LOADED: ${reason}`;
  process.stderr.write(line + '\n');
  const out = { systemMessage: line };
  if (withContext) {
    out.hookSpecificOutput = {
      hookEventName: 'SessionStart',
      additionalContext: `${line}. Do not continue the orchestrator's work; tell the user and wait for them.`,
    };
  }
  emit(out);
}

// ---------------------------------------------------------------- recorder
function samePath(a, b) {
  const norm = (p) => { const r = resolve(p).replace(/\\/g, '/'); return process.platform === 'win32' ? r.toLowerCase() : r; };
  if (norm(a) === norm(b)) return true;
  try { return norm(realpathSync.native(a)) === norm(realpathSync.native(b)); } catch { return false; }
}
function recorder(j) {
  if (!/^(Write|Edit)$/.test(String(j.tool_name))) return;
  const ti = j.tool_input && typeof j.tool_input === 'object' ? j.tool_input : {};
  const fp = str(ti.file_path);
  if (!fp) return;
  const abs = isAbsolute(fp) ? fp : resolve(str(j.cwd) || process.cwd(), fp);
  if (!samePath(abs, HANDOVER)) return;
  try {
    const buf = readFileSync(HANDOVER);
    appendLine(WRITES, {
      time: new Date().toISOString(),
      session_id: str(j.session_id),
      session_title: str(j.session_title),
      sha256: sha256(buf),
      bytes: buf.length,
    });
  } catch (e) {
    // A failed record is not hidden: the next feed finds no matching write and fails loudly. Refuse nothing here.
    process.stderr.write(`handover-feed recorder: could not record the hand-over write: ${msg(e)}\n`);
    try { appendLine(FEEDS, { time: new Date().toISOString(), session_id: str(j.session_id), event: 'recorder-error', reason: msg(e) }); } catch {}
  }
}

// ---------------------------------------------------------------- feed
function feed(j, rec) {
  const clear = rec.source === 'clear';
  if (!clear && rec.source !== 'startup') { appendLine(FEEDS, { ...rec, decision: 'skip', reason: `source is ${rec.source}, not clear or startup` }); return; }
  if (j.agent_type || j.agent_id) { appendLine(FEEDS, { ...rec, decision: 'skip', reason: 'the input carries agent_type or agent_id (a subagent)' }); return; }

  const writes = readJsonl(WRITES);
  const last = writes.length ? writes[writes.length - 1] : null;
  let buf = null;
  try { buf = readFileSync(HANDOVER); } catch (e) { if (!e || e.code !== 'ENOENT') throw e; }
  const text = buf ? buf.toString('utf8') : null;

  // Who is the orchestrator: the title key or the id key, nothing else.
  const tm = text ? /^Orchestrator title:[ \t]*([^\r\n]*?)[ \t]*\r?$/m.exec(text) : null;
  const fileTitle = tm && tm[1] ? tm[1] : null;
  const byTitle = !!(rec.session_title && fileTitle && rec.session_title.trim() === fileTitle);
  const byId = !!(rec.session_id && last && last.session_id === rec.session_id);
  let feedsCache = null;
  const feedsLog = () => (feedsCache ??= readJsonl(FEEDS));
  // Third key (version 2, orchestrator ruling after the re-check): the armed write. A desktop clear starts a NEW session with
  // source startup and an input that has no session_title, so neither key above can match. Only on startup: when the last
  // recorded hand-over write is not yet fed and is less than ARMED_MS old, and the session's cwd is the project root, this
  // session is taken as the cleared orchestrator. The orchestrator therefore starts no session and sends no message between
  // writing the hand-over and the user's clear (HANDOVER-TEMPLATE.md). Why not armed is always named in the skip reason.
  let armedWhy = null;
  if (!clear && !byTitle && !byId) {
    const age = last ? Date.now() - Date.parse(last.time) : NaN;
    if (!last) armedWhy = 'no hand-over write is recorded';
    else if (feedsLog().some((f) => f.decision === 'fed' && f.write_time === last.time && f.sha256 === last.sha256)) armedWhy = 'the last recorded hand-over write was already fed';
    else if (!Number.isFinite(age)) armedWhy = 'the last recorded hand-over write has no readable time';
    else if (age < -60000) armedWhy = 'the last recorded hand-over write is dated in the future';
    else if (age > ARMED_MS) armedWhy = `the last recorded hand-over write is older than ${ARMED_MINUTES} minutes (${Math.round(age / 60000)} minutes)`;
    else if (!(str(j.cwd) && samePath(str(j.cwd), root))) armedWhy = 'the session cwd is not the project root';
    else rec.armed_age_s = Math.round(age / 1000);
  }
  const byArmed = !clear && !byTitle && !byId && armedWhy === null;
  if (!byTitle && !byId && !byArmed) {
    const why = `neither key matches: session_title ${JSON.stringify(rec.session_title)} vs file title ${JSON.stringify(fileTitle)}; session_id ${JSON.stringify(rec.session_id)} vs last recorded writer ${JSON.stringify(last ? last.session_id : null)}`;
    if (!clear) { appendLine(FEEDS, { ...rec, decision: 'skip', reason: `startup, ${why}; no armed write: ${armedWhy}` }); return; } // every helper session starts this way: silent
    // A clear. A title on both sides that differs is a stranger: the quiet notice. Anything else means no key could be checked
    // (no title in the input, no title line in the file, or no hand-over at all): the orchestrator may be the one cleared,
    // so this is the loud failure, never the "not the orchestrator" notice (blind check B1).
    if (rec.session_title && fileTitle) {
      appendLine(FEEDS, { ...rec, decision: 'skip', reason: why });
      emit({ systemMessage: NOT_ORCHESTRATOR });
      return;
    }
    const parts = [];
    if (buf === null) parts.push('the hand-over file .harness\\ORCHESTRATOR-STATE.md does not exist');
    else if (!fileTitle) parts.push('the hand-over file has no "Orchestrator title:" line');
    if (!rec.session_title) parts.push('the hook input has no session_title');
    parts.push(last ? 'the session_id is not that of the last recorded hand-over write' : 'no hand-over write is recorded');
    return failLoud(rec, `this session cannot be matched to the hand-over (${parts.join('; ')})`);
  }
  rec.matched_by = byArmed ? 'armed-write' : byTitle && byId ? 'title+id' : byTitle ? 'title' : 'id';
  rec.identified = true;

  // Checks 1-5. Any failure feeds no file content.
  if (buf === null) return failLoud(rec, 'the hand-over file .harness\\ORCHESTRATOR-STATE.md does not exist');
  if (buf.length === 0 || !text.trim()) return failLoud(rec, 'the hand-over file is empty');
  const lines = text.split(/\r?\n/).filter((l) => l.trim() !== '');
  if (!/^DONE[ \t]+\S/.test(lines[lines.length - 1].trim())) return failLoud(rec, 'the hand-over file does not end with a "DONE <time>" line (it was not finished)');
  const sha = sha256(buf);
  rec.sha256 = sha;
  if (!last) return failLoud(rec, 'no hand-over write is recorded in handover-writes.jsonl (the file must be written with the Write or Edit tool)');
  rec.write_time = last.time;
  if (last.sha256 !== sha) return failLoud(rec, 'the hand-over file does not match the last recorded write (it changed outside a recorded write, or is older than the last hand-over write)');
  const fed = feedsLog().find((f) => f.decision === 'fed' && f.write_time === last.time && f.sha256 === sha);
  // A startup of the orchestrator's relaunched process must not be told its hand-over is missing: silent logged skip.
  if (fed && !clear) { appendLine(FEEDS, { ...rec, decision: 'skip', reason: `startup, this hand-over write was already fed at ${fed.time}` }); return; }
  if (fed) return failLoud(rec, `this hand-over write was already fed at ${fed.time}; the orchestrator must write a new hand-over before a second /clear`);
  if (text.length > MAX_CHARS) return failLoud(rec, `the hand-over file is ${text.length} characters; the limit is ${MAX_CHARS} (the docs cap is 10,000)`);

  const warn = text.length > WARN_CHARS ? `warning: ${text.length} characters, above the ${WARN_CHARS} target` : null;
  const header = `Hand-over file ${HANDOVER}, written ${last.time}, SHA-256 ${sha}. Its text follows.`;
  // Log first: if the log cannot be written, the "fed once" guarantee is gone, so this is a failure, not a feed.
  appendLine(FEEDS, { ...rec, decision: 'fed', reason: 'all checks passed', chars: text.length, ...(warn ? { warn } : {}) });
  emit({
    systemMessage: `hand-over loaded from .harness\\ORCHESTRATOR-STATE.md (${text.length} characters, SHA-256 ${sha.slice(0, 12)}, written ${last.time})${warn ? '; ' + warn : ''}`,
    hookSpecificOutput: { hookEventName: 'SessionStart', additionalContext: `${header}\n\n${text}` },
  });
}

// ---------------------------------------------------------------- main
let j;
try {
  j = JSON.parse(readFileSync(0, 'utf8'));
  if (!j || typeof j !== 'object' || Array.isArray(j)) throw new Error('input is not a JSON object');
} catch (e) {
  // The event is unknown, so only a systemMessage (valid for every event) and the stderr line; no hookSpecificOutput.
  failLoud({ time: new Date().toISOString(), session_id: null, session_title: null, source: null }, `hook input unreadable: ${msg(e)}`, false);
  j = null;
}
if (j) {
  if (j.hook_event_name === 'PostToolUse') {
    recorder(j);
  } else if (j.hook_event_name === 'SessionStart') {
    // input_keys: the names (never the values) of the keys the app really sent, so a live run shows the input's shape.
    const rec = { time: new Date().toISOString(), session_id: str(j.session_id), session_title: str(j.session_title), source: str(j.source), input_keys: Object.keys(j).sort() };
    try { feed(j, rec); } catch (e) {
      // On a startup that no key had matched yet, the session may be any helper: user-visible message only, no context line.
      failLoud(rec, `internal error: ${msg(e)}`, rec.source === 'clear' || rec.identified === true);
    }
  } else {
    try { appendLine(FEEDS, { time: new Date().toISOString(), decision: 'ignored', reason: `event ${String(j.hook_event_name)} is not handled by this hook` }); } catch {}
  }
}

// Read gate (version 1, 2026-12-05). PreToolUse, matcher "*". NEW CODE, not a PROVEN port: no component of
// harness-engineering that is rated PROVEN refuses a session's calls until it has read its rules (library-start and
// kit-start inject text and refuse nothing; design-gate and hypothesis-gate, which check a read from the transcript, are
// UNPROVEN and tied to that repository). Built on the user's word of 2026-12-05: "Yes, build it" (a hook that blocks
// every session until it has read the orchestration document). The transcript technique (a PreToolUse hook reads
// transcript_path, a helper is judged by its own file, a compact_boundary line starts a new segment, fail open) is the
// installed window-ceiling.mjs's.
//
// Rule. Until the session (or helper) has read every document of read-gate-docs.json in full, every tool call is
// refused (exit 2, one plain message on stderr naming the document's full path and what is still unread), except a
// Read of one of those documents. "In full": the lines of the file as it is now, 1 to its last line, are all covered
// by Reads that succeeded; one Read, or several (offset/limit slices) that together cover every line. A slice alone
// opens nothing. Nothing else passes before: not Grep, Glob, Bash, PowerShell, Write, Edit, ToolSearch, SendMessage,
// Agent, a question, a closing box. Calls sent in the same message as the first Read are judged before it has a
// result, so they are refused: send the Read alone first.
//
// What it reads. Every PreToolUse input carries transcript_path (window-ceiling.mjs, count-gate.mjs, creep-gate.mjs rely
// on it). A tool_use block named Read with a file_path that names a listed document, and its tool_result: the lines
// covered are toolUseResult.file.startLine .. startLine+numLines-1 (what the app actually returned; a result cut by the
// token cap covers fewer lines than the file has), else the line numbers printed in the result text. A result with
// is_error covers nothing.
//
// After a compaction. The transcript keeps a system line "compact_boundary" at every compaction (auto or manual); only
// Reads after the last one count, so a session whose copy was compacted away is refused until it reads again. (Reads
// that the app preserved verbatim across the boundary are not counted either: the hook errs towards a re-read, never
// towards a lock-out, since the read always opens the gate.)
//
// Helpers. A helper's call carries agent_id; its transcript_path is the parent's, and the helper's own record is
// <dir>/<parent session>/subagents/agent-<agent_id>.jsonl (the same derivation window-ceiling.mjs uses; its log shows
// 147 helper calls resolved so, none missing). Each helper is judged by its own file only: the parent's read does not
// count for it and its read does not count for the parent. A main session's transcript lines marked isSidechain are
// skipped.
//
// No lock-out. Any failure (input not JSON, no transcript_path, no data file, a bad data file, a missing document, a
// transcript that is absent or unreadable, an exception) lets the call through and writes a line to the log. A session
// that was already running when the hook was wired is judged on its whole transcript: it passes at once if it already
// read the document in full since its last compaction, otherwise it clears the gate by reading it.
//
// Paths. A document and a Read's file_path are compared after: backslashes to slashes, a Git Bash /c/ form to c:/, a
// \\?\ prefix dropped, relative forms resolved (against the line's cwd), . and .. removed, lower case.
//
// Log: .claude/logs/read-gate.jsonl (READ_GATE_LOGDIR). State per transcript (offset and coverage, so a call reads only
// the bytes added since the last): .claude/logs/read-gate-state/. READ_GATE_ROOT and READ_GATE_DOCS point a test at a
// throwaway root and data file.
//
// node .claude/hooks/read-gate.mjs --show <transcript.jsonl> [helper]   prints what that transcript has covered.
import { readFileSync, writeFileSync, appendFileSync, mkdirSync, existsSync, openSync, readSync, closeSync, fstatSync, renameSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, join, basename } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const ROOT = process.env.READ_GATE_ROOT ? resolve(process.env.READ_GATE_ROOT) : resolve(here, '..', '..');
const LOGDIR = process.env.READ_GATE_LOGDIR || resolve(ROOT, '.claude', 'logs');
const LOG = join(LOGDIR, 'read-gate.jsonl');
const STATEDIR = join(LOGDIR, 'read-gate-state');
const DOCS_FILE = process.env.READ_GATE_DOCS || join(here, 'read-gate-docs.json');

function log(o) {
  try { mkdirSync(LOGDIR, { recursive: true }); appendFileSync(LOG, JSON.stringify({ t: Date.now(), ...o }) + '\n'); } catch {}
}

// ---------- paths ----------
export function norm(p, cwd) {
  let x = String(p || '').trim().replace(/\\/g, '/');
  if (x.startsWith('//?/')) x = x.slice(4);
  const m = /^\/([a-zA-Z])\//.exec(x);
  if (m) x = m[1] + ':/' + x.slice(3);
  if (!/^[a-zA-Z]:\//.test(x) && !x.startsWith('/')) x = resolve(cwd || ROOT, x).replace(/\\/g, '/');
  else x = resolve(x).replace(/\\/g, '/');
  return x.replace(/\/+$/, '').toLowerCase();
}

// ---------- the data file ----------
// Returns { docs: [{ key, path, lines, reason }], skipped: [..] } or throws. A document that is missing or unreadable is
// skipped (logged), never required.
export function loadDocs(file = DOCS_FILE) {
  const data = JSON.parse(readFileSync(file, 'utf8'));
  const list = data && Array.isArray(data.documents) ? data.documents : null;
  if (!list) throw new Error('data file has no "documents" array');
  const docs = [], skipped = [];
  for (const d of list) {
    const p = d && typeof d.path === 'string' ? d.path.trim() : '';
    if (!p) { skipped.push({ path: null, why: 'entry without a path' }); continue; }
    const abs = /^([a-zA-Z]:[\\/]|[\\/])/.test(p) ? resolve(p) : resolve(ROOT, p);
    let text;
    try { text = readFileSync(abs, 'utf8'); } catch { skipped.push({ path: abs, why: 'document missing or unreadable' }); continue; }
    const parts = text.split('\n');
    if (parts[parts.length - 1] === '') parts.pop();
    docs.push({ key: norm(abs), path: abs, lines: parts.length, reason: typeof d.reason === 'string' ? d.reason : '' });
  }
  // Helper types that are not gated (a helper with no Read tool could never open the gate, e.g. web-fetch). Helpers only.
  const exempt = Array.isArray(data.exemptAgentTypes) ? data.exemptAgentTypes.filter((x) => typeof x === 'string').map((x) => x.trim().toLowerCase()).filter(Boolean) : [];
  return { docs, skipped, exempt };
}
// The type of a helper: the hook input's agent_type if it carries one, else agentType in the helper's meta file
// (<dir>/<parent session>/subagents/agent-<id>.meta.json). null when it cannot be found.
export function helperType(j, tp, agent) {
  if (typeof j.agent_type === 'string' && j.agent_type.trim()) return j.agent_type.trim().toLowerCase();
  try {
    const norm1 = tp.replace(/\\/g, '/');
    const meta = new RegExp(`agent-${agent}\\.jsonl$`).test(norm1)
      ? join(dirname(tp), `agent-${agent}.meta.json`)
      : join(dirname(tp), basename(tp).replace(/\.jsonl$/, ''), 'subagents', `agent-${agent}.meta.json`);
    const t = JSON.parse(readFileSync(meta, 'utf8')).agentType;
    return typeof t === 'string' && t.trim() ? t.trim().toLowerCase() : null;
  } catch { return null; }
}

// ---------- coverage: sorted, merged [from, to] intervals ----------
export function addInterval(list, a, b) {
  if (!(Number.isFinite(a) && Number.isFinite(b)) || b < a) return list;
  const out = [];
  let lo = a, hi = b, placed = false;
  for (const [x, y] of list) {
    if (y < lo - 1) out.push([x, y]);
    else if (x > hi + 1) { if (!placed) { out.push([lo, hi]); placed = true; } out.push([x, y]); }
    else { lo = Math.min(lo, x); hi = Math.max(hi, y); }
  }
  if (!placed) out.push([lo, hi]);
  return out;
}
// The lines 1..n that the intervals do not cover, as intervals.
export function gaps(list, n) {
  const out = [];
  let next = 1;
  for (const [x, y] of list) {
    if (x > next) out.push([next, Math.min(x - 1, n)]);
    next = Math.max(next, y + 1);
    if (next > n) break;
  }
  if (next <= n) out.push([next, n]);
  return out.filter(([x, y]) => x <= y && x <= n);
}
const fmtRanges = (g) => g.map(([x, y]) => (x === y ? `${x}` : `${x}-${y}`)).join(', ');

// What lines did one Read result return? [from, to] or null.
export function resultInterval(j, block) {
  const f = j && j.toolUseResult && typeof j.toolUseResult === 'object' ? j.toolUseResult.file : null;
  if (f && Number.isFinite(f.startLine) && Number.isFinite(f.numLines)) {
    return f.numLines > 0 ? [f.startLine, f.startLine + f.numLines - 1] : null;
  }
  let text = block.content;
  if (Array.isArray(text)) text = text.map((c) => (c && typeof c.text === 'string' ? c.text : '')).join('\n');
  if (typeof text !== 'string') return null;
  let lo = Infinity, hi = -Infinity;
  for (const ln of text.split('\n')) {
    const m = /^\s*(\d+)\t/.exec(ln);
    if (m) { const n = Number(m[1]); if (n < lo) lo = n; if (n > hi) hi = n; }
  }
  return hi >= lo ? [lo, hi] : null;
}

// ---------- reading a transcript ----------
export const docSig = (docs) => docs.map((d) => d.key).sort().join('|');
export function freshState(path, sig) {
  return { v: 1, path, sig, off: 0, cover: {}, pending: {}, boundaries: 0, openLogged: false };
}
export function scanText(s, text, helper, keys, hookCwd) {
  for (const line of text.split('\n')) {
    if (!line) continue;
    if (line.includes('"compact_boundary"')) {
      try {
        const j = JSON.parse(line);
        if (j.type === 'system' && j.subtype === 'compact_boundary') { s.cover = {}; s.pending = {}; s.boundaries++; s.openLogged = false; }
      } catch {}
      continue;
    }
    if (line.includes('"tool_use"') && line.includes('"Read"')) {
      let j; try { j = JSON.parse(line); } catch { continue; }
      if (j.type !== 'assistant' || !j.message || !Array.isArray(j.message.content)) continue;
      if (!helper && j.isSidechain) continue;
      for (const b of j.message.content) {
        if (!b || b.type !== 'tool_use' || b.name !== 'Read' || !b.input || typeof b.input.file_path !== 'string') continue;
        const key = norm(b.input.file_path, j.cwd || hookCwd);
        if (keys.has(key) && typeof b.id === 'string') s.pending[b.id] = key;
      }
      continue;
    }
    if (line.includes('"tool_result"') && Object.keys(s.pending).length) {
      let j; try { j = JSON.parse(line); } catch { continue; }
      if (j.type !== 'user' || !j.message || !Array.isArray(j.message.content)) continue;
      if (!helper && j.isSidechain) continue;
      for (const b of j.message.content) {
        if (!b || b.type !== 'tool_result' || !Object.hasOwn(s.pending, b.tool_use_id)) continue;
        const key = s.pending[b.tool_use_id];
        delete s.pending[b.tool_use_id];
        if (b.is_error) continue;
        const iv = resultInterval(j, b);
        if (iv) s.cover[key] = addInterval(s.cover[key] || [], iv[0], iv[1]);
      }
    }
  }
}
// Reads only the bytes added since the last call; whole lines only.
export function readTranscript(path, helper, keys, sig, hookCwd, useCache = true) {
  const sp = statePath(path);
  let s = null;
  if (useCache) { try { s = JSON.parse(readFileSync(sp, 'utf8')); } catch {} }
  if (!s || s.v !== 1 || s.path !== path || s.sig !== sig) s = freshState(path, sig);
  const fd = openSync(path, 'r');
  try {
    const size = fstatSync(fd).size;
    const headAt = (len) => { const b = Buffer.alloc(len); readSync(fd, b, 0, len, 0); return b.toString('hex'); };
    // the file was rewritten: shorter than before, or its first bytes are not the ones the cache was built from
    if (size < s.off || (s.off > 0 && typeof s.head === 'string' && headAt(s.head.length / 2) !== s.head)) s = freshState(path, sig);
    if (size > s.off) {
      const buf = Buffer.alloc(size - s.off);
      readSync(fd, buf, 0, buf.length, s.off);
      const last = buf.lastIndexOf(10);
      if (last >= 0) {
        scanText(s, buf.subarray(0, last + 1).toString('utf8'), helper, keys, hookCwd);
        s.off += last + 1;
        s.head = headAt(Math.min(200, s.off));
      }
    }
  } finally { closeSync(fd); }
  if (useCache) saveState(path, s);
  return s;
}
function statePath(path) {
  const key = basename(dirname(dirname(path))) + '-' + basename(path).replace(/\.jsonl$/, '');
  return join(STATEDIR, key.replace(/[^A-Za-z0-9_.-]/g, '_') + '.json');
}
function saveState(path, s) {
  try { mkdirSync(STATEDIR, { recursive: true }); const sp = statePath(path), tmp = sp + '.' + process.pid; writeFileSync(tmp, JSON.stringify(s)); renameSync(tmp, sp); } catch {}
}

// Documents the transcript has not covered in full (against the files as they are now).
export function unread(s, docs) {
  const out = [];
  for (const d of docs) {
    const g = gaps(s.cover[d.key] || [], d.lines);
    if (g.length) out.push({ doc: d, gaps: g });
  }
  return out;
}

// ---------- command line ----------
const main = !globalThis.READ_GATE_IMPORT;
const argv = process.argv.slice(2);
if (main && argv[0] === '--show') {
  try {
    const { docs } = loadDocs();
    const s = readTranscript(resolve(argv[1]), argv[2] === 'helper', new Set(docs.map((d) => d.key)), docSig(docs), process.cwd(), false);
    process.stdout.write(JSON.stringify({ boundaries: s.boundaries, documents: docs.map((d) => ({ path: d.path, lines: d.lines, covered: s.cover[d.key] || [], unreadGaps: gaps(s.cover[d.key] || [], d.lines) })) }) + '\n');
    process.exit(0);
  } catch (e) { process.stderr.write(String((e && e.message) || e) + '\n'); process.exit(1); }
}

// ---------- the hook ----------
if (main) hook();
function hook() {
  let j;
  try { j = JSON.parse(readFileSync(0, 'utf8')); } catch { log({ decision: 'allow', note: 'hook input unreadable' }); process.exit(0); }
  if (!j || j.hook_event_name !== 'PreToolUse') process.exit(0);
  const rec = {
    session: typeof j.session_id === 'string' ? j.session_id.slice(0, 8) : null,
    agent: j.agent_id ? String(j.agent_id).replace(/^agent-/, '') : null,
    tool: String(j.tool_name || '').slice(0, 60),
  };
  try {
    let loaded;
    try { loaded = loadDocs(); } catch (e) { log({ ...rec, decision: 'allow', note: 'data file unusable: ' + String((e && e.message) || e).slice(0, 120) }); process.exit(0); }
    const { docs, skipped, exempt } = loaded;
    for (const sk of skipped) log({ ...rec, note: 'document skipped: ' + sk.why, path: sk.path });
    if (!docs.length) { log({ ...rec, decision: 'allow', note: 'no document to require' }); process.exit(0); }
    const tp = typeof j.transcript_path === 'string' ? j.transcript_path : '';
    if (!tp) { log({ ...rec, decision: 'allow', note: 'no transcript_path' }); process.exit(0); }
    if (rec.agent && exempt.length) {
      const type = helperType(j, tp, rec.agent);
      if (type && exempt.includes(type)) { log({ ...rec, decision: 'allow', why: 'exempt agent type', agentType: type }); process.exit(0); }
    }
    let path = tp, src = 'own';
    if (rec.agent) {
      const own = new RegExp(`agent-${rec.agent}\\.jsonl$`);
      if (!own.test(tp.replace(/\\/g, '/'))) {
        path = join(dirname(tp), basename(tp).replace(/\.jsonl$/, ''), 'subagents', `agent-${rec.agent}.jsonl`);
        src = 'derived';
      }
    }
    if (!existsSync(path)) { log({ ...rec, src, decision: 'allow', note: rec.agent ? 'helper transcript not found' : 'transcript not found' }); process.exit(0); }
    const keys = new Set(docs.map((d) => d.key));
    const cwd = typeof j.cwd === 'string' ? j.cwd : undefined;
    const s = readTranscript(path, !!rec.agent, keys, docSig(docs), cwd);
    const missing = unread(s, docs);
    if (!missing.length) {
      if (!s.openLogged) { log({ ...rec, src, decision: 'allow', why: 'read in full', boundaries: s.boundaries }); s.openLogged = true; saveState(path, s); }
      process.exit(0);
    }
    // Gate shut. Only a Read of a document still unread passes.
    const ti = j.tool_input && typeof j.tool_input === 'object' ? j.tool_input : {};
    if (rec.tool === 'Read' && typeof ti.file_path === 'string') {
      const k = norm(ti.file_path, cwd);
      if (missing.some((m) => m.doc.key === k)) { log({ ...rec, src, decision: 'allow', why: 'read of a required document', boundaries: s.boundaries }); process.exit(0); }
    }
    const list = missing.map((m) => `${m.doc.path} (${m.doc.lines} lines; not yet read: lines ${fmtRanges(m.gaps)})`).join('; ');
    const again = s.boundaries ? ' This session was compacted after you read it, so a copy from before the compaction does not count.' : '';
    const why = `read gate: before any other work, read ${missing.length > 1 ? 'these documents' : 'this document'} in full: ${list}. In full means every line, in one Read or in several that together cover all of them; a Read that stops short does not open the gate.${again} Only a Read of ${missing.length > 1 ? 'them' : 'it'} is allowed until then; a call sent in the same message as that Read is refused too, so send the Read on its own. Why: CLAUDE.md "Read first" and docs\\orchestration\\ORCHESTRATION.md line 3.`;
    log({ ...rec, src, decision: 'deny', boundaries: s.boundaries, missing: missing.map((m) => ({ path: m.doc.path, gaps: m.gaps })) });
    process.stderr.write(why + '\n');
    process.exit(2);
  } catch (e) {
    log({ ...rec, decision: 'allow', note: 'error: ' + String((e && e.message) || e).slice(0, 120) });
    process.exit(0);
  }
}

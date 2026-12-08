// Self-tests of read-gate.mjs (2026-12-05). Run: node read-gate.test.mjs [hook file, default read-gate.mjs beside this file]
// Nothing outside a temporary folder is written: a throwaway project root holds a 10-line stand-in for
// docs/orchestration/ORCHESTRATION.md, a data file, and fake transcripts shaped like the app's (a Read's tool_use line
// and its tool_result line with toolUseResult.file {startLine, numLines, totalLines}; shapes copied from real transcripts).
// READ_GATE_ROOT, READ_GATE_DOCS and READ_GATE_LOGDIR point the hook at it, so the real logs are never touched.
// A refusing case was shown failing once against a deliberately broken copy of the hook (list in merge-note.md).
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, appendFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const HOOK = resolve(here, process.argv[2] || 'read-gate.mjs');
const T = mkdtempSync(join(tmpdir(), 'read-gate-'));
const ROOT = join(T, 'proj');
const LOGDIR = join(T, 'logs');
const DOCS = join(T, 'docs.json');
const PROJ = join(T, 'transcripts');          // stands for ~/.claude/projects/<folder>/
mkdirSync(join(ROOT, 'docs', 'orchestration'), { recursive: true });
mkdirSync(PROJ, { recursive: true });
const DOC = join(ROOT, 'docs', 'orchestration', 'ORCHESTRATION.md');
const OTHER = join(ROOT, 'docs', 'other.md');
writeFileSync(DOC, Array.from({ length: 10 }, (_, i) => `line ${i + 1}`).join('\n') + '\n');
writeFileSync(OTHER, 'x\n');
const setDocs = (paths) => writeFileSync(DOCS, JSON.stringify({ version: 1, documents: paths.map((p) => ({ path: p })) }));
setDocs(['docs/orchestration/ORCHESTRATION.md']);

let pass = 0, fail = 0;
const ENV = { ...process.env, READ_GATE_ROOT: ROOT, READ_GATE_DOCS: DOCS, READ_GATE_LOGDIR: LOGDIR };
function run(input, env = {}) {
  const r = spawnSync(process.execPath, [HOOK], { input: typeof input === 'string' ? input : JSON.stringify(input), encoding: 'utf8', env: { ...ENV, ...env } });
  return { code: r.status, err: r.stderr || '', out: r.stdout || '' };
}
function expect(name, r, code, re) {
  const ok = r.code === code && (!re || re.test(r.err + r.out));
  ok ? pass++ : fail++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok ? '' : `  (exit ${r.code}; ${(r.err || r.out).slice(0, 200)})`}`);
}
const logText = () => { try { return readFileSync(join(LOGDIR, 'read-gate.jsonl'), 'utf8'); } catch { return ''; } };

// ---- fake transcripts ----
let n = 0;
const newSession = () => { const id = `s${String(++n).padStart(7, '0')}-0000-4000-8000-000000000000`; return { id, tp: join(PROJ, id + '.jsonl') }; };
let tuid = 0;
const line = (o) => JSON.stringify(o) + '\n';
const asstRead = (id, file_path, o = {}) => line({ type: 'assistant', isSidechain: !!o.side, cwd: o.cwd || ROOT, message: { role: 'assistant', content: [{ type: 'tool_use', id, name: 'Read', input: { file_path, ...(o.input || {}) } }] } });
const userResult = (id, o = {}) => {
  const start = o.start ?? 1, num = o.num ?? 10;
  const content = o.content ?? Array.from({ length: num }, (_, i) => `${start + i}\tline ${start + i}`).join('\n');
  const obj = { type: 'user', isSidechain: !!o.side, message: { role: 'user', content: [{ tool_use_id: id, type: 'tool_result', content, ...(o.error ? { is_error: true } : {}) }] } };
  if (!o.noMeta && !o.error) obj.toolUseResult = { type: 'text', file: { filePath: DOC, content: 'x', numLines: num, startLine: start, totalLines: o.total ?? 10, ...(o.cap ? { truncatedByTokenCap: true } : {}) } };
  return line(obj);
};
const readPair = (file_path, o = {}) => { const id = 'toolu_' + (++tuid); return asstRead(id, file_path, o) + userResult(id, o); };
const boundary = () => line({ parentUuid: null, isSidechain: false, type: 'system', subtype: 'compact_boundary', content: 'Conversation compacted', level: 'info', compactMetadata: { trigger: 'auto' } });
const filler = () => line({ type: 'assistant', isSidechain: false, message: { role: 'assistant', content: [{ type: 'text', text: 'hello' }] } });
const mk = (s, text) => writeFileSync(s.tp, text);

const pre = (s, tool_name, tool_input, extra = {}) => ({ hook_event_name: 'PreToolUse', session_id: s.id, transcript_path: s.tp, cwd: ROOT, tool_name, tool_use_id: 'toolu_x', tool_input, ...extra });
const bash = (s, extra) => pre(s, 'Bash', { command: 'ls' }, extra);

// =========== the gate is shut until the read ===========
let s = newSession(); mk(s, filler());
expect('shut: Bash before any read is refused, message names the full path and says in full', run(bash(s)), 2, new RegExp(DOC.replace(/[\\^$.*+?()[\]{}|]/g, '\\$&') + '.*lines 1-10[\\s\\S]*in full', 'i'));
expect('shut: Grep refused', run(pre(s, 'Grep', { pattern: 'x' })), 2, /read gate/);
expect('shut: Write refused', run(pre(s, 'Write', { file_path: join(ROOT, 'a.txt'), content: 'x' })), 2);
expect('shut: ToolSearch refused', run(pre(s, 'ToolSearch', { query: 'select:SendMessage' })), 2);
expect('shut: Agent (starting a helper) refused', run(pre(s, 'Agent', { description: 'read: x', model: 'sonnet', prompt: 'p' })), 2);
expect('shut: Read of another file refused', run(pre(s, 'Read', { file_path: OTHER })), 2);
expect('shut: Read of the document passes', run(pre(s, 'Read', { file_path: DOC })), 0);
expect('shut: Read of the document with offset/limit passes (a slice is part of doing the read)', run(pre(s, 'Read', { file_path: DOC, offset: 5, limit: 3 })), 0);
expect('shut: other event (PostToolUse) is ignored', run({ ...pre(s, 'Bash', { command: 'ls' }), hook_event_name: 'PostToolUse' }), 0);

// =========== what opens the gate ===========
s = newSession(); mk(s, filler() + readPair(DOC));
expect('open: one Read of lines 1-10 opens the gate', run(bash(s)), 0);

s = newSession(); mk(s, filler() + readPair(DOC, { start: 1, num: 5 }));
expect('slice alone (1-5 of 10) does not open the gate; message names lines 6-10', run(bash(s)), 2, /lines 6-10/);

s = newSession(); mk(s, readPair(DOC, { start: 1, num: 5 }) + readPair(DOC, { start: 6, num: 5 }));
expect('open: two slices that together cover every line open it', run(bash(s)), 0);

s = newSession(); mk(s, readPair(DOC, { start: 1, num: 5 }) + readPair(DOC, { start: 7, num: 4 }));
expect('two slices with a hole (line 6) do not open it', run(bash(s)), 2, /lines 6\b/);

s = newSession(); mk(s, readPair(DOC, { start: 1, num: 6, cap: true }));
expect('a Read cut by the token cap (6 of 10 lines returned) does not open it', run(bash(s)), 2, /lines 7-10/);

s = newSession(); { const id = 'toolu_e1'; mk(s, asstRead(id, DOC) + userResult(id, { error: true })); }
expect('a Read that failed (is_error) does not open it', run(bash(s)), 2);

s = newSession(); mk(s, asstRead('toolu_p1', DOC));
expect('a Read with no result yet does not open it', run(bash(s)), 2);

s = newSession(); mk(s, readPair(DOC, { noMeta: true }));
expect('open: result without toolUseResult, lines taken from the numbered text', run(bash(s)), 0);

s = newSession(); mk(s, readPair(DOC, { noMeta: true, start: 1, num: 4 }));
expect('numbered-text fallback: lines 1-4 only does not open it', run(bash(s)), 2, /lines 5-10/);

s = newSession(); mk(s, readPair(OTHER, { num: 1, total: 1 }));
expect('a full Read of some other file does not open it', run(bash(s)), 2);

s = newSession(); mk(s, readPair(DOC));
writeFileSync(DOC, Array.from({ length: 12 }, (_, i) => `line ${i + 1}`).join('\n') + '\n');
expect('the document grew to 12 lines after the read: the old read no longer covers it', run(bash(s)), 2, /lines 11-12/);
writeFileSync(DOC, Array.from({ length: 10 }, (_, i) => `line ${i + 1}`).join('\n') + '\n');

// =========== compaction ===========
s = newSession(); mk(s, readPair(DOC) + boundary() + filler());
expect('compaction after the read: gate shut again, message says it was compacted', run(bash(s)), 2, /compacted/);
expect('compaction: the re-read itself passes', run(pre(s, 'Read', { file_path: DOC })), 0);
appendFileSync(s.tp, readPair(DOC));
expect('compaction: after reading again the gate is open (state cache picks up the appended bytes)', run(bash(s)), 0);
appendFileSync(s.tp, boundary());
expect('a second compaction shuts it again', run(bash(s)), 2);
s = newSession(); mk(s, boundary() + readPair(DOC));
expect('a read after the last boundary counts', run(bash(s)), 0);

// =========== path forms ===========
const forms = [
  ['forward slashes', DOC.replace(/\\/g, '/')],
  ['upper case', DOC.toUpperCase()],
  ['mixed slashes', DOC.replace(/\\/g, '/').replace('/docs/', '\\docs\\')],
  ['dot segments', join(ROOT, 'docs', 'other', '..', 'orchestration', '.', 'ORCHESTRATION.md')],
  ['relative to cwd', 'docs/orchestration/ORCHESTRATION.md'],
  ['Git Bash /c/ form', '/' + DOC.replace(/\\/g, '/').replace(/^([A-Za-z]):/, (m, d) => d.toLowerCase())],
  ['\\\\?\\ prefix', '\\\\?\\' + DOC],
];
for (const [name, p] of forms) {
  s = newSession(); mk(s, readPair(p));
  expect(`path form in the transcript's Read: ${name}`, run(bash(s)), 0);
  s = newSession(); mk(s, filler());
  expect(`path form in the live Read (passes while shut): ${name}`, run(pre(s, 'Read', { file_path: p })), 0);
}

// =========== helpers ===========
// A helper's call carries agent_id; transcript_path is the parent's; the helper's own file is <session>/subagents/agent-<id>.jsonl.
const AG = 'a0123456789abcdef';
const helperFile = (parent) => { const d = join(PROJ, parent.id, 'subagents'); mkdirSync(d, { recursive: true }); return join(d, `agent-${AG}.jsonl`); };
s = newSession(); mk(s, readPair(DOC));
let hf = helperFile(s); writeFileSync(hf, filler());
expect('helper: the parent has read in full, the helper has not: the helper is refused', run(bash(s, { agent_id: AG })), 2, /read gate/);
expect('helper: the parent itself is open', run(bash(s)), 0);
expect('helper: its Read of the document passes', run(pre(s, 'Read', { file_path: DOC }, { agent_id: AG })), 0);
appendFileSync(hf, readPair(DOC, { side: true }));
expect('helper: after its own full Read it is open', run(bash(s, { agent_id: AG })), 0);
s = newSession(); mk(s, filler() + readPair(DOC, { side: true }));
hf = helperFile(s); writeFileSync(hf, filler());
expect('helper: a read marked isSidechain in the parent file does not open the parent', run(bash(s)), 2);
expect('helper: and does not open a helper whose own file lacks it', run(bash(s, { agent_id: AG })), 2);
s = newSession(); mk(s, filler());
expect('helper: its own file missing: let through (fail open, logged)', run(bash(s, { agent_id: AG })), 0, /^$/);
expect('helper: the log says helper transcript not found', { code: 0, err: '', out: logText() }, 0, /helper transcript not found/);

// =========== fail open ===========
s = newSession(); mk(s, filler());
expect('fail open: input is not JSON', run('not json'), 0);
expect('fail open: no transcript_path', run({ hook_event_name: 'PreToolUse', session_id: s.id, tool_name: 'Bash', tool_input: { command: 'ls' } }), 0);
expect('fail open: transcript file absent', run({ ...bash(s), transcript_path: join(PROJ, 'nope.jsonl') }), 0);
expect('fail open: data file absent', run(bash(s), { READ_GATE_DOCS: join(T, 'absent.json') }), 0);
writeFileSync(join(T, 'bad.json'), '{ oops');
expect('fail open: data file is not JSON', run(bash(s), { READ_GATE_DOCS: join(T, 'bad.json') }), 0);
writeFileSync(join(T, 'nodocs.json'), '{"version":1}');
expect('fail open: data file has no documents array', run(bash(s), { READ_GATE_DOCS: join(T, 'nodocs.json') }), 0);
setDocs(['docs/orchestration/GONE.md']);
expect('fail open: the required document does not exist', run(bash(s)), 0);
setDocs([]);
expect('fail open: empty document list', run(bash(s)), 0);
setDocs(['docs/orchestration/ORCHESTRATION.md']);
const lg = logText();
for (const re of [/hook input unreadable/, /no transcript_path/, /transcript not found/, /data file unusable/, /document skipped/, /no document to require/]) {
  expect(`fail open is logged: ${re.source}`, { code: 0, err: '', out: lg }, 0, re);
}
expect('the data file still gates after the fail-open cases (control)', run(bash(s)), 2);

// =========== the document list is data ===========
const DOC2 = join(ROOT, 'docs', 'second.md');
writeFileSync(DOC2, 'a\nb\nc\n');
setDocs(['docs/orchestration/ORCHESTRATION.md', 'docs/second.md']);
s = newSession(); mk(s, readPair(DOC));
expect('two documents: only the first read: refused, the second is named', run(bash(s)), 2, /second\.md \(3 lines/);
expect('two documents: the Read of the unread one passes', run(pre(s, 'Read', { file_path: DOC2 })), 0);
expect('two documents: the Read of the already-read one is refused while the other is missing', run(pre(s, 'Read', { file_path: DOC })), 2);
appendFileSync(s.tp, readPair(DOC2, { num: 3, total: 3 }));
expect('two documents: both read: open', run(bash(s)), 0);
setDocs(['docs/orchestration/ORCHESTRATION.md']);

// =========== exempt helper types (a helper with no Read tool, e.g. web-fetch) ===========
writeFileSync(join(T, 'exempt.json'), JSON.stringify({ version: 1, exemptAgentTypes: ['web-fetch'], documents: [{ path: 'docs/orchestration/ORCHESTRATION.md' }] }));
const XE = { READ_GATE_DOCS: join(T, 'exempt.json') };
const metaOf = (parent, type) => { const f = helperFile(parent).replace(/.jsonl$/, '.meta.json'); writeFileSync(f, JSON.stringify({ agentType: type, isBuiltIn: true })); return f; };
s = newSession(); mk(s, filler()); writeFileSync(helperFile(s), filler()); metaOf(s, 'web-fetch');
const wf = (extra) => pre(s, 'WebFetch', { url: 'https://example.com', prompt: 'p' }, { agent_id: AG, ...extra });
expect('exempt: a web-fetch helper (type from its meta file) passes a WebFetch call', run(wf(), XE), 0);
expect('exempt: its SubagentHandback passes too', run(pre(s, 'SubagentHandback', {}, { agent_id: AG }), XE), 0);
expect('exempt: the pass is logged', { code: 0, err: '', out: logText() }, 0, /exempt agent type/);
expect('exempt: the same helper is gated when the data file has no exempt list', run(wf()), 2, /read gate/);
metaOf(s, 'general-purpose');
expect('exempt: a general-purpose helper (type from meta) is still gated', run(wf(), XE), 2, /read gate/);
metaOf(s, 'web-fetch');
expect('exempt: type from the hook input (agent_type) passes', run(wf({ agent_type: 'web-fetch' }), XE), 0);
expect('exempt: agent_type in the input beats the meta file (general-purpose is gated)', run(wf({ agent_type: 'general-purpose' }), XE), 2);
s = newSession(); mk(s, filler()); writeFileSync(helperFile(s), filler());
expect('exempt: type cannot be found (no meta file, no agent_type): gated as before', run(wf(), XE), 2);
writeFileSync(helperFile(s).replace(/.jsonl$/, '.meta.json'), '{ not json');
expect('exempt: unreadable meta file: gated as before', run(wf(), XE), 2);
s = newSession(); mk(s, filler());
expect('exempt: never for a main session (agent_type web-fetch, no agent_id)', run(pre(s, 'Bash', { command: 'ls' }, { agent_type: 'web-fetch' }), XE), 2);
s = newSession(); mk(s, filler()); writeFileSync(helperFile(s), filler()); metaOf(s, 'web-fetch');
expect('exempt: a helper of an exempt type is not asked to read (even a Bash call passes)', run(pre(s, 'Bash', { command: 'ls' }, { agent_id: AG }), XE), 0);

// =========== state cache ===========
s = newSession(); mk(s, filler());
run(bash(s));                                              // builds the cache
{ const full = asstRead('toolu_c1', DOC) + userResult('toolu_c1'); const cut = full.indexOf('\n') + 1 + 40;
  appendFileSync(s.tp, full.slice(0, cut));                // the Read's tool_use line whole, its result line half written
  expect('cache: a half-written result line is not consumed (still shut)', run(bash(s)), 2);
  appendFileSync(s.tp, full.slice(cut));                   // the rest arrives
  expect('cache: once the line is complete the read counts (open)', run(bash(s)), 0); }
s = newSession(); mk(s, readPair(DOC) + filler() + filler());
expect('cache: first call opens', run(bash(s)), 0);
mk(s, filler());                                           // file now shorter than the cached offset
expect('cache: a file shorter than the cached offset is read afresh (shut again)', run(bash(s)), 2);



console.log(`\n${pass} passed, ${fail} failed`);
try { rmSync(T, { recursive: true, force: true }); } catch {}
process.exit(fail ? 1 : 0);

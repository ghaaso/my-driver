// count-tokens.mjs: tokens spent per setup session, from Claude Code transcripts.
// Rule (harness-kit ORCHESTRATION.md §3): input + cache creation + cache read + output,
// once per message id, from the transcripts. Node standard library only.
//
// Usage:
//   node tools/count-tokens.mjs --sessions tools/sessions.txt --out docs/harness/TOKEN-COUNT.md --cap 77
//   node tools/count-tokens.mjs --file <one .jsonl transcript>      (self-check mode, prints per-id figures)

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const FIELDS = ['input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens'];
export const DEFAULT_PROJECTS = path.join(os.homedir(), '.claude', 'projects');
// Claude Code names a project's transcript folder by replacing every non-alphanumeric character of the project path with '-'
// (as .claude/hooks/count-gate.mjs does); the project is the folder above tools/.
const PROJECT_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const PREFERRED_PROJECT = PROJECT_ROOT.replace(/[^A-Za-z0-9]/g, '-');

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export function stripLocal(id) {
  return id.startsWith('local_') ? id.slice('local_'.length) : id;
}

function isIdToken(t) {
  return UUID_RE.test(stripLocal(t));
}

// Parses the session list: "<row name> <id> [<id> ...]" per line.
// "-" as the only id marks a session that has not started (shown, not counted).
export function parseList(text) {
  const rows = [];
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const name = [];
    const ids = [];
    for (const tok of line.split(/\s+/)) {
      if (tok === '-' || isIdToken(tok)) ids.push(tok);
      else name.push(tok);
    }
    if (ids.length === 0) {
      throw new Error(`BLOCKED: list line has no session id: "${line}"`);
    }
    rows.push({ name: name.join(' '), ids });
  }
  return rows;
}

// Finds <uuid>.jsonl: first in the preferred project folder, then in every folder under projectsRoot.
// Returns an array of matching absolute paths (0 = not found, >1 = ambiguous).
export function findTranscript(uuid, projectsRoot = DEFAULT_PROJECTS) {
  if (!fs.existsSync(projectsRoot)) return [];
  const preferred = path.join(projectsRoot, PREFERRED_PROJECT, `${uuid}.jsonl`);
  if (fs.existsSync(preferred)) return [preferred];
  const matches = [];
  for (const d of fs.readdirSync(projectsRoot, { withFileTypes: true })) {
    if (!d.isDirectory()) continue;
    const p = path.join(projectsRoot, d.name, `${uuid}.jsonl`);
    if (fs.existsSync(p)) matches.push(p);
  }
  return matches;
}

// The main transcript plus every <dir>/<uuid>/subagents/agent-*.jsonl.
export function sessionFiles(mainPath, uuid) {
  const files = [mainPath];
  const sub = path.join(path.dirname(mainPath), uuid, 'subagents');
  if (fs.existsSync(sub)) {
    for (const f of fs.readdirSync(sub).sort()) {
      if (/^agent-.*\.jsonl$/.test(f)) files.push(path.join(sub, f));
    }
  }
  return files;
}

// Scans one transcript file into `seen` (message id -> tokens). An id already in `seen`
// is skipped (counted once per session). Returns per-file counts for the notes.
export function scanFile(filePath, seen) {
  const res = { bad: 0, missingFields: 0, newIds: 0 };
  const text = fs.readFileSync(filePath, 'utf8');
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    let obj;
    try {
      obj = JSON.parse(line);
    } catch {
      res.bad++;
      continue;
    }
    if (!obj || obj.type !== 'assistant' || !obj.message || typeof obj.message.usage !== 'object' || obj.message.usage === null) {
      continue;
    }
    const id = obj.message.id;
    if (typeof id !== 'string' || id === '') {
      res.bad++;
      continue;
    }
    if (seen.has(id)) continue;
    const usage = obj.message.usage;
    let tokens = 0;
    for (const f of FIELDS) {
      const v = usage[f];
      if (typeof v === 'number' && Number.isFinite(v)) tokens += v;
      else res.missingFields++;
    }
    seen.set(id, tokens);
    res.newIds++;
  }
  return res;
}

// Counts one row (one setup session, possibly several ids).
export function countRow(row, projectsRoot = DEFAULT_PROJECTS) {
  const seen = new Map();
  const idResults = [];
  const notes = [];
  let filesCounted = 0;
  for (const raw of row.ids) {
    if (raw === '-') continue;
    const uuid = stripLocal(raw);
    if (!UUID_RE.test(uuid)) {
      idResults.push({ raw, counted: false, reason: 'not a session id' });
      continue;
    }
    const matches = findTranscript(uuid, projectsRoot);
    if (matches.length === 0) {
      idResults.push({ raw, counted: false, reason: 'transcript not found' });
      continue;
    }
    if (matches.length > 1) {
      idResults.push({ raw, counted: false, reason: `transcript ambiguous (${matches.length} matches)` });
      continue;
    }
    const main = matches[0];
    const files = sessionFiles(main, uuid);
    for (const f of files) {
      const r = scanFile(f, seen);
      filesCounted++;
      if (r.bad) notes.push(`${row.name}: ${r.bad} unparseable line(s) skipped and counted in ${f}`);
      if (r.missingFields) notes.push(`${row.name}: ${r.missingFields} missing usage field(s) counted as 0 in ${f}`);
    }
    idResults.push({ raw, counted: true, path: main, files: files.length });
  }
  const anyCounted = idResults.some((i) => i.counted);
  const tokens = [...seen.values()].reduce((a, b) => a + b, 0);
  return {
    name: row.name,
    ids: row.ids,
    notStarted: row.ids.every((i) => i === '-'),
    idResults,
    counted: anyCounted,
    filesCounted,
    distinctIds: seen.size,
    tokens: anyCounted ? tokens : 0,
    notes,
  };
}

const M = (n) => (n / 1e6).toFixed(2);

export function renderReport(results, cap, generated) {
  const out = [];
  out.push(`Generated ${generated}`);
  out.push('');
  out.push('| Row | Ids | Files counted | Tokens spent (M, 2 decimals) |');
  out.push('| --- | --- | --- | --- |');
  let total = 0;
  for (const r of results) {
    const ids = r.ids.join(', ');
    if (r.notStarted) out.push(`| ${r.name} | - | - | not started |`);
    else if (!r.counted) out.push(`| ${r.name} | ${ids} | 0 | not counted |`);
    else {
      out.push(`| ${r.name} | ${ids} | ${r.filesCounted} | ${M(r.tokens)} |`);
      total += r.tokens;
    }
  }
  out.push('');
  out.push('**Not counted**');
  const missing = [];
  for (const r of results) for (const i of r.idResults) if (!i.counted) missing.push(`- ${r.name}: ${i.raw}: ${i.reason}`);
  if (missing.length) out.push(...missing);
  else out.push('- none');
  const notes = results.flatMap((r) => r.notes);
  if (notes.length) {
    out.push('');
    out.push('**Notes**');
    out.push(...notes.map((n) => `- ${n}`));
  }
  out.push('');
  out.push(`Total counted: ${M(total)} M`);
  out.push(`Cap: ${cap} M`);
  out.push(`Remaining: ${((cap * 1e6 - total) / 1e6).toFixed(2)} M`);
  out.push('');
  out.push('Not counted rows are not in the total');
  out.push('');
  return out.join('\n');
}

function parseArgs(argv) {
  const a = {};
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i];
    if (!k.startsWith('--')) throw new Error(`unexpected argument: ${k}`);
    const v = argv[i + 1];
    if (v === undefined || v.startsWith('--')) throw new Error(`missing value for ${k}`);
    a[k.slice(2)] = v;
    i++;
  }
  return a;
}

export function main(argv, { projectsRoot = DEFAULT_PROJECTS, log = console.log } = {}) {
  const a = parseArgs(argv);
  if (a.file) {
    const seen = new Map();
    const r = scanFile(a.file, seen);
    log(`file: ${a.file}`);
    for (const [id, t] of seen) log(`id ${id} ${t}`);
    log(`distinct ids: ${seen.size}`);
    log(`total tokens: ${[...seen.values()].reduce((x, y) => x + y, 0)}`);
    log(`unparseable lines skipped: ${r.bad}; missing usage fields counted as 0: ${r.missingFields}`);
    return 0;
  }
  if (!a.sessions || !a.out) {
    log('usage: node tools/count-tokens.mjs --sessions <list file> --out <table file> [--cap 77]');
    return 2;
  }
  const rows = parseList(fs.readFileSync(a.sessions, 'utf8'));
  const cap = Number(a.cap ?? 77);
  const results = rows.map((row) => countRow(row, projectsRoot));
  for (const r of results) {
    for (const i of r.idResults) {
      if (i.counted) log(`${r.name} | ${i.raw} -> ${i.path} (${i.files} file(s))`);
      else log(`${r.name} | ${i.raw} -> NOT COUNTED: ${i.reason}`);
    }
  }
  const report = renderReport(results, cap, new Date().toISOString());
  fs.mkdirSync(path.dirname(path.resolve(a.out)), { recursive: true });
  fs.writeFileSync(a.out, report, 'utf8');
  log(`wrote ${a.out}`);
  return 0;
}

if (process.argv[1] && pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (e) {
    console.error(String(e.message || e));
    process.exitCode = 1;
  }
}

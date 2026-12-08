// P08 assembly: builds DEFINITION.md and OPEN-RISKS.md from the helper files. Run: node assemble.mjs "<done stamp>"
import fs from 'node:fs';
const W = 'C:/Users/User/OneDrive/Documents/My Driver/docs/product/work/P08/';
const P = 'C:/Users/User/OneDrive/Documents/My Driver/docs/product/';
const stamp = process.argv[2];
const rd = f => fs.readFileSync(W + f, 'utf8').replace(/\r/g, '');
const noDone = s => s.split('\n').filter(l => !/^DONE \d/.test(l)).join('\n').trim();
const demote = s => s.replace(/^## /gm, '### ');

// 6.2 mapping of the 38 rows the raw trace left as GAP (P08, from each row's ledger text)
const GAPMAP = [
 ['PL RK-04','RWD-04, RWD-20, PAY-011 (R1); principle PR-9; the additive-only half is replaced by A8/UR-10 (PAY-012)'],
 ['PL RK-05','PAY-005, PAY-003, PAY-008, WF-14 (R1)'],
 ['PL RK-08','PRV-005 (R1); PRV-013 (later, UR-6); PII zones out (UR-9)'],
 ['PL MV-4','INT-22, INT-24, INT-26, INT-33, FACE-21 (R1)'],
 ['PL S2-04','MOV-022 (R1)'],
 ['PL S3-06','MOV-027, WF-05, WF-06 (R1)'],
 ['PL S3-20','MOV-001, MOV-003, MOV-004, PRV-007 (R1)'],
 ['PL S3-21','MOV-002 (R1)'],
 ['PL S5-07','WF-19, FUEL-003 (R1); closing never blocks (WF-23)'],
 ['PL S7-10','RWD-09 (R1)'],
 ['PL S7-23','RWD-04 (R1); RWD-11 (later, UR-6)'],
 ['PL S9-05','PAY-011, PAY-031 (R1); FUEL-033 per-km rate (out, D-06)'],
 ['PL S10-22','RWD-01 (R1)'],
 ['PL S10-23','RWD-01 to RWD-08 (R1)'],
 ['PL S10-24','PAY-001, PAY-003, PAY-004 (R1)'],
 ['PL S10-35','RWD-01 (R1)'],
 ['PL S11-02','FUEL-003, FUEL-006 (R1)'],
 ['PL S11-03','FUEL-004, FUEL-007, FUEL-010 (R1)'],
 ['PL S11-10','RWD-03, RWD-06, RWD-21, PAY-015 (R1)'],
 ['PL S11-11','RWD-05, RWD-06 (R1); league RWD-11 (later, UR-6)'],
 ['PL S11-18','RWD-04, RWD-20, PAY-006 (R1)'],
 ['PL S12-03','MOV-027, MOV-028, WF-04, WF-09 (R1)'],
 ['PL S12-05','MOV-002, MOV-003, PRV-007 (R1)'],
 ['PL S12-18','RWD-01 (R1)'],
 ['PL B1.5','RWD-09 (R1); send-after-commit is architecture-owned'],
 ['PL B1.7','PAY-006, PRV-002 (R1)'],
 ['PL B1.11','changed by A8/UR-10: PAY-012, PAY-010 (R1)'],
 ['PL B1.12','RWD-20, PAY-011 (R1); principle PR-9'],
 ['PL B1.13','PAY-007, PAY-020 (R1)'],
 ['PL B1.14','PRINCIPLES RL-08, RL-14; RWD-10 (R1); "no ranking" and "no penalty kind" changed by A6 and A8'],
 ['PL B2.3','FUEL-009, PAY-014 (R1)'],
 ['PL B3.2','PAY-031, FUEL-012 (R1)'],
 ['PL B3.4','PAY-003, INT-08 (R1)'],
 ['PL B3.14','WF-05 (R1)'],
 ['PL B3.15','WF-04 (R1)'],
 ['PL B6.9','RWD-04, RWD-20 (R1); screen named only (X1)'],
 ['PL B7.5','WF-34, WF-31, FACE-21 (R1)'],
 ['GS G-12','PAY-011 (R1)'],
];
const gm = new Map(GAPMAP);

// scope
let scope = rd('scope.md');
scope = scope.slice(scope.indexOf('## 1.'));
const unset = scope.indexOf('## Unsettled');
const unsetText = unset >= 0 ? scope.slice(unset) : '';
if (unset >= 0) scope = scope.slice(0, unset);
scope = demote(noDone(scope));

// trace
let tr = rd('trace-section.md');
tr = tr.slice(tr.indexOf('## Trace'), tr.indexOf('## Gaps') >= 0 ? tr.indexOf('## Gaps') : undefined);
let n = 0;
tr = tr.split('\n').map(l => {
  const m = l.match(/^\| (P[L] [^|]+?|GS [^|]+?) \|(.*)\| GAP \|$/);
  if (m && gm.has(m[1].trim())) { n++; const c = l.split('|'); c[3] = ' ' + gm.get(m[1].trim()) + ' '; c[4] = ' traced (P08 mapping, §6.2) '; return c.join('|'); }
  return l;
}).join('\n');
const st = {}; for (const l of tr.split('\n')) { const c = l.split('|'); if (c.length > 5 && /^ (PL|GS) /.test(c[1])) { const s = c[4].trim().replace(/ \(.*$/, '').replace(/,.*$/, ''); st[s] = (st[s] || 0) + 1; } }
const counts = '#### Counts\n\n' + Object.entries(st).map(([k, v]) => `- ${k}: ${v}`).join('\n') + `\n- rows in total: ${Object.values(st).reduce((a, b) => a + b, 0)}; rows mapped by P08 in §6.2: ${n}; GAP rows left: ${st['GAP'] || 0}\n`;
tr = counts + '\n' + demote(tr).replace(/^### Trace/m, '#### Trace').trim();
const gapTable = '| Row | Mapped to |\n|---|---|\n' + GAPMAP.map(([a, b]) => `| ${a} | ${b} |`).join('\n');

let def = fs.readFileSync(W + 'DEFINITION-template.md', 'utf8').replace(/\r/g, '');
def = def.replace('<<SCOPE>>', scope + (unsetText ? '\n\n' + demote(noDone(unsetText)) : ''))
 .replace('<<TRACE>>', tr).replace('<<GAPMAP>>', gapTable).replace('<<DONE>>', 'DONE ' + stamp + '\n');
fs.writeFileSync(P + 'DEFINITION.md', def);

// OPEN-RISKS
const phase = k => {
  k = k.toLowerCase();
  if (k.includes('device')) return 'build (Phase 4) device tests, then field test';
  if (k.includes('legal')) return 'legal review before launch (orchestrator to the user)';
  if (k.includes('cost')) return 'P09 architecture';
  if (k.includes('third')) return 'P09 ADRs';
  if (k.includes('answer')) return 'P09 (build to the stated assumption); the orchestrator if it proves wrong';
  if (k.includes('data') || k.includes('design')) return 'P09 / build planner';
  return 'P09 / build planner';
};
let rk = noDone(rd('risks.md'));
rk = rk.split('\n').map(l => {
  if (/^\| Ref \|/.test(l)) return l + ' Settling phase |';
  if (/^\|---/.test(l)) return l + '---|';
  const c = l.split('|');
  if (c.length >= 8 && /^\| /.test(l)) { const status = c[5].trim(); return l + ' ' + (/^closed/i.test(status) ? '— (closed)' : phase(c[4])) + ' |'; }
  return l;
}).join('\n');
rk = demote(rk.replace(/^# .*\n/, ''));
let head = fs.readFileSync(W + 'OPEN-RISKS-head.md', 'utf8').replace(/\r/g, '');
fs.writeFileSync(P + 'OPEN-RISKS.md', head + '\n' + rk.trim() + '\n\nDONE ' + stamp + '\n');
const pr = fs.readFileSync(P + 'PRINCIPLES.md', 'utf8').replace(/DONE 2026-12-05 \(time on DEFINITION\.md's done line\)/, 'DONE ' + stamp);
fs.writeFileSync(P + 'PRINCIPLES.md', pr);
console.log('mapped', n, 'status', JSON.stringify(st), 'OR', /OPEN|UNSETTLED/.test(scope) ? 'scope has OPEN/UNSETTLED' : 'scope clean');

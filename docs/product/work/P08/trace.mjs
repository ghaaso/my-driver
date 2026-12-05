import fs from 'fs';
const root = process.argv[2];
const papers = ['LOCATION-PRESENCE','INTEGRITY','FUEL-MILEAGE','FACE-CHECKS','WORKFLOW','PAY-LEDGER','REWARDS','PRIVACY'];
const text = Object.fromEntries(papers.map(p => [p, fs.readFileSync(`${root}/docs/product/design/${p}.md`,'utf8').split(/\r?\n/)]));
const reqRe = /\b(MOV|INT|FUEL|FACE|WF|PAY|RWD|PRV)-\d+\b/g;
function rows(file) {
  const out = [];
  fs.readFileSync(file,'utf8').split(/\r?\n/).forEach((l,i) => {
    if (!l.startsWith('|')) return;
    const c = l.split('|').map(s => s.trim());
    const id = c[1].replace(/\*/g,'');
    if (!/^[A-Z]/.test(id) || !c.includes('R1')) return;
    const ownerCol = c.find(x => /^P2\d|^architecture/.test(x)) || '';
    out.push({id, line:i+1, owner:ownerCol});
  });
  return out;
}
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const res = [];
let untraced = 0;
for (const [src,file] of [['PL','docs/product/EMS-PORT-LEDGER.md'],['GS','docs/product/EMS-GAP-SCAN.md']]) {
  for (const r of rows(`${root}/${file}`)) {
    const re = new RegExp(`(^|[^A-Za-z0-9.-])${esc(r.id)}(?![0-9a-z]|\\.\\d)`);
    const hits = []; const reqs = new Set(); let laterHit = false;
    for (const p of papers) text[p].forEach((l,i) => {
      if (re.test(l)) { hits.push(`${p}:${i+1}`); (l.match(reqRe)||[]).forEach(x=>reqs.add(x)); if (/\blater\b/i.test(l)) laterHit = true; }
    });
    if (!hits.length) untraced++;
    res.push(`| ${src} ${r.id} | ${src}:${r.line} | ${r.owner} | ${[...reqs].join(', ')||'—'} | ${laterHit?'yes':''} | ${hits.slice(0,6).join(' ')}${hits.length>6?' …':''} |`);
  }
}
console.log('rows', res.length, 'with no citing line', untraced);
fs.writeFileSync(`${root}/docs/product/work/P08/trace.md`, '| Row | Line | Owner | Requirement ids on lines citing it | "later" on a citing line | Citing lines |\n|---|---|---|---|---|---|\n'+res.join('\n')+'\n');

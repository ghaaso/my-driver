// Tests for the driver Pay pages (ids dui_pay_001-004). No network, no npm, no browser.
// Run: node prototype/driver-ui/test/pay.test.mjs
// The pages run in a vm context with a small fake DOM and a minimal fake `MD` (the same
// technique as prototype/owner-ui/test/bridge.test.mjs). The real, unchanged components.js of
// the owner UI is loaded for MD.ui and MD.fmt. The shell's files are not needed.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ownerRoot = path.resolve(root, '..', 'owner-ui');
const readFile = (p) => fs.readFileSync(p, 'utf8');
const componentsSrc = readFile(path.join(ownerRoot, 'js', 'components.js'));
const paySrc = readFile(path.join(root, 'js', 'pages', 'pay.js'));
const standInSrc = readFile(path.join(root, 'data', 'stand-in-pay.js'));

let failed = 0;
function check(id, name, fn) {
  try { fn(); console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}
function yes(cond, what) { if (!cond) throw new Error(what); }
function has(text, part, what) { yes(text.indexOf(part) >= 0, (what || 'text') + ' lacks ' + JSON.stringify(part) + ' in: ' + text.slice(0, 400)); }
function lacks(text, part, what) { yes(text.indexOf(part) < 0, (what || 'text') + ' must not contain ' + JSON.stringify(part) + ' in: ' + text.slice(0, 400)); }

/* ---------------------------------------------------------------- fake DOM */
class TextNode {
  constructor(t) { this.nodeType = 3; this.data = String(t); this.parentNode = null; this.children = []; }
  get textContent() { return this.data; }
}
class El {
  constructor(tag, doc) {
    this.tag = String(tag).toLowerCase(); this.nodeType = 1; this.children = []; this.attrs = {}; this.listeners = {};
    this.parentNode = null; this.className = ''; this.hidden = false; this.disabled = false; this.style = {}; this._value = ''; this.doc = doc;
  }
  appendChild(c) { if (c.parentNode) c.parentNode.removeChild(c); c.parentNode = this; this.children.push(c); return c; }
  removeChild(c) { const i = this.children.indexOf(c); if (i >= 0) { this.children.splice(i, 1); c.parentNode = null; } return c; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  set textContent(v) { this.children.forEach((c) => { c.parentNode = null; }); this.children = []; if (v !== '' && v != null) this.appendChild(new TextNode(v)); }
  get textContent() { return this.children.map((c) => c.textContent).join(''); }
  set innerHTML(v) { this.children = []; this._html = v; }
  get innerHTML() { return this._html || ''; }
  setAttribute(k, v) { if (k === 'class') this.className = String(v); else { this.attrs[k] = String(v); if (k === 'value') this._value = String(v); } }
  getAttribute(k) { if (k === 'class') return this.className; return k in this.attrs ? this.attrs[k] : null; }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
  dispatch(type, ev) {
    if (type === 'click' && this.disabled) return;
    (this.listeners[type] || []).forEach((f) => f(Object.assign({ type, key: '', preventDefault() {}, target: this }, ev || {})));
  }
  click() { this.dispatch('click'); }
  get value() { return this._value; }
  set value(v) { this._value = String(v); }
  focus() { this.doc.activeElement = this; }
  get classList() {
    const self = this;
    return {
      add(c) { if (!self.className.split(' ').includes(c)) self.className = (self.className + ' ' + c).trim(); },
      remove(c) { self.className = self.className.split(' ').filter((x) => x && x !== c).join(' '); },
      toggle() {}, contains(c) { return self.className.split(' ').includes(c); }
    };
  }
  querySelectorAll(sel) { return all(this).filter((n) => n !== this && matches(n, sel)); }
  querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
}
function matches(n, sel) {
  if (n.nodeType !== 1) return false;
  let m = /^\.([\w-]+)$/.exec(sel);
  if (m) return n.className.split(' ').includes(m[1]);
  m = /^\[([\w-]+)="([^"]*)"\]$/.exec(sel);
  if (m) return n.getAttribute(m[1]) === m[2];
  return n.tag === sel;
}
function all(node) {
  const out = [node];
  (node.children || []).forEach((c) => { all(c).forEach((x) => out.push(x)); });
  return out;
}
function makeDocument() {
  const doc = { activeElement: null };
  doc.createElement = (t) => new El(t, doc);
  doc.createElementNS = (ns, t) => new El(t, doc);
  doc.createTextNode = (t) => new TextNode(t);
  doc.head = new El('head', doc);
  doc.body = new El('body', doc);
  doc.documentElement = new El('html', doc);
  doc.getElementById = (id) => all(doc.head).concat(all(doc.body)).find((n) => n.nodeType === 1 && n.getAttribute('id') === id) || null;
  return doc;
}

/* ---------------------------------------------------------------- the fake shell and the page loader */
function makeMD(document, log) {
  const MD = { lang: 'en', pages: {} };
  const isNode = (x) => !!x && typeof x === 'object' && typeof x.nodeType === 'number';
  const isDict = (x) => !!x && typeof x === 'object' && !isNode(x) && !Array.isArray(x) && ('en' in x || 'ur' in x);
  MD.isNode = isNode; MD.isDict = isDict;
  MD.t = (d) => (d == null ? '' : typeof d !== 'object' ? String(d) : d[MD.lang] || d.en || '');
  MD.append = (parent, c) => {
    if (c == null || c === false) return parent;
    if (Array.isArray(c)) { c.forEach((x) => MD.append(parent, x)); return parent; }
    if (isNode(c)) { parent.appendChild(c); return parent; }
    if (isDict(c)) { parent.appendChild(document.createTextNode(MD.t(c))); return parent; }
    parent.appendChild(document.createTextNode(String(c)));
    return parent;
  };
  MD.h = (tag, attrs, kids) => {
    const e = document.createElement(tag);
    if (attrs) {
      for (const k of Object.keys(attrs)) {
        const v = attrs[k];
        if (v == null || v === false) continue;
        if (k === 'class') e.className = v;
        else if (k === 'text') e.textContent = v;
        else if (k.slice(0, 2) === 'on' && typeof v === 'function') e.addEventListener(k.slice(2), v);
        else if (v === true) e.setAttribute(k, '');
        else e.setAttribute(k, v);
      }
    }
    if (kids != null) MD.append(e, kids);
    return e;
  };
  MD.icon = (name) => { const s = document.createElementNS('svg', 'svg'); s.setAttribute('class', 'md-ico'); return s; };
  MD.registerPage = (id, def) => { MD.pages[id] = def; };
  MD.go = (id, params) => { log.go.push([id, params]); };
  MD.toast = (x) => { log.toast.push(MD.isDict(x) || typeof x !== 'object' ? MD.t(x) : MD.t(x.text)); };
  MD.push = (o) => { log.push.push(o); };
  MD.rerender = () => {};
  return MD;
}

// opts: {snapshot, offline, ffi(log), lang, native}
function boot(opts) {
  opts = opts || {};
  const document = makeDocument();
  const log = { go: [], toast: [], handle: [], query: [], push: [] };
  const ctx = vm.createContext({ console, setTimeout() { return 0; }, clearTimeout() {}, document });
  ctx.window = ctx;
  const MD = makeMD(document, log);
  MD.lang = opts.lang || 'en';
  ctx.MD = MD;
  vm.runInContext(componentsSrc, ctx, { filename: 'components.js' });
  vm.runInContext(paySrc, ctx, { filename: 'pay.js' });
  let W = null;
  if (opts.snapshot) {
    vm.runInContext(standInSrc, ctx, { filename: 'stand-in-pay.js' });
    W = { snapshot: opts.snapshot, autoDecide: false, offline: !!opts.offline };
    ctx.MD_FFI = {
      query(id, p) {
        const f = ctx.MD_STUB_VIEWS[id];
        if (!f) throw new Error('unknown view ' + id);
        log.query.push(id);
        const o = f(W, p || {});
        return o === undefined ? null : o;
      },
      handle(c) {
        log.handle.push(JSON.parse(JSON.stringify(c)));
        const f = ctx.MD_STUB_CMDS[c.cmd];
        return f ? f(c, W) : { ok: false, error: 'unknown_command', effects: [] };
      }
    };
  } else if (opts.ffi) {
    ctx.MD_FFI = opts.ffi(log);
  }
  return {
    ctx, MD, document, log, W,
    page: (id, params) => MD.pages[id].render(params || {}, {}),
    ffi: ctx.MD_FFI
  };
}
// a scripted bridge: views is {id: object | function(params)}, every command is recorded and answered ok
function scripted(views, answer) {
  return (log) => ({
    query(id, p) { log.query.push(id); const v = views[id]; return typeof v === 'function' ? v(p || {}) : (v === undefined ? null : v); },
    handle(c) { log.handle.push(JSON.parse(JSON.stringify(c))); return answer ? answer(c) : { ok: true, effects: [] }; }
  });
}

const text = (n) => n.textContent.replace(/\s+/g, ' ').trim();
const els = (n, tag) => all(n).filter((x) => x.nodeType === 1 && (!tag || x.tag === tag));
const buttons = (n) => els(n, 'button');
const byLabel = (n, label) => buttons(n).filter((b) => text(b) === label);
function tap(n, label) {
  const b = byLabel(n, label);
  if (!b.length) throw new Error('no button "' + label + '" in: ' + buttons(n).map(text).join(' | '));
  b[0].click();
  return b[0];
}
const withClass = (n, cls) => all(n).filter((x) => x.nodeType === 1 && x.className.split(' ').includes(cls));
const inputsIn = (n) => all(n).filter((x) => x.nodeType === 1 && ['input', 'textarea', 'select'].includes(x.tag));

/* sample views for the scripted bridge */
const T = (en, ur) => ({ en, ur });
const PAYMENT = { kind: 'payment', id: 'pm-1', amount: 54200, method: 'bank', masked: '••• 4821', date: '2026-12-30' };
const baseFigures = { earned: 55000, deductions: 800, advances: 0, owed: 54200 };
function payView(answer, extra) {
  return Object.assign({ neutral: false, lastSyncMin: 0, period: { from: '2026-12-01', to: '2026-12-30', label: T('1–30 Dec', '1–30 دسمبر') }, answer,
    figures: baseFigures, lines: [{ id: 'l1', label: T('Base pay', 'بنیادی تنخواہ'), amount: 55000, source: T('Pay settings', 'تنخواہ کی ترتیب') }],
    advance: { state: 'can', available: 22000 }, book: [] }, extra || {});
}

/* ================================================================ dui_pay_001 */
check('dui_pay_001', 'payday: the answer card shows the payment with Received and Not received; Received sends payment_answer', () => {
  // scripted bridge: one answer card, two buttons, the right commands
  const a = boot({ ffi: scripted({ pay: payView(PAYMENT) }) });
  const p = a.page('pay');
  const t = text(p);
  has(t, 'Payment from your owner'); has(t, 'Rs 54,200'); has(t, 'Bank'); has(t, '••• 4821');
  eq(withClass(p, 'pay-answer').length, 1, 'one answer card only');
  yes(byLabel(p, 'Received').length === 1 && byLabel(p, 'Not received').length === 1, 'both answer buttons');
  tap(p, 'Received');
  eq(a.log.handle, [{ cmd: 'payment_answer', id: 'pm-1', answer: 'received' }], 'Received command');
  const b = boot({ ffi: scripted({ pay: payView(PAYMENT) }) });
  tap(b.page('pay'), 'Not received');
  eq(b.log.handle, [{ cmd: 'payment_answer', id: 'pm-1', answer: 'notReceived' }], 'Not received command');

  // priority: payment, then statement, then notice, then nothing; unknown stays neutral
  const st = { kind: 'statement', id: 'st-1', label: T('Statement · 1–30 Dec', 'گوشوارہ'), earned: 55000, deductions: 800, paid: 54200 };
  const c = boot({ ffi: scripted({ pay: payView(st) }) });
  const pc = c.page('pay'); const tc = text(pc);
  has(tc, 'Statement · 1–30 Dec'); has(tc, 'Rs 55,000'); has(tc, '−Rs 800'); has(tc, 'Rs 54,200');
  tap(pc, 'Confirmed');
  eq(c.log.handle, [{ cmd: 'statement_answer', id: 'st-1', answer: 'confirmed' }], 'statement command');
  tap(boot({ ffi: scripted({ pay: payView(st) }) }).page('pay'), 'Not confirmed');
  const d = boot({ ffi: scripted({ pay: payView({ kind: 'notice', id: 'nt-1', amount: 800, title: T('Late start · Tue', 'x'), date: '2026-12-08' }) }) });
  const pd = d.page('pay'); has(text(pd), 'A deduction of Rs 800'); tap(pd, 'Read it');
  eq(d.log.go, [['pay-notice', { id: 'nt-1' }]], 'Read it opens the notice');
  has(text(boot({ ffi: scripted({ pay: payView({ kind: 'none' }) }) }).page('pay')), 'Nothing to answer');
  const un = text(boot({ ffi: scripted({ pay: payView(null) }) }).page('pay'));
  has(un, 'Not known yet'); lacks(un, 'Nothing to answer', 'unknown answer is not "nothing"');

  // earned and owed are two separate figures; both actions and the book link are on the page
  const e = boot({ snapshot: 'ordinaryDay' }); const pe = e.page('pay'); const te = text(pe);
  eq(withClass(pe, 'pay-fig').length, 2, 'two figures');
  has(te, 'Earned'); has(te, 'Owed to you'); has(te, 'Rs 33,000'); has(te, 'Rs 32,200');
  byLabel(pe, 'Ask advance')[0].click(); byLabel(pe, 'Add expense')[0].click(); tap(pe, 'See the whole book');
  eq(e.log.go.map((x) => x[0]), ['advance', 'expense', 'pay-book'], 'links');

  // walk through the payday snapshot on the stand-in: payment -> statement -> nothing
  const w = boot({ snapshot: 'payday' }); const pw = w.page('pay');
  has(text(pw), 'Payment from your owner'); has(text(pw), 'Rs 54,200');
  tap(pw, 'Received');
  eq(w.log.handle[0], { cmd: 'payment_answer', id: 'pm-1', answer: 'received' }, 'stand-in payment command');
  has(text(pw), 'Statement · 1–30 Dec'); lacks(text(pw), 'Payment from your owner', 'payment card replaced');
  tap(pw, 'Confirmed');
  eq(w.log.handle[1], { cmd: 'statement_answer', id: 'st-1', answer: 'confirmed' }, 'stand-in statement command');
  has(text(pw), 'Nothing to answer');
  eq(w.W.pay.payments[0].answer, 'received', 'stand-in recorded the answer');

  // payment and statement pages: to answer, answered yes, answered no
  const pg = (ans) => text(boot({ ffi: scripted({ payment: Object.assign({ id: 'pm-1', amount: 54200, method: 'raast', masked: '••• 4821', date: '2026-12-30', ref: 'R1', answer: ans }) }) }).page('payment', { id: 'pm-1' }));
  const p1 = boot({ ffi: scripted({ payment: { id: 'pm-1', amount: 54200, method: 'bank', masked: '', date: '2026-12-30', answer: 'pending' } }) }).page('payment', { id: 'pm-1' });
  yes(byLabel(p1, 'Received').length === 1, 'payment page to answer');
  has(pg('received'), 'You said: received'); lacks(pg('received'), 'Not received', 'answered yes hides the buttons'); has(pg('received'), 'Raast');
  has(pg('notReceived'), 'You said: not received'); has(pg('notReceived'), 'Your owner has been told.');
  const sg = (ans) => boot({ ffi: scripted({ statement: { id: 'st-1', label: T('Statement · 1–30 Dec', 'x'), earned: 55000, deductions: 800, paid: 54200, answer: ans } }) }).page('statement', { id: 'st-1' });
  yes(byLabel(sg('pending'), 'Confirmed').length === 1, 'statement to answer');
  has(text(sg('confirmed')), 'You confirmed this statement'); has(text(sg('notConfirmed')), 'You did not confirm this statement');
  lacks(text(sg('confirmed')), 'Not confirmed', 'answered statement hides the buttons');
});

/* ================================================================ dui_pay_002 */
check('dui_pay_002', 'opening pay-notice sends notice_seen once; the page has no text input', () => {
  const a = boot({ snapshot: 'ordinaryDay' });
  const p = a.page('pay-notice', { id: 'nt-1' });
  eq(a.log.handle, [{ cmd: 'notice_seen', id: 'nt-1' }], 'notice_seen on open');
  eq(inputsIn(p).length, 0, 'no input, textarea or select');
  yes(all(p).every((n) => n.nodeType !== 1 || n.getAttribute('contenteditable') == null), 'nothing editable');
  const t = text(p);
  has(t, '−Rs 800'); has(t, 'Late start · Tue'); has(t, '08:00'); has(t, '08:15'); has(t, '08:42'); has(t, 'Evidence');
  has(t, 'Your duty started 27 minutes after the shift. Your owner confirmed a deduction.');
  has(t, 'Seen'); has(t, 'This notice has no reply');
  // the notice leaves the answer slot once it is seen, and is not sent a second time
  a.page('pay-notice', { id: 'nt-1' });
  eq(a.log.handle.length, 1, 'notice_seen is not repeated');
  has(text(a.page('pay')), 'Nothing to answer');

  // English | اردو switch: the explanation changes, nothing else is sent
  const b = boot({ snapshot: 'ordinaryDay' });
  const pb = b.page('pay-notice', { id: 'nt-1' });
  const sw = byLabel(pb, 'English').length + byLabel(pb, 'اردو').length;
  eq(sw, 2, 'language switch has both endonyms');
  tap(pb, 'اردو');
  has(text(pb), 'آپ کی ڈیوٹی شفٹ کے 27 منٹ بعد شروع ہوئی'); lacks(text(pb), 'Your duty started 27 minutes', 'english explanation gone');
  has(text(pb), 'Urdu text is a draft');
  yes(withClass(pb, 'pay-text').some((n) => n.getAttribute('dir') === 'rtl' && n.getAttribute('lang') === 'ur'), 'urdu text is right-to-left');
  eq(inputsIn(pb).length, 0, 'no input after the switch');
  tap(pb, 'English');
  has(text(pb), 'Your duty started 27 minutes after the shift.');
  eq(b.log.handle.length, 1, 'switching language sends nothing');

  // a notice that is already seen sends nothing; a withdrawn one says so and strikes the amount
  const c = boot({ snapshot: 'payday' });
  const pc = c.page('pay-notice', { id: 'nt-2' });
  eq(c.log.handle, [], 'already seen: no command');
  has(text(pc), 'Withdrawn by your owner'); has(text(pc), 'Nothing is taken for it.');
  yes(els(pc, 's').some((s) => text(s) === '−Rs 500'), 'withdrawn amount is struck');
  eq(inputsIn(pc).length, 0, 'withdrawn: no input');

  // unknown id: neutral page, no command, no input
  const d = boot({ snapshot: 'ordinaryDay' });
  const pd = d.page('pay-notice', { id: 'nope' });
  has(text(pd), 'Not known yet'); eq(d.log.handle, [], 'unknown id sends nothing'); eq(inputsIn(pd).length, 0, 'unknown: no input');
  const e = boot({ snapshot: 'ordinaryDay' });
  e.page('pay-notice', {}); eq(e.log.handle, [], 'no id sends nothing');
});

/* ================================================================ dui_pay_003 */
check('dui_pay_003', 'advance offers only amounts within what is available and shows an open request instead of asking; expense states', () => {
  // can ask: options above what is available are never offered
  const adv = { state: 'can', available: 12000, options: [10000, 15000, 20000], takenFrom: T('Taken from December pay', 'x'), request: null };
  const a = boot({ ffi: scripted({ advance: adv }) });
  const p = a.page('advance');
  const chips = els(p, 'button').filter((b) => b.className.split(' ').includes('pay-chip'));
  eq(chips.map(text), ['Rs 10,000'], 'only the amount within 12,000');
  has(text(p), 'Rs 12,000'); has(text(p), 'Available now'); has(text(p), 'Of your pay so far');
  eq(inputsIn(p).length, 0, 'no free amount entry');
  const ask = byLabel(p, 'Ask')[0];
  yes(ask && ask.disabled === true, 'Ask is disabled until an amount is chosen'); has(text(p), 'Choose an amount first.');
  chips[0].click();
  const chips2 = els(p, 'button').filter((b) => b.className.split(' ').includes('pay-chip'));
  eq(chips2[0].getAttribute('aria-checked'), 'true', 'chosen chip is marked');
  const ask2 = byLabel(p, 'Ask')[0];
  yes(ask2 && ask2.disabled === false, 'Ask is enabled after a choice');
  ask2.click();
  eq(a.log.handle, [{ cmd: 'advance_request', amount: 10000 }], 'advance_request command');

  // one request already open: it is shown and nothing is asked
  const open = { state: 'open', available: 22000, options: [], takenFrom: T('Taken from December pay', 'x'), request: { id: 'ad-1', amount: 15000, state: 'pending', takenFrom: T('Taken from December pay', 'x') } };
  const b = boot({ ffi: scripted({ advance: open }) });
  const pb = b.page('advance'); const tb = text(pb);
  has(tb, 'Rs 15,000'); has(tb, 'Waiting for your owner'); has(tb, 'Taken from December pay');
  eq(byLabel(pb, 'Ask').length, 0, 'no Ask button');
  eq(els(pb, 'button').filter((x) => x.className.split(' ').includes('pay-chip')).length, 0, 'no chips');
  // nothing available, advances off
  has(text(boot({ ffi: scripted({ advance: { state: 'none', available: 0, options: [], request: null } }) }).page('advance')), 'Nothing to ask for right now');
  const off = boot({ ffi: scripted({ advance: { state: 'off', available: null, options: [], request: null } }) }).page('advance');
  has(text(off), 'Advances are not on'); eq(byLabel(off, 'Ask').length, 0, 'off: not offered');
  // the Pay page does not offer the advance button when advances are off
  const po = boot({ ffi: scripted({ pay: payView({ kind: 'none' }, { advance: { state: 'off', available: null } }) }) }).page('pay');
  eq(byLabel(po, 'Ask advance').length, 0, 'pay page: no Ask advance when off'); eq(byLabel(po, 'Add expense').length, 1, 'Add expense stays');

  // on the stand-in: three chips, ask 15,000, then the open request shows and a second ask is refused
  const w = boot({ snapshot: 'ordinaryDay' });
  const pw = w.page('advance');
  eq(els(pw, 'button').filter((x) => x.className.split(' ').includes('pay-chip')).map(text), ['Rs 10,000', 'Rs 15,000', 'Rs 20,000'], 'video chips');
  tap(pw, 'Rs 15,000'); tap(pw, 'Ask');
  eq(w.log.handle, [{ cmd: 'advance_request', amount: 15000 }], 'stand-in ask');
  has(text(pw), 'Waiting for your owner'); has(text(pw), 'Rs 15,000'); eq(byLabel(pw, 'Ask').length, 0, 'ask replaced by the open request');
  const again = w.ffi.handle({ cmd: 'advance_request', amount: 10000 });
  eq([again.ok, again.error], [false, 'open_request'], 'second request refused');
  const bad = boot({ snapshot: 'ordinaryDay' }).ffi.handle({ cmd: 'advance_request', amount: 25000 });
  eq([bad.ok, bad.error], [false, 'amount_not_offered'], 'amount outside the options refused');
  w.W.pay.advanceReqs[0].state = 'disbursed';
  const pw2 = w.page('advance');
  has(text(pw2), 'Approved'); has(text(pw2), 'Last request');

  // expense: kind chips, amount, receipt tile, who paid, Send; then waiting -> approved -> not approved
  const x = boot({ snapshot: 'payday' });
  x.log.acts = [];
  x.ctx.MDNative = { act(j) { x.log.acts.push(JSON.parse(j)); return 'a1'; } };
  const px = x.page('expense');
  const kindChips = els(px, 'button').filter((b) => b.className.split(' ').includes('pay-chip')).map(text);
  eq(kindChips, ['Parking', 'Toll', 'Other'], 'kinds');
  let send = byLabel(px, 'Send')[0]; yes(send.disabled === true, 'Send disabled at first'); has(text(px), 'Choose what it was for.');
  tap(px, 'Parking');
  send = byLabel(px, 'Send')[0]; yes(send.disabled === true, 'Send disabled without amount'); has(text(px), 'Enter the amount.');
  const input = els(px, 'input')[0];
  eq([input.getAttribute('inputmode'), input.getAttribute('autocomplete'), input.getAttribute('spellcheck')], ['numeric', 'off', 'false'], 'amount input attributes');
  yes(all(px).some((n) => n.nodeType === 1 && n.tag === 'label' && n.getAttribute('for') === 'pay-amount'), 'amount has a label');
  input.value = '1,2a00'; input.dispatch('input');
  eq(input.value, '1200', 'digits only');
  has(text(px), 'Rs 1,200');
  send = byLabel(px, 'Send')[0]; yes(send.disabled === false, 'Send enabled with kind and amount');
  tap(px, 'Take a photo of the receipt');
  x.ctx.MD_actDone('a1', JSON.stringify({ ok: true, ref: 'sample' }));
  has(text(px), 'Receipt photo attached');
  eq(x.log.acts[0].act, 'photo', 'photo act asked'); eq(x.log.acts[0].kind, 'receipt', 'receipt photo');
  tap(px, 'Out of pocket'); tap(px, 'From the float');
  tap(px, 'Send');
  eq(x.log.handle, [{ cmd: 'expense_record', kind: 'parking', amount: 1200, source: 'float', receipt: true }], 'expense_record command');
  // after Send: the request and its status instead of the form
  const ts = text(px);
  has(ts, 'Rs 1,200'); has(ts, 'Parking'); has(ts, 'Receipt photo attached'); has(ts, 'From the float'); has(ts, 'Waiting for your owner');
  eq(byLabel(px, 'Send').length, 0, 'form is replaced by the status');
  const mine = x.W.pay.expenses[x.W.pay.expenses.length - 1];
  eq([mine.state, mine.source, mine.amount], ['waiting', 'float', 1200], 'stand-in holds the request');
  mine.state = 'approved';
  const px2 = x.page('expense');
  has(text(px2), 'Approved'); has(text(px2), 'Counted against the float.');
  mine.source = 'pocket';
  has(text(x.page('expense')), 'Paid back in the next pay run.');
  mine.state = 'notApproved';
  has(text(x.page('expense')), 'Not approved');
  tap(px2, 'Add another expense');
  const pl = text(px2);
  has(pl, 'Sent before'); has(pl, 'Not approved'); has(pl, 'Your owner did not approve this one. Nothing will be paid back.'); has(pl, 'Approved');
  eq(byLabel(px2, 'Send').length, 1, 'form is back');
  // offline: the command is queued and the page says so
  const o = boot({ snapshot: 'ordinaryDay', offline: true });
  const po2 = o.page('expense'); tap(po2, 'Other');
  const inp = els(po2, 'input')[0]; inp.value = '300'; inp.dispatch('input'); tap(po2, 'Send');
  has(text(po2), 'Saved · sends when online'); has(o.log.toast.join(' | '), 'Saved · sends when online');
  const bad2 = o.ffi.handle({ cmd: 'expense_record', kind: 'toll', amount: 0, source: 'pocket' });
  eq([bad2.ok, bad2.error], [false, 'bad_amount'], 'zero amount refused');
});

/* ================================================================ dui_pay_004 */
check('dui_pay_004', 'a null pay figure renders neutral, not Rs 0; book keeps voided rows struck with their reason', () => {
  const noRs0 = (t, what) => yes(!/Rs\s*0(?![\d,])/.test(t), (what || 'text') + ' shows Rs 0: ' + t.slice(0, 300));
  // pay page with null figures
  const a = boot({ ffi: scripted({ pay: payView({ kind: 'none' }, { figures: { earned: null, deductions: null, advances: null, owed: null }, lines: [{ id: 'l', label: T('Base pay', 'x'), amount: null, source: null }] }) }) });
  const t = text(a.page('pay'));
  has(t, '–'); has(t, 'Not known yet'); noRs0(t, 'pay page'); has(t, 'Earned'); has(t, 'Owed to you');
  // one figure known, the other null: only the null one is neutral
  const b = boot({ ffi: scripted({ pay: payView({ kind: 'none' }, { figures: { earned: 33000, deductions: 800, advances: 0, owed: null } }) }) });
  const pb = b.page('pay'); const tb = text(pb);
  has(tb, 'Rs 33,000'); noRs0(tb, 'half known'); has(tb, 'Not known yet');
  eq(withClass(pb, 'pay-fig').map((n) => /Rs/.test(text(n))), [true, false], 'earned known, owed neutral');
  // bridge gone or not synced: neutral, never a guessed state
  const c = boot({ ffi: scripted({}) });
  const tc = text(c.page('pay')); has(tc, 'Not known yet'); noRs0(tc, 'no bridge'); lacks(tc, 'Nothing to answer', 'no guessed answer');
  const f = boot({ snapshot: 'fresh' });
  const pf = f.page('pay'); const tf = text(pf);
  has(tf, 'Not known yet'); noRs0(tf, 'fresh snapshot'); lacks(tf, 'Nothing to answer', 'fresh: no guessed answer'); eq(byLabel(pf, 'Ask advance').length, 0, 'fresh: no advance');
  eq(byLabel(pf, 'Received').length + byLabel(pf, 'Confirmed').length, 0, 'fresh: nothing to answer offered');

  // the book: voided rows struck with the reason, null amount neutral, by date and reversible
  const w = boot({ snapshot: 'payday' });
  const pb2 = w.page('pay-book'); const tw = text(pb2);
  const struck = els(pb2, 's').map(text);
  yes(struck.includes('Parking · entered twice') && struck.includes('Late start · Mon'), 'voided labels struck: ' + struck.join(' | '));
  yes(struck.includes('Rs 1,200') && struck.includes('−Rs 500'), 'voided amounts struck: ' + struck.join(' | '));
  has(tw, 'Cancelled'); has(tw, 'Reason: Entered twice by mistake.'); has(tw, 'Reason: Your owner withdrew it.');
  has(tw, 'Rs 55,000'); has(tw, '−Rs 800'); has(tw, 'Rs 54,200');
  const heads = () => els(pb2, 'h2').map(text);
  eq(heads()[0], 'Wed 30 Dec', 'newest date first');
  tap(pb2, 'Oldest first');
  eq(heads()[0], 'Tue 1 Dec', 'oldest date first after the switch');
  tap(pb2, 'Newest first');
  eq(heads()[0], 'Wed 30 Dec', 'and back');
  // a row of a deduction opens its notice
  const rowBtn = withClass(pb2, 'pay-line').filter((n) => n.getAttribute('role') === 'button');
  yes(rowBtn.length === 2, 'two rows with a notice open it');
  rowBtn[0].click(); eq(w.log.go[w.log.go.length - 1][0], 'pay-notice', 'row opens the notice');
  const nb = boot({ ffi: scripted({ 'pay-book': { owed: null, rows: [{ id: 'r', date: '2026-12-05', label: T('Base pay', 'x'), amount: null, kind: 'earn', note: null, voided: false, reason: null }] } }) });
  const tn = text(nb.page('pay-book')); has(tn, '–'); has(tn, 'Not known yet'); noRs0(tn, 'null book row');
  has(text(boot({ ffi: scripted({ 'pay-book': { owed: 0, rows: [] } }) }).page('pay-book')), 'Nothing is written in the book yet.');

  // money: integer PKR, 3-digit grouping, minus sign; Urdu page keeps Latin digits and right-to-left text
  const m = boot({ ffi: scripted({ pay: payView(PAYMENT, { figures: { earned: 1234567, deductions: 800, advances: 0, owed: 1233767 } }) }) });
  const tm = text(m.page('pay')); has(tm, 'Rs 1,234,567'); has(tm, 'Rs 1,233,767');
  const ur = boot({ lang: 'ur', snapshot: 'payday' });
  const tu = text(ur.page('pay')); has(tu, 'تنخواہ کی کتاب'); has(tu, 'Rs 54,200'); has(tu, 'مل گئی'); has(tu, 'نہیں ملی');
  const exp = text(boot({ lang: 'ur', snapshot: 'payday' }).page('expense')); has(exp, 'پارکنگ'); has(exp, 'بھیجیں');
  // every page is registered under the Pay tab with a title
  for (const id of ['pay', 'pay-notice', 'payment', 'statement', 'advance', 'expense', 'pay-book']) {
    const def = boot({ snapshot: 'ordinaryDay' }).MD.pages[id];
    yes(def && def.tab === 'pay' && def.title && typeof def.render === 'function', 'page ' + id + ' registered with tab pay');
  }
});

console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_pay_001-004)');
process.exit(failed ? 1 : 0);

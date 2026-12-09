// Tests for the driver UI Me tab (ids dui_me_001-004; dui_me_005-006 cover the other states and the stand-in).
// No network, no npm, no browser: a small fake DOM runs the owner shell's helpers (MD.h, MD.t, MD.registerPage),
// the owner UI's components.js (reused unchanged by the driver shell), data/stand-in-me.js and js/pages/me.js.
// Run: node prototype/driver-ui/test/me.test.mjs
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ownerRoot = path.resolve(root, '../owner-ui');
const readMine = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const readOwner = (p) => fs.readFileSync(path.join(ownerRoot, p), 'utf8');
const SRC = {
  shell: readOwner('js/shell.js'),
  components: readOwner('js/components.js'),
  standIn: readMine('data/stand-in-me.js'),
  me: readMine('js/pages/me.js')
};

let failed = 0;
const pending = [];
function check(id, name, fn) {
  pending.push((async () => {
    try { await fn(); console.log('ok   ' + id + ' ' + name); }
    catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
  })());
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}
function ok(c, what) { if (!c) throw new Error(what || 'check failed'); }

/* ---------------------------------------------------------------- fake DOM */
function textNode(t) { return { nodeType: 3, textContent: String(t), children: [], parent: null }; }
function matchesOne(n, sel) {
  if (n.nodeType !== 1) return false;
  const re = /^([a-zA-Z][\w-]*)?((?:\.[\w-]+|\[[\w-]+(?:=(?:"[^"]*"|[^\]]*))?\])*)$/.exec(sel.trim());
  if (!re) return false;
  if (re[1] && re[1].toLowerCase() !== n.tag.toLowerCase()) return false;
  const rest = re[2] || '';
  const parts = rest.match(/\.[\w-]+|\[[^\]]+\]/g) || [];
  for (const p of parts) {
    if (p[0] === '.') { if (!n._cls.has(p.slice(1))) return false; }
    else {
      const m = /^\[([\w-]+)(?:=(?:"([^"]*)"|([^\]]*)))?\]$/.exec(p);
      const v = n.getAttribute(m[1]);
      if (v === null) return false;
      const want = m[2] !== undefined ? m[2] : m[3];
      if (want !== undefined && v !== want) return false;
    }
  }
  return true;
}
function el(tag) {
  const e = {
    nodeType: 1, tag, children: [], parent: null, attrs: {}, style: {}, listeners: {}, _cls: new Set(), hidden: false, disabled: false, value: '',
    get className() { return [...this._cls].join(' '); },
    set className(v) { this._cls = new Set(String(v).split(/\s+/).filter(Boolean)); },
    classList: {
      add(...c) { c.forEach((x) => e._cls.add(x)); }, remove(...c) { c.forEach((x) => e._cls.delete(x)); },
      toggle(c, f) { if (f === undefined ? !e._cls.has(c) : f) e._cls.add(c); else e._cls.delete(c); }, contains(c) { return e._cls.has(c); }
    },
    setAttribute(k, v) { this.attrs[k] = String(v); if (k === 'class') this.className = v; if (k === 'disabled') this.disabled = true; },
    getAttribute(k) { return Object.prototype.hasOwnProperty.call(this.attrs, k) ? this.attrs[k] : null; },
    removeAttribute(k) { delete this.attrs[k]; if (k === 'disabled') this.disabled = false; },
    appendChild(c) { if (c.parent) c.parent.removeChild(c); c.parent = this; this.children.push(c); return c; },
    removeChild(c) { const i = this.children.indexOf(c); if (i >= 0) this.children.splice(i, 1); c.parent = null; return c; },
    remove() { if (this.parent) this.parent.removeChild(this); },
    get textContent() { return this.children.map((c) => c.textContent).join(''); },
    set textContent(v) { this.children.forEach((c) => { c.parent = null; }); this.children = []; if (v !== '' && v != null) this.appendChild(textNode(v)); },
    set innerHTML(v) { this.children = []; this._html = v; },
    get innerHTML() { return this._html || ''; },
    addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); },
    removeEventListener() {},
    dispatch(t, ev) { (this.listeners[t] || []).slice().forEach((f) => f(Object.assign({ type: t, preventDefault() {}, stopPropagation() {} }, ev || {}))); },
    click() { if (!this.disabled) this.dispatch('click'); },
    focus() {},
    querySelectorAll(sel) {
      const sels = sel.split(',').map((s) => s.trim());
      const out = [];
      (function walk(n) { n.children.forEach((c) => { if (c.nodeType === 1) { if (sels.some((s) => matchesOne(c, s))) out.push(c); walk(c); } }); })(this);
      return out;
    },
    querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
  };
  return e;
}
function fakeDocument() {
  const head = el('head'), body = el('body');
  return {
    head, body, documentElement: el('html'),
    createElement: el, createElementNS: (ns, t) => el(t), createTextNode: textNode,
    querySelector(sel) { return head.querySelector(sel) || body.querySelector(sel); },
    querySelectorAll(sel) { return head.querySelectorAll(sel).concat(body.querySelectorAll(sel)); },
    addEventListener() {}, removeEventListener() {}, activeElement: null
  };
}
const text = (n) => n.textContent.replace(/ /g, ' ');   // the owner components put a no-break space after Rs and in times
function walk(n, f) { f(n); (n.children || []).forEach((c) => walk(c, f)); }
function findAll(n, pred) { const out = []; walk(n, (x) => { if (x.nodeType === 1 && pred(x)) out.push(x); }); return out; }
function buttons(n) { return findAll(n, (x) => x.tag === 'button'); }
function pressables(n) { return findAll(n, (x) => x.tag === 'button' || x.getAttribute('role') === 'button'); }
function btn(n, label) { return buttons(n).filter((b) => text(b).trim() === label); }
function press(n, label) {
  const hit = btn(n, label)[0] || pressables(n).filter((b) => text(b).indexOf(label) >= 0)[0];
  if (!hit) throw new Error('no button "' + label + '" in: ' + text(n).slice(0, 300));
  hit.click();
}
const tick = async () => { for (let i = 0; i < 4; i++) await new Promise((r) => setImmediate(r)); };

/* ---------------------------------------------------------------- the booted app */
const STATES = ['fresh', 'joining', 'waiting', 'ordinaryDay', 'payday'];
const clone = (o) => JSON.parse(JSON.stringify(o));

function boot(stateName, opts) {
  opts = opts || {};
  const document = fakeDocument();
  const timers = [];
  const win = {};
  win.window = win;
  Object.assign(win, {
    document, console, JSON, Date, Math, Object, Array, String, Number, Error, Promise,
    setTimeout: (fn, ms) => { timers.push({ fn, ms }); return timers.length; }, clearTimeout() {}
  });
  const ctx = vm.createContext(win);
  const run = (src, name) => vm.runInContext(src, ctx, { filename: name });
  run(SRC.shell, 'shell.js');
  run(SRC.components, 'components.js');
  win.MD_STUB_VIEWS = {}; win.MD_STUB_CMDS = {};                 // the shell's registries
  run(SRC.standIn, 'stand-in-me.js');
  const MD = win.MD;

  const W = { stateName, date: '2026-12-09', offline: !!opts.offline };
  const log = [];            // every command the pages sent
  const acts = [];           // every device act the pages asked for
  const toasts = [], confirms = [], notices = [], goes = [];
  const state = { confirmAnswer: true, actResult: { ok: true }, queryBroken: false };
  win.MD_FFI = {
    query(id, params) {
      if (state.queryBroken) throw new Error('offline');
      const fn = win.MD_STUB_VIEWS[id];
      if (!fn) throw new Error('unknown view ' + id);
      const out = fn(W, params || {});
      return out === undefined ? null : out;
    },
    handle(c) {
      log.push(clone(c));
      const fn = win.MD_STUB_CMDS[c.cmd];
      if (!fn) return { ok: false, error: 'unknown_command:' + c.cmd, effects: [] };
      try {
        // the shell's handle(): an array or {effects, id}; queued while offline unless the command is local only
        const r = fn(c, W);
        const obj = r && !Array.isArray(r) ? r : null;
        const out = { ok: true, effects: (Array.isArray(r) ? r : (obj && obj.effects) || []).slice() };
        if (obj && obj.id != null) out.id = obj.id;
        if (W.offline && c.cmd !== 'export') out.queued = true;
        return out;
      } catch (e) { return { ok: false, error: e.variant || e.message, effects: [] }; }
    }
  };

  const container = el('div');
  let cur = null;
  function mount() {
    const reg = MD.pages[cur.id];
    if (!reg) throw new Error('page not registered: ' + cur.id);
    const node = reg.render(cur.params, { data: win.MD_FFI, lang: MD.lang, state: stateName });
    node.classList.add('md-page');
    container.textContent = '';
    container.appendChild(node);
    return node;
  }
  MD.go = (id, params) => { goes.push([id, params || {}]); cur = { id, params: params || {} }; if (MD.pages[id]) mount(); };
  MD.rerender = () => { if (cur && MD.pages[cur.id]) mount(); };
  MD.back = () => {};
  MD.setLang = (l) => { MD.lang = l; MD.rerender(); };
  MD.toast = (x) => { toasts.push(typeof x === 'object' && x && !x.nodeType ? MD.t(x.text || x) : MD.t(x)); };
  MD.confirm = (o) => { confirms.push(o); return Promise.resolve(state.confirmAnswer); };
  MD.notice = (o) => { notices.push(o); return Promise.resolve(); };
  MD.act = (a) => { acts.push(clone(a)); return Promise.resolve(state.actResult); };

  run(SRC.me, 'me.js');
  return {
    win, MD, W, log, acts, toasts, confirms, notices, goes, timers, state, container,
    go(id, params) { MD.go(id, params); return container; },
    page() { return container; },
    lastCmd() { return log[log.length - 1]; }
  };
}
const entries = (c) => c.querySelectorAll('[data-me-entry]');
const SKIP_WORDS = /undefined|NaN|\[object|null/;

/* ================================================================ dui_me_001 */
check('dui_me_001', 'me holds at most four entries; goal offer shows Accept and Not now; Accept sends goal_answer', async () => {
  // every world: at most four entries
  for (const s of STATES) {
    const t = boot(s);
    t.go('me');
    ok(entries(t.container).length <= 4, s + ': more than four entries');
  }
  const t = boot('ordinaryDay');
  t.go('me');
  eq(entries(t.container).map((e) => e.getAttribute('data-me-entry')), ['goal', 'rewards', 'leave', 'more'], 'four grouped entries');
  const more = entries(t.container)[3];
  eq(findAll(more, (x) => x.getAttribute('role') === 'button').length, 3, 'the last entry groups my driving, my records, my details');
  const txt = text(t.container);
  ok(txt.indexOf('A goal from your owner') >= 0, 'goal offer title');
  ok(txt.indexOf('Clean on-time days') >= 0 && txt.indexOf('Rs 3,000') >= 0, 'goal text and reward: ' + txt);
  eq(btn(t.container, 'Accept').length, 1, 'one Accept');
  eq(btn(t.container, 'Not now').length, 1, 'one Not now');
  press(t.container, 'Accept');
  await tick();
  eq(t.lastCmd(), { cmd: 'goal_answer', id: 'goal-1', answer: 'accept' }, 'command sent');
  ok(toasts_has(t, 'Goal accepted'), 'toast');
  eq(btn(t.container, 'Accept').length, 0, 'offer is gone after Accept');
  ok(text(t.container).indexOf('My progress') >= 0, 'progress card replaces the offer');
  ok(entries(t.container).length <= 4, 'still at most four');
  // Not now keeps the way back to the offer
  const u = boot('ordinaryDay');
  u.go('me');
  press(u.container, 'Not now');
  await tick();
  eq(u.lastCmd(), { cmd: 'goal_answer', id: 'goal-1', answer: 'not_now' }, 'not_now sent');
  ok(text(u.container).indexOf('You said not now') >= 0, 'snoozed line');
  eq(entries(u.container).length, 4, 'four entries after Not now');
  press(u.container, 'A goal from your owner');
  eq(u.goes[u.goes.length - 1][0], 'goal', 'the card opens the goal page');
  eq(btn(u.container, 'Accept').length, 1, 'Accept is still offered on the goal page');
  ok(text(u.container).indexOf('change your mind') >= 0, 'goal page says it can be changed');
  // a command that fails does not change the page
  const v = boot('ordinaryDay');
  v.go('me');
  v.win.MD_STUB_CMDS.goal_answer = () => { const e = new Error('x'); e.variant = 'Boom'; throw e; };
  press(v.container, 'Accept');
  await tick();
  ok(v.toasts.some((x) => x.indexOf('Couldn’t send') >= 0), 'failure says so');
  eq(btn(v.container, 'Accept').length, 1, 'offer stays');
});
function toasts_has(t, s) { return t.toasts.some((x) => x.indexOf(s) >= 0); }

/* ================================================================ dui_me_002 */
check('dui_me_002', 'leave Send sends leave_request with days and kind and shows waiting', async () => {
  const t = boot('ordinaryDay');
  t.go('leave');
  const view = t.win.MD_FFI.query('leave', {});
  const work = view.days.filter((d) => !d.rest).map((d) => d.date);
  const rest = view.days.filter((d) => d.rest);
  ok(rest.length >= 1, 'a rest day is offered');
  // Send says why it is off
  ok(text(t.container).indexOf('Pick at least one day first.') >= 0, 'reason shown while no day is picked');
  const send0 = btn(t.container, 'Send')[0];
  ok(send0 && send0.disabled, 'Send is off with no day');
  // rest day chip is not selectable
  const chips = () => findAll(t.container, (x) => x.tag === 'button' && x.getAttribute('aria-pressed') !== null);
  const restChip = chips().filter((c) => text(c).indexOf('rest day') >= 0)[0];
  ok(restChip && restChip.disabled, 'rest day chip disabled');
  // pick two days (chips are rebuilt after each tap)
  const dayChip = (iso) => {
    const label = t.win.MD.fmt.dateShort(iso);
    return chips().filter((c) => text(c).indexOf(label) === 0)[0];
  };
  dayChip(work[0]).click();
  dayChip(work[1]).click();
  eq(dayChip(work[0]).getAttribute('aria-pressed'), 'true', 'first day selected');
  eq(dayChip(work[1]).getAttribute('aria-pressed'), 'true', 'second day selected');
  eq(chips().filter((c) => text(c) === 'Casual')[0].getAttribute('aria-pressed'), 'true', 'Casual is the default kind');
  const sendBtn = btn(t.container, 'Send')[0];
  ok(sendBtn && !sendBtn.disabled, 'Send is on with days picked');
  sendBtn.click();
  await tick();
  eq(t.lastCmd(), { cmd: 'leave_request', days: [work[0], work[1]], kind: 'casual' }, 'command sent');
  const after = text(t.container);
  ok(after.indexOf('Waiting for your owner') >= 0, 'shows waiting');
  eq(btn(t.container, 'Send').length, 0, 'no second request while one waits');
  ok(after.indexOf('Casual') >= 0, 'kind shown');
  // the owner answers a few seconds later (prototype): approved, streak note
  eq(t.timers.length, 1, 'one auto-answer timer');
  t.timers[0].fn();
  ok(text(t.container).indexOf('Approved') >= 0, 'approved shows after the answer');
  ok(text(t.container).indexOf('Approved leave does not break your streak.') >= 0, 'streak note');
  eq(btn(t.container, 'Send').length, 1, 'form is back after an answer');

  // sick kind and a not-approved answer
  const u = boot('ordinaryDay');
  u.go('leave');
  const uchips = () => findAll(u.container, (x) => x.tag === 'button' && x.getAttribute('aria-pressed') !== null);
  uchips().filter((c) => text(c).indexOf(u.win.MD.fmt.dateShort(work[2])) === 0)[0].click();
  uchips().filter((c) => text(c) === 'Sick')[0].click();
  btn(u.container, 'Send')[0].click();
  await tick();
  eq(u.lastCmd(), { cmd: 'leave_request', days: [work[2]], kind: 'sick' }, 'sick command');
  u.win.MD_STUB_CMDS.me_simulate({ what: 'leave', outcome: 'notApproved' }, u.W);
  u.MD.rerender();
  ok(text(u.container).indexOf('Not approved') >= 0 && text(u.container).indexOf('call your owner') >= 0, 'not approved text');

  // no network: saved on the phone, marked, never refused
  const w = boot('ordinaryDay', { offline: true });
  w.go('leave');
  const wchips = () => findAll(w.container, (x) => x.tag === 'button' && x.getAttribute('aria-pressed') !== null);
  wchips().filter((c) => text(c).indexOf(w.win.MD.fmt.dateShort(work[0])) === 0)[0].click();
  btn(w.container, 'Send')[0].click();
  await tick();
  ok(text(w.container).indexOf('Saved · sends when online') >= 0, 'offline line');
  ok(text(w.container).indexOf('Waiting for your owner') >= 0, 'still waiting');
  eq(w.timers.length, 0, 'no auto answer while offline');
});

/* ================================================================ dui_me_003 */
check('dui_me_003', 'driving shows each figure beside its own average and no score', async () => {
  const t = boot('ordinaryDay');
  t.go('driving');
  const v = t.win.MD_FFI.query('driving', {});
  eq(v.metrics.length, 9, 'nine figures');
  ok(!('score' in v), 'no score field in the view');
  const rows = t.container.querySelectorAll('[data-metric]');
  eq(rows.length, 9, 'nine rows');
  v.metrics.forEach((m) => {
    const row = rows.filter((r) => r.getAttribute('data-metric') === m.key)[0];
    ok(row, 'row for ' + m.key);
    const rt = text(row);
    const fig = (x, shown) => (shown != null ? shown : typeof x === 'object' ? x.en : String(x));
    ok(rt.indexOf(m.label.en) >= 0, m.key + ': label');
    ok(rt.indexOf('Your 4-week average') >= 0, m.key + ': own average caption');
    ok(rt.indexOf('Your 4-week average ' + fig(m.avg4w, m.avgText)) >= 0, m.key + ': own average ' + fig(m.avg4w, m.avgText) + ' in the same row: ' + rt);
    const val = row.querySelector('.md-row__val');
    ok(val && text(val).indexOf(fig(m.value, m.valueText)) === 0, m.key + ': value ' + fig(m.value, m.valueText));
  });
  const by = (k) => text(rows.filter((r) => r.getAttribute('data-metric') === k)[0]);
  ok(by('braking').indexOf('Above your average') >= 0 && by('braking').indexOf('4.1') >= 0 && by('braking').indexOf('2.3') >= 0, 'harsh braking 4.1 beside 2.3, marked above');
  ok(by('accel').indexOf('Within your average') >= 0, 'harsh acceleration within');
  ok(by('episodes').indexOf('Below your average') >= 0, 'speeding episodes below');
  ok(by('moving').indexOf('14 h 20') >= 0 && by('moving').indexOf('13 h 50') >= 0, 'moving time shown as hours');
  ok(by('distance').indexOf('Within your average') >= 0, 'distance within');
  ok(by('variation').indexOf('Within your average') >= 0, 'speed variation within');
  const all = text(t.container);
  ok(!/score/i.test(all), 'the word score is not on the page');
  ok(all.indexOf('Each figure is beside your own average of the last 4 weeks.') >= 0, 'footnote');
  ok(all.indexOf('This week · your own figures') >= 0, 'heading');
  // Urdu draft renders the same rows
  t.MD.setLang('ur');
  eq(t.container.querySelectorAll('[data-metric]').length, 9, 'nine rows in Urdu');
  ok(!/score/i.test(text(t.container)), 'no score in Urdu');
  // not synced: neutral, never 0
  const n = boot('fresh');
  n.go('driving');
  const nrows = n.container.querySelectorAll('[data-metric]');
  eq(nrows.length, 9, 'still nine rows');
  nrows.forEach((r) => { eq(text(r.querySelector('.md-row__val')), '–', 'neutral value'); ok(text(r).indexOf('Not known yet') >= 0, 'neutral mark'); });
  ok(text(n.container).indexOf('Nothing is wrong') >= 0, 'neutral explanation');
});

/* ================================================================ dui_me_004 */
check('dui_me_004', 'consent withdrawal sends consent_withdraw and states it takes effect at the next duty end', async () => {
  const t = boot('ordinaryDay');
  t.go('details');
  const cards = t.container.querySelectorAll('[data-consent]');
  eq(cards.map((c) => c.getAttribute('data-consent')), ['location', 'photos', 'payRecords'], 'three consents');
  eq(btn(t.container, 'Withdraw').length, 3, 'a Withdraw on each');
  // cancel in the sheet: nothing is sent
  t.state.confirmAnswer = false;
  btn(cards[0], 'Withdraw')[0].click();
  await tick();
  eq(t.log.length, 0, 'declined sheet sends nothing');
  eq(t.confirms.length, 1, 'sheet shown');
  ok(t.confirms[0].body.indexOf('takes effect at the next duty end') >= 0, 'the sheet says it takes effect at the next duty end: ' + t.confirms[0].body);
  ok(t.confirms[0].body.indexOf('Without location you cannot start duty.') >= 0, 'the location sheet says what stops');
  // confirm
  t.state.confirmAnswer = true;
  btn(t.container.querySelectorAll('[data-consent]')[0], 'Withdraw')[0].click();
  await tick();
  eq(t.lastCmd(), { cmd: 'consent_withdraw', purpose: 'location' }, 'command sent');
  const loc = t.container.querySelectorAll('[data-consent]')[0];
  eq(loc.getAttribute('data-consent-state'), 'withdrawing', 'state');
  ok(text(loc).indexOf('Withdrawn · takes effect at the next duty end') >= 0, 'the row states it: ' + text(loc));
  eq(btn(loc, 'Withdraw').length, 0, 'no second withdraw');
  ok(t.toasts.some((x) => x.indexOf('takes effect at the next duty end') >= 0), 'toast states it');
  eq(btn(t.container, 'Withdraw').length, 2, 'the others stay');
  // the duty ends: the withdrawal is in force
  t.win.MD_STUB_CMDS.me_simulate({ what: 'dutyEnd' }, t.W);
  t.MD.rerender();
  eq(t.container.querySelectorAll('[data-consent]')[0].getAttribute('data-consent-state'), 'off', 'off after duty end');
  // Urdu sheet says it too (draft text)
  const u = boot('ordinaryDay');
  u.MD.lang = 'ur';
  u.go('details');
  btn(u.container.querySelectorAll('[data-consent]')[1], 'واپس لیں')[0].click();
  await tick();
  ok(u.confirms[0].body.indexOf('اگلی ڈیوٹی کے اختتام پر نافذ ہوگی') >= 0, 'Urdu sheet text');
  eq(u.lastCmd(), { cmd: 'consent_withdraw', purpose: 'photos' }, 'photos command');
  // offline: saved, marked
  const o = boot('ordinaryDay', { offline: true });
  o.go('details');
  btn(o.container.querySelectorAll('[data-consent]')[2], 'Withdraw')[0].click();
  await tick();
  ok(o.toasts.indexOf('Saved · sends when online') >= 0, 'offline toast');
});

/* ================================================================ dui_me_005 */
check('dui_me_005', 'every page renders in every state, in English and Urdu, with no league, no placeholder text and null shown neutral', async () => {
  const PAGES = ['me', 'goal', 'progress', 'rewards', 'leave', 'driving', 'records', 'details'];
  const variants = [
    [], [{ what: 'goal', to: 'accepted' }], [{ what: 'goal', to: 'reached' }], [{ what: 'goal', to: 'none' }],
    [{ what: 'baseline', to: 'set' }], [{ what: 'licence', state: 'expiring' }], [{ what: 'licence', state: 'expired' }]
  ];
  for (const s of STATES) for (const lang of ['en', 'ur']) for (const sim of variants) for (const p of PAGES) {
    const t = boot(s);
    t.MD.lang = lang;
    sim.forEach((c) => t.win.MD_STUB_CMDS.me_simulate(Object.assign({ cmd: 'me_simulate' }, c), t.W));
    t.go(p);
    const tt = text(t.container);
    const where = s + '/' + lang + '/' + JSON.stringify(sim) + '/' + p;
    ok(tt.trim().length > 0, where + ': empty page');
    ok(!SKIP_WORDS.test(tt), where + ': placeholder text in ' + tt.slice(0, 200));
    ok(!/league/i.test(tt), where + ': league text');
    if (p === 'me') ok(entries(t.container).length <= 4, where + ': more than four entries');
  }
  // states of progress
  let t = boot('ordinaryDay');
  t.go('progress');
  ok(text(t.container).indexOf('Your baseline 74 · provisional') >= 0, 'baseline provisional');
  ok(text(t.container).indexOf('Against your baseline +4') >= 0, 'against baseline');
  ok(text(t.container).indexOf('A goal from your owner') >= 0, 'offered goal reachable from progress');
  t = boot('payday');
  t.go('progress');
  let tt = text(t.container);
  ok(tt.indexOf('Your baseline 74') >= 0 && tt.indexOf('provisional') < 0, 'baseline set');
  ok(tt.indexOf('18 of 24 days') >= 0, 'goal bar 18 of 24');
  ok(tt.indexOf('13 days in a row') >= 0 && tt.indexOf('1 freeze day left this month') >= 0, 'streak and freeze');
  t.win.MD_STUB_CMDS.me_simulate({ what: 'goal', to: 'reached' }, t.W);
  t.MD.rerender();
  tt = text(t.container);
  ok(tt.indexOf('Goal reached') >= 0 && tt.indexOf('Waiting for the review window') >= 0 && tt.indexOf('Rs 3,000') >= 0, 'goal reached waits for the review window: ' + tt);
  press(t.container, 'My rewards');
  eq(t.goes[t.goes.length - 1][0], 'rewards', 'goal reached links to rewards');
  t = boot('fresh');
  t.go('progress');
  ok(text(t.container).indexOf('Your baseline is not known yet') >= 0 && text(t.container).indexOf('–') >= 0, 'fresh: neutral progress');
  // me neutral never 0
  t = boot('fresh');
  t.go('me');
  ok(text(t.container).indexOf('Not known yet') >= 0, 'fresh: me neutral');

  // rewards: four states
  t = boot('payday');
  t.go('rewards');
  eq(t.container.querySelectorAll('[data-reward-group]').map((g) => g.getAttribute('data-reward-group')), ['payable', 'pending', 'paid', 'cancelled'], 'four reward groups in order');
  tt = text(t.container);
  ok(tt.indexOf('Payable · 1 · Rs 3,000') >= 0, 'payable group sum');
  ok(tt.indexOf('Review window closed') >= 0 && tt.indexOf('Waiting for the review window') >= 0, 'payable and pending text');
  ok(tt.indexOf('Approved · Paid in the pay run') >= 0, 'paid text');
  ok(tt.indexOf('A flag was found in the review window.') >= 0, 'cancelled shows its reason');
  press(t.container, 'Read the rules');
  eq(t.notices.length, 1, 'rules sheet');
  t = boot('ordinaryDay');
  t.go('rewards');
  ok(text(t.container).indexOf('No rewards yet') >= 0, 'empty rewards');

  // goal page
  t = boot('ordinaryDay');
  t.go('goal');
  ok(text(t.container).indexOf('Paid after the week closes and the review window.') >= 0, 'goal text');
  press(t.container, 'Accept');
  await tick();
  ok(text(t.container).indexOf('Goal accepted') >= 0, 'goal page after accept');
  t = boot('fresh');
  t.go('goal');
  ok(text(t.container).indexOf('No goal this period') >= 0, 'no goal state');

  // records: the day's sequence, earlier and later, a day with a notice, a rest day, export
  t = boot('ordinaryDay');
  t.go('records');
  tt = text(t.container);
  ok(tt.indexOf('Duty on') >= 0 && tt.indexOf('Home → School') >= 0 && tt.indexOf('Fuel · 28.4 L') >= 0, 'day sequence');
  eq(btn(t.container, 'Later').length, 0, 'no later than today');
  press(t.container, 'Earlier');
  const prevDay = t.win.MD.fmt.dateShort('2026-12-08');
  ok(text(t.container).indexOf(prevDay) >= 0, 'moved to the day before');
  ok(text(t.container).indexOf('Emergency: Breakdown') >= 0, 'previous day content');
  eq(btn(t.container, 'Later').length, 1, 'later is back');
  // a rest day (Sunday 2026-12-06) is empty
  t.go('records', { date: '2026-12-06' });
  ok(text(t.container).indexOf('Nothing recorded on this day') >= 0, 'rest day is empty');
  // the deduction links to its notice
  t.go('records', { date: '2026-12-02' });
  press(t.container, 'Pay notice: late start');
  eq(t.goes[t.goes.length - 1], ['pay-notice', { id: 'pn-1' }], 'deduction opens the pay notice');
  t = boot('fresh');
  t.go('records');
  ok(text(t.container).indexOf('Nothing recorded on this day') >= 0, 'fresh: records empty');
  // export through share_file
  t = boot('ordinaryDay');
  t.go('records');
  press(t.container, 'Export CSV');
  await tick();
  eq(t.lastCmd(), { cmd: 'export', format: 'csv', from: '2026-11-26', to: '2026-12-09' }, 'export command');
  eq(t.acts[0], { act: 'share_file', path: 'exports/my-records-2026-11-26-2026-12-09.csv' }, 'share_file act');
  ok(t.toasts.indexOf('File ready to share') >= 0, 'ready toast');
  press(t.container, 'Export JSON'); await tick();
  press(t.container, 'Export summary'); await tick();
  eq(t.log.filter((c) => c.cmd === 'export').map((c) => c.format), ['csv', 'json', 'summary'], 'three formats');
  eq(t.acts.length, 3, 'three shares');
  t.state.actResult = { ok: false };
  press(t.container, 'Export JSON'); await tick();
  ok(t.toasts.indexOf('Saved on this phone. Sharing did not open.') >= 0, 'share failed says where the file is');

  // details
  t = boot('ordinaryDay');
  t.go('details');
  eq(['profile-pay', 'language', 'consents', 'phone-owner'], entries(t.container).map((e) => e.getAttribute('data-me-entry')), 'four groups on details');
  tt = text(t.container);
  ok(tt.indexOf('Licence valid until 14 Mar 2029') >= 0, 'licence expiry');
  ok(tt.indexOf('Bank · ••• 4821') >= 0, 'payout set');
  press(t.container, 'My profile');
  eq(t.goes[t.goes.length - 1], ['profile', { resubmit: true }], 'profile resubmit');
  // payout editor: step-up, validation, command
  t.go('details');
  press(t.container, 'Where my pay goes');
  ok(t.container.querySelector('[data-details="payout-editor"]'), 'editor opens');
  btn(t.container, 'Raast')[0].click();
  btn(t.container, 'Save')[0].click();
  await tick();
  ok(text(t.container).indexOf('Enter the full number, at least 6 characters.') >= 0, 'error next to the field');
  eq(t.log.length, 0, 'nothing sent with a short number');
  const input = t.container.querySelector('input');
  input.value = '0300 1234567';
  input.dispatch('input');
  btn(t.container, 'Save')[0].click();
  await tick();
  eq(t.confirms[t.confirms.length - 1].money, true, 'asks for the PIN step first');
  eq(t.lastCmd(), { cmd: 'payout_set', method: 'raast', account: '03001234567' }, 'payout_set');
  ok(text(t.container).indexOf('Raast · ••• 4567') >= 0, 'new payout shown');
  press(t.container, 'Where my pay goes');
  btn(t.container, 'Cash')[0].click();
  btn(t.container, 'Save')[0].click();
  await tick();
  eq(t.lastCmd(), { cmd: 'payout_set', method: 'cash', account: null }, 'cash needs no number');
  // language, new phone, call and WhatsApp
  const urBtn = findAll(t.container, (x) => x.tag === 'button' && x.getAttribute('lang') === 'ur')[0];
  urBtn.click();
  eq(t.MD.lang, 'ur', 'language switch');
  t.MD.setLang('en');
  press(t.container, 'I have a new phone');
  eq(t.notices.length, 1, 'new phone sheet');
  press(t.container, 'Call my owner'); await tick();
  press(t.container, 'WhatsApp my owner'); await tick();
  eq(t.acts.map((a) => a.act), ['call_owner', 'whatsapp_owner'], 'owner acts');
  t.state.actResult = { ok: false };
  press(t.container, 'Call my owner'); await tick();
  ok(t.toasts.indexOf('Couldn’t open that. Try again.') >= 0, 'act failure says so');
  // expiring licence
  t = boot('ordinaryDay');
  t.win.MD_STUB_CMDS.me_simulate({ what: 'licence', state: 'expiring' }, t.W);
  t.go('details');
  ok(text(t.container).indexOf('Licence expires in 20 days') >= 0, 'expiring licence');
  t.go('me');
  ok(text(t.container).indexOf('Licence expires in 20 days') >= 0, 'expiring licence on me');
  // no owner WhatsApp: off, with the reason
  t = boot('ordinaryDay');
  t.W.me = null;
  t.win.MD_STUB_VIEWS.me(t.W);
  t.W.me.owner.hasWhatsapp = false;
  t.go('details');
  ok(btn(t.container, 'WhatsApp my owner')[0].disabled && text(t.container).indexOf('Your owner has not added WhatsApp.') >= 0, 'WhatsApp off with its reason');

  // no data at all (view missing or bridge down): neutral page with a way to retry, never zeros
  for (const p of PAGES) {
    t = boot('ordinaryDay');
    t.state.queryBroken = true;
    t.go(p);
    tt = text(t.container);
    ok(tt.indexOf('Not known yet') >= 0 && btn(t.container, 'Try again').length === 1, p + ': neutral page when the view is not there');
    t.state.queryBroken = false;
    btn(t.container, 'Try again')[0].click();
    eq(btn(t.container, 'Try again').length, 0, p + ': retry repaints the page from the view');
  }
});

/* ================================================================ dui_me_006 */
check('dui_me_006', 'the stand-in registers its views and commands with a shape header and refuses bad commands', async () => {
  const t = boot('ordinaryDay');
  ['me', 'goal', 'progress', 'rewards', 'leave', 'driving', 'records', 'details'].forEach((v) => ok(typeof t.win.MD_STUB_VIEWS[v] === 'function', 'view ' + v));
  ['goal_answer', 'leave_request', 'payout_set', 'consent_withdraw', 'export'].forEach((c) => ok(typeof t.win.MD_STUB_CMDS[c] === 'function', 'command ' + c));
  ok(/VIEW SHAPES/.test(SRC.standIn) && /COMMANDS \(K-D2\)/.test(SRC.standIn), 'shape header');
  const h = (c) => t.win.MD_FFI.handle(c);
  eq(h({ cmd: 'leave_request', days: [], kind: 'casual' }).ok, false, 'no days');
  eq(h({ cmd: 'leave_request', days: ['2026-12-13'], kind: 'casual' }).ok, false, 'rest day refused');
  eq(h({ cmd: 'leave_request', days: ['2026-12-10'], kind: 'weird' }).ok, false, 'bad kind');
  eq(h({ cmd: 'goal_answer', id: 'nope', answer: 'accept' }).ok, false, 'unknown goal');
  eq(h({ cmd: 'goal_answer', id: 'goal-1', answer: 'maybe' }).ok, false, 'bad answer');
  eq(h({ cmd: 'payout_set', method: 'bank', account: '12' }).ok, false, 'short account');
  eq(h({ cmd: 'payout_set', method: 'crypto', account: '123456' }).ok, false, 'bad method');
  eq(h({ cmd: 'consent_withdraw', purpose: 'nothing' }).ok, false, 'unknown consent');
  eq(h({ cmd: 'export', format: 'pdf' }).ok, false, 'bad format');
  const e = h({ cmd: 'export', format: 'json', from: '2026-12-01', to: '2026-12-09' });
  eq([e.ok, e.id], [true, 'exports/my-records-2026-12-01-2026-12-09.json'], 'export returns the path as id');
  eq(h({ cmd: 'export', format: 'json' }).queued, undefined, 'export is never queued');
  const l = h({ cmd: 'leave_request', days: ['2026-12-11', '2026-12-10'], kind: 'sick' });
  eq(l.ok, true, 'leave accepted');
  eq(h({ cmd: 'leave_request', days: ['2026-12-14'], kind: 'sick' }).ok, false, 'one open request at a time');
  eq(t.win.MD_FFI.query('leave', {}).requests[0].days, ['2026-12-10', '2026-12-11'], 'days sorted');
  // views are well-formed under every snapshot
  for (const s of STATES) {
    const u = boot(s);
    const v = u.win.MD_FFI.query('me', {});
    ok(v && 'goal' in v && 'rewards' in v && 'leave' in v, s + ': me view');
    eq(u.win.MD_FFI.query('driving', {}).metrics.length, 9, s + ': nine figures');
  }
  // no league anywhere in the three files
  ok(!/league/i.test(SRC.me.replace(/No league\./, '')) && !/league/i.test(SRC.standIn), 'no league in the code');
});

await Promise.all(pending);
console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_me_001-004; dui_me_005-006 states and stand-in)');
process.exit(failed ? 1 : 0);

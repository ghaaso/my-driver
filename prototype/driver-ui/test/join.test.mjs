// Tests for the driver UI pairing pages (ids dui_join_001-005). No network, no npm.
// Run: node prototype/driver-ui/test/join.test.mjs
// The pages run against a small fake DOM with the owner shell's real MD helpers and components
// (prototype/owner-ui/js/shell.js and components.js, reused unchanged), the stand-in file of this unit
// and a fake bridge, so every check goes through real clicks, input events and the K-D2 envelope.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ownerRoot = path.resolve(root, '..', 'owner-ui');
const read = (p) => fs.readFileSync(p, 'utf8');
const SRC = {
  shell: read(path.join(ownerRoot, 'js', 'shell.js')),
  components: read(path.join(ownerRoot, 'js', 'components.js')),
  standIn: read(path.join(root, 'data', 'stand-in-join.js')),
  join: read(path.join(root, 'js', 'pages', 'join.js'))
};

let failed = 0;
function check(id, name, fn) {
  try { fn(); console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}
function ok(cond, what) { if (!cond) throw new Error(what); }
function has(hay, needle, what) { if (String(hay).indexOf(needle) < 0) throw new Error((what || 'text') + ': ' + JSON.stringify(needle) + ' not in ' + JSON.stringify(String(hay).slice(0, 400))); }

/* ------------------------------------------------------------------ fake DOM */
class TextNode {
  constructor(t) { this.nodeType = 3; this.textContent = String(t); this.parentNode = null; }
}
class El {
  constructor(tag, doc) {
    this.nodeType = 1; this.tagName = tag.toUpperCase(); this.tag = tag; this.doc = doc;
    this.children = []; this.parentNode = null; this.attrs = {}; this.listeners = {};
    this.disabled = false; this.value = ''; this.checked = false; this.style = {}; this.hidden = false; this._html = '';
  }
  get className() { return this.attrs['class'] || ''; }
  set className(v) { this.attrs['class'] = String(v); }
  get classList() {
    const self = this;
    const list = () => self.className.split(/\s+/).filter(Boolean);
    return {
      add(...c) { const l = list(); c.forEach((x) => { if (l.indexOf(x) < 0) l.push(x); }); self.className = l.join(' '); },
      remove(...c) { self.className = list().filter((x) => c.indexOf(x) < 0).join(' '); },
      toggle(c, on) { const has_ = list().indexOf(c) >= 0; const want = on === undefined ? !has_ : !!on; if (want && !has_) this.add(c); if (!want && has_) this.remove(c); },
      contains(c) { return list().indexOf(c) >= 0; }
    };
  }
  appendChild(c) { if (c.parentNode) c.parentNode.removeChild(c); this.children.push(c); c.parentNode = this; return c; }
  removeChild(c) { const i = this.children.indexOf(c); if (i >= 0) { this.children.splice(i, 1); c.parentNode = null; } return c; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  setAttribute(k, v) { this.attrs[k] = String(v); if (k === 'disabled') this.disabled = true; }
  getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; }
  removeAttribute(k) { delete this.attrs[k]; if (k === 'disabled') this.disabled = false; }
  hasAttribute(k) { return k in this.attrs; }
  get textContent() { return this.children.map((c) => (c.nodeType === 3 ? c.textContent : c.textContent)).join(''); }
  set textContent(v) { this.children.forEach((c) => { c.parentNode = null; }); this.children = []; if (v !== '' && v != null) this.appendChild(new TextNode(v)); }
  set innerHTML(v) { this._html = v; this.children = []; }
  get innerHTML() { return this._html; }
  get isConnected() { let n = this; while (n) { if (n === this.doc.body) return true; n = n.parentNode; } return false; }
  addEventListener(t, fn) { (this.listeners[t] = this.listeners[t] || []).push(fn); }
  removeEventListener() {}
  dispatch(t, ev) {
    const e = Object.assign({ type: t, target: this, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } }, ev || {});
    (this.listeners[t] || []).slice().forEach((fn) => fn(e));
    return e;
  }
  click() { if (this.disabled) return; this.dispatch('click'); }
  focus() { this.doc.activeElement = this; }
  select() {}
  matches(sel) {
    const m = /^([a-zA-Z0-9]*)(?:#([\w-]+))?((?:\.[\w-]+)*)((?:\[[^\]]+\])*)$/.exec(sel);
    if (!m) throw new Error('fake selector not supported: ' + sel);
    if (m[1] && m[1].toLowerCase() !== this.tag) return false;
    if (m[2] && this.attrs.id !== m[2]) return false;
    for (const c of (m[3] || '').split('.').filter(Boolean)) if (!this.classList.contains(c)) return false;
    for (const a of (m[4] || '').match(/\[[^\]]+\]/g) || []) {
      const am = /^\[([\w-]+)(?:="([^"]*)")?\]$/.exec(a);
      if (!am) throw new Error('fake attribute selector not supported: ' + a);
      if (!(am[1] in this.attrs)) return false;
      if (am[2] !== undefined && this.attrs[am[1]] !== am[2]) return false;
    }
    return true;
  }
  all(sel) {
    const out = [];
    const walk = (n) => { n.children.forEach((c) => { if (c.nodeType === 1) { if (c.matches(sel)) out.push(c); walk(c); } }); };
    walk(this);
    return out;
  }
  querySelectorAll(sel) { return this.all(sel); }
  querySelector(sel) { return this.all(sel)[0] || null; }
}
function makeDoc() {
  const doc = {};
  doc.createElement = (t) => new El(t, doc);
  doc.createElementNS = (ns, t) => new El(t, doc);
  doc.createTextNode = (t) => new TextNode(t);
  doc.documentElement = new El('html', doc);
  doc.head = new El('head', doc);
  doc.body = new El('body', doc);
  doc.getElementById = () => null;
  doc.querySelector = () => null;
  doc.addEventListener = () => {};
  doc.activeElement = null;
  return doc;
}

/* ------------------------------------------------------------------ fake clock */
function makeClock() {
  let now = 0, nid = 1;
  const timers = [];
  const clock = {
    setTimeout(fn, ms) { const id = nid++; timers.push({ id, at: now + (ms || 0), fn, every: 0 }); return id; },
    setInterval(fn, ms) { const id = nid++; timers.push({ id, at: now + ms, fn, every: ms }); return id; },
    clear(id) { const i = timers.findIndex((t) => t.id === id); if (i >= 0) timers.splice(i, 1); },
    advance(ms) {
      const target = now + ms;
      for (;;) {
        let best = null;
        timers.forEach((t) => { if (t.at <= target && (!best || t.at < best.at)) best = t; });
        if (!best) break;
        now = best.at;
        if (best.every) best.at += best.every; else timers.splice(timers.indexOf(best), 1);
        best.fn();
      }
      now = target;
    },
    pending() { return timers.length; }
  };
  return clock;
}

/* ------------------------------------------------------------------ the world: owner shell helpers + this unit */
function boot(opts) {
  opts = opts || {};
  const doc = makeDoc();
  const clock = makeClock();
  const win = {};
  win.window = win;
  Object.assign(win, {
    document: doc, console, setTimeout: clock.setTimeout, setInterval: clock.setInterval,
    clearTimeout: clock.clear, clearInterval: clock.clear,
    addEventListener() {}, removeEventListener() {}, location: { hash: '', search: '' }
  });
  const ctx = vm.createContext(win);
  const run = (src, name) => vm.runInContext(src, ctx, { filename: name });
  win.MD_STANDIN = { CODE_LEN: opts.len === undefined ? 8 : opts.len };
  run(SRC.shell, 'shell.js');
  run(SRC.components, 'components.js');
  const MD = win.MD;
  if (!opts.noStandIn) run(SRC.standIn, 'stand-in-join.js');

  const W = { offline: !!opts.offline };
  if (opts.world) Object.assign(W, opts.world);
  const calls = [];       // every command, in order
  const queries = [];
  const acts = [];        // every device act
  const goLog = [];
  win.MD_FFI = {
    live: false,
    query(view, params) {
      queries.push(view);
      if (opts.viewOverride && view in opts.viewOverride) return opts.viewOverride[view](W, params);
      const fn = win.MD_STUB_VIEWS && win.MD_STUB_VIEWS[view];
      if (!fn) throw new Error('no stub view ' + view);
      const out = fn(W, params || {});
      return out === undefined ? null : out;
    },
    handle(c) {
      calls.push(JSON.parse(JSON.stringify(c)));
      const fn = win.MD_STUB_CMDS && win.MD_STUB_CMDS[c.cmd];
      if (!fn) throw new Error('no stub cmd ' + c.cmd);
      return fn(c, W);
    }
  };
  // device acts: answered 300 ms later through MD_actDone, like the shell does (K-D3)
  let actN = 0;
  if (!opts.noNative) {
    win.MDNative = {
      act(json) {
        const act = JSON.parse(json);
        acts.push(act);
        const id = 'act-' + (++actN);
        const answer = opts.act ? opts.act(act) : win.MD_STANDIN_JOIN.actSample(act);
        clock.setTimeout(() => win.MD_actDone(id, JSON.stringify(answer)), 300);
        return id;
      }
    };
  }

  // a minimal shell: go mounts the page the way the real router does
  let current = null;
  function mount(id, params) {
    const reg = MD.pages[id];
    if (!reg) throw new Error('page not registered: ' + id);
    const rootEl = reg.render(params || {}, { lang: MD.lang });
    rootEl.classList.add('md-page');
    while (doc.body.children.length) doc.body.removeChild(doc.body.children[0]);
    doc.body.appendChild(rootEl);
    current = { id, params: params || {} };
    return rootEl;
  }
  MD.go = (id, params) => { goLog.push([id, params || {}]); if (MD.pages[id]) mount(id, params); };   // pages of other units (duty) are not loaded here
  MD.back = () => { goLog.push(['back']); };
  MD.rerender = () => { if (current) mount(current.id, current.params); };
  MD.setLang = (l) => { MD.lang = l === 'ur' ? 'ur' : 'en'; MD.rerender(); };
  const toasts = [];
  MD.toast = (x) => { toasts.push(MD.t(x && x.text !== undefined ? x.text : x)); };
  MD.lang = opts.lang || 'en';
  run(SRC.join, 'join.js');
  return {
    win, MD, doc, clock, W, calls, acts, goLog, queries, toasts,
    mount, go: (id, params) => mount(id, params),   // opens a page for the test (not a navigation of the page under test: goLog stays clean)
    page: () => doc.body.children[0],
    current: () => current
  };
}

/* ------------------------------------------------------------------ helpers over the fake DOM */
const text = (n) => (n.nodeType === 3 ? n.textContent : n.textContent);
function box(env) { return env.page().all('input.dj-box'); }
function typeDigits(env, digits) {
  const boxes = box(env);
  for (let i = 0; i < digits.length; i++) { boxes[i].value = digits[i]; boxes[i].dispatch('input'); }
}
function buttonByText(root_, label) {
  const hit = root_.all('button').filter((b) => text(b).trim() === label);
  if (!hit.length) throw new Error('no button "' + label + '" among: ' + root_.all('button').map((b) => JSON.stringify(text(b).trim())).join(', '));
  return hit[0];
}
const hasButton = (root_, label) => root_.all('button').some((b) => text(b).trim() === label);
const statusText = (env) => text(env.page().querySelector('.dj-status')).trim();
const cmds = (env) => env.calls.map((c) => c.cmd);
const DEAD_MSG = 'This code no longer works. Ask your owner for a new one.';

function joinWith(env, code) {
  env.go('join');
  typeDigits(env, code);
  buttonByText(env.page(), 'Join').click();
}
function fillProfile(env, opts) {
  opts = opts || {};
  env.go('profile');
  ['nicFront', 'nicBack', 'licence', 'selfie', 'photo'].forEach((k) => {
    env.page().querySelector('[data-kind="' + k + '"]').click();
    env.clock.advance(300);
  });
}

/* ================================================================== dui_join_001 */
check('dui_join_001', 'join: boxes follow CODE_LEN, keypad, auto-advance, paste, link and QR fill them; the right code sends join {code} and goes to profile', () => {
  // all seven pages are registered without a tab bar
  const e0 = boot();
  ['join', 'profile', 'status', 'allow', 'consent', 'contract', 'face-enrol'].forEach((id) => {
    ok(e0.MD.pages[id], 'page ' + id + ' registered');
    eq(e0.MD.pages[id].tab, null, 'tab of ' + id);
    ok(e0.MD.pages[id].title && e0.MD.pages[id].title.en && e0.MD.pages[id].title.ur, 'title {en, ur} of ' + id);
  });
  // no code length typed in the page or its stand-in
  ok(!/CODE_LEN\s*[:=][^=]/.test(SRC.join) && !/CODE_LEN\s*[:=][^=]/.test(SRC.standIn), 'CODE_LEN is only read, never set');

  // CODE_LEN = 8 shown 4+4
  const env = boot({ len: 8 });
  env.go('join');
  const boxes = box(env);
  eq(boxes.length, 8, 'boxes');
  eq(env.page().all('span.dj-gap').length, 1, 'one gap: two groups of four');
  eq(boxes[0].getAttribute('inputmode'), 'numeric', 'numeric keypad');
  eq(boxes[0].getAttribute('autocomplete'), 'one-time-code', 'autofill on the first box');
  has(text(env.page()), 'Enter the owner’s code'); has(text(env.page()), 'The owner shows it in person');
  has(text(env.page()), 'Scan QR'); has(text(env.page()), 'Type the 8 digits');
  eq(buttonByText(env.page(), 'Join').disabled, true, 'Join is off until full');
  eq(env.page().querySelectorAll('button').filter((b) => b.getAttribute('lang') === 'ur').length, 1, 'English · اردو switch');

  // typing: auto-advance and Join on when full
  boxes[0].value = '4'; boxes[0].dispatch('input');
  ok(env.doc.activeElement === boxes[1], 'focus moves to the next box');
  typeDigits(env, '47192058');
  eq(boxes.map((b) => b.value).join(''), '47192058', 'digits kept');
  const joinBtn = buttonByText(env.page(), 'Join');
  eq(joinBtn.disabled, false, 'Join is on when full');
  ok(env.doc.activeElement === joinBtn, 'focus moves to Join after the last digit');
  has(statusText(env), 'Ready');

  // letters and a long autofill into one box
  boxes[3].value = 'x'; boxes[3].dispatch('input');
  eq(boxes[3].value, '', 'a letter does not stay');
  eq(buttonByText(env.page(), 'Join').disabled, true, 'a gap turns Join off again');

  // (box 3 was emptied above: retype and send)
  typeDigits(env, '47192058');
  buttonByText(env.page(), 'Join').click();
  eq(env.calls[env.calls.length - 1], { cmd: 'join', code: '47192058' }, 'join command');
  eq(env.goLog[env.goLog.length - 1], ['profile', {}], 'goes straight to profile');

  // backspace on an empty box clears the one before and moves back
  const e2 = boot();
  e2.go('join');
  typeDigits(e2, '471');
  const b2 = box(e2);
  b2[3].dispatch('keydown', { key: 'Backspace' });
  eq(b2[2].value, '', 'previous box cleared'); ok(e2.doc.activeElement === b2[2], 'focus went back');
  b2[0].value = '49'; b2[0].dispatch('input');   // typed over a filled box: the new digit wins, the next box is untouched
  eq(b2[0].value, '9', 'typed over a filled box'); eq(b2[1].value, '7', 'next box untouched');

  // paste fills every box, formatted or not
  const e3 = boot();
  e3.go('join');
  const ev = box(e3)[4].dispatch('paste', { clipboardData: { getData: () => '4719 2058' } });
  eq(ev.defaultPrevented, true, 'the paste is handled by the page');
  eq(box(e3).map((b) => b.value).join(''), '47192058', 'paste filled all boxes');
  eq(buttonByText(e3.page(), 'Join').disabled, false, 'Join on after paste');

  // an invite link or a full code fills the boxes and carries the full invite
  ['mdinv1.ab12cd.47192058', 'https://mydriver.cc/join/mdinv1.ab12cd.47192058'].forEach((link) => {
    const e4 = boot();
    e4.go('join', { code: link });
    eq(box(e4).map((b) => b.value).join(''), '47192058', 'link fills the boxes: ' + link);
    buttonByText(e4.page(), 'Join').click();
    eq(e4.calls[0], { cmd: 'join', code: '47192058', invite: 'mdinv1.ab12cd.47192058' }, 'join with the full invite');
    eq(e4.goLog.pop(), ['profile', {}], 'profile');
  });
  // a plain link code (digits only)
  const e5 = boot();
  e5.go('join', { code: '47192058' });
  eq(box(e5).map((b) => b.value).join(''), '47192058', 'plain code param');

  // Scan QR: the K-D3 act scan_qr, answered later
  const e6 = boot();
  e6.go('join');
  buttonByText(e6.page(), 'Scan QR').click();
  eq(e6.acts, [{ act: 'scan_qr' }], 'act');
  eq(box(e6).map((b) => b.value).join(''), '', 'nothing before the answer');
  e6.clock.advance(300);
  eq(box(e6).map((b) => b.value).join(''), '47192058', 'the scan filled the boxes');
  buttonByText(e6.page(), 'Join').click();
  eq(e6.calls[0].invite, 'mdinv1.a1b2c3d4.47192058', 'the scanned invite travels with the code');
  // a failed scan says so and leaves typing open
  const e7 = boot({ act: () => ({ ok: false, error: 'cancelled' }) });
  e7.go('join');
  buttonByText(e7.page(), 'Scan QR').click(); e7.clock.advance(300);
  eq(e7.toasts, ['Could not scan. Type the code instead.'], 'scan failure toast');
  // no native bridge at all: the stand-in's own answer after 300 ms
  const e8 = boot({ noNative: true });
  e8.go('join');
  buttonByText(e8.page(), 'Scan QR').click(); e8.clock.advance(300);
  eq(box(e8).length, 8); eq(box(e8).map((b) => b.value).join(''), '47192058', 'stand-in scan');

  // the box count is CODE_LEN, whatever it is
  [6, 10, 12].forEach((n) => {
    const en = boot({ len: n });
    en.go('join');
    eq(box(en).length, n, 'boxes for CODE_LEN ' + n);
    eq(en.page().all('span.dj-gap').length, Math.ceil(n / 4) - 1, 'gaps for CODE_LEN ' + n);
    typeDigits(en, '123456789012'.slice(0, n));
    has(text(en.page()), 'Ready');
  });
  // the page needs CODE_LEN from stand-in.js: without it the render fails loudly (the shell shows its "could not open" page)
  const e9 = boot({ len: null });
  let threw = false;
  try { e9.go('join'); } catch (e) { threw = /CODE_LEN/.test(e.message); }
  ok(threw, 'a missing CODE_LEN is an error, not a guess');

  // Urdu: right to left page, the code row stays left to right, draft strings
  const eu = boot({ lang: 'ur' });
  eu.go('join');
  eq(eu.page().querySelector('.dj-codeRow').getAttribute('dir'), 'ltr', 'digits stay left to right');
  has(text(eu.page()), 'مالک کا کوڈ لکھیں');
});

/* ================================================================== dui_join_002 */
check('dui_join_002', 'join: wrong code shows tries left and keeps the digits; expired, used, replaced and locked show the one message; no network keeps the digits and joins by itself', () => {
  // wrong: 4 tries left, digits kept, no navigation, each wrong try counts down
  const env = boot();
  joinWith(env, '12345678');
  has(statusText(env), 'This code is not right. 4 tries left.');
  eq(box(env).map((b) => b.value).join(''), '12345678', 'digits kept after a wrong code');
  eq(env.goLog.length, 0, 'no navigation');
  eq(box(env)[0].getAttribute('aria-invalid'), 'true', 'boxes marked invalid');
  buttonByText(env.page(), 'Join').click();
  has(statusText(env), '3 tries left');
  buttonByText(env.page(), 'Join').click();
  has(statusText(env), '2 tries left');
  buttonByText(env.page(), 'Join').click();
  has(statusText(env), '1 try left');
  ok(statusText(env).indexOf('1 tries') < 0, 'singular');
  // editing a digit clears the error and re-checks fullness
  box(env)[7].value = '9'; box(env)[7].dispatch('input');
  has(statusText(env), 'Ready'); eq(box(env)[0].getAttribute('aria-invalid'), 'false');
  // the 5th wrong try locks the code: the one message
  buttonByText(env.page(), 'Join').click();
  eq(statusText(env), DEAD_MSG, 'after 5 wrong tries');
  eq(box(env).map((b) => b.value).join(''), '12345679', 'digits kept when locked');
  // locked is locked even for the right code
  typeDigits(env, '47192058');
  buttonByText(env.page(), 'Join').click();
  eq(statusText(env), DEAD_MSG, 'the right code on a locked invite');
  eq(env.goLog.length, 0);

  // expired, used, replaced, locked: one message, digits kept
  const seen = {};
  [['0', 'expired'], ['1', 'used'], ['2', 'replaced'], ['3', 'locked']].forEach(([d, why]) => {
    const e = boot();
    joinWith(e, d.repeat(8));
    eq(e.calls[0].cmd, 'join');
    eq(statusText(e), DEAD_MSG, why + ' message');
    seen[statusText(e)] = (seen[statusText(e)] || 0) + 1;
    eq(box(e).map((b) => b.value).join(''), d.repeat(8), why + ': digits kept');
    eq(e.goLog.length, 0, why + ': stays on join');
  });
  eq(Object.keys(seen).length, 1, 'all four share one message');
  // the bridge may name the cause: still the same message
  ['expired', 'used', 'replaced', 'locked', 'code_dead'].forEach((err) => {
    const e = boot({ world: {} });
    e.win.MD_STUB_CMDS.join = () => ({ ok: false, error: err, effects: [] });
    joinWith(e, '47192058');
    eq(statusText(e), DEAD_MSG, 'error ' + err);
  });

  // no network: the digits are kept, the page says so, and it joins by itself when online
  const en = boot();
  joinWith(en, '55555555');
  has(statusText(en), 'No network. Your digits are kept. This joins by itself when you are online.');
  eq(box(en).map((b) => b.value).join(''), '55555555', 'digits kept offline');
  eq(en.goLog.length, 0);
  eq(cmds(en), ['join']);
  en.clock.advance(3999);
  eq(cmds(en), ['join'], 'not before the retry time');
  en.clock.advance(1);
  eq(cmds(en), ['join', 'join'], 'retried by itself');
  eq(en.calls[1], { cmd: 'join', code: '55555555' }, 'the same digits');
  eq(en.goLog[en.goLog.length - 1], ['profile', {}], 'joined when the network came back');
  en.clock.advance(20000);
  eq(cmds(en).length, 2, 'no more tries after joining');

  // the page re-opened while the join waits for the network: the digits come back from the view
  const er = boot();
  joinWith(er, '55555555');
  er.win.MD_JOIN.reset();   // the page's own memory is gone (app restarted)
  er.go('join');
  has(statusText(er), 'No network');
  eq(box(er).map((b) => b.value).join(''), '55555555');
  // a bridge that throws is treated as no network, never as a wrong code
  const ex = boot();
  ex.win.MD_FFI.handle = () => { throw new Error('down'); };
  ex.go('join'); typeDigits(ex, '47192058'); buttonByText(ex.page(), 'Join').click();
  has(statusText(ex), 'No network');
  // a retry timer dies with its page
  const ep = boot();
  joinWith(ep, '55555555');
  ep.go('profile');
  const before = ep.calls.length;
  ep.clock.advance(12000);
  eq(ep.calls.length, before, 'no retry after the page was left');
});

/* ================================================================== dui_join_003 */
check('dui_join_003', 'profile: Send names what is missing until all five photos are taken, then sends send_profile and shows status waiting', () => {
  const env = boot();
  env.go('profile');
  const names = ['NIC front', 'NIC back', 'Licence', 'Selfie', 'Photo'];
  const tiles = () => env.page().all('button.dj-tile');
  eq(tiles().length, 5, 'five tiles');
  names.forEach((n, i) => has(text(tiles()[i]), n));
  has(text(env.page()), 'Photos · 0 of 5');
  ['NIC', 'Licence', 'Expiry'].forEach((n) => ok(env.page().all('label').some((l) => text(l).trim() === n), 'field label ' + n));
  has(text(env.page()), 'Format: 35202-1234567-1'); has(text(env.page()), 'Format: 14 Mar 2029');
  const send = () => buttonByText(env.page(), 'Send to owner');

  send().click();
  has(text(env.page()), 'Still to take: NIC front, NIC back, Licence, Selfie, Photo');
  eq(cmds(env), [], 'nothing is sent while photos are missing');
  eq(env.goLog.length, 0);

  // the in-app camera act, with the guide per kind
  env.page().querySelector('[data-kind="nicFront"]').click();
  eq(env.acts[0], { act: 'photo', kind: 'nicFront', guide: 'card' }, 'photo act');
  env.clock.advance(300);
  has(text(env.page()), 'Photos · 1 of 5');
  eq(env.page().querySelector('[data-kind="nicFront"]').getAttribute('data-state'), 'taken');
  // the reader filled the NIC from the photo
  eq(env.page().querySelector('#dj-f-nic').value, '35202-1234567-1', 'NIC read from the photo');
  has(text(env.page()), 'Read from your photo. Check it.');
  env.page().querySelector('[data-kind="licence"]').click(); env.clock.advance(300);
  env.page().querySelector('[data-kind="selfie"]').click(); env.clock.advance(300);
  eq(env.acts[2], { act: 'photo', kind: 'selfie', guide: 'face' }, 'selfie guide');

  // the first licence photo is advised to be retaken (DR-18): still counts, may be kept
  const licTile = () => env.page().querySelector('[data-kind="licence"]');
  eq(licTile().getAttribute('data-state'), 'retake');
  has(text(licTile()), 'Retake advised'); has(text(env.page()), 'Keep it');
  eq(env.page().querySelector('#dj-f-licence').value, 'LHR-0425-8891');
  eq(env.page().querySelector('#dj-f-expiry').value, '14 Mar 2029');

  send().click();
  has(text(env.page()), 'Still to take: NIC back, Photo');
  ok(text(env.page()).indexOf('Still to take: NIC back, Selfie') < 0, 'only the missing ones are named');
  eq(cmds(env), []);

  env.page().querySelector('[data-kind="nicBack"]').click(); env.clock.advance(300);
  env.page().querySelector('[data-kind="photo"]').click(); env.clock.advance(300);
  has(text(env.page()), 'Photos · 5 of 5');
  buttonByText(env.page(), 'Keep it').click();
  eq(licTile().getAttribute('data-state'), 'taken', 'Keep it accepts the photo');
  ok(!hasButton(env.page(), 'Keep it'));

  send().click();
  eq(cmds(env), ['send_profile']);
  eq(env.calls[0].photos && Object.keys(env.calls[0].photos).sort(), ['licence', 'nicBack', 'nicFront', 'photo', 'selfie'], 'all five photos');
  eq(env.calls[0].fields, { nic: '35202-1234567-1', licence: 'LHR-0425-8891', expiry: '14 Mar 2029' }, 'fields');
  eq(env.goLog[env.goLog.length - 1], ['status', {}], 'goes to status');
  eq(env.page().querySelector('h2[data-state="waiting"]') !== null, true, 'status shows waiting');
  has(text(env.page()), 'Waiting for the owner'); has(text(env.page()), 'Nothing to do.');

  // typed fields: a refused format stays empty, a loose one is tidied
  const e2 = boot();
  e2.go('profile');
  const nic = e2.page().querySelector('#dj-f-nic');
  nic.value = 'abc'; nic.dispatch('change');
  eq(nic.value, '', 'format refused: stays empty');
  has(text(e2.page()), 'Not understood, so it is left empty. Format: 35202-1234567-1');
  nic.value = '3520212345671'; nic.dispatch('change');
  eq(nic.value, '35202-1234567-1', 'tidied');
  eq(text(e2.page().querySelector('#dj-f-nic').parentNode.querySelector('.dj-err')), '', 'error cleared');
  const exp = e2.page().querySelector('#dj-f-expiry');
  [['14/03/2029', '14 Mar 2029'], ['2029-03-14', '14 Mar 2029'], ['14 march 2029', '14 Mar 2029'], ['31 Feb 2029', ''], ['soon', '']].forEach(([raw, want]) => {
    exp.value = raw; exp.dispatch('change'); eq(exp.value, want, 'expiry ' + raw);
  });
  const lic = e2.page().querySelector('#dj-f-licence');
  lic.value = 'lhr 0425 8891'; lic.dispatch('change'); eq(lic.value, 'LHR-0425-8891');
  // fields may be left empty: only the photos gate Send
  ['nicFront', 'nicBack', 'licence', 'selfie', 'photo'].forEach((k) => { e2.page().querySelector('[data-kind="' + k + '"]').click(); e2.clock.advance(300); });
  lic.value = ''; nic.value = '';
  e2.page().querySelector('#dj-f-expiry').value = '';
  buttonByText(e2.page(), 'Send to owner').click();
  eq(e2.goLog[e2.goLog.length - 1][0], 'status', 'sent with fields left empty');
  eq(e2.calls[0].fields && Object.keys(e2.calls[0].fields), [], 'only filled fields are sent');
  // a camera that is refused names the fix and takes nothing
  const e3 = boot({ act: () => ({ ok: false, error: 'denied' }) });
  e3.go('profile');
  e3.page().querySelector('[data-kind="selfie"]').click(); e3.clock.advance(300);
  eq(e3.toasts, ['The camera did not open. Allow the camera and try again.']);
  has(text(e3.page()), 'Photos · 0 of 5');
  // offline: saved on the phone, status says so
  const e4 = boot({ offline: true });
  fillProfile(e4);
  buttonByText(e4.page(), 'Send to owner').click();
  eq(e4.calls[0].cmd, 'send_profile');
  eq(e4.goLog[e4.goLog.length - 1][0], 'status');
  has(text(e4.page()), 'Saved · sends when online');
});

/* ================================================================== dui_join_004 */
check('dui_join_004', 'status: accepted goes on to allow notifications; declined returns to profile with the tiles kept; new phone and unknown are named', () => {
  // accepted: the page checks by itself, shows Accepted, continues after 1.5 s
  const env = boot();
  fillProfile(env);
  buttonByText(env.page(), 'Send to owner').click();
  has(text(env.page()), 'Waiting for the owner');
  env.clock.advance(3000);
  has(text(env.page()), 'Waiting for the owner');
  env.clock.advance(3000);   // the 3rd check: the owner has accepted
  eq(env.page().querySelector('h2[data-state="accepted"]') !== null, true, 'Accepted shown');
  has(text(env.page()), 'Your owner accepted your profile.');
  const goBefore = env.goLog.length;
  env.clock.advance(1499);
  eq(env.goLog.length, goBefore, 'not before 1.5 s');
  env.clock.advance(1);
  eq(env.goLog[env.goLog.length - 1], ['allow', { which: 'notifications' }], 'continues to allow notifications');
  has(text(env.page()), 'Notifications'); has(text(env.page()), 'Reminders and notices');
  eq(env.goLog.length, goBefore + 1, 'continues once');

  // accepted at once through the demo control
  const e2 = boot();
  fillProfile(e2);
  buttonByText(e2.page(), 'Send to owner').click();
  buttonByText(e2.page(), 'Owner accepts (demo)').click();
  eq(e2.page().querySelector('h2[data-state="accepted"]') !== null, true);
  e2.clock.advance(1500);
  eq(e2.goLog[e2.goLog.length - 1][0], 'allow');

  // declined: back to profile, tiles and fields kept, the owner's request in words, Call owner
  const e3 = boot();
  fillProfile(e3);
  const nicFieldBefore = e3.page().querySelector('#dj-f-nic').value;
  buttonByText(e3.page(), 'Send to owner').click();
  buttonByText(e3.page(), 'Owner declines (demo)').click();
  eq(e3.page().querySelector('h2[data-state="declined"]') !== null, true, 'declined shown');
  has(text(e3.page()), 'Your owner asked you to send it again');
  ok(hasButton(e3.page(), 'Call owner') && hasButton(e3.page(), 'Send again'), 'Call owner and Send again');
  e3.clock.advance(1500);
  eq(e3.goLog[e3.goLog.length - 1], ['profile', { declined: true }], 'returns to profile');
  has(text(e3.page()), 'Your owner asked you to send it again');
  has(text(e3.page()), 'Photos · 5 of 5');
  eq(e3.page().all('button.dj-tile').map((b) => b.getAttribute('data-state')).join(','), 'taken,taken,taken,taken,taken', 'tiles kept');
  eq(e3.page().querySelector('#dj-f-nic').value, nicFieldBefore, 'fields kept');
  ok(nicFieldBefore !== '', 'the fields had been filled');
  buttonByText(e3.page(), 'Call owner').click();
  eq(e3.acts[e3.acts.length - 1], { act: 'call_owner' }, 'Call owner act');
  // sending again works with no new photos
  buttonByText(e3.page(), 'Send to owner').click();
  eq(e3.calls[e3.calls.length - 1].cmd, 'send_profile');
  eq(e3.goLog[e3.goLog.length - 1][0], 'status');
  has(text(e3.page()), 'Waiting for the owner');
  // the same after the app was restarted: the tiles come back from the phone's saved view
  const e3b = boot({ world: { join: { tiles: { nicFront: 'taken', nicBack: 'taken', licence: 'taken', selfie: 'taken', photo: 'taken' }, fields: { nic: '35202-1234567-1', licence: '', expiry: '' }, declined: true } } });
  e3b.go('profile');
  has(text(e3b.page()), 'Photos · 5 of 5'); has(text(e3b.page()), 'Your owner asked you to send it again');
  eq(e3b.page().querySelector('#dj-f-nic').value, '35202-1234567-1');
  // Send again from the status page goes to profile at once
  const e3c = boot();
  fillProfile(e3c); buttonByText(e3c.page(), 'Send to owner').click();
  buttonByText(e3c.page(), 'Owner declines (demo)').click();
  buttonByText(e3c.page(), 'Send again').click();
  eq(e3c.goLog[e3c.goLog.length - 1], ['profile', { declined: true }]);

  // new phone waiting is a different owner decision with its own words
  const e4 = boot({ world: { join: { status: { state: 'new_phone', polls: 0 } } } });
  e4.go('status');
  has(text(e4.page()), 'Waiting for the owner to approve your new phone');
  eq(e4.page().querySelector('h2[data-state="new_phone"]') !== null, true);
  // not known yet (no view): neutral, never a guess
  const e5 = boot({ viewOverride: { status: () => null } });
  e5.go('status');
  has(text(e5.page()), 'Checking with your owner'); has(text(e5.page()), 'Not known yet');
  ok(text(e5.page()).indexOf('Accepted') < 0 && text(e5.page()).indexOf('Waiting') < 0, 'no guessed state');
  // the polling timer dies with the page
  const e6 = boot();
  e6.go('status');
  e6.go('join');
  e6.clock.advance(15000);
  eq(e6.queries.filter((v) => v === 'status').length, 1, 'no more status checks after leaving');
  // Urdu draft strings render for the same states
  const eu = boot({ lang: 'ur' });
  eu.go('status');
  has(text(eu.page()), 'مالک کا انتظار ہے');
});

/* ================================================================== dui_join_005 */
check('dui_join_005', 'allow, consent, contract, face-enrol: Not now never blocks, switches start off, Accept sends consent_decide with only the switched-on purposes and opens duty', () => {
  // allow x3 with the video's texts; Allow and Not now of equal weight
  const env = boot();
  env.go('allow', { which: 'notifications' });
  has(text(env.page()), 'Notifications'); has(text(env.page()), 'Reminders and notices'); has(text(env.page()), 'Step 1 of 3');
  const kindOf = (b) => /md-btn--(\w+)/.exec(b.className)[1];
  eq(kindOf(buttonByText(env.page(), 'Allow')), kindOf(buttonByText(env.page(), 'Not now')), 'equal weight');
  buttonByText(env.page(), 'Allow').click();
  eq(env.acts, [{ act: 'ask_permission', which: 'notifications' }], 'the system dialog follows the notice');
  env.clock.advance(300);
  eq(env.calls[0], { cmd: 'permission_answer', which: 'notifications', allowed: true });
  eq(env.goLog[env.goLog.length - 1], ['allow', { which: 'location' }]);
  has(text(env.page()), 'Location'); has(text(env.page()), 'Only while you are on duty, even when the app is closed');

  // Not now on location: no system dialog, nothing blocked, the next ask and then consent
  const actsBefore = env.acts.length;
  buttonByText(env.page(), 'Not now').click();
  eq(env.acts.length, actsBefore, 'Not now asks the system nothing');
  eq(env.calls[1], { cmd: 'permission_answer', which: 'location', allowed: false });
  eq(env.goLog[env.goLog.length - 1], ['allow', { which: 'battery' }]);
  has(text(env.page()), 'Keep running'); has(text(env.page()), 'So duty is not stopped by the phone');
  buttonByText(env.page(), 'Allow').click(); env.clock.advance(300);
  eq(env.calls[2], { cmd: 'permission_answer', which: 'battery', allowed: true });
  eq(env.goLog[env.goLog.length - 1][0], 'consent', 'Not now on location still reaches consent');
  eq(env.W.join.permissions, { notifications: true, location: false, battery: true });

  // a system dialog that says no, or never answers: the same, nothing blocks
  const e2 = boot({ act: () => ({ ok: true, granted: false }) });
  e2.go('allow', { which: 'location' });
  buttonByText(e2.page(), 'Allow').click(); e2.clock.advance(300);
  eq(e2.calls[0], { cmd: 'permission_answer', which: 'location', allowed: false }, 'refused in the system dialog');
  eq(e2.goLog[e2.goLog.length - 1], ['allow', { which: 'battery' }]);

  // consent: three switches, all off; the contract row; Accept and the row of equal reach
  env.go('consent');
  const sw = env.page().all('input[type="checkbox"]');
  eq(sw.length, 3, 'three switches');
  eq(sw.map((s) => s.checked), [false, false, false], 'switches start off');
  eq(sw.map((s) => s.getAttribute('role')), ['switch', 'switch', 'switch']);
  ['Location during duty', 'Photos for fuel and expenses', 'Pay records', 'Monitoring contract', 'Read and accept'].forEach((s) => has(text(env.page()), s));
  has(text(env.page()), 'Without Location, duty cannot start.');
  sw[0].checked = true; sw[0].dispatch('change');
  ok(text(env.page()).indexOf('Without Location, duty cannot start.') < 0, 'the warning goes with the switch');
  sw[2].checked = true; sw[2].dispatch('change');
  buttonByText(env.page(), 'Accept').click();
  eq(env.calls[3], { cmd: 'consent_decide', purposes: ['location', 'pay'] }, 'only the switched-on purposes');
  eq(env.calls[4], { cmd: 'contract_sign' }, 'Accept also accepts the contract');
  eq(env.goLog[env.goLog.length - 1], ['duty', {}], 'opens duty');
  eq(env.W.join.purposes, { location: true, photos: false, pay: true });

  // nothing switched on: an empty list, still allowed (duty then says "consent needed")
  const e3 = boot();
  e3.go('consent');
  buttonByText(e3.page(), 'Accept').click();
  eq(e3.calls[0], { cmd: 'consent_decide', purposes: [] });
  eq(e3.goLog[e3.goLog.length - 1][0], 'duty');
  // a refused save stays on the page and says so
  const e3b = boot();
  e3b.win.MD_STUB_CMDS.consent_decide = () => ({ ok: false, error: 'bridge', effects: [] });
  e3b.go('consent'); buttonByText(e3b.page(), 'Accept').click();
  has(text(e3b.page()), 'Could not save. Try again.'); eq(e3b.goLog.length, 0);

  // the contract page: read, accept, back to consent with the row marked
  const e4 = boot();
  e4.go('consent');
  e4.page().all('.md-row')[0].dispatch('click');
  eq(e4.goLog[e4.goLog.length - 1][0], 'contract');
  eq(e4.page().querySelector('ol.dj-clauses').children.length, 5, 'the clauses are readable');
  buttonByText(e4.page(), 'Accept the contract').click();
  eq(e4.calls[0], { cmd: 'contract_sign' });
  eq(e4.goLog[e4.goLog.length - 1][0], 'consent');
  has(text(e4.page()), 'Accepted');
  buttonByText(e4.page(), 'Accept').click();
  eq(cmds(e4), ['contract_sign', 'consent_decide'], 'a signed contract is not signed twice');

  // face enrolment only when the owner turned face checks on
  const e5 = boot();
  e5.go('consent');
  buttonByText(e5.page(), 'Face checks are on (demo)').click();
  buttonByText(e5.page(), 'Accept').click();
  eq(e5.goLog[e5.goLog.length - 1][0], 'face-enrol', 'face checks on: enrol before duty');
  has(text(e5.page()), 'Your owner gave you a 4-digit code');
  // empty code: say so, no act
  buttonByText(e5.page(), 'Start').click();
  has(text(e5.page()), 'Type the 4 digits first.'); eq(e5.acts.length, 0);
  // wrong code (counts), capture failure (counts), then it stops after 3
  const setCode = (e, c) => { e.page().querySelector('#dj-face-code').value = c; };
  setCode(e5, '0000'); buttonByText(e5.page(), 'Start').click();
  eq(e5.page().getAttribute('data-state'), 'capturing');
  has(text(e5.page()), 'Capturing…');
  eq(e5.acts[0].act, 'face_frames'); eq(e5.acts[0].moves.length, 3, 'three moves');
  e5.clock.advance(300);
  has(text(e5.page()), 'That code is not right. Check it with your owner. 2 tries left.');
  setCode(e5, '9999'); buttonByText(e5.page(), 'Start').click(); e5.clock.advance(300);
  has(text(e5.page()), 'It did not work. Try again in good light. 1 try left.');
  setCode(e5, '9999'); buttonByText(e5.page(), 'Start').click(); e5.clock.advance(300);
  eq(e5.page().getAttribute('data-state'), 'failed', 'failure to enrol after 3 tries');
  has(text(e5.page()), 'Face check could not be set up'); has(text(e5.page()), 'Your owner has been told. You check in by hand instead. It costs you nothing.');
  buttonByText(e5.page(), 'Continue').click();
  eq(e5.goLog[e5.goLog.length - 1][0], 'duty', 'failure never blocks duty');
  // success
  const e6 = boot({ world: { join: { needFace: true } } });
  e6.go('face-enrol');
  e6.page().querySelector('#dj-face-code').value = '2468'; buttonByText(e6.page(), 'Start').click(); e6.clock.advance(300);
  eq(e6.calls[0], { cmd: 'face_enrol', code: '2468', frames: 3 });
  eq(e6.page().getAttribute('data-state'), 'enrolled');
  has(text(e6.page()), 'Face saved on your phone');
  buttonByText(e6.page(), 'Continue').click();
  eq(e6.goLog[e6.goLog.length - 1][0], 'duty');

  // every page and state renders in English and Urdu with no leftovers
  ['en', 'ur'].forEach((lang) => {
    const ev = boot({ lang });
    [['join'], ['join', { code: '47192058' }], ['profile'], ['profile', { declined: true }], ['status'], ['allow', { which: 'notifications' }], ['allow', { which: 'location' }], ['allow', { which: 'battery' }], ['consent'], ['contract'], ['face-enrol']].forEach(([id, p]) => {
      ev.go(id, p);
      const t_ = text(ev.page());
      ok(t_.length > 10, lang + ' ' + id + ' has text');
      ok(!/undefined|\[object|\{[a-z]+\}/.test(t_), lang + ' ' + id + ': leftover in ' + JSON.stringify(t_.slice(0, 200)));
      if (lang === 'ur') ok(/[؀-ۿ]/.test(t_), 'ur ' + id + ' shows Urdu');
    });
  });
});

console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_join_001-005)');
process.exit(failed ? 1 : 0);

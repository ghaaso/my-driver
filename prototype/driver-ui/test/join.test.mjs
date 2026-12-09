// Tests for the driver UI pairing pages (ids dui_join_001-005, and dui_join_006 on the merged shell data layer).
// No network, no npm. Run: node prototype/driver-ui/test/join.test.mjs
// The pages run against a small fake DOM with the owner shell's real MD helpers and components
// (prototype/owner-ui/js/shell.js and components.js, reused unchanged), the stand-in file of this unit and a
// fake bridge that behaves like the shell's stub (ffi-stub.js: the K2 envelope carries only ok, error, effects,
// queued), so every check goes through real clicks, input events and the K-D2 envelope.
// dui_join_006 loads the shell row's real stand-in.js and ffi-stub.js when they are present and runs the pairing
// through them (skipped, and said so, when they are not).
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
const REAL = {
  standIn: path.join(root, 'data', 'stand-in.js'),
  stub: path.join(root, 'data', 'ffi-stub.js'),
  shell: path.join(root, 'js', 'shell.js')
};

let failed = 0, skipped = 0;
function check(id, name, fn) {
  try { const r = fn(); if (r === 'skip') { skipped++; console.log('skip ' + id + ' ' + name); } else console.log('ok   ' + id + ' ' + name); }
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
  get textContent() { return this.children.map((c) => c.textContent).join(''); }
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
  return {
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
}

/* ------------------------------------------------------------------ the shell row's data layer, as far as this unit meets it */
const codeOf = (pattern, n) => { let s = ''; while (s.length < n) s += pattern; return s.slice(0, n); };
function makeStandIn(len) {
  return {
    CODE_LEN: len,
    sample: {
      code: codeOf('47192058', len), expiredCode: codeOf('00000001', len), usedCode: codeOf('00000002', len),
      household: '5f3a9c21',
      photoReads: { nic_front: { nic: '35202-1234567-1' }, nic_back: {}, licence: { licence: 'LHR-0425-8891', expiry: '2029-03-14' }, selfie: {}, photo: {} }
    }
  };
}
function makeWorld(len, over) {
  const W = {
    stage: 'join', offline: false, queued: 0,
    owner: { phone: '0300 1234567' },
    driver: { id: 'drv-1', name: 'Imran', nic: '35202-1234567-1', licence: 'LHR-0425-8891', licenceExpiry: '2029-03-14', joined: false },
    setup: { joined: false, profile: 'none', permissions: { notifications: null, location: null, battery: null }, consent: false, contract: false, faceNeeded: false },
    invite: { code: codeOf('47192058', len), state: 'live', triesLeft: 5 }
  };
  if (over) { for (const k in over) { W[k] = typeof over[k] === 'object' && over[k] && !Array.isArray(over[k]) && W[k] ? Object.assign(W[k], over[k]) : over[k]; } }
  return W;
}
/* the stub's way from a command's return to the K2 envelope (ffi-stub.js handle) */
function stubHandle(win, W, c) {
  const name = c.cmd;
  const fn = win.MD_STUB_CMDS[name];
  if (typeof fn !== 'function') return { ok: false, error: 'unknown_command:' + name, effects: [] };
  if (W.offline && name === 'join') return { ok: false, error: 'offline', effects: [] };
  let r;
  try { r = fn(c, W); } catch (e) { return { ok: false, error: (e && (e.variant || e.message)) || 'error', effects: [] }; }
  const list = Array.isArray(r) ? r : (r && Array.isArray(r.effects) ? r.effects : []);
  const obj = r && !Array.isArray(r) ? r : null;
  const env = { ok: !(obj && obj.ok === false) };
  if (obj && obj.error != null) env.error = obj.error;
  env.effects = list.slice();
  if (obj && obj.id != null) env.id = obj.id;
  if (env.ok && W.offline && name !== 'permission_answer' && !(obj && obj.queued === false)) { env.queued = true; W.queued++; }
  return env;
}
/* what the shell's stub answers to a device act (ffi-stub.js sampleFor) */
function sampleAct(a, W, len) {
  const sm = makeStandIn(len).sample;
  switch (a.act) {
    case 'scan_qr': return { ok: true, text: 'mdinv1.5f3a9c21.' + sm.code, code: sm.code };
    case 'photo': return { ok: true, kind: a.kind, uri: 'sample://photo/' + a.kind, hash: 'sha256:' + a.kind, read: sm.photoReads[a.kind] != null ? sm.photoReads[a.kind] : null };
    case 'face_frames': return { ok: true, moves: a.moves, frames: Math.max(3, (a.moves || []).length), passed: true };
    case 'ask_permission': return { ok: true, which: a.which, granted: true };
    case 'call_owner': return { ok: true, number: W.owner.phone };
    default: return { ok: false, error: 'unknown_act' };
  }
}

/* ------------------------------------------------------------------ the world: owner shell helpers + this unit */
function boot(opts) {
  opts = opts || {};
  const len = opts.len === undefined ? 8 : opts.len;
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
  const calls = [], queries = [], acts = [], goLog = [], toasts = [];
  let W;
  if (opts.real) {
    // the shell row's real data layer: ffi-stub.js, stand-in.js, then this unit's stand-in
    run(read(REAL.stub), 'ffi-stub.js');
    run(read(REAL.standIn), 'stand-in.js');
    run(SRC.standIn, 'stand-in-join.js');
    win.MD_FFI.setState(opts.state || 'fresh');
    if (opts.driverShell) win.__driverShell = true;
    W = win.MD_FFI.world();
    const q0 = win.MD_FFI.query, h0 = win.MD_FFI.handle;
    win.MD_FFI.query = (v, p) => { queries.push(v); return q0(v, p); };
    win.MD_FFI.handle = (c, a) => { calls.push(JSON.parse(JSON.stringify(c))); return h0(c, a); };
    const a0 = win.MDNative.act;
    win.MDNative.act = (j) => { acts.push(JSON.parse(j)); return a0(j); };
    run(opts.driverShell ? read(REAL.shell) : SRC.shell, 'shell.js'); run(SRC.components, 'components.js');
  } else {
    win.MD_STANDIN = makeStandIn(len);
    if (opts.len === null) win.MD_STANDIN.CODE_LEN = null;
    run(SRC.shell, 'shell.js'); run(SRC.components, 'components.js');
    run(SRC.standIn, 'stand-in-join.js');
    W = makeWorld(len, opts.world);
    W.offline = !!opts.offline;
    win.MD_FFI = {
      live: false,
      query(view, params) {
        queries.push(view);
        if (opts.viewOverride && view in opts.viewOverride) return opts.viewOverride[view](W, params);
        const fn = win.MD_STUB_VIEWS[view];
        if (typeof fn !== 'function') return null;
        const out = fn(W, params || {});
        return out === undefined ? null : out;
      },
      handle(c) { calls.push(JSON.parse(JSON.stringify(c))); return stubHandle(win, W, c); },
      world: () => W
    };
    const answer = (a) => (opts.act ? opts.act(a, W) : sampleAct(a, W, len));
    if (opts.native) {
      // the phone shell without MD.act: MDNative.act(json) -> id, answered 300 ms later by MD_actDone
      let n = 0;
      win.MDNative = {
        act(json) {
          const a = JSON.parse(json); acts.push(a);
          const id = 'act-' + (++n), r = answer(a);
          clock.setTimeout(() => win.MD_actDone(id, JSON.stringify(r)), 300);
          return id;
        }
      };
    } else if (!opts.noDevice) {
      // the shell's MD.act: a Promise of the parsed answer (a thenable on the fake clock here)
      win.MD.act = (a) => { acts.push(JSON.parse(JSON.stringify(a))); const r = answer(a); return { then(fn) { clock.setTimeout(() => fn(r), 300); } }; };
    }
  }
  const MD = win.MD;

  // a minimal router: go mounts the page the way the real one does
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
  MD.go = (id, params) => { goLog.push([id, params || {}]); if (MD.pages[id]) mount(id, params); };
  const realAct = opts.driverShell ? MD.act : null;   // pages of other units (duty) are not loaded here
  MD.back = () => { goLog.push(['back']); };
  MD.rerender = () => { if (current) mount(current.id, current.params); };
  MD.setLang = (l) => { MD.lang = l === 'ur' ? 'ur' : 'en'; MD.rerender(); };
  MD.toast = (x) => { toasts.push(MD.t(x && x.text !== undefined ? x.text : x)); };
  MD.lang = opts.lang || 'en';
  run(SRC.join, 'join.js');
  return {
    win, MD, doc, clock, W, calls, acts, goLog, queries, toasts,
    go: (id, params) => mount(id, params),   // opens a page for the test (not a navigation of the page under test: goLog stays clean)
    page: () => doc.body.children[0],
    current: () => current
  };
}

/* ------------------------------------------------------------------ helpers over the fake DOM */
const text = (n) => n.textContent;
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
const KINDS = ['nic_front', 'nic_back', 'licence', 'selfie', 'photo'];
const tile = (env, k) => env.page().querySelector('[data-kind="' + k + '"]');

function joinWith(env, code) {
  env.go('join');
  typeDigits(env, code);
  buttonByText(env.page(), 'Join').click();
}
function takeAll(env) {
  KINDS.forEach((k) => { tile(env, k).click(); env.clock.advance(300); });
}
function fillProfile(env) { env.go('profile'); takeAll(env); }
/* a camera that advises a retake of the very first licence photo (what stand-in-join.js adds to the stub) */
function adviseFirstLicence() {
  let first = true;
  return (a, W) => {
    const r = sampleAct(a, W, 8);
    if (a.act === 'photo' && a.kind === 'licence' && first) { first = false; r.advice = 'retake'; }
    return r;
  };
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

  // a letter does not stay and turns Join off again
  boxes[3].value = 'x'; boxes[3].dispatch('input');
  eq(boxes[3].value, '', 'a letter does not stay');
  eq(buttonByText(env.page(), 'Join').disabled, true, 'a gap turns Join off again');

  // (box 3 was emptied above: retype and send)
  typeDigits(env, '47192058');
  buttonByText(env.page(), 'Join').click();
  eq(env.calls[env.calls.length - 1], { cmd: 'join', code: '47192058' }, 'join command');
  eq(env.goLog[env.goLog.length - 1], ['profile', {}], 'goes straight to profile');
  eq(env.W.setup.joined, true, 'the world says joined');

  // backspace on an empty box clears the one before and moves back; typing over a filled box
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
  // the shell opens join with the digits of ?code= (bare)
  const e5 = boot();
  e5.go('join', { code: '47192058' });
  eq(box(e5).map((b) => b.value).join(''), '47192058', 'plain code param');
  buttonByText(e5.page(), 'Join').click();
  eq(e5.calls[0], { cmd: 'join', code: '47192058' });

  // Scan QR: the K-D3 act scan_qr, answered later through MD.act; the full invite travels with the code
  const e6 = boot();
  e6.go('join');
  buttonByText(e6.page(), 'Scan QR').click();
  eq(e6.acts, [{ act: 'scan_qr' }], 'act');
  eq(box(e6).map((b) => b.value).join(''), '', 'nothing before the answer');
  e6.clock.advance(300);
  eq(box(e6).map((b) => b.value).join(''), '47192058', 'the scan filled the boxes');
  buttonByText(e6.page(), 'Join').click();
  eq(e6.calls[0].invite, 'mdinv1.5f3a9c21.47192058', 'the scanned invite travels with the code');
  // the same through MDNative.act + MD_actDone (a shell without MD.act)
  const e6n = boot({ native: true });
  e6n.go('join');
  buttonByText(e6n.page(), 'Scan QR').click();
  eq(e6n.acts, [{ act: 'scan_qr' }], 'native act');
  e6n.clock.advance(300);
  eq(box(e6n).map((b) => b.value).join(''), '47192058', 'native scan filled the boxes');
  // a failed scan says so and leaves typing open; no device at all says the same
  const e7 = boot({ act: () => ({ ok: false, error: 'cancelled' }) });
  e7.go('join');
  buttonByText(e7.page(), 'Scan QR').click(); e7.clock.advance(300);
  eq(e7.toasts, ['Could not scan. Type the code instead.'], 'scan failure toast');
  const e8 = boot({ noDevice: true });
  e8.go('join');
  buttonByText(e8.page(), 'Scan QR').click();
  eq(e8.toasts, ['Could not scan. Type the code instead.'], 'no device');
  eq(box(e8).length, 8, 'typing still works');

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

  // Urdu: the code row stays left to right, draft strings
  const eu = boot({ lang: 'ur' });
  eu.go('join');
  eq(eu.page().querySelector('.dj-codeRow').getAttribute('dir'), 'ltr', 'digits stay left to right');
  has(text(eu.page()), 'مالک کا کوڈ لکھیں');
});

/* ================================================================== dui_join_002 */
check('dui_join_002', 'join: wrong code shows tries left and keeps the digits; expired, used, replaced and locked show the one message; no network keeps the digits and joins by itself', () => {
  // wrong: 4 tries left, digits kept, no navigation, each wrong try counts down (the count comes from the join view)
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
  // an envelope that carries the count itself works too
  const ec = boot();
  ec.win.MD_FFI.handle = () => ({ ok: false, error: 'wrong_code', triesLeft: 2, effects: [] });
  joinWith(ec, '12345678');
  has(statusText(ec), '2 tries left');
  // and one that cannot say still names the problem without a number
  const ed = boot({ viewOverride: { join: () => null } });
  joinWith(ed, '12345678');
  eq(statusText(ed), 'This code is not right. Check the digits.');

  // expired, used, replaced, locked: one message, digits kept
  const seen = {};
  const sm = makeStandIn(8).sample;
  [[sm.expiredCode, 'expired'], [sm.usedCode, 'used'], ['22222222', 'replaced'], ['33333333', 'locked']].forEach(([code, why]) => {
    const e = boot();
    joinWith(e, code);
    eq(e.calls[0].cmd, 'join');
    eq(statusText(e), DEAD_MSG, why + ' message');
    seen[statusText(e)] = (seen[statusText(e)] || 0) + 1;
    eq(box(e).map((b) => b.value).join(''), code, why + ': digits kept');
    eq(e.goLog.length, 0, why + ': stays on join');
  });
  eq(Object.keys(seen).length, 1, 'all four share one message');
  // an invite the owner replaced or that expired while the app waited: the live code on a dead invite
  ['expired', 'used', 'replaced', 'locked'].forEach((state) => {
    const e = boot({ world: { invite: { state } } });
    joinWith(e, '47192058');
    eq(statusText(e), DEAD_MSG, 'live code on a ' + state + ' invite');
  });
  // the bridge may name the cause: still the same message
  ['expired', 'used', 'replaced', 'locked', 'code_dead'].forEach((err) => {
    const e = boot();
    e.win.MD_STUB_CMDS.join = () => ({ ok: false, error: err, effects: [] });
    joinWith(e, '47192058');
    eq(statusText(e), DEAD_MSG, 'error ' + err);
  });

  // no network (the Offline button of the switcher): the stub refuses join, the digits are kept, the page joins by itself when online
  const en = boot({ offline: true });
  joinWith(en, '47192058');
  has(statusText(en), 'No network. Your digits are kept. This joins by itself when you are online.');
  eq(box(en).map((b) => b.value).join(''), '47192058', 'digits kept offline');
  eq(en.goLog.length, 0);
  eq(cmds(en), ['join']);
  en.clock.advance(4000);
  eq(cmds(en), ['join', 'join'], 'retried by itself, still offline');
  has(statusText(en), 'No network');
  en.W.offline = false;   // the network is back
  en.clock.advance(3999);
  eq(cmds(en).length, 2, 'not before the retry time');
  en.clock.advance(1);
  eq(cmds(en), ['join', 'join', 'join'], 'retried when it was time');
  eq(en.calls[2], { cmd: 'join', code: '47192058' }, 'the same digits');
  eq(en.goLog[en.goLog.length - 1], ['profile', {}], 'joined when the network came back');
  en.clock.advance(20000);
  eq(cmds(en).length, 3, 'no more tries after joining');

  // the page re-opened (app restarted) while the join waits: the digits come back from the view
  const er = boot({ viewOverride: { join: () => ({ pendingCode: '47192058', triesLeft: 5 }) } });
  er.go('join');
  has(statusText(er), 'No network');
  eq(box(er).map((b) => b.value).join(''), '47192058', 'digits restored');
  er.clock.advance(4000);
  eq(er.calls[0], { cmd: 'join', code: '47192058' }, 'joins by itself');
  eq(er.goLog[er.goLog.length - 1], ['profile', {}]);
  // a bridge that throws is treated as no network, never as a wrong code
  const ex = boot();
  ex.win.MD_FFI.handle = () => { throw new Error('down'); };
  ex.go('join'); typeDigits(ex, '47192058'); buttonByText(ex.page(), 'Join').click();
  has(statusText(ex), 'No network');
  // a retry timer dies with its page
  const ep = boot({ offline: true });
  joinWith(ep, '47192058');
  ep.go('profile');
  const before = ep.calls.length;
  ep.clock.advance(12000);
  eq(ep.calls.length, before, 'no retry after the page was left');
});

/* ================================================================== dui_join_003 */
check('dui_join_003', 'profile: Send names what is missing until all five photos are taken, then sends send_profile and shows status waiting', () => {
  const env = boot({ act: adviseFirstLicence() });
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
  tile(env, 'nic_front').click();
  eq(env.acts[0], { act: 'photo', kind: 'nic_front', guide: 'card' }, 'photo act');
  eq(tile(env, 'nic_front').getAttribute('data-state'), 'empty', 'not before the answer');
  env.clock.advance(300);
  has(text(env.page()), 'Photos · 1 of 5');
  eq(tile(env, 'nic_front').getAttribute('data-state'), 'taken');
  // the reader filled the NIC from the photo
  eq(env.page().querySelector('#dj-f-nic').value, '35202-1234567-1', 'NIC read from the photo');
  has(text(env.page()), 'Read from your photo. Check it.');
  tile(env, 'licence').click(); env.clock.advance(300);
  tile(env, 'selfie').click(); env.clock.advance(300);
  eq(env.acts[2], { act: 'photo', kind: 'selfie', guide: 'face' }, 'selfie guide');

  // the first licence photo is advised to be retaken (DR-18): it still counts and may be kept
  eq(tile(env, 'licence').getAttribute('data-state'), 'retake');
  has(text(tile(env, 'licence')), 'Retake advised'); has(text(env.page()), 'Keep it');
  eq(env.page().querySelector('#dj-f-licence').value, 'LHR-0425-8891');
  eq(env.page().querySelector('#dj-f-expiry').value, '14 Mar 2029', 'the ISO expiry read from the photo is shown as typed');

  send().click();
  has(text(env.page()), 'Still to take: NIC back, Photo');
  ok(text(env.page()).indexOf('Still to take: NIC back, Selfie') < 0, 'only the missing ones are named');
  eq(cmds(env), []);

  tile(env, 'nic_back').click(); env.clock.advance(300);
  tile(env, 'photo').click(); env.clock.advance(300);
  has(text(env.page()), 'Photos · 5 of 5');
  buttonByText(env.page(), 'Keep it').click();
  eq(tile(env, 'licence').getAttribute('data-state'), 'taken', 'Keep it accepts the photo');
  ok(!hasButton(env.page(), 'Keep it'));
  // a retake replaces the photo
  tile(env, 'licence').click(); env.clock.advance(300);
  eq(tile(env, 'licence').getAttribute('data-state'), 'taken', 'the second licence photo is not advised again');

  send().click();
  eq(cmds(env), ['send_profile']);
  eq(Object.keys(env.calls[0].photos).sort(), ['licence', 'nic_back', 'nic_front', 'photo', 'selfie'], 'all five photos');
  eq(env.calls[0].fields, { nic: '35202-1234567-1', licence: 'LHR-0425-8891', expiry: '14 Mar 2029' }, 'fields');
  eq(env.goLog[env.goLog.length - 1], ['status', {}], 'goes to status');
  eq(env.W.setup.profile, 'sent', 'the world says sent');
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
  eq(text(nic.parentNode.querySelector('.dj-err')), '', 'error cleared');
  const exp = e2.page().querySelector('#dj-f-expiry');
  [['14/03/2029', '14 Mar 2029'], ['2029-03-14', '14 Mar 2029'], ['14 march 2029', '14 Mar 2029'], ['31 Feb 2029', ''], ['soon', '']].forEach(([raw, want]) => {
    exp.value = raw; exp.dispatch('change'); eq(exp.value, want, 'expiry ' + raw);
  });
  const lic = e2.page().querySelector('#dj-f-licence');
  lic.value = 'lhr 0425 8891'; lic.dispatch('change'); eq(lic.value, 'LHR-0425-8891');
  // fields may be left empty: only the photos gate Send
  takeAll(e2);
  lic.value = ''; nic.value = ''; exp.value = '';
  buttonByText(e2.page(), 'Send to owner').click();
  eq(e2.goLog[e2.goLog.length - 1][0], 'status', 'sent with fields left empty');
  eq(Object.keys(e2.calls[0].fields), [], 'only filled fields are sent');
  // a camera that is refused names the fix and takes nothing
  const e3 = boot({ act: () => ({ ok: false, error: 'denied' }) });
  e3.go('profile');
  tile(e3, 'selfie').click(); e3.clock.advance(300);
  eq(e3.toasts, ['The camera did not open. Allow the camera and try again.']);
  has(text(e3.page()), 'Photos · 0 of 5');
  // offline: saved on the phone first, the status says so
  const e4 = boot({ offline: true });
  fillProfile(e4);
  buttonByText(e4.page(), 'Send to owner').click();
  eq(e4.calls[0].cmd, 'send_profile');
  eq(e4.goLog[e4.goLog.length - 1][0], 'status');
  has(text(e4.page()), 'Saved · sends when online');
  // the send itself refused: stays on the page and says so
  const e5 = boot();
  e5.win.MD_STUB_CMDS.send_profile = () => ({ ok: false, error: 'bridge', effects: [] });
  fillProfile(e5);
  buttonByText(e5.page(), 'Send to owner').click();
  has(text(e5.page()), 'Not sent. Try again.'); eq(e5.goLog.length, 0);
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
  env.clock.advance(20000);
  eq(env.goLog.length, goBefore + 1, 'and the checking stopped');

  // accepted at once through the demo control
  const e2 = boot();
  fillProfile(e2);
  buttonByText(e2.page(), 'Send to owner').click();
  buttonByText(e2.page(), 'Owner accepts (demo)').click();
  eq(e2.page().querySelector('h2[data-state="accepted"]') !== null, true);
  e2.clock.advance(1500);
  eq(e2.goLog[e2.goLog.length - 1][0], 'allow');
  // a profile that was already accepted when the app opened goes on the same way
  const e2b = boot({ world: { setup: { joined: true, profile: 'accepted' } } });
  e2b.go('status');
  eq(e2b.page().querySelector('h2[data-state="accepted"]') !== null, true);
  e2b.clock.advance(1500);
  eq(e2b.goLog[e2b.goLog.length - 1], ['allow', { which: 'notifications' }]);

  // declined: back to profile, tiles and fields kept, the owner's request in words, Call owner
  const e3 = boot();
  fillProfile(e3);
  const nicBefore = e3.page().querySelector('#dj-f-nic').value;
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
  eq(e3.page().querySelector('#dj-f-nic').value, nicBefore, 'fields kept');
  ok(nicBefore !== '', 'the fields had been filled');
  buttonByText(e3.page(), 'Call owner').click(); e3.clock.advance(300);
  eq(e3.acts[e3.acts.length - 1], { act: 'call_owner' }, 'Call owner act');
  // sending again works with no new photos
  buttonByText(e3.page(), 'Send to owner').click();
  eq(e3.calls[e3.calls.length - 1].cmd, 'send_profile');
  eq(e3.goLog[e3.goLog.length - 1][0], 'status');
  has(text(e3.page()), 'Waiting for the owner');
  // the same after the app was restarted: the tiles come back from the phone's saved view
  const e3b = boot({ world: { setup: { joined: true, profile: 'sent' } } });
  e3b.win.MD_FFI.handle({ cmd: 'demo_owner_decision', to: 'declined' });
  e3b.go('profile');
  has(text(e3b.page()), 'Photos · 5 of 5'); has(text(e3b.page()), 'Your owner asked you to send it again');
  eq(e3b.page().querySelector('#dj-f-nic').value, '35202-1234567-1');
  eq(e3b.page().querySelector('#dj-f-expiry').value, '14 Mar 2029');
  // Send again from the status page goes to profile at once
  const e3c = boot();
  fillProfile(e3c); buttonByText(e3c.page(), 'Send to owner').click();
  buttonByText(e3c.page(), 'Owner declines (demo)').click();
  buttonByText(e3c.page(), 'Send again').click();
  eq(e3c.goLog[e3c.goLog.length - 1], ['profile', { declined: true }]);

  // new phone waiting is a different owner decision with its own words
  const e4 = boot({ world: { setup: { joined: true, profile: 'sent' } } });
  e4.win.MD_FFI.handle({ cmd: 'demo_owner_decision', to: 'new_phone' });
  e4.go('status');
  has(text(e4.page()), 'Waiting for the owner to approve your new phone');
  eq(e4.page().querySelector('h2[data-state="new_phone"]') !== null, true);
  // not known yet (no view): neutral, never a guess
  const e5 = boot({ viewOverride: { status: () => null } });
  e5.go('status');
  has(text(e5.page()), 'Checking with your owner'); has(text(e5.page()), 'Not known yet');
  ok(text(e5.page()).indexOf('Accepted') < 0 && text(e5.page()).indexOf('Waiting') < 0, 'no guessed state');
  // the polling timer dies with the page
  const e6 = boot({ world: { setup: { joined: true, profile: 'sent' } } });
  e6.go('status');
  e6.go('join');
  e6.clock.advance(15000);
  eq(e6.queries.filter((v) => v === 'status').length, 1, 'no more status checks after leaving');
  // Urdu draft strings render for the same states
  const eu = boot({ lang: 'ur', world: { setup: { joined: true, profile: 'sent' } } });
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
  has(text(env.page()), 'If you choose Not now, we ask again when you start duty.');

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
  eq(env.W.setup.permissions, { notifications: true, location: false, battery: true }, 'the world keeps the answers');

  // a system dialog that says no: the same, nothing blocks
  const e2 = boot({ act: () => ({ ok: true, granted: false }) });
  e2.go('allow', { which: 'location' });
  buttonByText(e2.page(), 'Allow').click(); e2.clock.advance(300);
  eq(e2.calls[0], { cmd: 'permission_answer', which: 'location', allowed: false }, 'refused in the system dialog');
  eq(e2.goLog[e2.goLog.length - 1], ['allow', { which: 'battery' }]);
  // no device answer at all: the same
  const e2b = boot({ noDevice: true });
  e2b.go('allow', { which: 'notifications' });
  buttonByText(e2b.page(), 'Allow').click();
  eq(e2b.calls[0], { cmd: 'permission_answer', which: 'notifications', allowed: false });
  eq(e2b.goLog[e2b.goLog.length - 1], ['allow', { which: 'location' }]);

  // consent: three switches, all off; the contract row; Accept
  env.go('consent');
  const sw = env.page().all('button[role="switch"]');
  eq(sw.length, 3, 'three switches');
  eq(sw.map((s) => s.getAttribute('aria-checked')), ['false', 'false', 'false'], 'switches start off');
  eq(sw.map((s) => s.getAttribute('role')), ['switch', 'switch', 'switch']);
  ['Location during duty', 'Photos for fuel and expenses', 'Pay records', 'Monitoring contract', 'Read and accept'].forEach((s) => has(text(env.page()), s));
  has(text(env.page()), 'Without Location, duty cannot start.');
  sw[0].click();
  ok(text(env.page()).indexOf('Without Location, duty cannot start.') < 0, 'the warning goes with the switch');
  sw[2].click();
  buttonByText(env.page(), 'Accept').click();
  eq(env.calls[3], { cmd: 'consent_decide', purposes: ['location', 'pay'] }, 'only the switched-on purposes');
  eq(env.calls[4], { cmd: 'contract_sign' }, 'Accept also accepts the contract');
  eq(env.goLog[env.goLog.length - 1], ['duty', {}], 'opens duty');
  eq(env.W.join.purposes, { location: true, photos: false, pay: true });
  eq([env.W.setup.consent, env.W.setup.contract, env.W.stage], [true, true, 'live'], 'the world is set up');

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
  // the page keeps the switches when the language changes
  const e3c = boot();
  e3c.go('consent');
  const s3 = e3c.page().all('button[role="switch"]');
  s3[1].click();
  e3c.MD.setLang('ur');
  eq(e3c.page().all('button[role="switch"]').map((s) => s.getAttribute('aria-checked')), ['false', 'true', 'false'], 'switches survive a re-render');

  // the contract page: read, accept, back to consent with the row marked
  const e4 = boot();
  e4.go('consent');
  e4.page().all('.md-row')[0].dispatch('click');
  eq(e4.goLog[e4.goLog.length - 1][0], 'contract');
  eq(e4.page().querySelector('.md-rows').children.length, 5, 'the clauses are readable');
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
  ok(e5.W.stage !== 'live', 'not live until the face is enrolled');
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
  const e6 = boot({ world: { setup: { faceNeeded: true } } });
  e6.go('face-enrol');
  e6.page().querySelector('#dj-face-code').value = '2468'; buttonByText(e6.page(), 'Start').click(); e6.clock.advance(300);
  eq(e6.calls[0], { cmd: 'face_enrol', code: '2468', frames: 3 });
  eq(e6.page().getAttribute('data-state'), 'enrolled');
  has(text(e6.page()), 'Face saved on your phone');
  buttonByText(e6.page(), 'Continue').click();
  eq(e6.goLog[e6.goLog.length - 1][0], 'duty');
  eq(e6.W.stage, 'live');

  // every page and state renders in English and Urdu with no leftovers
  ['en', 'ur'].forEach((lang) => {
    const ev = boot({ lang, world: { setup: { joined: true, profile: 'sent' } } });
    [['join'], ['join', { code: '47192058' }], ['profile'], ['profile', { declined: true }], ['status'], ['allow', { which: 'notifications' }], ['allow', { which: 'location' }], ['allow', { which: 'battery' }], ['consent'], ['contract'], ['face-enrol']].forEach(([id, p]) => {
      ev.go(id, p);
      const t_ = text(ev.page());
      ok(t_.length > 10, lang + ' ' + id + ' has text');
      ok(!/undefined|\[object|\{[a-z]+\}/.test(t_), lang + ' ' + id + ': leftover in ' + JSON.stringify(t_.slice(0, 200)));
      if (lang === 'ur') ok(/[؀-ۿ]/.test(t_), 'ur ' + id + ' shows Urdu');
    });
  });
});

/* ================================================================== dui_join_006 (merged: the shell row's real data layer) */
check('dui_join_006', 'merged result: the real ffi-stub.js and stand-in.js drive the whole pairing, Offline button included', () => {
  if (!fs.existsSync(REAL.stub) || !fs.existsSync(REAL.standIn)) return 'skip';
  const env = boot({ real: true, state: 'fresh' });
  const W = env.W;
  eq(W.stage, 'join');
  // the sample codes of the real stand-in: expired and used show the one message
  [env.win.MD_STANDIN.sample.expiredCode, env.win.MD_STANDIN.sample.usedCode].forEach((code) => {
    joinWith(env, code);
    eq(statusText(env), DEAD_MSG, 'sample code ' + code);
  });
  // wrong: the count comes from the join view, kept in W.invite
  joinWith(env, '12345678');
  has(statusText(env), 'This code is not right. 4 tries left.');
  // Offline button: join is refused by the stub, the digits are kept, and it joins when Online is back
  env.win.MD_FFI.proto.setOffline(true);
  env.go('join'); typeDigits(env, '47192058'); buttonByText(env.page(), 'Join').click();
  has(statusText(env), 'No network');
  eq(env.goLog.length, 0);
  env.win.MD_FFI.proto.setOffline(false);
  env.clock.advance(4000);
  eq(env.goLog[env.goLog.length - 1], ['profile', {}], 'joined by itself');
  eq([W.setup.joined, W.stage, W.invite.state], [true, 'profile', 'used']);
  // the profile, with the real photo reader samples and the first licence photo advised a retake
  env.go('profile');
  takeAll(env);
  eq(tile(env, 'licence').getAttribute('data-state'), 'retake', 'retake advised through MD_FFI.proto.actAnswers');
  buttonByText(env.page(), 'Keep it').click();
  eq(env.page().querySelector('#dj-f-nic').value, '35202-1234567-1');
  eq(env.page().querySelector('#dj-f-licence').value, 'LHR-0425-8891');
  eq(env.page().querySelector('#dj-f-expiry').value, '14 Mar 2029');
  buttonByText(env.page(), 'Send to owner').click();
  eq(env.goLog[env.goLog.length - 1], ['status', {}]);
  eq([W.setup.profile, W.stage], ['sent', 'status']);
  has(text(env.page()), 'Waiting for the owner');
  env.clock.advance(6000);
  env.clock.advance(1500);
  eq(env.goLog[env.goLog.length - 1], ['allow', { which: 'notifications' }], 'accepted, then allow');
  eq(W.setup.profile, 'accepted');
  // the three permissions: Allow, Not now, Allow
  buttonByText(env.page(), 'Allow').click(); env.clock.advance(300);
  buttonByText(env.page(), 'Not now').click();
  buttonByText(env.page(), 'Allow').click(); env.clock.advance(300);
  eq(env.goLog[env.goLog.length - 1][0], 'consent');
  eq(W.setup.permissions, { notifications: true, location: false, battery: true });
  const sw = env.page().all('button[role="switch"]');
  sw[0].click();
  buttonByText(env.page(), 'Accept').click();
  eq(env.goLog[env.goLog.length - 1], ['duty', {}]);
  eq([W.setup.consent, W.setup.contract, W.stage], [true, true, 'live']);
  // the snapshots start the pages in the right place: waiting shows status waiting, joining an empty profile
  const ew = boot({ real: true, state: 'waiting' });
  ew.go('status');
  has(text(ew.page()), 'Waiting for the owner');
  const ej = boot({ real: true, state: 'joining' });
  ej.go('profile');
  has(text(ej.page()), 'Photos · 0 of 5');
  const eo = boot({ real: true, state: 'ordinaryDay' });
  eo.go('consent');   // a set-up driver who reopens consent finds the contract accepted
  has(text(eo.page()), 'Accepted');
});

/* ================================================================== dui_join_007 (merged: the shell row's own MD.act, a real Promise) */
const flush = async () => { for (let i = 0; i < 5; i++) await Promise.resolve(); };
async function checkAsync(id, name, fn) {
  try { const r = await fn(); if (r === 'skip') { skipped++; console.log('skip ' + id + ' ' + name); } else console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
await checkAsync('dui_join_007', 'merged result: the shell row’s own MD.act (a Promise over MDNative.act) fills the boxes from a scan and takes photos', async () => {
  if (!fs.existsSync(REAL.shell) || !fs.existsSync(REAL.stub) || !fs.existsSync(REAL.standIn)) return 'skip';
  const env = boot({ real: true, driverShell: true, state: 'fresh' });
  ok(typeof env.MD.act === 'function', 'the shell row defines MD.act');
  env.go('join');
  buttonByText(env.page(), 'Scan QR').click();
  eq(env.acts, [{ act: 'scan_qr' }], 'act reached MDNative.act');
  env.clock.advance(300); await flush();
  eq(box(env).map((b) => b.value).join(''), '47192058', 'the scan filled the boxes');
  buttonByText(env.page(), 'Join').click();
  eq(env.calls[0], { cmd: 'join', code: '47192058', invite: 'mdinv1.5f3a9c21.47192058' });
  eq(env.goLog[env.goLog.length - 1], ['profile', {}]);
  env.go('profile');
  tile(env, 'nic_front').click(); env.clock.advance(300); await flush();
  eq(tile(env, 'nic_front').getAttribute('data-state'), 'taken');
  eq(env.page().querySelector('#dj-f-nic').value, '35202-1234567-1');
  tile(env, 'licence').click(); env.clock.advance(300); await flush();
  eq(tile(env, 'licence').getAttribute('data-state'), 'retake', 'the stand-in advises a retake of the first licence photo');
  env.go('allow', { which: 'notifications' });
  buttonByText(env.page(), 'Allow').click(); env.clock.advance(300); await flush();
  eq(env.goLog[env.goLog.length - 1], ['allow', { which: 'location' }]);
  // no native bridge: the shell answers {ok:false, error:'no_native'}, the page carries on
  const e2 = boot({ real: true, driverShell: true, state: 'fresh' });
  e2.win.MDNative = undefined;
  e2.go('join');
  buttonByText(e2.page(), 'Scan QR').click(); await flush();
  eq(e2.toasts, ['Could not scan. Type the code instead.']);
});

/* ================================================================== int_dui_dob_001-003 (md-x-int-dui-dob: birth date, PRV-025) */
check('int_dui_dob_001-003', 'profile: asks a birth date and send_profile carries it (001); under 18 shows the reason and sends nothing (002); an adult date goes on to status as before (003)', () => {
  const thisYear = new Date().getUTCFullYear();
  const env = boot();
  fillProfile(env);
  // 001: the page asks the date of birth, tidied like the other dates
  const dob = () => env.page().querySelector('#dj-f-dob');
  ok(dob() !== null, 'a birth date box');
  has(text(env.page()), 'Date of birth'); has(text(env.page()), 'Format: 14 Mar 1990');
  dob().value = '14/03/1990'; dob().dispatch('change');
  eq(dob().value, '14 Mar 1990', 'tidied');
  // 002: under 18 is refused on the page with the reason, nothing is sent
  const young = '14 Mar ' + (thisYear - 10);
  dob().value = young; dob().dispatch('change');
  buttonByText(env.page(), 'Send to owner').click();
  eq(cmds(env), [], 'nothing sent under 18');
  has(text(env.page()), 'A driver must be 18 or older, so this cannot be sent.');
  ok(!env.goLog.some((g) => g[0] === 'status'), 'stays on the profile');
  // the stand-in refuses the same way if the page ever sent it
  const photos = {}; KINDS.forEach((k) => { photos[k] = 'taken'; });
  const refused = env.win.MD_FFI.handle({ cmd: 'send_profile', photos, fields: { dob: young } });
  eq([refused.ok, refused.error], [false, 'under_age'], 'the stand-in refuses with under_age');
  eq(env.W.setup.profile, 'none', 'nothing kept');
  env.calls.length = 0;   // the direct call above is not the page's
  // typing a new date clears the reason
  dob().value = '14 Mar 1990'; dob().dispatch('change');
  eq(text(dob().parentNode.querySelector('.dj-err')), '', 'reason cleared');
  // 003: an adult date sends and carries the birth date
  buttonByText(env.page(), 'Send to owner').click();
  eq(cmds(env), ['send_profile']);
  eq(env.calls[0].fields.dob, '14 Mar 1990', 'send_profile carries the birth date');
  eq(env.goLog[env.goLog.length - 1], ['status', {}], 'goes to status');
  eq(env.W.setup.profile, 'sent');
});

console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_join_001-007 + int_dui_dob_001-003' + (skipped ? ', ' + skipped + ' skipped' : '') + ')');
process.exit(failed ? 1 : 0);

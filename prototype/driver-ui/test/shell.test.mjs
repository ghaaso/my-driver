// Shell tests for the driver UI (ids dui_shell_001-004, plus 005-006 for the stand-in world and the chrome).
// No network, no npm. Run: node prototype/driver-ui/test/shell.test.mjs
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');   // prototype/driver-ui
const readFile = (rel) => fs.readFileSync(path.resolve(root, rel), 'utf8');
const exists = (rel) => fs.existsSync(path.resolve(root, rel));
const indexHtml = readFile('index.html');

/* files of the four page rows: they land after the shell, so they may be absent here */
const PENDING = [
  'data/stand-in-join.js', 'data/stand-in-duty.js', 'data/stand-in-pay.js', 'data/stand-in-me.js',
  'js/pages/join.js', 'js/pages/duty.js', 'js/pages/pay.js', 'js/pages/me.js'
];

let failed = 0;
async function check(id, name, fn) {
  try { await fn(); console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}
function ok(cond, what) { if (!cond) throw new Error(what || 'assertion failed'); }

/* ------------------------------------------------------------------ a fake DOM, enough to run shell.js and components.js */
class FakeEl {
  constructor(tag, doc) {
    this.tag = tag; this.nodeType = 1; this.doc = doc; this.children = []; this.attrs = {}; this.style = {};
    this.className = ''; this._text = ''; this.hidden = false; this.parentNode = null; this.listeners = {};
  }
  get classList() {
    const self = this;
    const list = () => self.className.split(/\s+/).filter(Boolean);
    return {
      add(c) { const l = list(); if (l.indexOf(c) < 0) l.push(c); self.className = l.join(' '); },
      remove(c) { self.className = list().filter((x) => x !== c).join(' '); },
      toggle(c, on) { const has = list().indexOf(c) >= 0; const want = on === undefined ? !has : !!on; if (want && !has) this.add(c); if (!want && has) this.remove(c); },
      contains(c) { return list().indexOf(c) >= 0; }
    };
  }
  get textContent() { return this._text + this.children.map((c) => (c.nodeType === 3 ? c.textContent : c.textContent)).join(''); }
  set textContent(v) { this._text = String(v); this.children = []; }
  set innerHTML(v) { this._html = v; this.children = []; }
  get innerHTML() { return this._html || ''; }
  appendChild(c) { if (c.parentNode) c.parentNode.removeChild(c); c.parentNode = this; this.children.push(c); return c; }
  removeChild(c) { const i = this.children.indexOf(c); if (i >= 0) this.children.splice(i, 1); c.parentNode = null; return c; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  setAttribute(k, v) { this.attrs[k] = String(v); }
  getAttribute(k) { return Object.prototype.hasOwnProperty.call(this.attrs, k) ? this.attrs[k] : null; }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
  removeEventListener() {}
  focus() {}
  querySelectorAll(sel) {
    const want = sel.split(',').map((s) => s.trim().replace(/^\./, ''));
    const out = [];
    const walk = (n) => { n.children.forEach((c) => { if (c.nodeType === 1) { if (want.some((w) => c.classList.contains(w))) out.push(c); walk(c); } }); };
    walk(this);
    return out;
  }
  querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
  click() { (this.listeners.click || []).forEach((f) => f({ preventDefault() {} })); }
}
function fakeDocument() {
  const byId = {};
  const doc = {
    createElement: (t) => new FakeEl(t, doc),
    createElementNS: (ns, t) => new FakeEl(t, doc),
    createTextNode: (t) => ({ nodeType: 3, textContent: String(t), children: [] }),
    getElementById: (id) => (byId[id] = byId[id] || new FakeEl('div', doc)),
    addEventListener() {}, removeEventListener() {}, write() {}
  };
  doc.documentElement = new FakeEl('html', doc);
  doc.body = new FakeEl('body', doc);
  doc.activeElement = null;
  return doc;
}
const textOf = (n) => (n.nodeType === 3 ? n.textContent : n.textContent);
function allEls(n, out = []) { n.children.forEach((c) => { if (c.nodeType === 1) { out.push(c); allEls(c, out); } }); return out; }
function byText(n, t) { return allEls(n).filter((e) => e.textContent === t); }

/* ------------------------------------------------------------------ an environment: window, document, files run in order */
function makeEnv(o = {}) {
  const document = fakeDocument();
  const timers = [];
  const win = {
    document,
    location: Object.assign({ protocol: 'file:', search: '' }, o.location || {}),
    navigator: o.navigator || { languages: ['en-US'], language: 'en-US' },
    console,
    setTimeout: o.realTimers ? setTimeout : (f, ms) => { timers.push({ f, ms }); return timers.length; },
    clearTimeout: () => {},
    getComputedStyle: () => ({ getPropertyValue: () => '0ms' }),
    requestAnimationFrame: () => 0,
    Promise
  };
  if (o.MDNative) win.MDNative = o.MDNative;
  if (o.XMLHttpRequest) win.XMLHttpRequest = o.XMLHttpRequest;
  win.window = win;
  const ctx = vm.createContext(win);
  const env = { win, ctx, document, timers, loaded: [], missing: [] };
  env.run = (rel) => {
    if (!exists(rel)) { env.missing.push(rel); return false; }
    vm.runInContext(readFile(rel), ctx, { filename: rel });
    env.loaded.push(rel);
    return true;
  };
  env.eval = (src) => vm.runInContext(src, ctx);
  return env;
}

/* boot the shell with the stub, the stand-in and the owner components; optional pages registered before start */
function boot(o = {}) {
  const env = makeEnv(o);
  ['data/ffi-stub.js', 'data/stand-in.js', 'js/shell.js', '../owner-ui/js/components.js'].forEach((f) => ok(env.run(f), 'cannot load ' + f));
  const rendered = [];
  const MD = env.win.MD;
  const ids = o.pages || {};
  Object.keys(ids).forEach((id) => {
    const def = ids[id];
    MD.registerPage(id, {
      tab: def.tab, title: def.title || id, action: def.action,
      render: (params, c) => { rendered.push(id); return MD.h('div', { class: 'p-' + id }, id + (params && params.code ? ':' + params.code : '')); }
    });
  });
  if (o.start !== false) MD.start();
  const frame = env.document.getElementById('md-frame');
  return {
    env, MD, rendered, frame,
    tabbar: env.document.getElementById('md-tabbar'),
    topbar: env.document.getElementById('md-topbar'),
    main: env.document.getElementById('md-main'),
    status: env.document.getElementById('md-status'),
    draft: env.document.getElementById('md-draft'),
    switcher: env.document.getElementById('md-switcher'),
    ffi: env.win.MD_FFI,
    back: () => allEls(env.document.getElementById('md-topbar')).filter((e) => e.classList.contains('md-topbar__back'))[0],
    title: () => allEls(env.document.getElementById('md-topbar')).filter((e) => e.classList.contains('md-topbar__title'))[0].textContent,
    current: () => { const t = allEls(env.document.getElementById('md-tabbar')).filter((e) => e.tag === 'button' && e.attrs['aria-current'] === 'page'); return t.length ? t[0].textContent : null; }
  };
}

const ROOT_PAGES = {
  join: { tab: null }, profile: { tab: null }, status: { tab: null }, allow: { tab: null }, consent: { tab: null }, contract: { tab: null },
  duty: { tab: 'duty' }, trip: { tab: 'duty' }, errand: { tab: 'duty' },
  pay: { tab: 'pay' }, 'pay-notice': { tab: 'pay' }, statement: { tab: 'pay' },
  me: { tab: 'me' }, goal: { tab: 'me' }, records: { tab: 'me' }
};

/* ------------------------------------------------------------------ dui_shell_001 */
function scriptsOf(html) {
  const out = [];
  const re = /<script\b([^>]*)>([\s\S]*?)<\/script>/g;
  let m;
  while ((m = re.exec(html))) {
    const src = /\bsrc="([^"]*)"/.exec(m[1]);
    const id = /\bid="([^"]*)"/.exec(m[1]);
    out.push({ src: src ? src[1] : null, id: id ? id[1] : null, body: m[2], attrs: m[1] });
  }
  return out;
}

/* what a browser does with index.html: run the choice script (it document.writes the bridge), then the rest in order */
function loadIndex(o) {
  const env = makeEnv(o);
  const written = [];
  env.document.write = (s) => written.push(s);
  const sc = scriptsOf(indexHtml);
  for (const s of sc) {
    if (s.src) { env.run(s.src); continue; }
    if (s.id === 'md-bridge-choice') {
      vm.runInContext(s.body, env.ctx);
      written.splice(0).forEach((w) => { const m = /src="([^"]+)"/.exec(w); if (m) env.run(m[1]); });
      continue;
    }
    vm.runInContext(s.body, env.ctx);          // the inline MD.start()
  }
  return env;
}

await check('dui_shell_001', 'index.html loads the owner tokens, base and components, the stub on file or ?standin and ffi-live.js over http or with MDNative', () => {
  const links = [...indexHtml.matchAll(/<link rel="stylesheet" href="([^"]+)"/g)].map((m) => m[1]);
  eq(links, ['../owner-ui/css/tokens.css', '../owner-ui/css/base.css', 'css/driver.css'], 'stylesheets in order');
  links.forEach((l) => ok(exists(l), 'stylesheet missing on disk: ' + l));

  const sc = scriptsOf(indexHtml);
  const statics = sc.filter((s) => s.src).map((s) => s.src);
  const want = ['data/stand-in.js', 'data/stand-in-join.js', 'data/stand-in-duty.js', 'data/stand-in-pay.js', 'data/stand-in-me.js',
    'js/shell.js', '../owner-ui/js/components.js', 'js/pages/join.js', 'js/pages/duty.js', 'js/pages/pay.js', 'js/pages/me.js'];
  eq(statics, want, 'static script order (page and piece files listed from the start)');
  ['data/stand-in.js', 'js/shell.js', '../owner-ui/js/components.js', '../owner-ui/data/ffi-live.js', 'data/ffi-stub.js'].forEach((f) => ok(exists(f), 'missing on disk: ' + f));
  statics.filter((f) => PENDING.indexOf(f) < 0).forEach((f) => ok(exists(f), 'missing on disk: ' + f));
  ok(sc[sc.length - 1].body.trim() === 'MD.start();', 'MD.start() is the last script');
  ok(sc.filter((s) => s.src).every((s) => !/type="module"|defer|async/.test(s.attrs)), 'classic scripts only: a missing file cannot hold the others back');
  ok(sc.findIndex((s) => s.id === 'md-bridge-choice') < sc.findIndex((s) => s.src === 'data/stand-in.js'), 'the bridge comes first');

  // the choice script against fake locations (the same logic as the owner index.html)
  const m = sc.find((s) => s.id === 'md-bridge-choice');
  function choose(location, extra) {
    const written = [];
    const ctx = vm.createContext(Object.assign({ location, document: { write: (s) => written.push(s) } }, extra || {}));
    ctx.window = ctx;
    vm.runInContext(m.body, ctx);
    return written.join('\n');
  }
  const stub = (s) => s.indexOf('"data/ffi-stub.js"') >= 0 && s.indexOf('ffi-live.js') < 0;
  const live = (s) => s.indexOf('"../owner-ui/data/ffi-live.js"') >= 0 && s.indexOf('ffi-stub.js') < 0;
  ok(stub(choose({ protocol: 'file:', search: '' })), 'file origin must load the stub');
  ok(stub(choose({ protocol: 'http:', search: '?standin' })), '?standin must load the stub');
  ok(stub(choose({ protocol: 'https:', search: '?a=1&standin=1' })), 'standin among params must load the stub');
  ok(live(choose({ protocol: 'http:', search: '' })), 'http must load the live bridge');
  ok(live(choose({ protocol: 'https:', search: '?x=notstandin' })), 'a lookalike param must not select the stub');
  ok(live(choose({ protocol: 'file:', search: '' }, { MDNative: {} })), 'MDNative must load the live bridge');

  // the whole page, as a browser runs it, with whatever page files exist (the pending ones are skipped, as a 404 is)
  const f = loadIndex({ location: { protocol: 'file:', search: '' } });
  ok(f.loaded.indexOf('data/ffi-stub.js') >= 0 && f.loaded.indexOf('../owner-ui/data/ffi-live.js') < 0, 'file: stub loaded');
  ok(typeof f.win.MD_FFI.setState === 'function' && !f.win.MD_FFI.live, 'stub MD_FFI is not live');
  f.missing.forEach((x) => ok(PENDING.indexOf(x) >= 0, 'unexpected missing file ' + x));
  ok(f.win.MD && typeof f.win.MD.start === 'function', 'MD defined');
  ok(f.document.getElementById('md-main').children.length === 1, 'the first page rendered although other files may be absent');

  const mdNative = {
    query: (v) => (v === 'shell' ? '{"error":"unknown_view"}' : '{"error":"unknown_view"}'),
    handle: () => '{"ok":true,"effects":[]}'
  };
  const l = loadIndex({ location: { protocol: 'file:', search: '' }, MDNative: mdNative });
  ok(l.loaded.indexOf('../owner-ui/data/ffi-live.js') >= 0 && l.loaded.indexOf('data/ffi-stub.js') < 0, 'MDNative: live bridge loaded');
  eq(l.win.MD_FFI.live, true, 'MD_FFI.live');
  ok(l.document.getElementById('md-main').children.length === 1, 'live: join (or its placeholder) opened');
});

/* ------------------------------------------------------------------ dui_shell_002 */
await check('dui_shell_002', 'tab null hides the tab bar; duty, pay, me route to their roots; back returns to the tree parent', () => {
  const t = boot({ pages: ROOT_PAGES, search: '' });
  // fresh: join, a setup page
  eq(t.rendered, ['join'], 'fresh opens join');
  eq(t.tabbar.hidden, true, 'tab bar hidden on a tab-null page');
  eq(t.back().hidden, true, 'no back button on join');
  t.MD.back();
  eq(t.rendered, ['join'], 'back on a setup page does nothing');
  t.MD.go('allow');
  eq(t.tabbar.hidden, true, 'allow (tab null) hides the tab bar');
  t.MD.go('contract');
  eq(t.tabbar.hidden, true, 'contract hides the tab bar');
  eq(t.back().hidden, false, 'contract has a back button');
  t.MD.back();
  eq(t.rendered[t.rendered.length - 1], 'consent', 'contract goes back to consent');

  // the three tabs
  t.MD.go('duty');
  eq(t.tabbar.hidden, false, 'tab bar shown on duty');
  eq(t.current(), 'Duty', 'duty tab lit');
  t.MD.tab('pay'); eq(t.rendered[t.rendered.length - 1], 'pay'); eq(t.current(), 'Pay');
  t.MD.tab('me'); eq(t.rendered[t.rendered.length - 1], 'me'); eq(t.current(), 'Me');
  t.MD.tab('duty'); eq(t.rendered[t.rendered.length - 1], 'duty'); eq(t.current(), 'Duty');
  eq(t.back().hidden, true, 'no back button on a root');
  t.MD.tab('nonsense'); eq(t.rendered[t.rendered.length - 1], 'duty', 'unknown tab ignored');

  // the tree
  t.MD.go('trip'); eq(t.current(), 'Duty'); eq(t.back().hidden, false);
  t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'duty', 'trip back to duty');
  t.MD.go('errand'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'duty', 'errand back to duty');
  t.MD.tab('pay'); t.MD.go('pay-notice'); eq(t.current(), 'Pay');
  t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'pay', 'pay-notice back to pay');
  t.MD.go('statement'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'pay', 'statement back to pay');
  t.MD.tab('me'); t.MD.go('goal'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'me', 'goal back to me');
  // a cross-link goes back to where it came from (records belongs to Me and to the day on Duty)
  t.MD.go('records'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'me', 'records opened from me returns to me');
  t.MD.tab('duty'); t.MD.go('records'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'duty', 'records opened from duty returns to duty');

  // a tab remembers where you were; tapping the lit tab again returns to its root
  t.MD.tab('duty'); t.MD.go('trip'); t.MD.tab('pay'); t.MD.tab('duty');
  eq(t.rendered[t.rendered.length - 1], 'trip', 'duty tab returns to the open trip');
  t.MD.tab('duty'); eq(t.rendered[t.rendered.length - 1], 'duty', 'tapping the lit tab goes to its root');

  // back at a root: another tab goes to duty, duty itself offers to close (a toast)
  t.MD.tab('pay'); t.MD.back(); eq(t.rendered[t.rendered.length - 1], 'duty', 'back on pay goes to duty');
  const toasts = allEls(t.env.document.getElementById('md-overlay')).filter((e) => e.classList.contains('md-toast'));
  eq(toasts.length, 0, 'no toast yet');
  t.MD.back();
  const toasts2 = allEls(t.env.document.getElementById('md-overlay')).filter((e) => e.classList.contains('md-toast'));
  eq(toasts2.length, 1, 'back on duty shows the first-screen toast');
  ok(/first screen/.test(toasts2[0].textContent), 'toast text');

  // a page that is not loaded: a calm placeholder, the tab bar for a working page, none for a setup page
  const u = boot({ pages: {}, search: '' });
  ok(/not built/.test(u.main.children[0].textContent), 'unregistered page shows the placeholder');
  eq(u.tabbar.hidden, true, 'unregistered setup page (join) has no tab bar');
  u.MD.go('duty'); eq(u.tabbar.hidden, false, 'unregistered duty keeps the tab bar');
});

/* ------------------------------------------------------------------ dui_shell_003 */
await check('dui_shell_003', 'a registered stub view and command answer through MD_FFI.query and handle with the K2 envelope; unknown view is null', () => {
  const t = boot({ pages: ROOT_PAGES, start: false });
  const ffi = t.ffi, win = t.env.win;
  ffi.setState('ordinaryDay');
  win.MD_STUB_VIEWS.probe = (W, p) => ({ n: p && p.n != null ? p.n : 1, who: W.driver.name });
  win.MD_STUB_CMDS.probe_cmd = (c, W) => { W.probe = (W.probe || 0) + (c.by || 1); return ['probe', 'duty', 'probe']; };
  win.MD_STUB_CMDS.probe_obj = () => ({ effects: ['probe'], id: 'x9' });
  win.MD_STUB_CMDS.probe_refuse = () => { throw ffi.FfiError('NotReady', 'no'); };
  win.MD_STUB_CMDS.probe_no = () => ({ ok: false, error: 'rule', effects: ['probe'] });
  win.MD_STUB_CMDS.permission_answer = () => ['allow'];
  win.MD_STUB_CMDS.join = () => ['join'];

  eq(ffi.query('probe', { n: 5 }), { n: 5, who: 'Imran' }, 'query with params');
  eq(ffi.query('probe'), { n: 1, who: 'Imran' }, 'query without params');
  eq(ffi.query('no-such-view', {}), null, 'unknown view');
  eq(ffi.query('shell').stage, 'live', 'the shell view');

  eq(ffi.handle({ cmd: 'probe_cmd', by: 2 }), { ok: true, effects: ['probe', 'duty'] }, 'K2 envelope, effects deduplicated');
  eq(ffi.handle('probe_cmd', { by: 3 }).ok, true, 'string form');
  eq(ffi.world().probe, 5, 'the command changed the world');
  eq(ffi.handle({ cmd: 'probe_obj' }), { ok: true, effects: ['probe'], id: 'x9' }, 'object return carries id');
  eq(ffi.handle({ type: 'probe_cmd' }).ok, true, 'type works as the key');
  eq(ffi.handle({ cmd: 'nope' }), { ok: false, error: 'unknown_command:nope', effects: [] }, 'unknown command');
  eq(ffi.handle({ cmd: 'probe_refuse' }), { ok: false, error: 'NotReady', effects: [] }, 'refusal carries the variant');
  eq(ffi.handle({ cmd: 'probe_no' }), { ok: false, error: 'rule', effects: ['probe'] }, 'returned refusal');

  // offline: saved on the phone first (queued), local acts are not queued, join needs the network
  eq(ffi.handle({ cmd: 'set_offline', offline: true }), { ok: true, effects: ['shell'] }, 'set_offline is local');
  eq(ffi.handle({ cmd: 'probe_cmd' }), { ok: true, effects: ['probe', 'duty'], queued: true }, 'queued when offline');
  eq(ffi.world().queued, 1, 'queue counted');
  eq(ffi.handle({ cmd: 'permission_answer' }).queued, undefined, 'a local act is not queued');
  eq(ffi.handle({ cmd: 'join' }), { ok: false, error: 'offline', effects: [] }, 'join refused offline');
  eq(ffi.handle({ cmd: 'probe_no' }).queued, undefined, 'a refused command is not queued');
  const sh = ffi.query('shell');
  eq([sh.offline, sh.queued], [true, 1], 'shell view shows the queue');
  ffi.handle({ cmd: 'set_offline', offline: false });
  eq(ffi.handle({ cmd: 'probe_cmd' }).queued, undefined, 'online again, not queued');
  eq(ffi.world().queued, 0, 'queue sent');
  eq(ffi.query('shell').lastSyncMin, 0, 'synced just now');

  // a view that throws answers null (as the live bridge on any error) and logs
  win.MD_STUB_VIEWS.boom = () => { throw new Error('x'); };
  const origErr = win.console.error; win.console.error = () => {};
  eq(ffi.query('boom'), null, 'throwing view');
  win.console.error = origErr;
  // before setState nothing answers
  const fresh = boot({ start: false });
  let threw = false;
  try { fresh.ffi.query('shell'); } catch (e) { threw = true; }
  ok(threw, 'query before setState is a programming error');
});

/* ------------------------------------------------------------------ dui_shell_004 */
await check('dui_shell_004', 'MDNative.act from the stub calls window.MD_actDone with the same id and a sample result after 300 ms', () => {
  const t = boot({ start: false });
  const win = t.env.win, ffi = t.ffi;
  ffi.setState('ordinaryDay');
  ok(win.MDNative && typeof win.MDNative.act === 'function', 'the stub defines MDNative.act');
  const done = [];
  win.MD_actDone = (id, json) => done.push([id, json]);

  const id = win.MDNative.act(JSON.stringify({ act: 'scan_qr' }));
  eq(typeof id, 'string', 'act returns an id');
  eq(done.length, 0, 'the answer is not immediate');
  eq(t.env.timers.length, 1, 'one timer');
  eq(t.env.timers[0].ms, 300, 'answered after 300 ms');
  t.env.timers[0].f();
  eq(done.length, 1, 'MD_actDone called once');
  eq(done[0][0], id, 'same id');
  eq(typeof done[0][1], 'string', 'resultJson is a string');
  const r = JSON.parse(done[0][1]);
  eq(r.ok, true); eq(r.code, '47192058', 'sample code'); eq(r.text, 'mdinv1.5f3a9c21.47192058', 'sample QR text');

  // every act of K-D3 answers a sample; ids differ
  const acts = [
    [{ act: 'photo', kind: 'nic_front', guide: 'front' }, (x) => x.kind === 'nic_front' && x.uri === 'sample://photo/nic_front' && x.read.nic === '35202-1234567-1'],
    [{ act: 'photo', kind: 'licence' }, (x) => x.read.licence === 'LHR-0425-8891' && x.read.expiry === '2029-03-14'],
    [{ act: 'photo', kind: 'pump' }, (x) => x.read.litres === 28.4 && x.read.price === 290],
    [{ act: 'photo', kind: 'odometer' }, (x) => x.read.odometer === 48617],
    [{ act: 'photo', kind: 'selfie' }, (x) => x.read && Object.keys(x.read).length === 0],
    [{ act: 'face_frames', moves: ['left', 'right'] }, (x) => x.passed === true && x.moves.length === 2],
    [{ act: 'ask_permission', which: 'location' }, (x) => x.which === 'location' && x.granted === true],
    [{ act: 'open_maps', lat: 31.5, lng: 74.3, label: 'School' }, (x) => x.opened === true && x.label === 'School'],
    [{ act: 'call_owner' }, (x) => x.number === '0300 1234567'],
    [{ act: 'whatsapp_owner' }, (x) => x.number === '923001234567'],
    [{ act: 'share_file', path: 'x.csv' }, (x) => x.shared === 'x.csv'],
    [{ act: 'open_vendor_battery' }, (x) => x.opened === true]
  ];
  const seen = {};
  acts.forEach(([a, pred]) => {
    done.length = 0; t.env.timers.length = 0;
    const aid = win.MDNative.act(a);
    ok(!seen[aid], 'ids are unique'); seen[aid] = 1;
    t.env.timers[0].f();
    eq(done[0][0], aid, a.act + ' same id');
    const x = JSON.parse(done[0][1]);
    ok(x.ok === true && pred(x), a.act + ' sample: ' + done[0][1]);
  });
  // an object works as well as a string; another key name for the act; unknown acts are refused calmly
  done.length = 0; t.env.timers.length = 0;
  win.MDNative.act({ type: 'open_vendor_battery' }); t.env.timers[0].f();
  eq(JSON.parse(done[0][1]).opened, true, 'type key');
  done.length = 0; t.env.timers.length = 0;
  win.MDNative.act('{"act":"teleport"}'); t.env.timers[0].f();
  eq(JSON.parse(done[0][1]), { ok: false, error: 'unknown_act' }, 'unknown act');
  done.length = 0; t.env.timers.length = 0;
  win.MDNative.act('not json'); t.env.timers[0].f();
  eq(JSON.parse(done[0][1]).ok, false, 'bad json is a refusal, not a throw');
  // a prototype override shows a refusal path
  ffi.proto.actAnswers.ask_permission = { ok: true, which: 'location', granted: false };
  done.length = 0; t.env.timers.length = 0;
  win.MDNative.act({ act: 'ask_permission', which: 'location' }); t.env.timers[0].f();
  eq(JSON.parse(done[0][1]).granted, false, 'override');
  // a real MDNative.act is never replaced
  const real = makeEnv({ MDNative: { act: () => 'real-1' } });
  real.run('data/ffi-stub.js');
  eq(real.win.MDNative.act(), 'real-1', 'existing MDNative.act kept');
});

/* ------------------------------------------------------------------ dui_shell_005 */
await check('dui_shell_005', 'CODE_LEN is 8 shown 4+4; the five snapshots exist with the video names', () => {
  const t = boot({ start: false });
  const S = t.env.win.MD_STANDIN;
  eq(S.CODE_LEN, 8, 'CODE_LEN');
  eq(S.sample.code.length, S.CODE_LEN, 'sample code has CODE_LEN digits');
  eq(S.fmtCode('47192058'), '4719 2058', 'two groups of four');
  eq(S.fmtCode('4719'), '4719', 'first group only');
  eq(S.fmtCode('47192'), '4719 2', 'partial second group');
  eq(S.fmtCode('4719 2058 99'), '4719 2058', 'extra digits cut');
  eq(S.cleanCode('4719-2058'), '47192058', 'paste with a dash');
  ok(S.isCode('47192058') && !S.isCode('4719') && !S.isCode('4719205a'), 'isCode');
  eq(S.names, ['fresh', 'joining', 'waiting', 'ordinaryDay', 'payday'], 'snapshot names');
  const want = { fresh: ['join', 'join'], joining: ['profile', 'profile'], waiting: ['status', 'status'], ordinaryDay: ['live', 'duty'], payday: ['live', 'pay'] };
  S.names.forEach((n) => {
    const W = S.make(n);
    eq([W.stage, W.start.id], want[n], n + ' stage and start');
    eq([W.driver.name, W.pay.base, W.name], ['Imran', 55000, n], n + ' names');
  });
  eq(S.make('fresh').lastSyncMin, null, 'fresh has no sync yet (neutral, never 0)');
  eq(S.make('ordinaryDay').setup.consent, true, 'set up');
  eq(S.make('waiting').setup.profile, 'sent', 'waiting');
  // a seed from a piece runs at make
  S.seeds.push((W, n) => { W.duty = { from: n }; });
  eq(S.make('payday').duty.from, 'payday', 'seeds run');
  let threw = false;
  try { S.make('nope'); } catch (e) { threw = true; }
  ok(threw, 'unknown snapshot throws');
  // the code length is in one place only: the shell and the stub never hard-code it
  ok(!/CODE_LEN|\b8\b.*digit/.test(readFile('js/shell.js')), 'shell.js does not carry the code length');
});

/* ------------------------------------------------------------------ dui_shell_006 */
await check('dui_shell_006', 'language follows the phone, Urdu is right to left, the neutral offline line, invite link, top action, MD.act', async () => {
  // language
  const ur = boot({ pages: ROOT_PAGES, navigator: { languages: ['ur-PK', 'en'], language: 'ur-PK' } });
  eq(ur.MD.lang, 'ur', 'Urdu phone');
  eq(ur.frame.attrs.dir, 'rtl', 'right to left');
  eq(ur.env.document.documentElement.lang, 'ur', 'html lang');
  eq(ur.draft.hidden, false, 'draft note shown for Urdu');
  eq(ur.title(), 'join', 'page title shown');
  const en = boot({ pages: ROOT_PAGES, navigator: { languages: ['en-GB'], language: 'en-GB' } });
  eq([en.MD.lang, en.frame.attrs.dir, en.draft.hidden], ['en', 'ltr', true], 'English phone');
  const forced = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?lang=ur' } });
  eq(forced.MD.lang, 'ur', '?lang=ur overrides');
  en.MD.setLang('ur'); eq(en.frame.attrs.dir, 'rtl', 'setLang switches direction');
  en.MD.setLang('en'); eq(en.frame.attrs.dir, 'ltr');
  eq(textOf(en.tabbar).replace(/\s/g, ''), 'DutyPayMe', 'tabs in English');
  en.MD.setLang('ur'); ok(/ڈیوٹی/.test(textOf(en.tabbar)), 'tabs in Urdu');
  ok(/ڈرائیور/.test(textOf(en.switcher)) && /English/.test(textOf(en.switcher)) && /اردو/.test(textOf(en.switcher)), 'switcher has endonyms');

  // the first page follows the snapshot; ?state picks one
  const od = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=ordinaryDay' } });
  eq(od.rendered, ['duty'], 'ordinaryDay opens duty');
  eq(od.tabbar.hidden, false);
  const pd = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=payday' } });
  eq(pd.rendered, ['pay'], 'payday opens pay');
  const wt = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=waiting' } });
  eq(wt.rendered, ['status'], 'waiting opens status');
  // the switcher buttons
  const btn = (t, label) => allEls(t.switcher).filter((e) => e.tag === 'button' && e.textContent === label)[0];
  btn(od, 'Just joined').click();
  eq(od.rendered[od.rendered.length - 1], 'profile', 'switching to joining opens profile');
  eq(od.ffi.getState(), 'joining');
  btn(od, 'Payday').click();
  eq(od.rendered[od.rendered.length - 1], 'pay');

  // invite link: ?code opens join with the code, unless already joined
  const link = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=fresh&code=4719%202058' } });
  eq(link.main.children[0].textContent, 'join:47192058', 'join opened with the digits');
  const linked = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=ordinaryDay&code=47192058' } });
  eq(linked.rendered, ['duty'], 'a paired phone ignores the link code');

  // the neutral offline line
  const o = boot({ pages: ROOT_PAGES, location: { protocol: 'file:', search: '?state=ordinaryDay' } });
  eq(o.status.hidden, true, 'no line while online');
  o.ffi.proto.setOffline(true);
  eq(o.status.hidden, false, 'line shown offline');
  ok(o.status.textContent.indexOf('Saved · sends when online') === 0, 'exact neutral wording: ' + o.status.textContent);
  ok(/Last updated 1 min ago/.test(o.status.textContent), 'last sync shown');
  o.ffi.handle({ cmd: 'probe_x' });                    // unknown: not queued
  o.env.win.MD_STUB_CMDS.save_x = () => ['duty'];
  o.ffi.handle({ cmd: 'save_x' }); o.MD.rerender();
  ok(/1 waiting/.test(o.status.textContent), 'queue count: ' + o.status.textContent);
  o.ffi.proto.setOffline(false);
  eq(o.status.hidden, true, 'line gone when online');
  const f = boot({ pages: ROOT_PAGES });
  f.ffi.proto.setOffline(true);
  ok(/Not known yet/.test(f.status.textContent) && !/ 0 /.test(f.status.textContent), 'unknown sync is neutral, never 0: ' + f.status.textContent);
  // tab badges from the shell view
  od.ffi.world().badges.pay = 2; od.MD.rerender();
  ok(allEls(od.tabbar).some((e) => e.classList.contains('md-badge') && e.textContent === '2'), 'badge from W.badges');

  // a page's top-bar action appears with the page and is gone on the next
  const act = boot({ pages: Object.assign({}, ROOT_PAGES, { duty: { tab: 'duty', action: () => { const b = new FakeEl('button'); b.textContent = 'Emergency'; return b; } } }), location: { protocol: 'file:', search: '?state=ordinaryDay' } });
  const slot = allEls(act.topbar).filter((e) => e.attrs.id === 'md-topbar-act')[0];
  ok(slot, 'the action slot is in the top bar');
  eq(slot.textContent, 'Emergency', 'action shown on duty');
  act.MD.tab('pay'); eq(slot.textContent, '', 'action cleared on pay');

  // MD.act: the promise resolves with the parsed sample, with real timers
  const live = boot({ realTimers: true, location: { protocol: 'file:', search: '?state=ordinaryDay' } });
  const r = await live.MD.act({ act: 'scan_qr' });
  eq(r.code, '47192058', 'MD.act resolved with the sample');
  const none = makeEnv();                       // the shell alone: no MDNative at all (a live page over http)
  ok(none.run('js/shell.js'), 'shell loads alone');
  eq(await none.win.MD.act({ act: 'photo' }), { ok: false, error: 'no_native' }, 'no native: a calm refusal');
});

console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_shell_001-006)');
process.exit(failed ? 1 : 0);

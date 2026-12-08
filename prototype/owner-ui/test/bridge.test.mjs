// Bridge tests for the owner UI (ids int_ui_bridge_001-005). No network, no npm.
// Run: node prototype/owner-ui/test/bridge.test.mjs
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const liveSrc = read('data/ffi-live.js');
const shellSrc = read('js/shell.js');
const indexHtml = read('index.html');

let failed = 0;
function check(id, name, fn) {
  try { fn(); console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}

/* ---- fake XHR: records every request; routes answer by path ---- */
function makeXhr(routes, log) {
  return class FakeXhr {
    constructor() { this.headers = {}; }
    open(method, url, async) { this.method = method; this.url = url; this.async = async; }
    setRequestHeader(k, v) { this.headers[k] = v; }
    send(body) {
      log.push({ method: this.method, url: this.url, async: this.async, headers: this.headers, body });
      const r = routes(this.url, body);
      this.status = r.status; this.responseText = r.text;
    }
  };
}

function loadLive(win) {
  const ctx = vm.createContext({ window: win, JSON, Object, Array, String });
  vm.runInContext(liveSrc, ctx, { filename: 'ffi-live.js' });
  return win.MD_FFI;
}

const VIEW = { today: { state: 'on', place: 'home' }, n: [1, 2] };
function vehicleRoutes(url, body) {
  const b = JSON.parse(body);
  if (url === '/api/query') {
    if (b.view === 'home') return { status: 200, text: JSON.stringify(VIEW) };
    if (b.view === 'later') return { status: 200, text: '{"notBuilt":true}' };
    return { status: 404, text: '{"error":"unknown_view"}' };
  }
  if (url === '/api/handle') return { status: 200, text: JSON.stringify({ ok: true, effects: ['inbox', 'home'], id: 'x1' }) };
  return { status: 404, text: '{}' };
}

check('int_ui_bridge_001', 'XHR query posts the K1 body to /api/query and returns the parsed view', () => {
  const log = [];
  const ffi = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, log) });
  const out = ffi.query('home', { day: '2026-12-08' });
  eq(out, VIEW, 'view');
  eq(log.length, 1, 'requests');
  eq(log[0].method, 'POST'); eq(log[0].url, '/api/query'); eq(log[0].async, false, 'synchronous');
  eq(JSON.parse(log[0].body), { view: 'home', params: { day: '2026-12-08' } }, 'body');
  eq(ffi.query('home') && log[1].body, JSON.stringify({ view: 'home', params: {} }), 'empty params');
});

check('int_ui_bridge_002', 'notBuilt and unknown_view 404 reach the page as null', () => {
  const log = [];
  const ffi = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, log) });
  eq(ffi.query('later', {}), null, 'notBuilt');
  eq(ffi.query('nope', {}), null, 'unknown_view');
  const bad = loadLive({ XMLHttpRequest: makeXhr(() => ({ status: 200, text: 'not json' }), []) });
  eq(bad.query('home', {}), null, 'garbage');
  const boom = loadLive({ XMLHttpRequest: class { open() { throw new Error('net'); } } });
  eq(boom.query('home', {}), null, 'network failure');
});

check('int_ui_bridge_003', 'handle posts the command unchanged to /api/handle, returns the K2 envelope; live is true', () => {
  const log = [];
  const ffi = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, log) });
  eq(ffi.live, true, 'live');
  const cmd = { cmd: 'confirm_deduction', flagId: 'f1', amount: 500 };
  const out = ffi.handle(cmd);
  eq(out, { ok: true, effects: ['inbox', 'home'], id: 'x1' }, 'envelope');
  eq(log[0].url, '/api/handle'); eq(log[0].async, false, 'synchronous');
  eq(JSON.parse(log[0].body), cmd, 'body unchanged');
  eq(typeof ffi.setState, 'undefined', 'no setState when live');
  const down = loadLive({ XMLHttpRequest: makeXhr(() => ({ status: 500, text: 'oops' }), []) });
  eq(down.handle(cmd), { ok: false, error: 'http_500', effects: [] }, 'server error');
});

/* ---- fake DOM, enough to run shell.js and MD.start() ---- */
function fakeDom() {
  function el(tag) {
    const e = {
      tag, nodeType: 1, children: [], attrs: {}, style: {}, className: '', textContent: '', hidden: false,
      appendChild(c) { this.children.push(c); return c; },
      insertBefore(c) { this.children.push(c); return c; },
      removeChild() {}, remove() {}, replaceChildren() { this.children = []; },
      setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k]; }, removeAttribute() {},
      addEventListener() {}, removeEventListener() {}, focus() {}, scrollTo() {}, getBoundingClientRect() { return { top: 0, left: 0, width: 0, height: 0 }; },
      querySelector() { return null; }, querySelectorAll() { return []; },
      classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
      set innerHTML(v) { this._html = v; this.children = []; }, get innerHTML() { return this._html || ''; }
    };
    return e;
  }
  const byId = {};
  const document = {
    documentElement: el('html'),
    body: el('body'),
    createElement: el, createElementNS: (ns, t) => el(t),
    createTextNode: (t) => ({ nodeType: 3, textContent: String(t), children: [] }),
    getElementById: (id) => (byId[id] = byId[id] || el('div')),
    addEventListener() {}, removeEventListener() {}, querySelector() { return null; }, querySelectorAll() { return []; }
  };
  return document;
}
function text(n) { return n.nodeType === 3 ? n.textContent : (n.textContent || '') + n.children.map(text).join(''); }

function runShell(ffi) {
  const document = fakeDom();
  const win = { MD_FFI: ffi, document, addEventListener() {}, removeEventListener() {}, matchMedia: () => ({ matches: false, addEventListener() {} }), requestAnimationFrame: (f) => 0, location: { hash: '', search: '' } };
  win.window = win;
  const noop = () => 0;
  const ctx = vm.createContext(Object.assign(win, { document, console, setTimeout: noop, clearTimeout: noop, setInterval: noop, clearInterval: noop, getComputedStyle: () => ({ getPropertyValue: () => '0ms' }), Date, JSON, Math, Object, Array, String, Number, Error, Promise }));
  vm.runInContext(shellSrc, ctx, { filename: 'shell.js' });
  try { win.MD.start(); } catch (e) { /* pages are not loaded: only the switcher matters */ }
  return text(document.getElementById('md-switcher'));
}

check('int_ui_bridge_004', 'stub still loads with ?standin or a file origin and shows the switcher; over http it is hidden', () => {
  // the script choice in index.html, run against fake locations
  const m = indexHtml.match(/<script id="md-bridge-choice">([\s\S]*?)<\/script>/);
  if (!m) throw new Error('index.html has no md-bridge-choice script');
  function choose(location, extra) {
    const written = [];
    const ctx = vm.createContext(Object.assign({ location, document: { write: (s) => written.push(s) } }, extra || {}));
    ctx.window = ctx;
    vm.runInContext(m[1], ctx);
    return written.join('\n');
  }
  const has = (s, f) => s.indexOf('data/' + f) >= 0;
  let w = choose({ protocol: 'file:', search: '' });
  if (!has(w, 'ffi-stub.js') || has(w, 'ffi-live.js')) throw new Error('file origin must load the stub: ' + w);
  if (!has(w, 'stand-in.js')) throw new Error('stand-in.js must still load');
  w = choose({ protocol: 'http:', search: '?standin' });
  if (!has(w, 'ffi-stub.js') || has(w, 'ffi-live.js')) throw new Error('?standin must load the stub: ' + w);
  w = choose({ protocol: 'https:', search: '?a=1&standin=1' });
  if (!has(w, 'ffi-stub.js')) throw new Error('standin among params must load the stub');
  w = choose({ protocol: 'http:', search: '' });
  if (!has(w, 'ffi-live.js') || has(w, 'ffi-stub.js')) throw new Error('http must load the live bridge: ' + w);
  w = choose({ protocol: 'https:', search: '?x=notstandin' });
  if (!has(w, 'ffi-live.js')) throw new Error('a lookalike param must not select the stub');
  w = choose({ protocol: 'file:', search: '' }, { MDNative: {} });
  if (!has(w, 'ffi-live.js')) throw new Error('MDNative must load the live bridge');

  // the real stub loads and the shell shows the state group with it
  const stubWin = {};
  vm.runInContext(read('data/ffi-stub.js'), vm.createContext({ window: stubWin, console, Date, JSON, Object, Array, String, Math, setTimeout: () => 0, clearTimeout: () => 0, Error }));
  if (typeof stubWin.MD_FFI.setState !== 'function') throw new Error('stub did not define MD_FFI.setState');
  if (stubWin.MD_FFI.live) throw new Error('stub must not be live');
  const withStub = runShell(stubWin.MD_FFI);
  if (withStub.indexOf('Ordinary day') < 0) throw new Error('state switcher missing with the stub: ' + withStub);

  const liveFfi = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, []) });
  const withLive = runShell(liveFfi);
  if (withLive.indexOf('Ordinary day') >= 0 || withLive.indexOf('Fresh install') >= 0) throw new Error('state switcher must be hidden when live: ' + withLive);
});

check('int_ui_bridge_005', 'MDNative path: sync calls, no XHR, same results as the XHR path', () => {
  const calls = [];
  const MDNative = {
    query(viewId, paramsJson) { calls.push(['query', viewId, paramsJson]); return viewId === 'home' ? JSON.stringify(VIEW) : viewId === 'later' ? '{"notBuilt":true}' : '{"error":"unknown_view"}'; },
    handle(commandJson) { calls.push(['handle', commandJson]); return JSON.stringify({ ok: true, effects: ['inbox', 'home'], id: 'x1' }); }
  };
  const xhrLog = [];
  const nat = loadLive({ MDNative, XMLHttpRequest: makeXhr(() => { throw new Error('XHR must not be used'); }, xhrLog) });
  const xhr = loadLive({ XMLHttpRequest: makeXhr(vehicleRoutes, []) });
  const cmd = { cmd: 'confirm_deduction', flagId: 'f1', amount: 500 };
  eq(nat.query('home', { a: 1 }), xhr.query('home', { a: 1 }), 'home view');
  eq(nat.query('later', {}), null, 'notBuilt'); eq(nat.query('nope', {}), null, 'unknown');
  eq(nat.handle(cmd), xhr.handle(cmd), 'handle envelope');
  eq(xhrLog.length, 0, 'no XHR sent');
  eq(calls[0], ['query', 'home', '{"a":1}'], 'query args');
  eq(calls[calls.length - 1], ['handle', JSON.stringify(cmd)], 'handle arg');
  eq(nat.live, true, 'live');
});

console.log(failed ? failed + ' check(s) failed' : 'all checks passed (int_ui_bridge_001-005)');
process.exit(failed ? 1 : 0);

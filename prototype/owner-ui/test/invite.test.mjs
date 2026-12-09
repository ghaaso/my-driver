// Invite page tests for the owner UI (ids int_own_invite_001-003). No network, no npm.
// Run: node prototype/owner-ui/test/invite.test.mjs
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');

let failed = 0;
function check(id, name, fn) {
  try { fn(); console.log('ok   ' + id + ' ' + name); }
  catch (e) { failed++; console.log('FAIL ' + id + ' ' + name + '\n     ' + (e && e.message)); }
}
function eq(a, b, what) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x !== y) throw new Error((what || 'value') + ': got ' + x + ' want ' + y);
}

/* ---- a minimal fake DOM, enough for the setup page ---- */
class El {
  constructor(tag) { this.tag = tag; this.className = ''; this.children = []; this.attrs = {}; this.style = {}; this.dataset = {}; this.handlers = {}; this._text = ''; this.parent = null; this.isConnected = true; }
  get textContent() { return this._text + this.children.map((c) => c.textContent).join(''); }
  set textContent(v) { this._text = String(v); this.children = []; }
  appendChild(c) { c.parent = this; this.children.push(c); return c; }
  replaceWith(n) { const i = this.parent.children.indexOf(this); n.parent = this.parent; this.parent.children[i] = n; }
  setAttribute(k, v) { this.attrs[k] = String(v); }
  getAttribute(k) { return this.attrs[k] === undefined ? null : this.attrs[k]; }
  addEventListener(ev, fn) { this.handlers[ev] = fn; }
  querySelector() { return null; }
  querySelectorAll() { return []; }
  all(pred, out = []) { if (pred(this)) out.push(this); this.children.forEach((c) => c.all(pred, out)); return out; }
  hasClass(c) { return this.className.split(' ').indexOf(c) >= 0; }
}

function boot() {
  const intervals = [];
  const pages = {};
  const document = { createElement: (t) => new El(t), querySelector: () => null, head: new El('head') };
  const MD = { registerPage: (id, def) => { pages[id] = def; }, t: (d) => d && d.en, toast() {}, notice: () => Promise.resolve(), confirm: () => Promise.resolve(true), go() {}, back() {} };
  const win = {};
  win.window = win;
  const ctx = vm.createContext(Object.assign(win, {
    document, MD, JSON, Object, Array, String, Math, Date, Promise,
    setInterval: (fn) => { intervals.push(fn); return intervals.length; }, clearInterval() {},
    setTimeout: () => 0, clearTimeout() {}, console
  }));
  vm.runInContext(read('data/stand-in.js'), ctx, { filename: 'stand-in.js' });
  vm.runInContext(read('data/ffi-stub.js'), ctx, { filename: 'ffi-stub.js' });
  const ffi = win.MD_FFI;
  ffi.setState('fresh');
  const answers = [];
  const realHandle = ffi.handle;
  ffi.handle = function (c) { const r = realHandle.apply(this, arguments); if ((c.cmd || c.type) === 'invite_driver') answers.push(r); return r; };
  vm.runInContext(read('js/pages/setup.js'), ctx, { filename: 'setup.js' });
  const tick = (n) => { for (let i = 0; i < n; i++) intervals.slice().forEach((f) => f()); };
  return { pages, answers, tick };
}

const ID_RE = /^mdinv1\.[0-9a-f]{32}\.(\d{8})$/;
const codeText = (page) => page.all((e) => e.hasClass('setup-code'))[0].textContent;
const qrOf = (page) => page.all((e) => e.hasClass('setup-qr'))[0];
const timeText = (page) => page.all((e) => e.hasClass('setup-time'))[0].children.map((c) => c.textContent).join('|');

check('int_own_invite_001', 'the page shows the code part of the invite_driver answer id as 4+4', () => {
  const { pages, answers } = boot();
  const page = pages['setup-invite'].render();
  eq(answers.length, 1, 'invite_driver calls');
  const m = ID_RE.exec(answers[0].id);
  if (!m) throw new Error('answer id has the wrong shape: ' + answers[0].id);
  eq(codeText(page), m[1].slice(0, 4) + ' ' + m[1].slice(4), 'code shown');
  if (!/^\d{4} \d{4}$/.test(codeText(page))) throw new Error('not 4+4: ' + codeText(page));
});

check('int_own_invite_002', 'the QR is drawn from the whole id string', () => {
  const { pages, answers } = boot();
  const page = pages['setup-invite'].render();
  eq(qrOf(page).getAttribute('data-qr'), answers[0].id, 'QR text');
  eq(qrOf(page).children.length, 81, 'QR cells');
  if (qrOf(page).getAttribute('data-qr') === answers[0].id.split('.')[2]) throw new Error('QR drawn from the code part only');
});

check('int_own_invite_003', 'the countdown starts at 10:00 and New code asks again and shows the new code', () => {
  const { pages, answers, tick } = boot();
  const page = pages['setup-invite'].render();
  eq(timeText(page), 'Valid for 10:00|10:00', 'start');
  tick(3);
  eq(timeText(page), 'Valid for 09:57|10:00', 'after 3 s');
  const nb = page.all((e) => e.tag === 'button' && e.textContent === 'New code')[0];
  if (!nb) throw new Error('no New code button');
  nb.handlers.click();
  eq(answers.length, 2, 'invite_driver calls');
  if (answers[0].id === answers[1].id) throw new Error('New code gave the same id');
  eq(codeText(page), ID_RE.exec(answers[1].id)[1].replace(/^(\d{4})/, '$1 '), 'new code shown');
  eq(timeText(page), 'Valid for 10:00|10:00', 'restart');
  eq(qrOf(page).getAttribute('data-qr'), answers[1].id, 'new QR text');
});

if (failed) { console.log(failed + ' failed'); process.exit(1); }
console.log('all ok');

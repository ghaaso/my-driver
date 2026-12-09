// Tests for the driver UI Duty pieces (ids dui_duty_001-005). No network, no npm, no browser.
// Run: node prototype/driver-ui/test/duty.test.mjs
// The pages run for real: owner shell.js and components.js (reused unchanged) build the elements on a small fake DOM,
// the stand-in views and commands of data/stand-in-duty.js answer through a minimal fake MD_FFI, and the test
// plays the shell's router (MD.go, MD.rerender, MD.toast). Nothing of the md-x-dui-shell row is needed.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const drv = path.resolve(here, '..');
const owner = path.resolve(drv, '..', 'owner-ui');
const src = {
  shell: fs.readFileSync(path.join(owner, 'js/shell.js'), 'utf8'),
  comps: fs.readFileSync(path.join(owner, 'js/components.js'), 'utf8'),
  stand: fs.readFileSync(path.join(drv, 'data/stand-in-duty.js'), 'utf8'),
  page: fs.readFileSync(path.join(drv, 'js/pages/duty.js'), 'utf8')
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
function ok(c, msg) { if (!c) throw new Error(msg); }

/* ---------------------------------------------------------------- fake DOM */
class Txt { constructor(t) { this.nodeType = 3; this.textContent = String(t); this.parentNode = null; this.children = []; } }
class El {
  constructor(tag) {
    this.nodeType = 1; this.tag = tag; this.children = []; this.parentNode = null; this.attrs = {}; this.style = {};
    this.className = ''; this.hidden = false; this.disabled = false; this.value = ''; this.checked = false; this._html = ''; this.listeners = {};
    const self = this;
    this.classList = {
      add(c) { const s = self.className.split(/\s+/).filter(Boolean); if (!s.includes(c)) s.push(c); self.className = s.join(' '); },
      remove(c) { self.className = self.className.split(/\s+/).filter((x) => x && x !== c).join(' '); },
      toggle(c, on) { if (on === undefined) on = !self.classList.contains(c); on ? self.classList.add(c) : self.classList.remove(c); },
      contains(c) { return self.className.split(/\s+/).includes(c); }
    };
  }
  get textContent() { return this.children.map((c) => c.textContent).join(''); }
  set textContent(v) { this.children = []; if (v !== '' && v != null) this.appendChild(new Txt(v)); }
  set innerHTML(v) { this._html = String(v); this.children = []; }
  get innerHTML() { return this._html; }
  appendChild(c) { if (c.parentNode) c.parentNode.removeChild(c); c.parentNode = this; this.children.push(c); return c; }
  insertBefore(c) { return this.appendChild(c); }
  removeChild(c) { const i = this.children.indexOf(c); if (i >= 0) this.children.splice(i, 1); c.parentNode = null; return c; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  setAttribute(k, v) {
    this.attrs[k] = String(v);
    if (k === 'class') this.className = String(v);
    if (k === 'value') this.value = String(v);
    if (k === 'checked') this.checked = true;
    if (k === 'disabled') this.disabled = true;
  }
  getAttribute(k) { return k === 'class' ? this.className : (k in this.attrs ? this.attrs[k] : null); }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
  removeEventListener() {}
  focus() {}
  scrollTo() {}
  querySelector() { return null; }
  querySelectorAll() { return []; }
}
// the prototype-only strip (a <details>) is outside the product: tests look past it
function walk(n, f) { if (n.nodeType === 1) { if (n.tag === 'details') return; f(n); } for (const c of n.children || []) walk(c, f); }
function textOf(n) { if (n.nodeType === 3) return n.textContent; if (n.tag === 'details') return ''; return (n.children || []).map(textOf).join(''); }
function find(root, pred) { const out = []; walk(root, (e) => { if (pred(e)) out.push(e); }); return out; }
function hasText(root, s) { return textOf(root).includes(s); }
function buttons(root) { return find(root, (e) => e.tag === 'button'); }
function btn(root, label) {
  const b = buttons(root).filter((e) => e.textContent.trim() === label);
  if (!b.length) throw new Error('no button "' + label + '" in: ' + textOf(root).replace(/\s+/g, ' ').slice(0, 300));
  return b[0];
}
function hasBtn(root, label) { return buttons(root).some((e) => e.textContent.trim() === label); }
function row(root, title) {
  const r = find(root, (e) => /\bmd-row\b/.test(e.className) && e.textContent.includes(title));
  if (!r.length) throw new Error('no row "' + title + '"');
  return r[0];
}
function cardTap(root, title) {
  const r = find(root, (e) => /\bmd-card--tap\b/.test(e.className) && e.textContent.includes(title));
  if (!r.length) throw new Error('no tappable card "' + title + '"');
  return r[0];
}
function primaries(root) { return find(root, (e) => e.tag === 'button' && /\bmd-btn--primary\b/.test(e.className)); }
function click(el) {
  if (el.disabled) return false;
  for (const f of el.listeners.click || []) f({ target: el, preventDefault() {}, key: '' });
  return true;
}
function typeInto(input, v) { input.value = v; for (const f of input.listeners.input || []) f({ target: input }); }
function input(root, id) { const r = find(root, (e) => e.tag === 'input' && e.attrs.id === id); if (!r.length) throw new Error('no input ' + id); return r[0]; }
const settle = () => new Promise((r) => setImmediate(r));

/* ---------------------------------------------------------------- one booted world per test */
function boot(opts) {
  opts = opts || {};
  const els = {};
  const document = {
    documentElement: new El('html'), body: new El('body'),
    createElement: (t) => new El(t), createElementNS: (ns, t) => new El(t), createTextNode: (t) => new Txt(t),
    getElementById: (id) => (opts.noSlot && id === 'md-topbar-act' ? null : (els[id] = els[id] || new El('div'))), addEventListener() {}, removeEventListener() {}
  };
  const ctx = vm.createContext({
    console, Date, JSON, Math, Object, Array, String, Number, Error, Promise, parseFloat, isNaN, isFinite, RegExp,
    document, getComputedStyle: () => ({ getPropertyValue: () => '0ms' }), requestAnimationFrame: () => 0, history: { replaceState() {} },
    setTimeout: (f, ms) => { if ((ms || 0) <= 300) Promise.resolve().then(f); return 1; }, clearTimeout() {}
  });
  ctx.window = ctx;
  vm.runInContext(src.shell, ctx, { filename: 'owner shell.js' });
  vm.runInContext(src.comps, ctx, { filename: 'owner components.js' });
  vm.runInContext(src.stand, ctx, { filename: 'stand-in-duty.js' });
  vm.runInContext(src.page, ctx, { filename: 'duty.js' });
  const MD = ctx.MD;

  const W = { snapshot: 'ordinaryDay', now: '2026-12-08T08:00:00+05:00', noAutoTrip: true, offline: !!opts.offline };
  const log = [], acts = [], toasts = [], pushes = [];
  ctx.MD_FFI = {
    live: false,
    query(view, params) {
      const fn = ctx.MD_STUB_VIEWS[view];
      if (!fn) throw new Error('unknown view ' + view);
      const out = fn(W, params || {});
      return out === undefined ? null : out;
    },
    handle(c) {
      log.push(c);
      const fn = ctx.MD_STUB_CMDS[c.cmd];
      if (!fn) return { ok: false, error: 'unknown_command:' + c.cmd, effects: [] };
      try {
        const eff = fn(c, W) || [];
        const env = { ok: true, effects: Array.from(eff) };
        if (eff.queued) env.queued = true;
        return env;
      } catch (e) { return { ok: false, error: e.variant || e.message, effects: [] }; }
    }
  };
  const realAnswer = ctx.MD_DUTY_ACTS.answer;
  ctx.MD_DUTY_ACTS.answer = (spec) => { acts.push(spec); return realAnswer(spec); };

  const env = { ctx, MD, W, log, acts, toasts, pushes, cur: null, root: null, visited: [], els };
  function render() { const reg = MD.pages[env.cur.id]; env.root = reg ? reg.render(env.cur.params, { data: ctx.MD_FFI, lang: MD.lang }) : null; }
  MD.go = (id, p) => { env.cur = { id, params: p || {} }; env.visited.push(id); render(); };
  MD.rerender = () => { if (env.cur) render(); };
  MD.toast = (x) => { const t = x && typeof x === 'object' && !MD.isDict(x) && !MD.isNode(x) ? x.text : x; toasts.push(MD.t(t)); };
  MD.push = (o) => { pushes.push(MD.t(o.text)); };
  env.open = (id, p) => { MD.go(id, p); return env.root; };
  env.event = (kind) => { const r = ctx.MD_FFI.handle({ cmd: 'dd_event', kind }); ok(r.ok, 'dd_event ' + kind + ' failed: ' + r.error); MD.rerender(); return env.root; };
  env.cmdLog = (name) => log.filter((c) => c.cmd === name);
  env.topAct = () => els['md-topbar-act'] ? els['md-topbar-act'] : new El('div');
  env.dd = () => W.dd;
  return env;
}

/* ================================================================ dui_duty_001 */
check('dui_duty_001', 'Start duty sends duty_start and the status block shows on duty with End duty; consent needed and location off each show their own act', async () => {
  const t = boot();
  // registration: seven pages, seven views, the twelve commands
  eq(['duty', 'trip', 'errand', 'fuel', 'checklist', 'face-check', 'emergency'].filter((p) => !t.MD.pages[p]), [], 'pages registered');
  eq(['duty', 'trip', 'errand', 'fuel', 'checklist', 'face-check', 'emergency'].filter((p) => !t.ctx.MD_STUB_VIEWS[p]), [], 'views registered');
  eq(['duty_start', 'duty_end', 'trip_answer', 'place_add', 'parking_photo', 'errand_step', 'fuel_record', 'odometer_record', 'checklist_answer', 'checklist_finish', 'face_check', 'emergency'].filter((c) => !t.ctx.MD_STUB_CMDS[c]), [], 'commands registered');
  ok(t.ctx.MD_STUB_VIEWS.duty.length >= 1, 'view takes W');

  // off duty, work day: Start duty, no End duty, no Emergency in the top bar
  let r = t.open('duty');
  ok(hasText(r, 'Off duty'), 'Off duty shown');
  ok(hasText(r, 'Imran') && hasText(r, 'Shift 08:00'), 'driver and shift line');
  ok(hasBtn(r, 'Start duty') && !hasBtn(r, 'End duty'), 'Start duty only');
  eq(t.topAct().children.length, 0, 'no Emergency button off duty');
  click(btn(r, 'Start duty'));
  eq(t.cmdLog('duty_start').length, 1, 'duty_start sent once');
  eq(t.cmdLog('duty_start')[0], { cmd: 'duty_start' }, 'duty_start body');
  r = t.root;
  ok(hasText(r, 'On duty') && !hasText(r, 'Off duty'), 'on duty now');
  ok(hasText(r, 'Location is being recorded'), 'location line');
  ok(hasBtn(r, 'End duty') && !hasBtn(r, 'Start duty'), 'End duty replaces Start duty');
  eq(t.topAct().children.length, 1, 'Emergency button in the top bar on duty');
  ok(t.topAct().textContent.includes('Emergency'), 'its name');
  // the first task after Start duty is the odometer reading or the checklist, never blank
  ok(hasText(r, 'Before trip') || hasText(r, 'odometer'), 'a first task shown');

  // End duty: back off, summary figures neutral until known
  click(btn(r, 'End duty'));
  eq(t.cmdLog('duty_end').length, 1, 'duty_end sent');
  r = t.root;
  ok(hasText(r, 'Off duty') && hasBtn(r, 'Start duty'), 'off again');
  ok(hasText(r, '7 h 40') && hasText(r, '62 km'), 'Today 7 h 40 and 62 km: ' + textOf(r).slice(0, 200));
  eq(t.topAct().children.length, 0, 'Emergency gone after End duty');

  // rest day: Start offered, marked as a rest day
  const t2 = boot();
  t2.event('restDay');
  r = t2.open('duty');
  ok(hasText(r, 'Rest day') && hasBtn(r, 'Start duty'), 'rest day marked, Start duty offered');
  t2.event('leaveDay');
  ok(hasText(t2.root, 'Leave day') && hasBtn(t2.root, 'Start duty'), 'leave day marked');

  // consent needed: its own act, no Start duty
  const t3 = boot();
  t3.event('consentOff');
  r = t3.open('duty');
  ok(hasText(r, 'Consent needed') && hasBtn(r, 'Give consent'), 'consent act');
  ok(!hasBtn(r, 'Start duty'), 'no Start duty while consent is missing');
  click(btn(r, 'Give consent'));
  eq(t3.visited[t3.visited.length - 1], 'consent', 'Give consent opens the consent page');
  // a refused duty_start (consent withdrawn since the page was drawn) re-draws into the consent state, no crash
  const t4 = boot();
  r = t4.open('duty');
  t4.W.dd.consent = false;
  click(btn(r, 'Start duty'));
  ok(t4.log.some((c) => c.cmd === 'duty_start'), 'attempted');
  ok(hasBtn(t4.root, 'Give consent'), 'refusal turns into the consent act');

  // location off while on duty: Turn on location (the act), duty keeps running
  const t5 = boot();
  t5.open('duty'); click(btn(t5.root, 'Start duty'));
  t5.event('locationOff');
  r = t5.root;
  ok(hasText(r, 'On duty') && hasText(r, 'Location is off') && hasBtn(r, 'Turn on location'), 'location off act');
  ok(hasBtn(r, 'End duty'), 'End duty stays reachable');
  click(btn(r, 'Turn on location'));
  await settle(); await settle();
  eq(t5.acts.filter((a) => a.act === 'ask_permission').map((a) => a.which), ['location'], 'permission act asked');
  eq(t5.cmdLog('permission_answer').map((c) => [c.which, c.allowed]), [['location', true]], 'answer sent');
  ok(!hasBtn(t5.root, 'Turn on location') && hasText(t5.root, 'Location is being recorded'), 'back to plain on duty');

  // on past the cap: End duty with the plain reason
  const t6 = boot();
  t6.open('duty'); click(btn(t6.root, 'Start duty')); t6.event('pastCap');
  ok(hasText(t6.root, 'open too long') && hasBtn(t6.root, 'End duty'), 'past cap state');

  // unknown (not loaded): neutral, never a guessed off-duty, no act
  const t7 = boot();
  t7.event('neutral');
  r = t7.open('duty');
  ok(hasText(r, 'Not known yet'), 'neutral line');
  ok(!hasText(r, 'Off duty') && !hasBtn(r, 'Start duty') && !hasBtn(r, 'End duty'), 'no guessed state');
  const t8 = boot();
  t8.ctx.MD_FFI.query = () => { throw new Error('boom'); };
  ok(hasText(t8.open('duty'), 'Not known yet'), 'a failing view is neutral, not an error page');

  // offline: the act is saved and says so
  const t9 = boot({ offline: true });
  r = t9.open('duty');
  click(btn(r, 'Start duty'));
  ok(t9.toasts.includes('Saved · sends when online'), 'toast says saved: ' + JSON.stringify(t9.toasts));
  ok(hasText(t9.root, 'Saved · sends when online'), 'page keeps the saved line');
  ok(hasText(t9.root, 'On duty'), 'on duty even offline');
});

/* ================================================================ dui_duty_002 */
check('dui_duty_002', 'the task card shows the most urgent open item and +N more lists all; notices show the latest; the phone row shows only on evidence', async () => {
  const t = boot();
  let r = t.open('duty');
  ok(hasText(r, 'Nothing to do now') && !/more/.test(textOf(r).replace(/Prototype only[\s\S]*/, '')), 'nothing to do, no +N more');
  click(btn(r, 'Start duty'));
  t.event('errand');
  r = t.root;
  // open errand + checklist + odometer: the errand is the most urgent
  ok(hasText(r, 'New errand') && hasText(r, 'Pharmacy, Gulberg'), 'errand on the card');
  ok(!hasText(r, 'Take the odometer reading') && !hasText(r, 'Before trip'), 'only one item on the card');
  ok(hasBtn(r, '+2 more'), '+2 more: ' + buttons(r).map((b) => b.textContent.trim()).join('|'));
  click(btn(r, '+2 more'));
  r = t.root;
  ok(hasText(r, 'Before trip') && hasText(r, 'Take the odometer reading') && hasText(r, 'New errand'), 'the list holds all three');
  ok(hasBtn(r, 'Show less'), 'reversible');
  click(btn(r, 'Show less'));
  ok(!hasText(t.root, 'Take the odometer reading'), 'list closed again');
  // tapping the card opens the item's page
  click(cardTap(t.root, 'New errand'));
  eq(t.visited[t.visited.length - 1], 'errand', 'card opens the errand');
  t.open('duty');
  // a face check due outranks the errand
  t.event('face');
  r = t.root;
  ok(hasText(r, 'Face check') && hasBtn(r, '+3 more'), 'face check first, +3 more: ' + buttons(r).map((b) => b.textContent.trim()).join('|'));
  click(cardTap(r, 'Face check'));
  eq(t.visited[t.visited.length - 1], 'face-check', 'face card opens face-check');

  // the page sorts by urgency whatever order the view lists them in
  const t2 = boot();
  t2.open('duty'); click(btn(t2.root, 'Start duty'));
  const orig = t2.ctx.MD_STUB_VIEWS.duty;
  t2.ctx.MD_STUB_VIEWS.duty = (W, p) => { const v = orig(W, p); v.tasks.reverse(); return v; };
  t2.MD.rerender();
  ok(hasText(t2.root, 'Before trip') && !hasText(t2.root, 'Take the odometer reading'), 'reversed list: the checklist (urgency 4) beats the odometer (5)');
  ok(hasBtn(t2.root, '+1 more'), '+1 more');

  // notices: the newer replaces; none when empty
  const t3 = boot();
  let r3 = t3.open('duty');
  ok(!hasText(r3, 'Closure near School') && !hasText(r3, 'finding you'), 'no notice by default');
  r3 = t3.event('alert');
  ok(hasText(r3, 'Closure near School') && hasText(r3, 'Until 19:30') && hasText(r3, 'pickup may be late'), 'alert with the until time');
  r3 = t3.event('finding');
  ok(hasText(r3, 'Your owner is finding you') && hasText(r3, '15 min') && !hasText(r3, 'Closure near School'), 'the finding notice replaces the alert (latest)');
  r3 = t3.event('findingEnd');
  ok(hasText(r3, 'Closure near School'), 'alert shows again when the finding ends');
  // neither has an act: no button inside the notice
  ok(!buttons(r3).some((b) => /Closure|finding/.test(b.textContent)), 'no act on a notice');

  // phone row only on evidence
  const t4 = boot();
  ok(!hasText(t4.open('duty'), 'stopped duty'), 'no phone row by default');
  const r4 = t4.event('vendor');
  ok(hasText(r4, 'Your phone stopped duty at 11:20'), 'row on evidence');
  click(btn(r4, 'Let it keep running'));
  await settle();
  eq(t4.acts.map((a) => a.act), ['open_vendor_battery'], 'one tap to the vendor screen');
  ok(!hasText(t4.event('vendorClear'), 'stopped duty'), 'row gone without evidence');
});

/* ================================================================ dui_duty_003 */
check('dui_duty_003', 'the errand page offers exactly one primary act per state, requested to closed, and sends errand_step with the next state (also trip and face check sequences)', async () => {
  const t = boot();
  t.open('duty'); click(btn(t.root, 'Start duty'));
  t.event('errand');
  let r = t.open('errand', { id: t.dd().errand.id });
  const sequence = [
    ['requested', 'Accept', 'accepted'],
    ['accepted', 'On my way', 'en_route'],
    ['en_route', 'I have arrived', 'at_place'],
    ['at_place', 'Done', 'done']
  ];
  for (const [state, label, next] of sequence) {
    eq(t.dd().errand.state, state, 'state before');
    eq(primaries(r).length, 1, 'exactly one primary in ' + state);
    eq(primaries(r)[0].textContent.trim(), label, 'primary label in ' + state);
    if (state === 'requested') ok(hasBtn(r, 'Can’t do it'), 'Can’t do it offered when requested');
    if (state === 'at_place') ok(hasBtn(r, 'Waiting'), 'Waiting offered at the place');
    const before = t.cmdLog('errand_step').length;
    click(primaries(r)[0]);
    const sent = t.cmdLog('errand_step');
    eq(sent.length, before + 1, 'one errand_step sent');
    eq([sent[sent.length - 1].to, sent[sent.length - 1].id], [next, t.dd().errand.id], 'errand_step to the next state');
    r = t.root;
  }
  eq(t.dd().errand.state, 'done', 'closed as done');
  eq(primaries(r).length, 0, 'no primary once closed');
  ok(hasText(r, 'finished'), 'closed text names done');

  // waiting then done
  const w = boot();
  w.open('duty'); click(btn(w.root, 'Start duty')); w.event('errand');
  r = w.open('errand', {});
  for (let i = 0; i < 3; i++) click(primaries(w.root)[0]);
  eq(w.dd().errand.state, 'at_place', 'at the place');
  click(btn(w.root, 'Waiting'));
  eq(w.cmdLog('errand_step').pop().to, 'waiting', 'Waiting sent');
  r = w.root;
  eq(w.dd().errand.state, 'waiting', 'waiting');
  eq(primaries(r).length, 1, 'one primary while waiting');
  eq(primaries(r)[0].textContent.trim(), 'Done', 'Done while waiting');
  click(primaries(r)[0]);
  eq(w.dd().errand.state, 'done', 'done after waiting');

  // Can't do it: fixed reasons, no free text, closed text names it
  const a = boot();
  a.open('duty'); click(btn(a.root, 'Start duty')); a.event('errand');
  r = a.open('errand', {});
  click(btn(r, 'Can’t do it'));
  r = a.root;
  ok(hasText(r, 'Car problem') && hasText(r, 'No time') && hasText(r, 'The place is closed') && hasText(r, 'Other'), 'fixed reasons');
  eq(find(r, (e) => e.tag === 'input' || e.tag === 'textarea').length, 0, 'no free text');
  click(row(r, 'Car problem'));
  const sent = a.cmdLog('errand_step').pop();
  eq([sent.to, sent.reason], ['abandoned', 'car'], 'abandoned with its reason');
  eq(primaries(a.root).length, 0, 'closed: no primary');
  ok(hasText(a.root, 'could not do this errand'), 'text names abandoned');
  // cancelled by the owner
  const c = boot();
  c.open('duty'); click(btn(c.root, 'Start duty')); c.event('errand');
  c.dd().errand.state = 'cancelled';
  r = c.open('errand', {});
  eq(primaries(r).length, 0, 'cancelled: no primary');
  ok(hasText(r, 'cancelled'), 'text names cancelled');
  // the backend refuses a skipped step
  const s = boot();
  s.open('duty'); click(btn(s.root, 'Start duty')); s.event('errand');
  eq(s.ctx.MD_FFI.handle({ cmd: 'errand_step', id: s.dd().errand.id, to: 'done' }).error, 'bad_transition', 'skipping states is refused');
  // no errand: a neutral empty page, not an error
  const n = boot();
  ok(hasText(n.open('errand', {}), 'No errand right now'), 'no errand page');

  // trip: prompt -> running -> arrived; parking photo optional; save place pending; far arrival warns, never blocks
  const tr = boot();
  tr.open('duty'); click(btn(tr.root, 'Start duty'));
  ok(hasText(tr.open('trip', {}), 'No trip right now'), 'no trip yet');
  r = tr.event('trip');
  ok(hasText(r, 'Leaving') && hasText(r, 'Start a trip?') && hasBtn(r, 'Start trip') && hasBtn(r, 'Not a trip'), 'trip prompt');
  eq(primaries(r).length, 1, 'one primary on the prompt');
  click(btn(r, 'Start trip'));
  eq(tr.cmdLog('trip_answer').map((x) => x.answer), ['start'], 'trip_answer start');
  r = tr.root;
  ok(hasText(r, 'Home → School') && hasText(r, 'Driving') && hasBtn(r, 'Directions'), 'running trip with the route');
  click(btn(r, 'Directions'));
  await settle();
  eq(tr.acts.filter((x) => x.act === 'open_maps').length, 1, 'Directions goes through the maps act');
  r = tr.event('arriveFar');
  ok(hasText(r, 'Arrived · School') && hasText(r, '6.4 km') && hasText(r, '22 min'), 'arrived figures');
  ok(hasText(r, 'far from the place') && hasText(r, 'nothing is blocked'), 'warning, never a block');
  ok(hasBtn(r, 'Add a parking photo') && hasBtn(r, 'Save this place'), 'both optional acts offered');
  click(btn(r, 'Add a parking photo'));
  await settle(); await settle();
  eq(tr.cmdLog('parking_photo').length, 1, 'parking_photo sent');
  ok(hasText(tr.root, 'Parking photo saved'), 'parking saved');
  click(btn(tr.root, 'Save this place'));
  eq(tr.cmdLog('place_add').length, 1, 'place_add sent');
  ok(hasText(tr.root, 'your owner reviews new places') && !hasBtn(tr.root, 'Save this place'), 'pending review');
  const nt = boot();
  nt.open('duty'); click(btn(nt.root, 'Start duty')); nt.event('trip');
  click(btn(nt.open('trip', {}), 'Not a trip'));
  eq(nt.visited[nt.visited.length - 1], 'duty', 'Not a trip goes back to duty');
  ok(nt.dd().trip === null, 'trip dropped');

  // face check: pass, try again, locked (never blocks)
  const f = boot();
  f.open('duty'); click(btn(f.root, 'Start duty')); f.event('face');
  r = f.open('face-check', {});
  ok(hasBtn(r, 'Start') && /Turn your head|Blink|Look up/.test(textOf(r)), 'moves shown before the start');
  click(btn(r, 'Start'));
  await settle(); await settle();
  eq(f.acts.filter((x) => x.act === 'face_frames').length, 1, 'frames act');
  eq(f.cmdLog('face_check').length, 1, 'face_check sent');
  ok(hasText(f.root, 'Verified'), 'verified');
  const f2 = boot();
  f2.open('duty'); click(btn(f2.root, 'Start duty')); f2.event('faceFail');
  click(btn(f2.open('face-check', {}), 'Start'));
  await settle(); await settle();
  ok(hasText(f2.root, 'Try again') && hasText(f2.root, '2 tries left'), 'try again with the tries left');
  f2.event('faceFail');
  for (let i = 0; i < 2; i++) { click(btn(f2.root, 'Try again')); await settle(); await settle(); f2.event('faceFail'); }
  ok(hasText(f2.root, 'Your owner has been told') && hasText(f2.root, 'keep working'), 'locked: owner told, never blocks');
});

/* ================================================================ dui_duty_004 */
check('dui_duty_004', 'fuel Confirm is refused while a photo is missing and accepted with an empty figure (odometer the same); a duplicate asks Confirm anyway', async () => {
  const t = boot();
  t.open('duty'); click(btn(t.root, 'Start duty'));
  let r = t.open('fuel', {});
  ok(hasText(r, 'Pump display') && hasText(r, 'Odometer') && hasText(r, 'Receipt'), 'three shots');
  ok(hasText(r, 'Confirm · from the photos'), 'figures section');
  eq(primaries(r).length, 1, 'one primary: the next photo');
  ok(/Take photo · Pump display\s*\(1 of 3\)/.test(primaries(r)[0].textContent), 'next photo named: ' + primaries(r)[0].textContent);
  // refused with no photo at all
  click(btn(r, 'Confirm'));
  eq(t.cmdLog('fuel_record').length, 0, 'refused: nothing sent');
  r = t.root;
  ok(hasText(r, 'Photo missing') && hasText(r, 'Pump display, Odometer, Receipt'), 'names the missing photos');
  // pump photo reads the litres; still refused with two missing
  click(primaries(r)[0]);
  await settle(); await settle();
  r = t.root;
  eq(input(r, 'dd-fig-litres').value, '28.4', 'litres read from the pump photo');
  ok(hasText(r, 'Read from the Pump display photo'), 'says where the figure came from');
  click(btn(r, 'Confirm'));
  eq(t.cmdLog('fuel_record').length, 0, 'still refused with photos missing');
  ok(hasText(t.root, 'Odometer, Receipt') && !/Photo missing[\s\S]*Pump display,/.test(textOf(t.root).slice(textOf(t.root).indexOf('Photo missing'))), 'only the missing ones named');
  // take the other two by tapping their rows (retake path is the same act)
  click(row(t.root, 'Odometer')); await settle(); await settle();
  click(row(t.root, 'Receipt')); await settle(); await settle();
  r = t.root;
  eq(t.acts.filter((a) => a.act === 'photo').map((a) => a.kind), ['pump', 'odometer', 'receipt'], 'camera acts, in order');
  ok(t.acts.filter((a) => a.act === 'photo').every((a) => typeof a.guide === 'string' && a.guide.length > 3), 'each photo has a guide');
  eq([input(r, 'dd-fig-price').value, input(r, 'dd-fig-amount').value, input(r, 'dd-fig-odometerKm').value], ['290', '8236', '48617'], 'figures from the photos');
  eq(primaries(r).length, 1, 'ready: Confirm is the primary');
  eq(primaries(r)[0].textContent.trim(), 'Confirm', 'primary is Confirm');
  // an empty figure is accepted (a reading never blocks saving)
  typeInto(input(r, 'dd-fig-price'), '');
  typeInto(input(r, 'dd-fig-amount'), 'abc');
  click(btn(r, 'Confirm'));
  const sent = t.cmdLog('fuel_record');
  eq(sent.length, 1, 'accepted with figures empty');
  eq(sent[0].figures, { litres: 28.4, price: null, amount: null, odometerKm: 48617 }, 'empty and unreadable figures are null, never 0');
  eq(Object.keys(sent[0].shots).sort(), ['odometer', 'pump', 'receipt'], 'three photos sent');
  eq(sent[0].full, true, 'full tank default');
  r = t.root;
  ok(hasText(r, 'Recorded') && hasText(r, 'left empty') && hasBtn(r, 'Back to duty'), 'done card, empty figures shown as left empty');
  ok(!/Rs 0\b|\b0 L\b/.test(textOf(r)), 'no zero for an unknown figure');
  click(btn(r, 'Back to duty'));
  eq(t.visited[t.visited.length - 1], 'duty', 'back to duty');

  // a second fill, all figures typed, same as before: duplicate warning, Confirm anyway
  r = t.open('fuel', {});
  for (const k of ['pump', 'odometer', 'receipt']) { click(row(t.root, { pump: 'Pump display', odometer: 'Odometer', receipt: 'Receipt' }[k])); await settle(); await settle(); }
  click(btn(t.root, 'Confirm'));
  eq(t.cmdLog('fuel_record').length, 2, 'second fill saved (first with figures)');
  click(btn(t.root, 'Back to duty'));
  t.open('fuel', {});
  for (const k of ['Pump display', 'Odometer', 'Receipt']) { click(row(t.root, k)); await settle(); await settle(); }
  click(btn(t.root, 'Confirm'));
  eq(t.cmdLog('fuel_record').length, 3, 'third attempt reached the backend');
  r = t.root;
  ok(hasText(r, 'looks like a fill you already recorded') && hasBtn(r, 'Confirm anyway'), 'duplicate asks');
  ok(t.dd().fuelLast !== undefined, 'state kept');
  click(btn(r, 'Confirm anyway'));
  const last = t.cmdLog('fuel_record').pop();
  eq(last.confirmDuplicate, true, 'confirmed anyway');
  ok(hasText(t.root, 'Recorded'), 'recorded after Confirm anyway');

  // a refused photo (camera cancelled) leaves the page as it was
  const c = boot();
  c.ctx.MD_DUTY_ACTS.answer = () => ({ ok: false, cancelled: true });
  c.open('fuel', {});
  click(primaries(c.root)[0]); await settle(); await settle();
  ok(hasText(c.root, 'Not taken yet') && c.toasts.length === 0, 'cancelled camera: nothing changes, no error');

  // offline: saved and says so
  const o = boot({ offline: true });
  o.open('fuel', {});
  for (const k of ['Pump display', 'Odometer', 'Receipt']) { click(row(o.root, k)); await settle(); await settle(); }
  click(btn(o.root, 'Confirm'));
  ok(hasText(o.root, 'Saved · sends when online'), 'offline fill is saved and says so');

  // odometer reading: one shot, same rules
  const od = boot();
  od.open('duty'); click(btn(od.root, 'Start duty'));
  r = od.open('fuel', { mode: 'odometer', when: 'start' });
  ok(hasText(r, 'Odometer') && !hasText(r, 'Pump display') && !hasText(r, 'Full tank'), 'odometer mode has one shot and no tank');
  click(btn(r, 'Confirm'));
  eq(od.cmdLog('odometer_record').length, 0, 'odometer refused without its photo');
  click(primaries(od.root)[0]); await settle(); await settle();
  typeInto(input(od.root, 'dd-fig-odometerKm'), '');
  click(btn(od.root, 'Confirm'));
  eq(od.cmdLog('odometer_record').map((c) => [c.when, c.km]), [['start', null]], 'odometer accepted with the figure empty');
  click(btn(od.root, 'Back to duty'));
  ok(!hasText(od.root, 'Take the odometer reading'), 'the odometer task is gone from the card');
});

/* ================================================================ dui_duty_005 */
check('dui_duty_005', 'checklist Finish with a pending step sends checklist_finish and shows done with gaps; Emergency is absent off duty and works on duty', async () => {
  const t = boot();
  t.open('duty'); click(btn(t.root, 'Start duty'));
  let r = t.open('checklist', {});
  ok(hasText(r, 'Step 1 of 4') && hasText(r, 'Tyres look fine'), 'first step');
  ok(hasBtn(r, 'Finish'), 'Finish is there from the first step');
  click(btn(r, 'Yes'));
  const a1 = t.cmdLog('checklist_answer');
  eq(a1.length, 1, 'answer sent');
  eq([a1[0].stepId, a1[0].answer], ['s1', true], 'check answer');
  r = t.root;
  ok(hasText(r, 'Step 2 of 4') && hasText(r, 'Fuel is enough'), 'moves forward');
  // finish with three steps pending
  click(btn(r, 'Finish'));
  eq(t.cmdLog('checklist_finish').length, 1, 'checklist_finish sent with steps pending');
  r = t.root;
  ok(hasText(r, 'Finished with gaps'), 'shows done with gaps');
  ok(hasText(r, 'Fuel is enough') && hasText(r, 'Odometer') && hasText(r, 'Dashboard photo') && !hasText(r, 'Tyres look fine'), 'the gaps are listed, the answered one is not');
  eq(t.dd().checklist.state, 'done_with_gaps', 'state in the record');
  ok(hasText(t.open('duty'), 'Nothing to do now') || hasText(t.root, 'odometer'), 'duty still draws after the checklist is closed');
  ok(!hasBtn(t.root, 'Finish'), 'no stale Finish on the duty page');

  // every step answered: plain done; each input type
  const u = boot();
  u.open('duty'); click(btn(u.root, 'Start duty'));
  r = u.open('checklist', {});
  click(btn(r, 'Yes')); r = u.root;
  click(btn(r, 'Enough')); r = u.root;
  ok(hasText(r, 'Odometer (km)'), 'number step has a labelled field');
  click(btn(r, 'Save'));
  ok(hasText(u.root, 'Type a number'), 'empty number is not saved or guessed');
  eq(u.cmdLog('checklist_answer').length, 2, 'nothing sent for the empty number');
  typeInto(input(u.root, 'dd-step-s3'), '48,617');
  click(btn(u.root, 'Save'));
  eq(u.cmdLog('checklist_answer')[2].answer, 48617, 'number answer parsed');
  click(primaries(u.root)[0]); await settle(); await settle();
  const a4 = u.cmdLog('checklist_answer')[3];
  eq([a4.stepId, typeof a4.photoId], ['s4', 'string'], 'photo answer carries the photo');
  r = u.root;
  ok(hasText(r, 'Every step is answered') || hasText(r, 'Finished'), 'all answered');
  eq(primaries(r).length, 1, 'Finish is the primary once everything is answered');
  click(btn(r, 'Finish'));
  ok(hasText(u.root, 'Finished') && !hasText(u.root, 'with gaps'), 'plain done');
  eq(u.dd().checklist.state, 'done', 'done in the record');
  // skipping moves on and leaves the step open
  const k = boot();
  k.open('duty'); click(btn(k.root, 'Start duty'));
  r = k.open('checklist', {});
  click(btn(r, 'Skip this step'));
  ok(hasText(k.root, 'Step 2 of 4'), 'skip moves on');
  eq(k.cmdLog('checklist_answer').length, 0, 'skip sends nothing');
  // a missing checklist is a neutral page
  ok(hasText(boot().open('checklist', {}), 'No checklist right now'), 'no checklist page');

  // Emergency: absent off duty, in the top bar on duty
  const e = boot();
  r = e.open('duty');
  eq(e.topAct().children.length, 0, 'no Emergency in the top bar off duty');
  r = e.open('emergency', {});
  ok(!hasBtn(r, 'Accident') && !hasBtn(r, 'Breakdown'), 'no emergency kinds off duty');
  ok(hasBtn(r, 'Call owner'), 'Call owner still works');
  eq(e.ctx.MD_FFI.handle({ cmd: 'emergency', kind: 'other' }).error, 'not_on_duty', 'the backend refuses it off duty too');
  eq(e.cmdLog('emergency').length, 1, 'only that probe');
  e.open('duty'); click(btn(e.root, 'Start duty'));
  eq(e.topAct().children.length, 1, 'Emergency in the top bar on duty');
  click(e.topAct().children[0].tag === 'button' ? e.topAct().children[0] : find(e.topAct(), (x) => x.tag === 'button')[0]);
  eq(e.visited[e.visited.length - 1], 'emergency', 'the button opens the emergency page');
  r = e.root;
  ok(hasText(r, 'What happened?') && hasBtn(r, 'Accident') && hasBtn(r, 'Breakdown') && hasBtn(r, 'Other'), 'three kinds');
  eq(primaries(r).length, 0, 'the three are equal, none is a quiet primary');
  eq(e.topAct().children.length, 0, 'no second Emergency button on the emergency page');
  click(btn(r, 'Breakdown'));
  eq(e.cmdLog('emergency').pop(), { cmd: 'emergency', kind: 'breakdown' }, 'emergency sent with its kind');
  r = e.root;
  ok(hasText(r, 'Your owner has been told') && hasText(r, 'Time and position were sent') && hasBtn(r, 'Call owner'), 'result and Call owner');
  click(btn(r, 'Call owner'));
  await settle();
  eq(e.acts.filter((x) => x.act === 'call_owner').length, 1, 'Call owner is the dialer act');
  // no internet: saved on the phone, the call still works
  const q = boot({ offline: true });
  q.open('duty'); click(btn(q.root, 'Start duty'));
  q.open('emergency', {});
  click(btn(q.root, 'Accident'));
  r = q.root;
  ok(hasText(r, 'Saved on your phone') && hasText(r, 'Saved · sends when online') && hasBtn(r, 'Call owner'), 'offline emergency saved, call offered');
  ok(!hasText(r, 'Your owner has been told'), 'does not claim it was sent');
  // banners for the phone's own events (shell MD.push)
  const bn = boot();
  bn.event('errand'); bn.event('trip'); bn.event('alert');
  eq(bn.pushes.length, 3, 'three banners');
  ok(bn.pushes[0].includes('New errand') && bn.pushes[1].includes('Start a trip?') && bn.pushes[2].includes('Closure near School'), 'banner texts: ' + bn.pushes.join(' | '));
  // a shell without the top-bar slot: the button leads the page, on duty only
  const ns = boot({ noSlot: true });
  ok(!hasBtn(ns.open('duty'), 'Emergency'), 'no Emergency off duty (no slot)');
  click(btn(ns.root, 'Start duty'));
  ok(hasBtn(ns.root, 'Emergency'), 'Emergency leads the page when the shell has no top-bar slot');
  ok(!hasBtn(ns.open('emergency', {}), 'Emergency'), 'not on the emergency page itself');
  // the Emergency button is cleared when another page takes over (the shell clears it via the page marker)
  ok(e.root.getAttribute('data-dd') === '1', 'every page of the piece carries the marker the top-bar watcher looks for');

  // Urdu: every string has both languages, and every page draws right-to-left text without leftovers
  const S = e.MD.dutyStrings;
  const bad = Object.keys(S).filter((k) => !S[k] || !S[k].en || !S[k].ur || S[k].en === S[k].ur);
  eq(bad, [], 'strings with a missing or untranslated Urdu draft');
  e.MD.lang = 'ur';
  const ur = e.open('duty');
  ok(/[؀-ۿ]/.test(textOf(ur)) && !hasText(ur, 'Start duty') && !hasText(ur, 'End duty'), 'Urdu duty page');
  for (const id of ['trip', 'errand', 'fuel', 'checklist', 'face-check', 'emergency']) {
    const root = e.open(id, id === 'fuel' ? {} : {});
    ok(root && /[؀-ۿ]/.test(textOf(root)), 'Urdu text on ' + id);
  }
});

await Promise.all(pending);
console.log(failed ? failed + ' check(s) failed' : 'all checks passed (dui_duty_001-005)');
process.exit(failed ? 1 : 0);

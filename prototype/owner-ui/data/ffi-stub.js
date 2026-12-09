/* =====================================================================
   My Driver owner-UI prototype: window.MD_FFI (the stand-in for the core).
   PROTOTYPE ONLY. Classic script. Loaded BEFORE data/stand-in.js, so
   everything that needs MD_STANDIN is resolved lazily at call time.

   Three groups of names, each marked:
     // md-ffi: exists     same name and arguments as the real crate
                           (file:line from .harness/units/P42b-backend-surface.md Part A,
                           files under crates/md-ffi/src on origin/build)
     // ADR-001 planned    query(viewId, params), handle(command), ingest(batch)
     // prototype-only     setState(name) and the proto.* helpers

   handle(command): command is an object {cmd:'confirm_deduction', flagId, amount}
   ('cmd', 'type', 'name' or 'command' all work as the key) or handle('confirm_deduction', {..}).
   It returns {ok, error?, effects:[viewId...]} and changes the in-memory snapshot.
   ===================================================================== */
(function () {
  'use strict';

  var S = function () {
    if (!window.MD_STANDIN) throw new Error('MD_FFI: data/stand-in.js is not loaded');
    return window.MD_STANDIN;
  };
  var W = null;              // current world (snapshot)
  var stateName = null;
  var counter = 1000;
  function nid(p) { counter += 1; return p + '-' + counter; }
  function T(en, ur) { return { en: en, ur: ur || en }; }
  function clone(o) { return JSON.parse(JSON.stringify(o)); }
  function hex(a) { var s = '', i; for (i = 0; i < a.length; i++) s += (a[i] < 16 ? '0' : '') + a[i].toString(16); return s; }
  function bytesLen(b) { return b && typeof b.length === 'number' ? b.length : -1; }

  /* ----------------------- md-ffi: exists ----------------------- */
  function FfiError(variant, msg) {
    var e = new Error(msg || variant); e.name = 'FfiError'; e.variant = variant; return e;
  }
  var FfiPlatform = { Android: 'Android', Iphone: 'Iphone' };           // md-ffi: exists (bindings.rs:60-64)
  var FfiDeviceRole = { Driver: 'Driver', Owner: 'Owner' };             // md-ffi: exists (bindings.rs:169-173)

  // md-ffi: exists (bindings.rs:55-58), boundary test, none
  function echo_id128(id) {
    if (bytesLen(id) !== 16) throw FfiError('BadLength', 'id must be 16 bytes');
    return Array.prototype.slice.call(id);
  }
  // md-ffi: exists (bindings.rs:66-77) driver: map intent text, null if no maps app
  function driver_navigate_intent(lat_e7, lon_e7, platform, maps_app_installed) {
    if (!maps_app_installed) return null;
    var lat = (lat_e7 / 1e7).toFixed(6), lon = (lon_e7 / 1e7).toFixed(6);
    return platform === FfiPlatform.Iphone ? 'maps://?daddr=' + lat + ',' + lon : 'google.navigation:q=' + lat + ',' + lon;
  }
  // md-ffi: exists (bindings.rs:79-83) employer: WhatsApp link, null if not installed
  function employer_whatsapp_link(number, installed) {
    if (!installed) return null;
    return 'https://wa.me/' + String(number).replace(/[^0-9]/g, '');
  }
  // md-ffi: exists (bindings.rs:85-92) employer: one-tap call through the shell's Telephony
  function employer_call(phone, number) {
    if (phone && typeof phone.call === 'function') phone.call(number);
    else if (typeof window !== 'undefined' && window.MD && typeof window.MD.toast === 'function') window.MD.toast('Calling ' + number + ' (simulated)');
    window.MD_FFI.calls.push({ number: number, at: Date.now() });
  }

  // md-ffi: exists (bindings.rs:94-107) Store: in-memory map
  function Store() { this._records = {}; this._n = 0; }
  Store.new = function () { return new Store(); };                                     // bindings.rs:101-103
  Store.prototype.record_count = function () { return this._n; };                      // bindings.rs:105-107

  // md-ffi: exists (bindings.rs:141-166) Core
  function Core(clock, store, household) { this._clock = clock; this._store = store; this._household = household; this._devices = {}; }
  Core.new = function (clock, store, household) {                                      // bindings.rs:141-149
    if (bytesLen(household) !== 16) throw FfiError('BadLength', 'household must be 16 bytes');
    return new Core(clock, store, household);
  };
  Core.prototype.register_device = function (device, public_key) {                     // bindings.rs:151-162
    if (bytesLen(public_key) < 1 || bytesLen(public_key) > 65) throw FfiError('BadLength', 'public key is SEC1 P-256, max 65 bytes');
    this._devices[hex(device)] = true;
  };
  Core.prototype.session = function () { return new Session(this); };                 // bindings.rs:164-166

  // md-ffi: exists (bindings.rs:243-304) Session
  function Session(core) { this._core = core; this._uploads = []; this._seq = 0; }
  Session.prototype.apply = function (record) {                                        // bindings.rs:243-264
    if (bytesLen(record) < 1 || bytesLen(record) > 1048576) throw FfiError('TooLarge', 'record max 1 MiB');
    var key = hex(record).slice(0, 64);
    if (this._core._store._records[key]) return false;
    this._core._store._records[key] = true; this._core._store._n += 1;
    this._seq += 1; this._uploads.push({ device: [], seq: this._seq, bytes: Array.prototype.slice.call(record), queued_at_unix_ms: Date.now() });
    return true;
  };
  Session.prototype.write_duty_started = function (keys, actor_of, times, duty) {      // bindings.rs:266-287 (driver)
    var rec = [1, 2, 3, this._seq + 1];
    return this.apply(rec);
  };
  Session.prototype.replay = function (records) {                                      // bindings.rs:289-299
    if (!records || records.length > 100000) throw FfiError('TooMany', 'replay max 100,000 records');
    return records.length;
  };
  Session.prototype.take_uploads = function () { var u = this._uploads; this._uploads = []; return u; };   // bindings.rs:301-304

  /* ----------------------- world helpers ----------------------- */
  function need() { if (!W) throw new Error('MD_FFI: call setState(name) first'); return W; }
  function find(arr, id) { for (var i = 0; i < arr.length; i++) if (arr[i].id === id) return arr[i]; return null; }
  function setupSteps() { return S().helpers.setupSteps(W); }
  function advanceSetup() {
    var st = W.setup;
    if (st.profile === 'done' && st.contract !== 'done') {
      st.contract = 'waiting';
      if (st.places === 'done' && st.shifts === 'done' && st.vehicle === 'done' && st.pay === 'done' && (!W.faceNeeded || st.face === 'done')) {
        // prototype: the driver "accepts the contract" at once, so the owner's chain ends
        st.contract = 'done'; if (W.driver) W.driver.contract = 'accepted';
        W.stage = 'live';
        if (W.today.neutral) W.today = { state: 'off', place: null, verdict: null, lateMin: null, lastSyncMin: null, neutral: false };
        if (!W.payrunState) W.payrunState = { step: 0, revision: 1, stale: false, outcome: 'pending', holdReason: null, lines: [{ label: T('Base pay', 'بنیادی تنخواہ'), amount: W.rules.pay.rate || 0, source: 'pay settings' }] };
      }
    }
  }
  function toast(text, tier) {
    try {
      if (window.MD && typeof window.MD.push === 'function' && tier) window.MD.push({ tier: tier, text: text, go: ['home', {}] });
      else if (window.MD && typeof window.MD.toast === 'function') window.MD.toast(text);
    } catch (e) { /* prototype only: ignore */ }
  }
  function rerender() { try { if (window.MD && typeof window.MD.rerender === 'function') window.MD.rerender(); } catch (e) { /* ignore */ } }
  function clearTimers() { if (W && W.autoJoinTimer) { clearTimeout(W.autoJoinTimer); W.autoJoinTimer = null; } if (W && W.faceTimer) { clearTimeout(W.faceTimer); W.faceTimer = null; } }

  /* ----------------------- ADR-001 planned: query ----------------------- */
  // ADR-001 planned: query(view-id)  -> view-state object (shapes in data/stand-in.js)
  function query(viewId, params) {
    need();
    var fn = S().views[viewId];
    if (!fn) throw new Error('MD_FFI.query: unknown view id "' + viewId + '"');
    var out = fn(W, params || {});
    return out === undefined ? null : out;
  }

  /* ----------------------- ADR-001 planned: handle ----------------------- */
  var ERRAND_FLOW = ['requested', 'accepted', 'en_route', 'at_place', 'waiting', 'done'];
  var EFF = {
    flag: ['flag', 'inbox', 'home', 'ledger', 'money', 'payrun'], payment: ['payment', 'payments', 'money', 'home', 'inbox'],
    setup: ['setup', 'home', 'household', 'setup-all'], pay: ['payrun', 'money', 'home', 'payments']
  };
  var CMD = {};

  CMD.sign_up = function (a) {                           // extra: OW-01 (prototype-only helper for the fresh state)
    W.signup = { role: a.role || 'owner', passkey: true }; W.stage = 'setup';
    ['signup'].forEach(function (k) { W.setup[k] = 'done'; });
    ['invite', 'places', 'shifts', 'vehicle', 'pay'].forEach(function (k) { if (W.setup[k] === 'blocked') W.setup[k] = 'available'; });
    return EFF.setup;
  };
  CMD.invite_driver = function (a) {                     // OW-03: a new code, live for 10 minutes; the answer id is mdinv1.<32 hex>.<8 digits> (as the server's)
    var h = '', dg = '', i;
    for (i = 0; i < 32; i++) h += Math.floor(Math.random() * 16).toString(16);
    for (i = 0; i < 8; i++) dg += Math.floor(Math.random() * 10);
    var invId = 'mdinv1.' + h + '.' + dg;
    if (a) a._id = invId;
    W.invite = { state: 'live', code: dg.slice(0, 4) + ' ' + dg.slice(4), id: invId, expiresMs: Date.now() + 600000 };
    if (W.setup.invite === 'blocked') W.setup.invite = 'available';
    if (!W.driver && !W.autoJoinTimer) {
      // prototype: the driver "joins" after a few seconds so the chain moves on
      W.autoJoinTimer = setTimeout(function () { W.autoJoinTimer = null; if (W && W.invite.state === 'live') CMD.driver_joins({}); }, 6000);
    }
    return ['setup-invite', 'setup', 'home'];
  };
  CMD.driver_joins = function () {                       // extra, prototype-only: the driver redeems the code
    if (W.driver) return [];
    var base = S().make('midSetup');
    W.driver = base.driver; W.phones = base.phones; W.invite.state = 'used'; W.setup.invite = 'done'; W.setup.profile = 'available';
    var d = find(base.decisions, 'dec-profile-1'); if (d) W.decisions.push(d);
    toast('Imran Hussain joined. His profile is ready to check.', 'daily'); rerender();
    return ['setup-invite', 'setup', 'home', 'inbox'];
  };
  CMD.accept_profile = function () {                     // OW-04
    W.setup.profile = 'done'; W.decisions = W.decisions.filter(function (d) { return d.id !== 'dec-profile-1'; });
    advanceSetup(); return EFF.setup.concat(['inbox', 'decision']);
  };
  CMD.start_face_enrol = function () {                   // extra: OW-08 code with countdown; prototype enrols after 8 s
    W.faceNeeded = true; W.faceEnrol = { state: 'codeLive', code: String(1000 + Math.floor(Math.random() * 8999)), expiresMs: Date.now() + 600000 };
    if (W.setup.face === 'blocked') W.setup.face = 'available';
    if (W.faceTimer) clearTimeout(W.faceTimer);
    W.faceTimer = setTimeout(function () { W.faceTimer = null; if (W.faceEnrol.state === 'codeLive') { W.faceEnrol.state = 'enrolled'; W.setup.face = 'done'; advanceSetup(); toast('Face enrolment finished.'); rerender(); } }, 8000);
    return ['setup-face', 'setup', 'home'];
  };
  CMD.confirm_deduction = function (a) {                 // OW-33
    var f = find(W.flags, a.flagId); if (!f) throw FfiError('NotFound', 'flag');
    if (!f.eligible) throw FfiError('NotEligible', 'this flag is not deduction-eligible');
    var amount = typeof a.amount === 'number' ? a.amount : f.amount;
    f.status = 'confirmed'; f.amount = amount;
    W.ledger.push({ id: nid('l'), date: W.date, label: T('Deduction: ' + f.kind.replace(/_/g, ' '), 'کٹوتی'), amount: -amount, note: 'Flag ' + f.id, voided: false, kind: 'deduction' });
    if (W.payrunState) W.payrunState.lines.push({ label: T('Confirmed deduction: ' + f.kind.replace(/_/g, ' '), 'منظور شدہ کٹوتی'), amount: -amount, source: 'flag ' + f.id });
    if (W.payrunState && W.payrunState.step >= 2) W.payrunState.stale = true;
    return EFF.flag;
  };
  CMD.dismiss_flag = function (a) {
    var f = find(W.flags, a.flagId); if (!f) throw FfiError('NotFound', 'flag'); f.status = 'dismissed'; return EFF.flag;
  };
  CMD.decide = function (a) {                            // OW-04/05/27/40/45/47/51
    var d = find(W.decisions, a.id); if (!d) throw FfiError('NotFound', 'decision');
    var yes = ['approve', 'accept', 'confirm', 'waive'].indexOf(a.outcome) >= 0;
    if (d.type === 'profile') {
      if (d.id === 'dec-profile-1' && yes) { W.decisions = W.decisions.filter(function (x) { return x.id !== d.id; }); return CMD.accept_profile({}); }
      if (d.id === 'dec-profile-1' && !yes) { W.setup.profile = 'available'; }
    } else if (d.type === 'phone') {
      if (yes) W.phones.push({ id: nid('ph'), name: 'Samsung Galaxy A14', approved: true, lastSyncMin: 0 });
    } else if (d.type === 'advance') {
      var adv = find(W.balances.advances, 'adv-2'); if (adv) adv.state = yes ? 'disbursed' : 'rejected';
    } else if (d.type === 'reward') {
      if (yes && W.rewards) { W.rewards.pending = []; if (W.payrunState) W.payrunState.lines.push({ label: T('Reward approved', 'انعام منظور'), amount: 2000, source: 'reward rw-1' }); }
    } else if (d.type === 'presence') {
      var pf = find(W.flags, 'f-face-1'); if (pf) pf.status = yes ? 'dismissed' : 'open';
    } else if (d.type === 'waiver') {
      var wf = find(W.flags, 'f-wf-2'); if (wf && yes) wf.status = 'waived';
    }
    W.decisions = W.decisions.filter(function (x) { return x.id !== d.id; });
    return ['decision', 'inbox', 'home', 'balances', 'money', 'payrun', 'flag'];
  };
  CMD.approve_hours = function () { var p = W.payrunState; if (!p) throw FfiError('NotReady', 'no pay run'); W.hoursApproved = true; if (p.step < 1) p.step = 1; return EFF.pay; };
  CMD.run_pay = function () { var p = W.payrunState; if (!p || p.step < 1) throw FfiError('NotReady', 'approve hours first'); p.revision += 1; p.stale = false; p.step = Math.max(p.step, 2); return EFF.pay; };
  CMD.release_pay = function (a) {
    var p = W.payrunState; if (!p || p.step < 2) throw FfiError('NotReady', 'run pay first');
    var o = a.outcome || 'paid'; p.outcome = o;
    if (o === 'held') { p.holdReason = a.reason || 'Held by you'; p.step = 2; } else if (o === 'voided') { p.step = 2; } else { p.step = 3; }
    return EFF.pay;
  };
  CMD.record_payment = function (a) {                    // OW-43
    var kind = a.kind || 'payRunPayout', method = a.method || 'bank';
    var amount = typeof a.amount === 'number' ? a.amount : 0;
    var p = { id: nid('pm'), kind: kind, method: method, amount: amount, date: a.date || W.date, ref: a.ref || 'MD-' + counter, answer: 'pending', snaps: [],
      receipt: method === 'cash' ? null : { hash: 'sha256:' + counter + 'f00d', photo: true }, hoursAgo: 0 };
    W.payments.unshift(p);
    if (kind === 'payRunPayout' && W.payrunState && W.payrunState.step === 3) { W.payrunState.step = 4; W.payrunState.outcome = amount >= (W.payrunState.lines.reduce(function (s, l) { return s + l.amount; }, 0)) ? 'paid' : 'partlyPaid'; }
    a._id = p.id; return EFF.payment.concat(['payrun', 'record-payment']);
  };
  CMD.simulate_driver_answer = function (a) {            // extra, prototype-only
    var p = find(W.payments, a.id) || W.payments.filter(function (x) { return x.answer === 'pending'; })[0]; if (!p) return [];
    p.answer = a.answer || 'received'; toast('Imran answered: ' + p.answer, 'daily'); return EFF.payment;
  };
  CMD.post_without_ack = function (a) { var p = find(W.payments, a.id); if (!p) throw FfiError('NotFound', 'payment'); p.answer = 'postedNoAck'; return EFF.payment; };
  CMD.void_payment = function (a) { var p = find(W.payments, a.id); if (!p) throw FfiError('NotFound', 'payment'); p.answer = 'voided'; p.voidReason = a.reason || 'Voided by you'; return EFF.payment; };
  CMD.payment_evidence = function (a) { var p = find(W.payments, a.id); if (!p) throw FfiError('NotFound', 'payment'); p.receipt = p.receipt || { hash: 'sha256:' + a.id + 'e11d', photo: true }; return ['payment']; };
  CMD.withdraw_deduction = function (a) {                // OW-34
    var e = find(W.ledger, a.entryId); if (!e) throw FfiError('NotFound', 'ledger entry');
    e.voided = true; e.reason = a.reason || 'Withdrawn by you';
    if (W.payrunState) { W.payrunState.lines = W.payrunState.lines.filter(function (l) { return String(l.source).indexOf(e.note.replace('Flag ', 'flag ')) < 0; }); if (W.payrunState.step >= 2) W.payrunState.stale = true; }
    return ['ledger', 'payrun', 'money', 'flag'];
  };
  CMD.send_statement = function (a) { W.statement = a.answer || 'confirmed'; return ['money']; };   // extra, driver's answer simulated at once
  // md-x-int-own-money2: the stub commands of the money half (the real ones are md-owner commands/money.rs)
  CMD.change_loan_plan = function (a) {                  // PAY-037: a new plan version with one instalment fewer or more
    var l = find(W.loans, a.loanId) || W.loans[0]; if (!l) throw FfiError('NotFound', 'loan');
    var count = l.plan.count + (a.direction === -1 ? -1 : 1);
    if (count < 1 || count > 120 || count <= l.paidCount) throw FfiError('BadPlan', 'instalments');
    l.plan = { version: l.plan.version + 1, instalment: Math.ceil(l.outstanding / Math.max(1, count - l.paidCount)), count: count };
    l.history.push({ version: l.plan.version, reason: T('Changed by you', 'آپ نے بدلا') });
    return ['loan', 'balances', 'money'];
  };
  CMD.propose_goal = function (a) {                      // RWD-03: a goal waits for the driver's acceptance
    var target = Number(a.target); if (!(target > 0)) throw FfiError('BadTarget', 'target');
    W.rewards = W.rewards || { budget: null, cap: null, locked: false, rules: [], goals: [], pending: [] };
    W.rewards.goals.push({ id: nid('g'), title: a.metric === 'weeklyScore' ? T('Weekly score', 'ہفتہ وار سکور') : T('Clean on-time days', 'صاف بروقت دن'), target: target, progress: 0, state: 'proposed' });
    return ['rewards', 'home'];
  };
  CMD.approve_reward = function (a) {                    // RWD-21: only the owner's approval writes the money
    var r = W.rewards, p = r && find(r.pending, a.id); if (!p) throw FfiError('NotFound', 'reward');
    r.pending = r.pending.filter(function (x) { return x.id !== a.id; });
    if (W.payrunState) W.payrunState.lines.push({ label: T('Reward approved', 'انعام منظور'), amount: p.amount, source: 'reward ' + p.id });
    return ['rewards', 'payrun', 'ledger', 'money', 'decision', 'home'];
  };
  CMD.send_thanks = function (a) {                       // video 26: an amount and a reason, paid from the reward budget
    var amount = Number(a.amount); if (!(amount > 0) || !a.reason) throw FfiError('BadThanks', 'amount and reason');
    if (W.payrunState) W.payrunState.lines.push({ label: T('Thank-you', 'شکریہ'), amount: amount, source: a.reason });
    toast('Thank-you sent: Rs ' + amount, 'daily'); return ['rewards', 'payrun', 'ledger', 'money', 'home'];
  };
  CMD.save_place = function (a) {
    var v = a.values || a, p = a.id ? find(W.places, a.id) : null;
    if (!p) { p = { id: nid('p'), fuelStation: false, radiusM: 100, kind: 'frequent', lat: 31.5, lng: 74.35 }; W.places.push(p); }
    ['name', 'kind', 'radiusM', 'fuelStation', 'lat', 'lng'].forEach(function (k) { if (v[k] !== undefined) p[k] = v[k]; });
    if (!p.name) p.name = 'New place';
    if (W.setup.places !== 'done') W.setup.places = 'done';
    advanceSetup(); return ['hh-places', 'household', 'setup', 'home', 'edit-place', 'setup-all'];
  };
  CMD.save_shift = function (a) {
    var v = a.values || a, old = W.shift, nw = old ? clone(old) : { id: 'sh-1', days: ['work', 'work', 'work', 'work', 'work', 'work', 'rest'], start: '07:30', end: '17:30', graceMin: 10, capH: 10, overnight: false, split: false, history: [], validFrom: null };
    ['days', 'start', 'end', 'graceMin', 'capH', 'overnight', 'split'].forEach(function (k) { if (v[k] !== undefined) nw[k] = v[k]; });
    var vf = a.validFrom || v.validFrom;
    if (old && vf && vf !== old.validFrom) nw.history = (old.history || []).concat([{ validFrom: old.validFrom || '2026-01-01', summary: T(old.start + ' to ' + old.end + ', grace ' + old.graceMin + ' min', old.start + ' تا ' + old.end) }]);
    nw.validFrom = vf || nw.validFrom || W.date; W.shift = nw; W.setup.shifts = 'done'; advanceSetup();
    return ['hh-places', 'edit-shift', 'household', 'setup', 'home', 'setup-all'];
  };
  CMD.save_vehicle = function (a) {
    var v = a.values || a, x = a.id ? find(W.vehicles, a.id) : null;
    if (!x) { x = { id: nid('v'), name: 'New car', plate: '', fuelType: 'petrol', tankL: 40, kmPerL: 11, driver: W.driver ? W.driver.name : null, fence: null }; W.vehicles.push(x); }
    ['name', 'plate', 'fuelType', 'tankL', 'kmPerL', 'driver', 'fence'].forEach(function (k) { if (v[k] !== undefined) x[k] = v[k]; });
    if (!W.vehicleDetail) W.vehicleDetail = { baselineKmPerL: null, baseline: 'provisional', fills: [], odometer: [], service: [] };
    W.setup.vehicle = 'done'; advanceSetup(); return ['hh-car', 'vehicle', 'household', 'setup', 'home', 'setup-all'];
  };
  CMD.save_checklist = function (a) {                    // extra (OW-13)
    var v = a.values || a, c = a.id ? find(W.checklists, a.id) : null;
    if (!c) { c = { id: nid('cl'), title: T('New checklist', 'نئی چیک لسٹ'), pausePoint: 'dutyStart', schedule: null, steps: [] }; W.checklists.push(c); }
    ['title', 'pausePoint', 'schedule', 'steps'].forEach(function (k) { if (v[k] !== undefined) c[k] = v[k]; });
    return ['hh-places', 'edit-checklist'];
  };
  CMD.save_rule = function (a) {
    var g = a.group, v = a.values || {}, vf = a.validFrom || null, r = W.rules, k;
    if (g === 'pay') {
      var old = clone(r.pay);
      for (k in v) r.pay[k] = v[k];
      if (vf && old.rate && v.rate !== undefined && v.rate !== old.rate) { r.pay.history = (old.history || []).concat([{ validFrom: old.validFrom || '2026-01-01', summary: T('Rs ' + old.rate.toLocaleString('en-US') + ' a month', 'ماہانہ ' + old.rate) }]); }
      if (vf) r.pay.validFrom = vf; else if (!r.pay.validFrom) r.pay.validFrom = W.date;
      if (typeof r.pay.floor === 'number' && r.pay.floor > 0) { W.setup.pay = 'done'; advanceSetup(); } else { W.setup.pay = 'available'; }
    } else if (g === 'face') {
      for (k in v) W.face[k] = v[k];
      if (W.face.mode === 'match' && W.faceEnrol.state !== 'enrolled') { W.faceNeeded = true; if (W.setup.face === 'blocked' || W.setup.face === 'done') W.setup.face = 'available'; }
      else if (W.face.mode !== 'match') { W.faceNeeded = false; W.setup.face = 'blocked'; }
    } else if (g === 'driving') { for (k in v) W.driving[k] = v[k]; }
    else if (g === 'fuel') { W.fuelPrices.forEach(function (x) { if (v[x.type] !== undefined) { x.rs = v[x.type]; x.from = vf || W.date; } }); }
    else if (g === 'alerts') { for (k in v) r.tiers[k] = v[k]; }
    else throw FfiError('UnknownGroup', g);
    return ['edit-rule', 'hh-rules', 'hh-car', 'hh-driver', 'setup', 'home', 'household', 'setup-all', 'setup-face'];
  };
  CMD.start_find = function () {                         // OW-23
    if (W.today.neutral) { W.find = { mode: 'noFix', bearingDeg: null, distanceMin: null, distanceMax: null, ownAccM: 15, driverAccM: null, secondsLeft: 0, startedMs: 0 }; return ['find']; }
    W.find = { mode: 'live', bearingDeg: 135, distanceMin: 400, distanceMax: 600, ownAccM: 12, driverAccM: 14, secondsLeft: 900, startedMs: Date.now() };
    return ['find'];
  };
  CMD.set_find_mode = function (a) {                     // extra, prototype-only: show every find state
    var m = a.mode, f = W.find;
    if (m === 'close') { f.mode = 'close'; f.distanceMin = 20; f.distanceMax = 60; }
    else if (m === 'lowAccuracy') { f.mode = 'lowAccuracy'; f.driverAccM = 180; f.distanceMin = 300; f.distanceMax = 900; }
    else if (m === 'noFix') { f.mode = 'noFix'; f.bearingDeg = null; f.distanceMin = null; f.distanceMax = null; }
    else if (m === 'ended') { f.mode = 'ended'; f.startedMs = Date.now() - 901000; }
    else { f.mode = 'live'; f.distanceMin = 400; f.distanceMax = 600; f.driverAccM = 14; if (!f.startedMs) f.startedMs = Date.now(); }
    return ['find'];
  };
  CMD.end_employment = function (a) { W.ended = true; W.endChoice = a.choice || a.loanRemainder || 'whole'; return ['end-employment', 'hh-driver', 'household', 'home']; };
  CMD.request_errand = function (a) {                    // OW-40, B5.1
    var e = { id: nid('er'), placeId: a.placeId, at: a.at || W.now, state: 'requested', steps: [{ at: W.now, state: 'requested' }] };
    W.errands.unshift(e); a._id = e.id; return ['errand', 'home', 'day'];
  };
  CMD.cancel_errand = function (a) {
    var e = find(W.errands, a.id); if (!e) throw FfiError('NotFound', 'errand');
    e.state = 'cancelled'; e.steps.push({ at: W.now, state: 'cancelled' }); return ['errand', 'day'];
  };
  CMD.simulate_driver_step = function (a) {              // extra, prototype-only: the driver moves the errand on
    var e = find(W.errands, a.id) || W.errands.filter(function (x) { return ERRAND_FLOW.indexOf(x.state) >= 0 && x.state !== 'done'; })[0]; if (!e) return [];
    var i = ERRAND_FLOW.indexOf(e.state); if (i >= 0 && i < ERRAND_FLOW.length - 1) { e.state = ERRAND_FLOW[i + 1]; e.steps.push({ at: W.now, state: e.state }); }
    return ['errand', 'day'];
  };
  CMD.fetch_archive = function (a) { W.archiveFetched[a.month] = true; return ['month']; };      // OW-54
  CMD.save_spot_check = function (a) {                   // OW-28
    W.spotReading = { km: a.km, at: W.now };
    if (W.vehicleDetail) W.vehicleDetail.odometer.unshift({ date: W.date, km: a.km, kind: 'spotCheck' });
    return ['spot-check', 'vehicle'];
  };
  CMD.toggle_delegate = function (a) {                   // OW-06
    var p = find(W.delegates, a.id); if (!p) throw FfiError('NotFound', 'delegate');
    var i = p.types.indexOf(a.type); if (i >= 0) p.types.splice(i, 1); else p.types.push(a.type);
    W.delegateDecisions.unshift({ time: W.now, who: 'You', what: T((i >= 0 ? 'Revoked ' : 'Granted ') + a.type + ' for ' + p.name, 'تبدیلی') });
    return ['delegates', 'hh-rules'];
  };
  CMD.invite_delegate = function (a) {
    W.delegateInvites = (W.delegateInvites || []).concat([{ code: String(100 + Math.floor(Math.random() * 899)) + ' ' + String(100 + Math.floor(Math.random() * 899)) }]);
    return ['delegates'];
  };
  CMD.accept_goal = function (a) { var g = W.rewards && find(W.rewards.goals, a.id); if (g) g.state = 'accepted'; return ['rewards']; };
  CMD.raise_emergency = function (a) {                   // extra, prototype-only: OW-37 driver emergency card on home
    W.emergency = { kind: a.kind || 'breakdown', time: W.now, place: 'Canal Road near Hafeez Centre', phone: W.driver ? W.driver.phone : null };
    toast('Driver emergency: ' + W.emergency.kind, 'urgent'); return ['home'];
  };
  CMD.clear_emergency = function () { W.emergency = null; return ['home']; };
  CMD.set_offline = function (a) { W.offline = !!a.offline; return ['home']; };       // extra, prototype-only: the offline banner

  function handle(command, args) {
    need();
    var c = typeof command === 'string' ? Object.assign({ cmd: command }, args || {}) : command || {};
    var name = c.cmd || c.type || c.name || c.command;
    var fn = CMD[name];
    if (!fn) return { ok: false, error: 'unknown_command:' + name, effects: [] };
    try {
      var eff = fn(c) || [];
      var seen = {}, out = [];
      eff.forEach(function (e) { if (!seen[e]) { seen[e] = 1; out.push(e); } });
      return { ok: true, effects: out, id: c._id || null };
    } catch (e) {
      return { ok: false, error: (e && (e.variant || e.message)) || 'error', effects: [] };
    }
  }

  /* ----------------------- ADR-001 planned: ingest ----------------------- */
  function ingest(batch) { return { ok: true, ingested: 0 }; }       // does nothing

  /* ----------------------- prototype-only: setState ----------------------- */
  var NAMES = ['fresh', 'midSetup', 'ordinaryDay', 'urgentFlag', 'payday'];
  function setState(name) {                                           // prototype-only
    if (NAMES.indexOf(name) < 0) throw new Error('MD_FFI.setState: unknown state "' + name + '"');
    clearTimers(); W = S().make(name); stateName = name; return { ok: true, state: name };
  }

  window.MD_FFI = {
    // md-ffi: exists
    FfiError: FfiError, FfiPlatform: FfiPlatform, FfiDeviceRole: FfiDeviceRole,
    echo_id128: echo_id128, driver_navigate_intent: driver_navigate_intent, employer_whatsapp_link: employer_whatsapp_link, employer_call: employer_call,
    Store: Store, Core: Core, Session: Session,
    // ADR-001 planned
    query: query, handle: handle, ingest: ingest,
    // prototype-only
    setState: setState, stateNames: NAMES,
    getState: function () { return stateName; },
    now: function () { return need().now; },
    calls: [],
    proto: { raiseEmergency: function (kind) { return handle({ cmd: 'raise_emergency', kind: kind }); }, clearEmergency: function () { return handle({ cmd: 'clear_emergency' }); } }
  };
})();

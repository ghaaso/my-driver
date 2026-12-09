/* =====================================================================
   My Driver driver-UI prototype: stand-in data of the Pay pages.
   PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.
   Classic script. Loaded after data/ffi-stub.js and data/stand-in.js; it only
   adds entries to the registries the shell's ffi-stub defines:
     MD_STUB_VIEWS[id] = fn(W, params)      MD_STUB_CMDS[name] = fn(command, W)
   (K-D1 / K-D2 of docs/design/DRIVER-UI.md section 5). Pages never call this
   file; they call MD_FFI.query(viewId, params) and MD_FFI.handle(command).

   CONVENTIONS
   - t = {en, ur}.  Money = integer PKR (no decimals).  Dates = 'YYYY-MM-DD'.
   - Any field may be null = "not known yet": the page renders it neutral, never 0.
   - Negative amounts are taken off the pay (deductions, advances taken).
   - The world W belongs to the shell's stand-in.js. This file keeps its own part under
     W.pay, made on first use from the snapshot name (W.snapshot, W.stateName, W.state or
     W.name, whichever is a string): fresh, joining, waiting (no pay yet, everything
     neutral), ordinaryDay (mid-period, deduction notice unread, advance can be asked) and
     payday (payment to answer, then the statement). Unknown name = ordinaryDay.
   - W.offline truthy: every command answers {ok:true, queued:true} and the record keeps
     queued:true (the page shows "Saved · sends when online").
   - Decisions of the owner are simulated: an advance request or an expense is decided about
     six seconds later (W.autoDecide === false switches it off) and the page is redrawn.

   VIEW SHAPES (K-D1)
   pay        {neutral:bool, lastSyncMin:n|null,
               period:{from,to,label:t}|null,
               answer:null                                   (not known yet: neutral)
                     |{kind:'none'}                          (nothing to answer)
                     |{kind:'payment',id,amount,method,masked,date}
                     |{kind:'statement',id,label:t,earned,deductions,paid}
                     |{kind:'notice',id,amount,title:t,date},
               figures:{earned,deductions,advances,owed}|null,   earned = gross accrued, owed = net balance;
                                                              each may be null (shown apart, never one net figure)
               lines:[{id,label:t,amount,source:t}],           payslip lines of the period
               advance:{state:'can'|'open'|'none'|'off',available}, preview of the advance view
               book:[<book row>] (newest 3)}
   pay-notice {id,state:'inForce'|'withdrawn',amount,title:t,date,rule:t,
               evidence:[{time:'HH:MM',label:t}],explain:t,delivery:'delivered'|'seen',seen:bool,
               withdrawnNote:t|null}     (null view for an unknown id; there is no reply field)
   payment    {id,amount,method:'bank'|'raast'|'wallet'|'cash',masked,date,ref,
               answer:'pending'|'received'|'notReceived',queued?:bool}
   statement  {id,label:t,earned,deductions,paid,lines:[{label:t,amount}],
               answer:'pending'|'confirmed'|'notConfirmed',queued?:bool}
   advance    {state:'can'|'open'|'none'|'off',available:n|null,options:[n] (amounts within what is available),
               takenFrom:t,
               request:{id,amount,state:'pending'|'failed'|'disbursed'|'rejected',takenFrom:t,date,queued?}|null,
                  (state open: the one open request; otherwise the last decided one, if any)
               }
   expense    {kinds:[{id:'parking'|'toll'|'other',label:t}],sources:['pocket','float'],
               requests:[{id,kind,amount,source,receipt:bool,state:'waiting'|'approved'|'notApproved',date,queued?}]}
               (extra view, not in the K-D1 list: the form needs the kinds and the sent requests)
   pay-book   {owed:n|null,rows:[<book row>]}  every row, newest first (the page can reverse them)
   <book row> {id,date,label:t,amount:n|null,kind:'earn'|'deduct'|'advance'|'payment'|'expense'|'reward',
               note:t (the owner's or the system's note, shown to the driver),voided:bool,reason:t|null,
               noticeId?:string (the row opens that deduction notice)}

   COMMANDS (K-D2; envelope {ok,error?,effects:[viewId],queued?})
   notice_seen      {cmd:'notice_seen',id}                              error: unknown_notice
   payment_answer   {cmd:'payment_answer',id,answer:'received'|'notReceived'}   error: unknown_payment, bad_answer
   statement_answer {cmd:'statement_answer',id,answer:'confirmed'|'notConfirmed'}  error: unknown_statement, bad_answer
   advance_request  {cmd:'advance_request',amount}                      error: advances_off, open_request, nothing_available, amount_not_offered
   expense_record   {cmd:'expense_record',kind,amount,source:'pocket'|'float',receipt:bool}   error: bad_kind, bad_amount, bad_source
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function clone(o) { return o == null ? o : JSON.parse(JSON.stringify(o)); }
  function find(arr, id) { for (var i = 0; i < arr.length; i++) { if (arr[i].id === id) return arr[i]; } return null; }
  var counter = 700;
  function nid(p) { counter += 1; return p + '-' + counter; }

  var PERIOD = { from: '2026-12-01', to: '2026-12-30', label: T('1–30 Dec', '1–30 دسمبر') };
  var TAKEN = T('Taken from December pay', 'دسمبر کی تنخواہ سے کٹے گا');

  function snapshotName(W) {
    var c = [W && W.snapshot, W && W.stateName, W && W.state, W && W.name];
    for (var i = 0; i < c.length; i++) { if (typeof c[i] === 'string' && c[i]) return c[i]; }
    return 'ordinaryDay';
  }

  /* ---------------------------------------------------------------- the part of the world this file owns */
  function lateNotice(id, state) {
    return {
      id: id, state: state || 'inForce', amount: 800, date: '2026-12-08',
      title: T('Late start · Tue', 'دیر سے آغاز · منگل'),
      rule: T('Duty not started within 15 minutes of the shift', 'شفٹ کے 15 منٹ بعد تک ڈیوٹی شروع نہیں ہوئی'),
      evidence: [
        { time: '08:00', label: T('Shift starts', 'شفٹ شروع') },
        { time: '08:15', label: T('Grace ends', 'مہلت ختم') },
        { time: '08:42', label: T('Duty on', 'ڈیوٹی شروع') }
      ],
      explain: T('Your duty started 27 minutes after the shift. Your owner confirmed a deduction.',
        'آپ کی ڈیوٹی شفٹ کے 27 منٹ بعد شروع ہوئی۔ آپ کے مالک نے کٹوتی کی تصدیق کی۔'),
      seen: false, delivery: 'delivered', withdrawnNote: null
    };
  }

  function fresh(name) {
    var P = { __for: name, today: name === 'payday' ? '2026-12-30' : '2026-12-18', neutral: false, lastSyncMin: 0, period: clone(PERIOD), book: [], notices: [], payments: [], statements: [],
      advanceCfg: { enabled: false, available: null, options: [] }, advanceReqs: [], expenses: [] };
    if (name === 'fresh' || name === 'joining' || name === 'waiting') {
      P.neutral = true; P.lastSyncMin = null; P.period = null;
      return P;
    }
    if (name === 'payday') {
      var n1 = lateNotice('nt-1'); n1.seen = true; n1.delivery = 'seen';
      var n2 = lateNotice('nt-2', 'withdrawn');
      n2.date = '2026-12-01'; n2.amount = 500; n2.title = T('Late start · Mon', 'دیر سے آغاز · پیر');
      n2.seen = true; n2.delivery = 'seen';
      n2.withdrawnNote = T('Your owner withdrew this deduction. Nothing is taken for it.', 'آپ کے مالک نے یہ کٹوتی واپس لے لی۔ اس کی کوئی رقم نہیں کٹے گی۔');
      P.notices = [n1, n2];
      P.payments = [{ id: 'pm-1', amount: 54200, method: 'bank', masked: '••• 4821', date: '2026-12-30', ref: 'MD-DEC-01', answer: 'pending', queued: false }];
      P.statements = [{ id: 'st-1', after: 'pm-1', label: T('Statement · 1–30 Dec', 'گوشوارہ · 1–30 دسمبر'), earned: 55000, deductions: 800, paid: 54200, answer: 'pending', queued: false }];
      P.advanceCfg = { enabled: true, available: 0, options: [] };
      P.advanceReqs = [{ id: 'ad-1', amount: 20000, state: 'rejected', takenFrom: TAKEN, date: '2026-12-26', queued: false }];
      P.expenses = [
        { id: 'ex-1', kind: 'parking', amount: 1200, source: 'pocket', receipt: true, state: 'approved', date: '2026-12-18', queued: false },
        { id: 'ex-2', kind: 'toll', amount: 300, source: 'pocket', receipt: false, state: 'notApproved', date: '2026-12-22', queued: false }
      ];
      P.book = [
        { id: 'bk-1', date: '2026-12-30', label: T('Base pay · 1–30 Dec', 'بنیادی تنخواہ · 1–30 دسمبر'), amount: 55000, kind: 'earn', note: T('From the pay settings of your owner.', 'آپ کے مالک کی تنخواہ کی ترتیب سے۔'), voided: false, reason: null },
        { id: 'bk-2', date: '2026-12-08', label: T('Late start · Tue', 'دیر سے آغاز · منگل'), amount: -800, kind: 'deduct', note: T('Duty started 08:42, shift 08:00. Your owner confirmed it.', 'ڈیوٹی 08:42 پر شروع ہوئی، شفٹ 08:00۔ آپ کے مالک نے تصدیق کی۔'), voided: false, reason: null, noticeId: 'nt-1' },
        { id: 'bk-3', date: '2026-12-01', label: T('Late start · Mon', 'دیر سے آغاز · پیر'), amount: -500, kind: 'deduct', note: T('Entered by your owner.', 'آپ کے مالک نے درج کیا۔'), voided: true, reason: T('Your owner withdrew it.', 'آپ کے مالک نے واپس لے لیا۔'), noticeId: 'nt-2' },
        { id: 'bk-4', date: '2026-12-18', label: T('Expense · Parking', 'خرچہ · پارکنگ'), amount: 1200, kind: 'expense', note: T('Receipt photo attached. Paid back in the next pay run.', 'رسید کی تصویر لگی ہے۔ اگلی تنخواہ میں واپس ملے گا۔'), voided: false, reason: null },
        { id: 'bk-5', date: '2026-12-15', label: T('Parking · entered twice', 'پارکنگ · دوبارہ درج'), amount: 1200, kind: 'expense', note: T('The same receipt was entered a second time.', 'وہی رسید دوسری بار درج ہوئی۔'), voided: true, reason: T('Entered twice by mistake.', 'غلطی سے دو بار درج ہوا۔') }
      ];
      return P;
    }
    /* ordinaryDay and any other name: mid-period, pay so far 1-18 Dec, deduction notice unread */
    P.notices = [lateNotice('nt-1')];
    P.advanceCfg = { enabled: true, available: 22000, options: [10000, 15000, 20000] };
    P.book = [
      { id: 'bk-1', date: '2026-12-18', label: T('Base pay · 1–18 Dec', 'بنیادی تنخواہ · 1–18 دسمبر'), amount: 33000, kind: 'earn', note: T('Accrued so far. From the pay settings of your owner.', 'اب تک کی بنی ہوئی۔ آپ کے مالک کی تنخواہ کی ترتیب سے۔'), voided: false, reason: null },
      { id: 'bk-2', date: '2026-12-08', label: T('Late start · Tue', 'دیر سے آغاز · منگل'), amount: -800, kind: 'deduct', note: T('Duty started 08:42, shift 08:00. Your owner confirmed it.', 'ڈیوٹی 08:42 پر شروع ہوئی، شفٹ 08:00۔ آپ کے مالک نے تصدیق کی۔'), voided: false, reason: null, noticeId: 'nt-1' }
    ];
    return P;
  }

  function P(W) {
    var name = snapshotName(W);
    if (!W.pay || W.pay.__for !== name) W.pay = fresh(name);
    return W.pay;
  }

  /* ---------------------------------------------------------------- derived values */
  function live(rows) { return rows.filter(function (r) { return !r.voided; }); }
  function sumKind(P0, kind) {
    var tot = 0;
    live(P0.book).forEach(function (r) { if (r.kind === kind && r.amount != null) tot += r.amount; });
    return tot;
  }
  function figures(P0) {
    if (P0.neutral) return null;
    var earned = sumKind(P0, 'earn') + sumKind(P0, 'reward');
    var ded = -sumKind(P0, 'deduct');
    var adv = -sumKind(P0, 'advance');
    return { earned: earned, deductions: ded, advances: adv, owed: earned - ded - adv };
  }
  function lines(P0) {
    return live(P0.book).filter(function (r) { return r.kind === 'earn' || r.kind === 'deduct' || r.kind === 'advance' || r.kind === 'reward'; })
      .map(function (r) { return { id: r.id, label: r.label, amount: r.amount, source: r.kind === 'earn' ? T('Pay settings', 'تنخواہ کی ترتیب') : (r.kind === 'deduct' ? T('Owner confirmed', 'مالک نے تصدیق کی') : T('Owner approved', 'مالک نے منظور کیا')) }; });
  }
  function newestFirst(rows) {
    return rows.map(function (r, i) { return { r: r, i: i }; }).sort(function (a, b) {
      if (a.r.date !== b.r.date) return a.r.date < b.r.date ? 1 : -1;
      return b.i - a.i;
    }).map(function (x) { return x.r; });
  }
  function openReq(P0) {
    for (var i = 0; i < P0.advanceReqs.length; i++) { var s = P0.advanceReqs[i].state; if (s === 'pending' || s === 'failed') return P0.advanceReqs[i]; }
    return null;
  }
  function advanceOf(P0) {
    var o = openReq(P0);
    var cfg = P0.advanceCfg;
    var state = o ? 'open' : (!cfg.enabled ? 'off' : ((cfg.available == null || cfg.available <= 0 || !cfg.options.length) ? 'none' : 'can'));
    var request = o;
    if (!request && P0.advanceReqs.length) request = P0.advanceReqs[P0.advanceReqs.length - 1];
    var avail = cfg.enabled ? Math.max(0, cfg.available == null ? 0 : cfg.available) : null;
    return {
      state: state, available: P0.neutral ? null : avail,
      options: state === 'can' ? cfg.options.filter(function (a) { return a <= avail; }) : [],
      takenFrom: TAKEN, request: request ? clone(request) : null
    };
  }
  function answerOf(P0) {
    if (P0.neutral) return null;
    var i, p, s, n;
    for (i = 0; i < P0.payments.length; i++) {
      p = P0.payments[i];
      if (p.answer === 'pending') return { kind: 'payment', id: p.id, amount: p.amount, method: p.method, masked: p.masked, date: p.date };
    }
    for (i = 0; i < P0.statements.length; i++) {
      s = P0.statements[i];
      var after = s.after ? find(P0.payments, s.after) : null;
      if (s.answer === 'pending' && (!after || after.answer !== 'pending')) return { kind: 'statement', id: s.id, label: s.label, earned: s.earned, deductions: s.deductions, paid: s.paid };
    }
    for (i = 0; i < P0.notices.length; i++) {
      n = P0.notices[i];
      if (!n.seen && n.state === 'inForce') return { kind: 'notice', id: n.id, amount: n.amount, title: n.title, date: n.date };
    }
    return { kind: 'none' };
  }
  function bookRows(P0) {
    return newestFirst(P0.book).map(function (r) { return clone(r); });
  }
  function envelope(W, effects, extra) {
    var out = { ok: true, effects: effects };
    if (W.offline) out.queued = true;
    if (extra) { for (var k in extra) { if (Object.prototype.hasOwnProperty.call(extra, k)) out[k] = extra[k]; } }
    return out;
  }
  function fail(error) { return { ok: false, error: error, effects: [] }; }

  /* ---------------------------------------------------------------- views */
  VIEWS.pay = function (W) {
    var p = P(W);
    var adv = advanceOf(p);
    return {
      neutral: p.neutral, lastSyncMin: p.lastSyncMin, period: clone(p.period), answer: answerOf(p),
      figures: figures(p), lines: lines(p), advance: { state: p.neutral ? 'off' : adv.state, available: adv.available },
      book: bookRows(p).slice(0, 3)
    };
  };

  VIEWS['pay-notice'] = function (W, params) {
    var p = P(W);
    var n = find(p.notices, params && params.id);
    if (!n) return null;
    return clone(n);
  };

  VIEWS.payment = function (W, params) {
    var p = P(W);
    var pm = find(p.payments, params && params.id);
    return pm ? clone(pm) : null;
  };

  VIEWS.statement = function (W, params) {
    var p = P(W);
    var st = find(p.statements, params && params.id);
    if (!st) return null;
    var out = clone(st);
    out.lines = [
      { label: T('Earned', 'کمائی'), amount: st.earned },
      { label: T('Deductions', 'کٹوتیاں'), amount: st.deductions == null ? null : -st.deductions },
      { label: T('Paid', 'ادا شدہ'), amount: st.paid }
    ];
    delete out.after;
    return out;
  };

  VIEWS.advance = function (W) {
    var p = P(W);
    return advanceOf(p);
  };

  VIEWS.expense = function (W) {
    var p = P(W);
    return {
      kinds: [{ id: 'parking', label: T('Parking', 'پارکنگ') }, { id: 'toll', label: T('Toll', 'ٹول') }, { id: 'other', label: T('Other', 'دیگر') }],
      sources: ['pocket', 'float'],
      requests: newestFirst(p.expenses).slice(0, 5).map(function (r) { return clone(r); })
    };
  };

  VIEWS['pay-book'] = function (W) {
    var p = P(W);
    var f = figures(p);
    return { owed: f ? f.owed : null, rows: bookRows(p) };
  };

  /* ---------------------------------------------------------------- commands */
  function repaint() {
    try { if (window.MD && typeof window.MD.rerender === 'function') window.MD.rerender(); } catch (e) { /* prototype only */ }
  }
  function say(text, go) {
    try { if (window.MD && typeof window.MD.push === 'function') window.MD.push({ tier: 'record', text: text, go: go || ['pay', {}] }); } catch (e) { /* prototype only */ }
  }
  /* the owner decides a few seconds later (prototype only) */
  function later(W, p, fn) {
    if (W.autoDecide === false || typeof setTimeout !== 'function') return;
    setTimeout(function () { if (W.pay === p) { fn(); repaint(); } }, 6000);
  }

  CMDS.notice_seen = function (c, W) {
    var p = P(W);
    var n = find(p.notices, c && c.id);
    if (!n) return fail('unknown_notice');
    n.seen = true; n.delivery = 'seen';
    return envelope(W, ['pay', 'pay-notice', 'pay-book']);
  };

  CMDS.payment_answer = function (c, W) {
    var p = P(W);
    var pm = find(p.payments, c && c.id);
    if (!pm) return fail('unknown_payment');
    if (c.answer !== 'received' && c.answer !== 'notReceived') return fail('bad_answer');
    pm.answer = c.answer; pm.queued = !!W.offline;
    return envelope(W, ['pay', 'payment', 'statement']);
  };

  CMDS.statement_answer = function (c, W) {
    var p = P(W);
    var st = find(p.statements, c && c.id);
    if (!st) return fail('unknown_statement');
    if (c.answer !== 'confirmed' && c.answer !== 'notConfirmed') return fail('bad_answer');
    st.answer = c.answer; st.queued = !!W.offline;
    return envelope(W, ['pay', 'statement']);
  };

  CMDS.advance_request = function (c, W) {
    var p = P(W);
    var adv = advanceOf(p);
    if (adv.state === 'off') return fail('advances_off');
    if (adv.state === 'open') return fail('open_request');
    if (adv.state === 'none') return fail('nothing_available');
    if (adv.options.indexOf(c && c.amount) < 0) return fail('amount_not_offered');
    var req = { id: nid('ad'), amount: c.amount, state: 'pending', takenFrom: TAKEN, date: p.today, queued: !!W.offline };
    p.advanceReqs.push(req);
    later(W, p, function () {
      req.state = 'disbursed'; req.queued = false;
      p.advanceCfg.available = Math.max(0, p.advanceCfg.available - req.amount);
      p.book.push({ id: nid('bk'), date: req.date, label: T('Advance', 'پیشگی'), amount: -req.amount, kind: 'advance', note: TAKEN, voided: false, reason: null });
      say(T('Your advance of Rs ' + String(req.amount).replace(/\B(?=(\d{3})+(?!\d))/g, ',') + ' was approved.', 'آپ کی پیشگی منظور ہو گئی۔'), ['advance', {}]);
    });
    return envelope(W, ['pay', 'advance'], { id: req.id });
  };

  CMDS.expense_record = function (c, W) {
    var p = P(W);
    if (!c || ['parking', 'toll', 'other'].indexOf(c.kind) < 0) return fail('bad_kind');
    if (typeof c.amount !== 'number' || c.amount % 1 !== 0 || c.amount <= 0 || c.amount > 1000000) return fail('bad_amount');
    if (c.source !== 'pocket' && c.source !== 'float') return fail('bad_source');
    var ex = { id: nid('ex'), kind: c.kind, amount: c.amount, source: c.source, receipt: !!c.receipt, state: 'waiting', date: p.today, queued: !!W.offline };
    p.expenses.push(ex);
    later(W, p, function () {
      ex.state = 'approved'; ex.queued = false;
      say(T('Your expense was approved.', 'آپ کا خرچہ منظور ہو گیا۔'), ['expense', {}]);
    });
    return envelope(W, ['expense'], { id: ex.id });
  };
})();

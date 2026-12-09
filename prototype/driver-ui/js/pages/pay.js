/* My Driver driver-UI prototype: the Pay pages.
   Pages: pay, pay-notice, payment, statement, advance, expense, pay-book (all tab 'pay').
   Classic script, no modules. Strings are {en, ur} pairs (Urdu is a DRAFT, not reviewed).
   Builds against the MD API of the shell (registerPage, go, t, h, icon, toast), MD.ui and MD.fmt
   of ../owner-ui/js/components.js (unchanged), and the driver views and commands K-D1 / K-D2 of
   docs/design/DRIVER-UI.md section 5 through MD_FFI.query / MD_FFI.handle. The shape of every
   view and command is written in the header of data/stand-in-pay.js.
   Rules kept here: one answer due on top of Pay; earned and owed shown apart; money is integer PKR
   with 3-digit grouping; a null figure shows "–" and "Not known yet", never Rs 0; the deduction
   notice has no reply field; advances are chips of amounts within what is available. */
(function () {
  'use strict';

  var MD = window.MD;
  var h = MD.h;

  /* ---------------------------------------------------------------- strings */
  function X(en, ur) { return { en: en, ur: ur }; }
  var S = {
    tPay: X('Pay', 'تنخواہ'),
    tNotice: X('Pay notice', 'تنخواہ کا نوٹس'),
    tPayment: X('Payment', 'ادائیگی'),
    tStatement: X('Statement', 'گوشوارہ'),
    tAdvance: X('Advance', 'پیشگی'),
    tExpense: X('Expense', 'خرچہ'),
    tBook: X('Pay book', 'تنخواہ کی کتاب'),

    notKnown: X('Not known yet', 'ابھی معلوم نہیں'),
    unknownBody: X('This is not on your phone yet. It shows here when your phone syncs.', 'یہ ابھی آپ کے فون پر نہیں آیا۔ فون سنک ہونے پر یہاں نظر آئے گا۔'),
    queued: X('Saved · sends when online', 'محفوظ ہو گیا · نیٹ ملنے پر جائے گا'),
    failed: X('That did not go through. Try again.', 'یہ نہیں ہو سکا۔ دوبارہ کوشش کریں۔'),
    nothingHere: X('Nothing here', 'یہاں کچھ نہیں'),

    allCaught: X('Nothing to answer', 'جواب دینے کو کچھ نہیں'),
    allCaughtBody: X('Your pay is up to date.', 'آپ کی تنخواہ کا حساب تازہ ہے۔'),
    payFromOwner: X('Payment from your owner', 'مالک کی طرف سے ادائیگی'),
    received: X('Received', 'مل گئی'),
    notReceived: X('Not received', 'نہیں ملی'),
    youReceived: X('You said: received', 'آپ نے کہا: مل گئی'),
    youNotReceived: X('You said: not received', 'آپ نے کہا: نہیں ملی'),
    notReceivedBody: X('Your owner has been told.', 'آپ کے مالک کو بتا دیا گیا ہے۔'),
    statementOf: X('Statement', 'گوشوارہ'),
    confirmed: X('Confirmed', 'تصدیق کی'),
    notConfirmed: X('Not confirmed', 'تصدیق نہیں'),
    youConfirmed: X('You confirmed this statement', 'آپ نے گوشوارے کی تصدیق کی'),
    youNotConfirmed: X('You did not confirm this statement', 'آپ نے گوشوارے کی تصدیق نہیں کی'),
    noticeLbl: X('Pay notice', 'تنخواہ کا نوٹس'),
    deductionOf: X('A deduction of', 'کٹوتی'),
    readIt: X('Read it', 'پڑھیں'),

    earned: X('Earned', 'کمائی'),
    earnedHelp: X('Before deductions', 'کٹوتی سے پہلے'),
    owed: X('Owed to you', 'آپ کا بنتا ہے'),
    owedHelp: X('After deductions and advances', 'کٹوتی اور پیشگی کے بعد'),
    deductions: X('Deductions', 'کٹوتیاں'),
    paid: X('Paid', 'ادا شدہ'),
    paySoFar: X('Pay so far', 'اب تک کی تنخواہ'),
    net: X('net', 'خالص'),
    lastUpdated: X('Last updated', 'آخری اپ ڈیٹ'),

    askAdvance: X('Ask advance', 'پیشگی مانگیں'),
    advanceOpen: X('Advance request', 'پیشگی کی درخواست'),
    addExpense: X('Add expense', 'خرچہ درج کریں'),
    yourBook: X('Your pay book', 'آپ کی تنخواہ کی کتاب'),
    seeBook: X('See the whole book', 'پوری کتاب دیکھیں'),
    bookEmpty: X('Nothing is written in the book yet.', 'کتاب میں ابھی کچھ درج نہیں۔'),

    /* notice */
    deduction: X('Deduction', 'کٹوتی'),
    withdrawn: X('Withdrawn by your owner', 'مالک نے واپس لے لی'),
    inForce: X('Confirmed by your owner', 'مالک نے تصدیق کی'),
    rule: X('Rule', 'اصول'),
    evidence: X('Evidence', 'ثبوت'),
    explanation: X('In plain words', 'سادہ الفاظ میں'),
    delivered: X('Delivered', 'پہنچ گیا'),
    seen: X('Seen', 'دیکھ لیا'),
    noReply: X('This notice has no reply. If something is wrong, speak to your owner.', 'اس نوٹس کا جواب نہیں دیا جاتا۔ کچھ غلط ہو تو اپنے مالک سے بات کریں۔'),
    draftUr: X('Urdu text is a draft', 'اردو متن مسودہ ہے'),

    /* payment / statement pages */
    method: X('How', 'کیسے'),
    when: X('Date', 'تاریخ'),
    reference: X('Reference', 'حوالہ'),
    bank: X('Bank', 'بینک'), raast: X('Raast', 'راست'), wallet: X('Wallet', 'والٹ'), cash: X('Cash', 'نقد'),

    /* advance */
    availableNow: X('Available now', 'ابھی دستیاب'),
    ofPaySoFar: X('Of your pay so far', 'آپ کی اب تک کی تنخواہ میں سے'),
    howMuch: X('How much', 'کتنی'),
    ask: X('Ask', 'مانگیں'),
    chooseAmount: X('Choose an amount first.', 'پہلے رقم چنیں۔'),
    waitingOwner: X('Waiting for your owner', 'مالک کے جواب کا انتظار'),
    approved: X('Approved', 'منظور'),
    notApproved: X('Not approved', 'منظور نہیں'),
    advFailed: X('Approved, but the payment did not go through. Your owner will try again.', 'منظور ہوئی، مگر ادائیگی نہیں ہو سکی۔ آپ کے مالک دوبارہ کوشش کریں گے۔'),
    advNone: X('Nothing to ask for right now', 'ابھی مانگنے کو کچھ نہیں'),
    advNoneBody: X('What you can ask for grows as you earn.', 'جتنا آپ کماتے ہیں، مانگنے کی حد بڑھتی ہے۔'),
    advOff: X('Advances are not on', 'پیشگی چالو نہیں'),
    advOffBody: X('Your owner has not turned advances on.', 'آپ کے مالک نے پیشگی چالو نہیں کی۔'),
    advOpenBody: X('You have one request open. You can ask again after your owner answers.', 'آپ کی ایک درخواست کھلی ہے۔ مالک کے جواب کے بعد دوبارہ مانگ سکتے ہیں۔'),
    lastRequest: X('Last request', 'پچھلی درخواست'),
    sentAdvance: X('Request sent to your owner', 'درخواست مالک کو بھیج دی'),
    errOpen: X('You already have an open request.', 'آپ کی ایک درخواست پہلے سے کھلی ہے۔'),
    errNone: X('Nothing is available to ask for now.', 'ابھی مانگنے کو کچھ دستیاب نہیں۔'),

    /* expense */
    whatFor: X('What for', 'کس لیے'),
    parking: X('Parking', 'پارکنگ'), toll: X('Toll', 'ٹول'), other: X('Other', 'دیگر'),
    amount: X('Amount (Rs)', 'رقم (روپے)'),
    amountPh: X('For example 1200…', 'مثلاً 1200…'),
    receipt: X('Receipt', 'رسید'),
    takeReceipt: X('Take a photo of the receipt', 'رسید کی تصویر لیں'),
    receiptOk: X('Receipt photo attached', 'رسید کی تصویر لگ گئی'),
    retake: X('Take it again', 'دوبارہ لیں'),
    noCamera: X('The camera is not available here.', 'یہاں کیمرا دستیاب نہیں۔'),
    paidBy: X('Who paid', 'کس نے دیے'),
    pocket: X('Out of pocket', 'اپنی جیب سے'),
    float_: X('From the float', 'فلوٹ سے'),
    send: X('Send', 'بھیجیں'),
    chooseKind: X('Choose what it was for.', 'پہلے چنیں کہ کس لیے تھا۔'),
    enterAmount: X('Enter the amount.', 'رقم لکھیں۔'),
    sentBefore: X('Sent before', 'پہلے بھیجے'),
    addAnother: X('Add another expense', 'ایک اور خرچہ درج کریں'),
    receiptAttached: X('Receipt photo attached', 'رسید کی تصویر لگی ہے'),
    noReceipt: X('No receipt photo', 'رسید کی تصویر نہیں'),
    paidBack: X('Paid back in the next pay run.', 'اگلی تنخواہ میں واپس ملے گا۔'),
    countedFloat: X('Counted against the float.', 'فلوٹ میں شمار ہوا۔'),
    notPaidBack: X('Your owner did not approve this one. Nothing will be paid back.', 'آپ کے مالک نے اسے منظور نہیں کیا۔ کچھ واپس نہیں ملے گا۔'),

    /* book */
    sortNew: X('Newest first', 'نیا پہلے'),
    sortOld: X('Oldest first', 'پرانا پہلے'),
    cancelled: X('Cancelled', 'منسوخ'),
    reason: X('Reason', 'وجہ'),
    owedNow: X('Owed to you', 'آپ کا بنتا ہے')
  };

  /* ---------------------------------------------------------------- bridge helpers */
  function q(view, params) {
    try { return window.MD_FFI && window.MD_FFI.query ? (window.MD_FFI.query(view, params || {}) || null) : null; } catch (e) { return null; }
  }
  function send(cmd) {
    try {
      if (window.MD_FFI && window.MD_FFI.handle) return window.MD_FFI.handle(cmd) || { ok: false, error: 'empty', effects: [] };
    } catch (e) { /* fall through */ }
    return { ok: false, error: 'no_bridge', effects: [] };
  }
  /* true when the command went through (queued on the phone counts); says so to the driver otherwise */
  function feedback(env, errText) {
    if (!env || !env.ok) { MD.toast(errText || S.failed); return false; }
    if (env.queued) MD.toast(S.queued);
    return true;
  }

  /* ---------------------------------------------------------------- small builders */
  function ui() { return MD.ui; }
  function money(n) { return MD.fmt.money(n); }
  function isNum(n) { return typeof n === 'number' && !isNaN(n); }
  function amt(n, cls) { return h('bdi', { class: 'pay-amt' + (cls ? ' ' + cls : '') }, money(isNum(n) ? n : null)); }
  function eyebrow(t) { return h('div', { class: 'pay-eyebrow' }, t); }
  function note(t) { return h('p', { class: 'pay-note' }, t); }
  function mark(tone, label) { return ui().statusMark(tone, label); }
  function card(kids, cls) { return h('div', { class: 'md-card pay-card' + (cls ? ' ' + cls : '') }, kids); }
  function btn(label, onTap, kind, extra) {
    var o = { label: label, kind: kind || 'secondary', onTap: onTap, full: true };
    if (extra) { for (var k in extra) { if (Object.prototype.hasOwnProperty.call(extra, k)) o[k] = extra[k]; } }
    return ui().button(o);
  }
  function btnRow(kids) { return h('div', { class: 'pay-btns' }, kids); }
  function neutralBox(title, body) {
    return ui().emptyState({ title: title || S.notKnown, body: body || S.unknownBody });
  }
  function methodLabel(m) { return S[m] || { en: String(m == null ? '' : m), ur: String(m == null ? '' : m) }; }
  function joinDot(parts) {
    var out = h('span', null);
    var first = true;
    parts.forEach(function (p) {
      if (p == null || p === '') return;
      if (!first) out.appendChild(document.createTextNode(' · '));
      MD.append(out, p); first = false;
    });
    return out;
  }
  function chips(opts, value, onPick, label) {
    return h('div', { class: 'pay-chips', role: 'radiogroup', 'aria-label': label ? MD.t(label) : null }, opts.map(function (o) {
      return h('button', {
        type: 'button', class: 'pay-chip', role: 'radio', 'aria-checked': value === o.v ? 'true' : 'false', 'data-focus': 'chip-' + o.v,
        onclick: function () { onPick(o.v); }
      }, o.label);
    }));
  }
  function seg(opts, value, onPick, label) {
    return h('div', { class: 'pay-seg', role: 'radiogroup', 'aria-label': label ? MD.t(label) : null }, opts.map(function (o) {
      return h('button', {
        type: 'button', role: 'radio', lang: o.lang || null, 'aria-checked': value === o.v ? 'true' : 'false', 'data-focus': 'seg-' + o.v,
        onclick: function () { onPick(o.v); }
      }, o.label);
    }));
  }

  /* ---------------------------------------------------------------- styles (own prefix, tokens of the owner UI) */
  var CSS = [
    '.pay-page{display:flex;flex-direction:column;gap:var(--sp-4);padding:var(--sp-4);padding-bottom:var(--sp-6);color:var(--c-text);font-size:var(--fs-s);line-height:var(--lh-body)}',
    '.pay-card{display:flex;flex-direction:column;gap:var(--sp-3);min-width:0}',
    '.pay-eyebrow{font-size:var(--fs-xs);font-weight:var(--fw-strong);color:var(--c-text-muted)}',
    '.pay-note{margin:0;color:var(--c-text-muted);overflow-wrap:anywhere}',
    '.pay-text{margin:0;overflow-wrap:anywhere}',
    '.pay-amt{font-variant-numeric:tabular-nums;white-space:nowrap;unicode-bidi:isolate}',
    '.pay-big{font-size:var(--fs-num);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.pay-mid{font-size:var(--fs-l);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.pay-figs{display:grid;grid-template-columns:1fr 1fr;gap:var(--sp-3)}',
    '.pay-fig{display:flex;flex-direction:column;gap:var(--sp-1);min-width:0}',
    '.pay-fig__lbl{font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '.pay-btns{display:flex;gap:var(--sp-2);flex-wrap:wrap}',
    '.pay-btns>*{flex:1 1 0;min-width:140px}',
    '.pay-lines{display:flex;flex-direction:column}',
    '.pay-line{display:flex;justify-content:space-between;gap:var(--sp-3);padding:var(--sp-2) 0;border-top:1px solid var(--c-border);min-height:var(--tap-min);align-items:center}',
    '.pay-line__main{display:flex;flex-direction:column;min-width:0}',
    '.pay-line__sub{font-size:var(--fs-xs);color:var(--c-text-muted);overflow-wrap:anywhere}',
    '.pay-void{text-decoration:line-through}',
    '.pay-group{margin:0;font-size:var(--fs-xs);font-weight:var(--fw-strong);color:var(--c-text-muted)}',
    '.pay-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.pay-chip{min-height:var(--tap-min);padding:0 var(--sp-4);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font:inherit;cursor:pointer;touch-action:manipulation;transition:background-color var(--dur-fast),transform var(--dur-fast) var(--ease-out)}',
    '.pay-chip:hover{background:var(--c-surface-2)}',
    '.pay-chip:active{transform:scale(.97)}',
    '.pay-chip[aria-checked=true]{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary);font-weight:var(--fw-strong)}',
    '.pay-seg{display:flex;border:1px solid var(--c-border);border-radius:var(--radius-m);overflow:hidden}',
    '.pay-seg button{flex:1;min-height:var(--tap-min);border:0;background:var(--c-surface);color:var(--c-text);font:inherit;cursor:pointer;padding:0 var(--sp-2);touch-action:manipulation}',
    '.pay-seg button:hover{background:var(--c-surface-2)}',
    '.pay-seg button+button{border-inline-start:1px solid var(--c-border)}',
    '.pay-seg button[aria-checked=true]{background:var(--c-primary);color:var(--c-on-primary);font-weight:var(--fw-strong)}',
    '.pay-field{display:flex;flex-direction:column;gap:var(--sp-1)}',
    '.pay-field>label,.pay-lbl{font-size:var(--fs-s);font-weight:var(--fw-strong)}',
    '.pay-in{box-sizing:border-box;width:100%;min-height:var(--tap-min);padding:0 var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-m);background:var(--c-surface);color:var(--c-text);font:inherit;font-variant-numeric:tabular-nums}',
    '.pay-tile{display:flex;align-items:center;gap:var(--sp-3);width:100%;min-height:var(--tap-min);padding:var(--sp-3);border:2px dashed var(--c-border);border-radius:var(--radius-m);background:var(--c-surface);color:var(--c-text);font:inherit;text-align:start;cursor:pointer;touch-action:manipulation}',
    '.pay-tile:hover{background:var(--c-surface-2)}',
    '.pay-tile.is-done{border-style:solid;border-color:var(--c-ok)}',
    '.pay-chip:focus-visible,.pay-seg button:focus-visible,.pay-in:focus-visible,.pay-tile:focus-visible{outline:2px solid var(--c-focus);outline-offset:2px}',
    '.pay-reason{font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '@media (prefers-reduced-motion:reduce){.pay-chip{transition:none}.pay-chip:active{transform:none}}'
  ].join('\n');
  function injectCss() {
    try {
      if (document.getElementById && document.getElementById('pay-css')) return;
      var s = document.createElement('style');
      s.setAttribute('id', 'pay-css');
      s.textContent = CSS;
      (document.head || document.documentElement).appendChild(s);
    } catch (e) { /* no DOM to style */ }
  }

  /* ---------------------------------------------------------------- device acts (K-D3), photo only */
  var pendingActs = {};
  function act(a, done) {
    var N = window.MDNative;
    if (!N || typeof N.act !== 'function') { done(null); return; }
    if (!window.__payActHook) {
      var prev = window.MD_actDone;
      window.MD_actDone = function (id, res) {
        var cb = pendingActs[String(id)];
        if (cb) { delete pendingActs[String(id)]; var r = null; try { r = typeof res === 'string' ? JSON.parse(res) : res; } catch (e) { r = null; } cb(r); }
        else if (typeof prev === 'function') prev(id, res);
      };
      window.__payActHook = true;
    }
    var id;
    try { id = N.act(JSON.stringify(a)); } catch (e) { done(null); return; }
    pendingActs[String(id)] = done;
  }

  /* ---------------------------------------------------------------- page frame */
  function page(build) {
    return function (params) {
      injectCss();
      var root = h('div', { class: 'pay-page' });
      function draw() {
        var out;
        try { out = build(params || {}, draw); }
        catch (e) { if (window.console) console.error('pay page failed:', e); out = [neutralBox(S.notKnown, S.unknownBody)]; }
        var key = null;
        try { var a = document.activeElement; key = a && a.getAttribute ? a.getAttribute('data-focus') : null; } catch (e) { key = null; }
        root.textContent = '';
        MD.append(root, out);
        if (key) { try { var again = root.querySelector('[data-focus="' + key + '"]'); if (again && again.focus) again.focus({ preventScroll: true }); } catch (e) { /* keep going */ } }
      }
      draw();
      return root;
    };
  }
  function reg(id, title, build) {
    MD.registerPage(id, { tab: 'pay', title: title, render: page(build) });
  }

  /* ---------------------------------------------------------------- answer card (payment, statement, notice) */
  function paymentBody(p, redraw) {
    var kids = [eyebrow(S.payFromOwner), h('div', { class: 'pay-big' }, [amt(p.amount)]),
      note(joinDot([methodLabel(p.method), p.masked, p.date ? MD.fmt.dateShort(p.date) : null]))];
    var ans = p.answer || 'pending';
    if (ans === 'pending') {
      kids.push(btnRow([
        btn(S.received, function () { var e = send({ cmd: 'payment_answer', id: p.id, answer: 'received' }); if (feedback(e)) redraw(); }),
        btn(S.notReceived, function () { var e = send({ cmd: 'payment_answer', id: p.id, answer: 'notReceived' }); if (feedback(e)) redraw(); })
      ]));
    } else if (ans === 'received') {
      kids.push(h('div', { role: 'status' }, [mark('ok', S.youReceived)]));
    } else {
      kids.push(h('div', { role: 'status' }, [mark('record', S.youNotReceived)]));
      kids.push(note(S.notReceivedBody));
    }
    if (ans !== 'pending' && p.queued) kids.push(note(S.queued));
    return kids;
  }

  function statementBody(s, redraw) {
    var kids = [eyebrow(s.label || S.statementOf)];
    var rows = [[S.earned, s.earned], [S.deductions, isNum(s.deductions) ? -s.deductions : null], [S.paid, s.paid]];
    var list = h('div', { class: 'pay-lines' });
    rows.forEach(function (r) {
      list.appendChild(h('div', { class: 'pay-line' }, [h('span', null, r[0]), h('span', { class: 'md-strong' }, [amt(r[1])])]));
    });
    kids.push(list);
    var ans = s.answer || 'pending';
    if (ans === 'pending') {
      kids.push(btnRow([
        btn(S.confirmed, function () { var e = send({ cmd: 'statement_answer', id: s.id, answer: 'confirmed' }); if (feedback(e)) redraw(); }),
        btn(S.notConfirmed, function () { var e = send({ cmd: 'statement_answer', id: s.id, answer: 'notConfirmed' }); if (feedback(e)) redraw(); })
      ]));
    } else if (ans === 'confirmed') {
      kids.push(h('div', { role: 'status' }, [mark('ok', S.youConfirmed)]));
    } else {
      kids.push(h('div', { role: 'status' }, [mark('record', S.youNotConfirmed)]));
      kids.push(note(S.notReceivedBody));
    }
    if (ans !== 'pending' && s.queued) kids.push(note(S.queued));
    return kids;
  }

  function answerCard(a, redraw) {
    if (a == null) {
      return card([eyebrow(S.tPay), mark('neutral', S.notKnown), note(S.unknownBody)], 'pay-answer pay-answer--unknown');
    }
    if (a.kind === 'payment') return card(paymentBody(a, redraw), 'pay-answer pay-answer--payment');
    if (a.kind === 'statement') return card(statementBody(a, redraw), 'pay-answer pay-answer--statement');
    if (a.kind === 'notice') {
      return card([
        eyebrow(S.noticeLbl),
        h('div', { class: 'pay-mid' }, [MD.t(S.deductionOf), ' ', amt(a.amount)]),
        note(a.title),
        btn(S.readIt, function () { MD.go('pay-notice', { id: a.id }); }, 'primary')
      ], 'pay-answer pay-answer--notice');
    }
    return card([mark('ok', S.allCaught), note(S.allCaughtBody)], 'pay-answer pay-answer--none');
  }

  /* ---------------------------------------------------------------- book rows (pay page preview and pay-book) */
  function bookRow(r, noDate) {
    var title = r.voided ? h('s', { class: 'pay-void' }, r.label) : h('span', null, r.label);
    var sub = h('div', { class: 'pay-line__sub' }, [joinDot([noDate ? null : MD.fmt.dateShort(r.date), r.voided ? S.cancelled : null, r.note])]);
    var main = h('div', { class: 'pay-line__main' }, [h('div', null, [title]), sub]);
    if (r.voided && r.reason) main.appendChild(h('div', { class: 'pay-line__sub' }, [joinDot([MD.t(S.reason) + ': ' + MD.t(r.reason)])]));
    var val = h('span', { class: 'md-strong' }, [r.voided ? h('s', { class: 'pay-void' }, [amt(r.amount)]) : amt(r.amount)]);
    var row = h('div', { class: 'pay-line' }, [main, val]);
    if (r.noticeId) {
      row.setAttribute('role', 'button'); row.setAttribute('tabindex', '0');
      row.addEventListener('click', function () { MD.go('pay-notice', { id: r.noticeId }); });
      row.addEventListener('keydown', function (ev) { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); MD.go('pay-notice', { id: r.noticeId }); } });
    }
    return row;
  }

  /* ---------------------------------------------------------------- page: pay */
  var NEUTRAL_PAY = { neutral: true, lastSyncMin: null, period: null, answer: null, figures: null, lines: [], advance: { state: 'off', available: null }, book: [] };

  function figure(label, help, val) {
    return h('div', { class: 'pay-fig' }, [
      h('div', { class: 'pay-fig__lbl' }, label),
      h('div', { class: 'pay-mid' }, [amt(val)]),
      h('div', { class: 'pay-fig__lbl' }, isNum(val) ? help : S.notKnown)
    ]);
  }

  function buildPay(params, redraw) {
    var v = q('pay') || NEUTRAL_PAY;
    var f = v.figures || { earned: null, owed: null };
    var out = [];

    /* 1. the one answer due */
    out.push(answerCard(v.neutral ? null : v.answer, redraw));

    /* 2. earned and owed, shown apart, with the payslip lines */
    var figKids = [
      h('div', { class: 'pay-eyebrow' }, [joinDot([S.paySoFar, v.period ? v.period.label : null, v.period && f.owed != null ? S.net : null])]),
      h('div', { class: 'pay-figs' }, [figure(S.earned, S.earnedHelp, f.earned), figure(S.owed, S.owedHelp, f.owed)])
    ];
    var lines = v.lines || [];
    if (lines.length) {
      var list = h('div', { class: 'pay-lines' });
      lines.forEach(function (l) {
        list.appendChild(h('div', { class: 'pay-line' }, [
          h('div', { class: 'pay-line__main' }, [h('span', null, l.label), l.source ? h('span', { class: 'pay-line__sub' }, l.source) : null]),
          h('span', { class: 'md-strong' }, [amt(l.amount)])
        ]));
      });
      figKids.push(list);
    }
    out.push(card(figKids, 'pay-figures'));

    /* 3. the two things the driver can start */
    var adv = v.advance || { state: 'off' };
    var acts = [];
    if (adv.state !== 'off') {
      acts.push(btn(adv.state === 'open' ? S.advanceOpen : S.askAdvance, function () { MD.go('advance', {}); }));
    }
    acts.push(btn(S.addExpense, function () { MD.go('expense', {}); }));
    out.push(btnRow(acts));

    /* 4. the book */
    var book = v.book || [];
    var bookKids = [];
    if (book.length) book.forEach(function (r) { bookKids.push(bookRow(r)); });
    else bookKids.push(note(v.neutral ? S.notKnown : S.bookEmpty));
    bookKids.push(btn(S.seeBook, function () { MD.go('pay-book', {}); }, 'tertiary'));
    out.push(ui().section(S.yourBook, [h('div', { class: 'pay-lines' }, bookKids)]));
    return out;
  }

  /* ---------------------------------------------------------------- page: pay-notice */
  var noticeSent = {};
  function buildNotice(params, redraw, local) {
    var id = params && params.id;
    if (local.id !== id) { local.id = id; local.lang = null; }
    var v = id == null ? null : q('pay-notice', { id: id });
    if (!v) return [neutralBox(S.notKnown, S.unknownBody)];
    if (!v.seen && !noticeSent[v.id]) {
      noticeSent[v.id] = true;
      var env = send({ cmd: 'notice_seen', id: v.id });
      if (env && env.ok) v = q('pay-notice', { id: id }) || v;
    }
    var lang = local.lang || (MD.lang === 'ur' ? 'ur' : 'en');
    var pick = function (d) { return d == null ? '' : (typeof d === 'object' ? (d[lang] || d.en || '') : String(d)); };
    var withdrawn = v.state === 'withdrawn';
    var out = [];

    var head = [eyebrow(S.deduction),
      h('div', { class: 'pay-big' }, [withdrawn ? h('s', { class: 'pay-void' }, [amt(isNum(v.amount) ? -v.amount : null)]) : amt(isNum(v.amount) ? -v.amount : null)]),
      h('div', { class: 'md-strong' }, v.title),
      h('div', { role: 'status' }, [withdrawn ? mark('ok', S.withdrawn) : mark('record', S.inForce)])];
    if (withdrawn && v.withdrawnNote) head.push(note(v.withdrawnNote));
    out.push(card(head, 'pay-notice-head'));

    /* the explanation, in the language the driver picks here (the app language stays as it is) */
    var explainKids = [
      seg([{ v: 'en', label: 'English', lang: 'en' }, { v: 'ur', label: 'اردو', lang: 'ur' }], lang, function (l) { local.lang = l; redraw(); }, S.explanation),
      h('p', { class: 'pay-text', lang: lang, dir: lang === 'ur' ? 'rtl' : 'ltr' }, pick(v.explain))
    ];
    if (lang === 'ur') explainKids.push(note(S.draftUr));
    if (v.rule) explainKids.push(h('p', { class: 'pay-text', lang: lang, dir: lang === 'ur' ? 'rtl' : 'ltr' }, [h('strong', null, pick(S.rule) + ': '), pick(v.rule)]));
    out.push(card(explainKids, 'pay-notice-explain'));

    /* evidence: the times as they were recorded */
    var ev = v.evidence || [];
    if (ev.length) {
      out.push(ui().section(S.evidence, [h('div', { class: 'md-vstack' }, ev.map(function (e) {
        return ui().timelineRow({ time: e.time, title: e.label, state: 'past' });
      }))]));
    }

    /* delivery: delivered, then seen. No reply field. */
    out.push(card([
      h('div', { role: 'status' }, [v.seen || v.delivery === 'seen' ? mark('ok', S.seen) : mark('neutral', S.delivered)]),
      note(S.noReply)
    ], 'pay-notice-foot'));
    return out;
  }

  /* ---------------------------------------------------------------- page: payment, statement */
  function idFromPay(params, kind) {
    if (params && params.id != null) return params.id;
    var p = q('pay');
    return p && p.answer && p.answer.kind === kind ? p.answer.id : null;
  }
  function buildPayment(params, redraw) {
    var id = idFromPay(params, 'payment');
    var v = id == null ? null : q('payment', { id: id });
    if (!v) return [neutralBox(S.notKnown, S.unknownBody)];
    var out = [card(paymentBody(v, redraw), 'pay-answer pay-answer--payment')];
    if (v.ref) out.push(note(joinDot([MD.t(S.reference) + ': ' + v.ref])));
    return out;
  }
  function buildStatement(params, redraw) {
    var id = idFromPay(params, 'statement');
    var v = id == null ? null : q('statement', { id: id });
    if (!v) return [neutralBox(S.notKnown, S.unknownBody)];
    return [card(statementBody(v, redraw), 'pay-answer pay-answer--statement')];
  }

  /* ---------------------------------------------------------------- page: advance */
  function requestCard(r, takenFrom) {
    var kids = [eyebrow(S.advanceOpen), h('div', { class: 'pay-big' }, [amt(r.amount)])];
    var st = r.state;
    if (st === 'pending') kids.push(h('div', { role: 'status' }, [mark('neutral', S.waitingOwner)]));
    else if (st === 'failed') { kids.push(h('div', { role: 'status' }, [mark('daily', S.approved)])); kids.push(note(S.advFailed)); }
    else if (st === 'disbursed') kids.push(h('div', { role: 'status' }, [mark('ok', S.approved)]));
    else kids.push(h('div', { role: 'status' }, [mark('record', S.notApproved)]));
    if (st !== 'rejected' && (r.takenFrom || takenFrom)) kids.push(note(r.takenFrom || takenFrom));
    if (r.queued) kids.push(note(S.queued));
    return card(kids, 'pay-request');
  }

  function buildAdvance(params, redraw, local) {
    var v = q('advance');
    if (!v) return [neutralBox(S.notKnown, S.unknownBody)];
    var out = [];
    var state = v.state;
    if (state === 'open' && v.request) {
      out.push(requestCard(v.request, v.takenFrom));
      out.push(note(S.advOpenBody));
      return out;
    }
    if (state === 'off') return [ui().emptyState({ title: S.advOff, body: S.advOffBody })];
    if (state === 'none') {
      out.push(ui().emptyState({ title: S.advNone, body: S.advNoneBody }));
      if (v.request) out.push(requestCard(v.request, v.takenFrom));
      return out;
    }
    /* can ask: chips of amounts within what is available, never a free amount */
    var avail = isNum(v.available) ? v.available : 0;
    var opts = (v.options || []).filter(function (a) { return isNum(a) && a > 0 && a <= avail; });
    if (!opts.length) return [ui().emptyState({ title: S.advNone, body: S.advNoneBody })];
    if (local.amount != null && opts.indexOf(local.amount) < 0) local.amount = null;
    out.push(card([
      eyebrow(S.availableNow), h('div', { class: 'pay-big' }, [amt(avail)]), note(S.ofPaySoFar)
    ], 'pay-available'));
    var pick = h('div', { class: 'pay-field' }, [
      h('div', { class: 'pay-lbl' }, S.howMuch),
      chips(opts.map(function (a) { return { v: a, label: money(a) }; }), local.amount, function (a) { local.amount = a; redraw(); }, S.howMuch)
    ]);
    var askBtn = btn(S.ask, function () {
      var env = send({ cmd: 'advance_request', amount: local.amount });
      var err = env && env.error === 'open_request' ? S.errOpen : (env && env.error === 'nothing_available' ? S.errNone : null);
      if (feedback(env, err)) { local.amount = null; MD.toast(S.sentAdvance); }
      redraw();
    }, 'primary', local.amount == null ? { disabled: true, reason: S.chooseAmount } : null);
    out.push(card([pick, askBtn], 'pay-ask'));
    if (v.request) out.push(ui().section(S.lastRequest, [requestCard(v.request, v.takenFrom)]));
    return out;
  }

  /* ---------------------------------------------------------------- page: expense */
  var KIND_ORDER = ['parking', 'toll', 'other'];
  function kindLabel(id, kinds) {
    for (var i = 0; i < (kinds || []).length; i++) { if (kinds[i].id === id) return kinds[i].label; }
    return S[id] || id;
  }
  function expenseStatus(r) {
    var kids = [];
    if (r.state === 'waiting') kids.push(mark('neutral', S.waitingOwner));
    else if (r.state === 'approved') kids.push(mark('ok', S.approved));
    else kids.push(mark('record', S.notApproved));
    return h('div', { role: 'status' }, kids);
  }
  function expenseCard(r, kinds, big) {
    var kids = [eyebrow(S.tExpense), big ? h('div', { class: 'pay-big' }, [amt(r.amount)]) : h('div', { class: 'pay-mid' }, [amt(r.amount)]),
      note(joinDot([kindLabel(r.kind, kinds), r.receipt ? S.receiptAttached : S.noReceipt, r.source === 'float' ? S.float_ : S.pocket])),
      expenseStatus(r)];
    if (r.state === 'approved') kids.push(note(r.source === 'float' ? S.countedFloat : S.paidBack));
    if (r.state === 'notApproved') kids.push(note(S.notPaidBack));
    if (r.queued) kids.push(note(S.queued));
    return card(kids, 'pay-expense pay-expense--' + r.state);
  }

  function buildExpense(params, redraw, local) {
    var v = q('expense') || { kinds: [], sources: ['pocket', 'float'], requests: [] };
    var kinds = (v.kinds && v.kinds.length) ? v.kinds : KIND_ORDER.map(function (k) { return { id: k, label: S[k] }; });
    var requests = v.requests || [];
    var out = [];

    /* just sent: show it and its status instead of the form (the status updates when the owner answers) */
    if (local.justSent) {
      var sent = null;
      requests.forEach(function (r) { if (r.id === local.justSent) sent = r; });
      if (sent) {
        out.push(expenseCard(sent, kinds, true));
        out.push(btn(S.addAnother, function () { local.justSent = null; redraw(); }, 'primary'));
        return out;
      }
      local.justSent = null;
    }

    var kindChips = h('div', { class: 'pay-field' }, [
      h('div', { class: 'pay-lbl' }, S.whatFor),
      chips(kinds.map(function (k) { return { v: k.id, label: k.label }; }), local.kind, function (k) { local.kind = k; redraw(); }, S.whatFor)
    ]);

    var input = h('input', {
      type: 'text', id: 'pay-amount', name: 'expense-amount', class: 'pay-in', inputmode: 'numeric', pattern: '[0-9]*',
      autocomplete: 'off', spellcheck: 'false', 'data-focus': 'amount', placeholder: MD.t(S.amountPh), value: local.digits || ''
    });
    var preview = h('div', { class: 'pay-reason', 'aria-live': 'polite' });
    var sendWrap = h('div', null);
    function amountNow() { var n = parseInt(local.digits || '', 10); return isNaN(n) ? null : n; }
    function paintSend() {
      var n = amountNow();
      preview.textContent = '';
      if (n != null) preview.appendChild(amt(n));
      sendWrap.textContent = '';
      var why = local.kind == null ? S.chooseKind : (n == null || n <= 0 ? S.enterAmount : null);
      sendWrap.appendChild(btn(S.send, function () {
        var env = send({ cmd: 'expense_record', kind: local.kind, amount: amountNow(), source: local.source, receipt: !!local.receipt });
        if (feedback(env)) {
          local.kind = null; local.digits = ''; local.receipt = false;
          local.justSent = env.id || null;
        }
        redraw();
      }, 'primary', why ? { disabled: true, reason: why } : null));
    }
    input.addEventListener('input', function () {
      var digits = String(input.value || '').replace(/[^0-9]/g, '').slice(0, 7);
      local.digits = digits;
      if (input.value !== digits) input.value = digits;
      paintSend();
    });
    var amountField = h('div', { class: 'pay-field' }, [h('label', { for: 'pay-amount' }, S.amount), input, preview]);

    var tile = h('button', {
      type: 'button', class: 'pay-tile' + (local.receipt ? ' is-done' : ''),
      onclick: function () {
        act({ act: 'photo', kind: 'receipt', guide: 'receipt' }, function (res) {
          if (res && res.ok !== false) { local.receipt = true; redraw(); } else { MD.toast(S.noCamera); }
        });
      }
    }, [local.receipt ? MD.icon('tick') : null, h('span', null, local.receipt ? MD.t(S.receiptOk) + ' · ' + MD.t(S.retake) : S.takeReceipt)]);
    var receiptField = h('div', { class: 'pay-field' }, [h('div', { class: 'pay-lbl' }, S.receipt), tile]);

    var srcField = h('div', { class: 'pay-field' }, [
      h('div', { class: 'pay-lbl' }, S.paidBy),
      seg([{ v: 'pocket', label: S.pocket }, { v: 'float', label: S.float_ }], local.source, function (s) { local.source = s; redraw(); }, S.paidBy)
    ]);

    paintSend();
    out.push(card([kindChips, amountField, receiptField, srcField, sendWrap], 'pay-form'));

    if (requests.length) {
      out.push(ui().section(S.sentBefore, [h('div', { class: 'md-vstack' }, requests.map(function (r) { return expenseCard(r, kinds, false); }))]));
    }
    return out;
  }

  /* ---------------------------------------------------------------- page: pay-book */
  function buildBook(params, redraw, local) {
    var v = q('pay-book');
    if (!v) return [neutralBox(S.notKnown, S.unknownBody)];
    var rows = (v.rows || []).slice();
    if (local.order === 'old') rows.reverse();
    var out = [card([eyebrow(S.owedNow), h('div', { class: 'pay-big' }, [amt(v.owed)]), isNum(v.owed) ? null : mark('neutral', S.notKnown)], 'pay-book-head')];
    out.push(seg([{ v: 'new', label: S.sortNew }, { v: 'old', label: S.sortOld }], local.order || 'new', function (o) { local.order = o; redraw(); }, S.tBook));
    if (!rows.length) { out.push(note(S.bookEmpty)); return out; }
    var groups = [];
    rows.forEach(function (r) {
      var g = groups.length ? groups[groups.length - 1] : null;
      if (!g || g.date !== r.date) { g = { date: r.date, rows: [] }; groups.push(g); }
      g.rows.push(r);
    });
    groups.forEach(function (g) {
      out.push(ui().section(MD.fmt.dateShort(g.date), [h('div', { class: 'pay-lines' }, g.rows.map(function (r) { return bookRow(r, true); }))]));
    });
    return out;
  }

  /* ---------------------------------------------------------------- registration */
  function withLocal(fn, init) {
    var local = init();
    return function (params, redraw) { return fn(params, redraw, local); };
  }
  reg('pay', S.tPay, buildPay);
  reg('pay-notice', S.tNotice, withLocal(buildNotice, function () { return { id: null, lang: null }; }));
  reg('payment', S.tPayment, buildPayment);
  reg('statement', S.tStatement, buildStatement);
  reg('advance', S.tAdvance, withLocal(buildAdvance, function () { return { amount: null }; }));
  reg('expense', S.tExpense, withLocal(buildExpense, function () { return { kind: null, digits: '', source: 'pocket', receipt: false, justSent: null }; }));
  reg('pay-book', S.tBook, withLocal(buildBook, function () { return { order: 'new' }; }));
})();

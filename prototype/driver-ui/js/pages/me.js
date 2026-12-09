/* My Driver driver-UI prototype: Me tab pages.
   Pages: me, goal, progress, rewards, leave, driving, records, details.
   Piece md-x-dui-me. Classic script, no modules. Strings are {en, ur} pairs (Urdu is a DRAFT).
   Builds against the contracts of docs/design/DRIVER-UI.md sections 3 B 18, 4 rows 24-29 and 5 only:
   MD.registerPage, synchronous MD_FFI.query(viewId, params) and MD_FFI.handle(command) (K-D1, K-D2),
   the device acts of K-D3 (share_file, call_owner, whatsapp_owner) through one helper, callAct below.
   Texts follow docs/design/DEMO-VIDEO-FLOW.md (driver screens 11, 20-24). No league. No score for the driver
   on the driving page. Null renders neutral, never 0. */
(function () {
  'use strict';

  var MD = window.MD;
  if (!MD || !MD.registerPage) return;
  var h = MD.h;

  /* ---------------------------------------------------------------- strings */
  var S = {
    me: { en: 'Me', ur: 'میں' },
    goalFromOwner: { en: 'A goal from your owner', ur: 'آپ کے مالک کی طرف سے ہدف' },
    goalT: { en: 'Goal', ur: 'ہدف' },
    myProgress: { en: 'My progress', ur: 'میری پیش رفت' },
    rewards: { en: 'Rewards', ur: 'انعامات' },
    myRewards: { en: 'My rewards', ur: 'میرے انعامات' },
    leave: { en: 'Leave', ur: 'چھٹی' },
    myDriving: { en: 'My driving', ur: 'میری ڈرائیونگ' },
    myRecords: { en: 'My records', ur: 'میرا ریکارڈ' },
    myDetails: { en: 'My details', ur: 'میری تفصیلات' },
    accept: { en: 'Accept', ur: 'قبول کریں' },
    notNow: { en: 'Not now', ur: 'ابھی نہیں' },
    rulesDetails: { en: 'Rules and details', ur: 'اصول اور تفصیل' },
    goalAccepted: { en: 'Goal accepted', ur: 'ہدف قبول ہو گیا' },
    goalLater: { en: 'Okay. You can still accept it here.', ur: 'ٹھیک ہے۔ آپ اسے یہاں بعد میں بھی قبول کر سکتے ہیں۔' },
    snoozedLine: { en: 'You said not now. Tap to answer.', ur: 'آپ نے ابھی نہیں کہا۔ جواب کے لیے دبائیں۔' },
    noGoalT: { en: 'No goal this period', ur: 'اس مدت میں کوئی ہدف نہیں' },
    noGoalB: { en: 'Your owner has not offered a goal. Nothing is needed from you.', ur: 'آپ کے مالک نے ہدف نہیں دیا۔ آپ کو کچھ کرنے کی ضرورت نہیں۔' },
    goalNotNowNote: { en: 'Your owner sees that you have not accepted yet. You can change your mind here any time.', ur: 'آپ کے مالک کو نظر آتا ہے کہ آپ نے ابھی قبول نہیں کیا۔ آپ یہاں کسی وقت بھی فیصلہ بدل سکتے ہیں۔' },
    goalIsAccepted: { en: 'Goal accepted', ur: 'ہدف قبول ہو گیا' },
    paidAfter: { en: 'Paid after the week closes and the review window.', ur: 'ہفتہ اور ریویو مدت ختم ہونے کے بعد ادا ہوتا ہے۔' },
    thisWeek: { en: 'This week', ur: 'اس ہفتے' },
    notKnown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    notKnownBody: { en: 'Nothing is wrong. This fills in when the phone has synced.', ur: 'کوئی خرابی نہیں۔ فون کے سنک ہونے پر یہ بھر جائے گا۔' },
    tryAgain: { en: 'Try again', ur: 'دوبارہ کوشش کریں' },
    failed: { en: 'Couldn’t send that. Try again.', ur: 'یہ نہیں بھیجا جا سکا۔ دوبارہ کوشش کریں۔' },
    savedQueued: { en: 'Saved · sends when online', ur: 'محفوظ · نیٹ ملنے پر بھیجا جائے گا' },
    baselineNone: { en: 'Your baseline is not known yet', ur: 'آپ کا بنیادی معیار ابھی معلوم نہیں' },
    provisional: { en: 'provisional', ur: 'عارضی' },
    provisionalHelp: { en: 'It firms up as more weeks are recorded.', ur: 'مزید ہفتے ریکارڈ ہونے پر یہ پکا ہو جاتا ہے۔' },
    goalReached: { en: 'Goal reached', ur: 'ہدف پورا ہو گیا' },
    reviewWait: { en: 'Waiting for the review window', ur: 'ریویو مدت کا انتظار' },
    seeRewards: { en: 'My rewards', ur: 'میرے انعامات' },
    noRewards: { en: 'No rewards yet', ur: 'ابھی کوئی انعام نہیں' },
    noRewardsBody: { en: 'Rewards from goals and thank-yous from your owner appear here.', ur: 'ہدف کے انعامات اور مالک کے شکریے یہاں نظر آئیں گے۔' },
    readRules: { en: 'Read the rules', ur: 'اصول پڑھیں' },
    rulesT: { en: 'Reward rules', ur: 'انعام کے اصول' },
    close: { en: 'Close', ur: 'بند کریں' },
    askDays: { en: 'Ask for days off', ur: 'چھٹی کے دن مانگیں' },
    whichDays: { en: 'Which days', ur: 'کون سے دن' },
    kindQ: { en: 'Kind', ur: 'قسم' },
    casual: { en: 'Casual', ur: 'اتفاقی' },
    sick: { en: 'Sick', ur: 'بیماری' },
    send: { en: 'Send', ur: 'بھیجیں' },
    pickDay: { en: 'Pick at least one day first.', ur: 'پہلے کم از کم ایک دن چنیں۔' },
    restDay: { en: 'rest day', ur: 'آرام کا دن' },
    waitingOwner: { en: 'Waiting for your owner', ur: 'آپ کے مالک کا انتظار' },
    approved: { en: 'Approved', ur: 'منظور' },
    notApproved: { en: 'Not approved', ur: 'منظور نہیں' },
    leaveApprovedNote: { en: 'Approved leave does not break your streak.', ur: 'منظور شدہ چھٹی آپ کا سلسلہ نہیں توڑتی۔' },
    leaveDeclinedNote: { en: 'You can ask for other days, or call your owner.', ur: 'آپ دوسرے دن مانگ سکتے ہیں یا مالک کو فون کر سکتے ہیں۔' },
    leaveWaitNote: { en: 'One request at a time. You will see the answer here.', ur: 'ایک وقت میں ایک درخواست۔ جواب یہاں نظر آئے گا۔' },
    leaveSent: { en: 'Leave request sent', ur: 'چھٹی کی درخواست بھیج دی گئی' },
    thisWeekOwn: { en: 'This week · your own figures', ur: 'اس ہفتے · آپ کے اپنے اعداد' },
    drivingNote: { en: 'Each figure is beside your own average of the last 4 weeks.', ur: 'ہر عدد کے ساتھ آپ کی پچھلے 4 ہفتوں کی اپنی اوسط ہے۔' },
    yourAvg: { en: 'Your 4-week average', ur: 'آپ کی 4 ہفتوں کی اوسط' },
    withinAvg: { en: 'Within your average', ur: 'آپ کی اوسط کے اندر' },
    aboveAvg: { en: 'Above your average', ur: 'آپ کی اوسط سے اوپر' },
    belowAvg: { en: 'Below your average', ur: 'آپ کی اوسط سے نیچے' },
    earlier: { en: 'Earlier', ur: 'پچھلا دن' },
    later: { en: 'Later', ur: 'اگلا دن' },
    nothingThatDay: { en: 'Nothing recorded on this day', ur: 'اس دن کچھ ریکارڈ نہیں ہوا' },
    nothingThatDayB: { en: 'Rest days and days before you joined stay empty.', ur: 'آرام کے دن اور شمولیت سے پہلے کے دن خالی رہتے ہیں۔' },
    exportT: { en: 'Export', ur: 'برآمد' },
    exportHelp: { en: 'Your own records, to keep or to share. Opens your phone’s share sheet.', ur: 'آپ کا اپنا ریکارڈ، رکھنے یا بھیجنے کے لیے۔ فون کی شیئر شیٹ کھلتی ہے۔' },
    exportJson: { en: 'Export JSON', ur: 'JSON برآمد کریں' },
    exportCsv: { en: 'Export CSV', ur: 'CSV برآمد کریں' },
    exportSummary: { en: 'Export summary', ur: 'خلاصہ برآمد کریں' },
    exportReady: { en: 'File ready to share', ur: 'فائل بھیجنے کے لیے تیار ہے' },
    exportSaved: { en: 'Saved on this phone. Sharing did not open.', ur: 'اس فون پر محفوظ ہے۔ شیئرنگ نہیں کھل سکی۔' },
    // details
    myProfile: { en: 'My profile', ur: 'میری پروفائل' },
    profNotSent: { en: 'Not sent yet', ur: 'ابھی بھیجی نہیں' },
    profWaiting: { en: 'Waiting for your owner', ur: 'آپ کے مالک کا انتظار' },
    profDeclined: { en: 'Your owner asked you to send it again', ur: 'آپ کے مالک نے دوبارہ بھیجنے کو کہا ہے' },
    sendAgain: { en: 'Tap to send it again', ur: 'دوبارہ بھیجنے کے لیے دبائیں' },
    payoutT: { en: 'Where my pay goes', ur: 'میری تنخواہ کہاں جاتی ہے' },
    payoutNone: { en: 'Not set · tap to set', ur: 'طے نہیں · طے کرنے کے لیے دبائیں' },
    bank: { en: 'Bank', ur: 'بینک' },
    raast: { en: 'Raast', ur: 'راست' },
    wallet: { en: 'Wallet', ur: 'والٹ' },
    cash: { en: 'Cash', ur: 'نقد' },
    accountQ: { en: 'Account or wallet number', ur: 'اکاؤنٹ یا والٹ نمبر' },
    accountBad: { en: 'Enter the full number, at least 6 characters.', ur: 'پورا نمبر لکھیں، کم از کم 6 حروف۔' },
    save: { en: 'Save', ur: 'محفوظ کریں' },
    cancel: { en: 'Cancel', ur: 'منسوخ' },
    payoutConfirmT: { en: 'Change where your pay goes?', ur: 'تنخواہ کی جگہ بدلیں؟' },
    payoutConfirmB: { en: 'Your next pay will go here. Your owner is told about the change.', ur: 'آپ کی اگلی تنخواہ یہاں جائے گی۔ آپ کے مالک کو تبدیلی کی خبر ہوگی۔' },
    payoutSaved: { en: 'Pay details saved', ur: 'تنخواہ کی تفصیل محفوظ ہو گئی' },
    language: { en: 'Language', ur: 'زبان' },
    consents: { en: 'Your consent', ur: 'آپ کی رضامندی' },
    consentOn: { en: 'On', ur: 'آن' },
    consentOff: { en: 'Off', ur: 'بند' },
    consentNotGiven: { en: 'Not given yet', ur: 'ابھی نہیں دی' },
    consentWithdrawing: { en: 'Withdrawn · takes effect at the next duty end', ur: 'واپس لی گئی · اگلی ڈیوٹی کے اختتام پر نافذ ہوگی' },
    withdraw: { en: 'Withdraw', ur: 'واپس لیں' },
    withdrawT: { en: 'Withdraw this consent?', ur: 'یہ رضامندی واپس لیں؟' },
    withdrawTakes: { en: 'It takes effect at the next duty end.', ur: 'یہ اگلی ڈیوٹی کے اختتام پر نافذ ہوگی۔' },
    withdrawLoc: { en: 'Without location you cannot start duty.', ur: 'لوکیشن کے بغیر آپ ڈیوٹی شروع نہیں کر سکتے۔' },
    withdrawn: { en: 'Withdrawn. It takes effect at the next duty end.', ur: 'واپس لی گئی۔ یہ اگلی ڈیوٹی کے اختتام پر نافذ ہوگی۔' },
    phoneOwner: { en: 'Phone and owner', ur: 'فون اور مالک' },
    newPhone: { en: 'I have a new phone', ur: 'میرے پاس نیا فون ہے' },
    newPhoneSub: { en: 'Ask your owner for a new code', ur: 'اپنے مالک سے نیا کوڈ مانگیں' },
    newPhoneT: { en: 'Moving to a new phone', ur: 'نئے فون پر منتقلی' },
    newPhone1: { en: 'Ask your owner for a new code.', ur: 'اپنے مالک سے نیا کوڈ مانگیں۔' },
    newPhone2: { en: 'Install My Driver on the new phone and tap “I am a driver”.', ur: 'نئے فون پر My Driver انسٹال کریں اور “میں ڈرائیور ہوں” دبائیں۔' },
    newPhone3: { en: 'Type the code. Your owner accepts the new phone.', ur: 'کوڈ لکھیں۔ آپ کا مالک نیا فون قبول کرے گا۔' },
    newPhone4: { en: 'Your old phone stops when they accept.', ur: 'قبول ہوتے ہی آپ کا پرانا فون رک جائے گا۔' },
    gotIt: { en: 'Got it', ur: 'سمجھ گیا' },
    callOwner: { en: 'Call my owner', ur: 'مالک کو فون کریں' },
    whatsappOwner: { en: 'WhatsApp my owner', ur: 'مالک کو واٹس ایپ کریں' },
    noPhone: { en: 'Your owner has not added a phone number.', ur: 'آپ کے مالک نے فون نمبر نہیں دیا۔' },
    noWhatsapp: { en: 'Your owner has not added WhatsApp.', ur: 'آپ کے مالک نے واٹس ایپ نہیں دیا۔' },
    actFailed: { en: 'Couldn’t open that. Try again.', ur: 'یہ نہیں کھل سکا۔ دوبارہ کوشش کریں۔' }
  };

  function L(en, ur) { return MD.lang === 'ur' ? ur : en; }
  function tx(x) { return MD.t(x); }
  function ui() { return MD.ui; }
  function fmt() { return MD.fmt; }

  /* ---------------------------------------------------------------- css (prefix me-) */
  var CSS = [
    '.me-page{display:flex;flex-direction:column;gap:var(--sp-3);color:var(--c-text)}',
    '.me-muted{color:var(--c-text-muted);font-size:var(--fs-s)}',
    '.me-xs{color:var(--c-text-muted);font-size:var(--fs-xs)}',
    '.me-strong{font-weight:var(--fw-strong)}',
    '.me-big{font-size:var(--fs-num);font-weight:var(--fw-strong);line-height:var(--lh-tight);font-variant-numeric:tabular-nums}',
    '.me-lead{font-size:var(--fs-m);font-weight:var(--fw-strong)}',
    '.me-stack{display:flex;flex-direction:column;gap:var(--sp-2)}',
    '.me-btnrow{display:flex;gap:var(--sp-2);flex-wrap:wrap;margin-block-start:var(--sp-2)}',
    '.me-btnrow>*{flex:1 1 0;min-width:120px}',
    '.me-note{padding:var(--sp-3);border-radius:var(--radius-s);background:var(--c-surface-2);font-size:var(--fs-s)}',
    '.me-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.me-chip{touch-action:manipulation;min-height:var(--tap-min);padding:0 var(--sp-3);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font-family:inherit;font-size:var(--fs-s);cursor:pointer}',
    '.me-chip[aria-pressed=true]{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary);font-weight:var(--fw-strong)}',
    '.me-chip:disabled{opacity:.55;cursor:default}',
    '.me-chip:hover:not(:disabled){border-color:var(--c-primary)}',
    '.me-chip:focus-visible,.me-input:focus-visible{outline:3px solid var(--c-focus);outline-offset:2px}',
    '.me-label{display:flex;flex-direction:column;gap:var(--sp-1);font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.me-input{min-height:var(--tap-min);padding:0 var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-s);background:var(--c-bg);color:var(--c-text);font-family:inherit;font-size:var(--fs-m);width:100%;box-sizing:border-box}',
    '.me-error{color:var(--c-urgent);font-size:var(--fs-s)}',
    '.me-ring{--p:0;width:120px;height:120px;border-radius:50%;display:flex;align-items:center;justify-content:center;flex:0 0 auto;background:conic-gradient(var(--c-primary) calc(var(--p) * 1%),var(--c-border) 0)}',
    '.me-ring--neutral{background:none;border:3px dashed var(--c-neutral)}',
    '.me-ring__in{width:96px;height:96px;border-radius:50%;background:var(--c-surface);display:flex;flex-direction:column;align-items:center;justify-content:center}',
    '.me-ring__num{font-size:var(--fs-xl);font-weight:var(--fw-strong);line-height:var(--lh-tight);font-variant-numeric:tabular-nums}',
    '.me-ring__cap{font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '.me-hero{display:flex;align-items:center;gap:var(--sp-4)}',
    '.me-hero__txt{display:flex;flex-direction:column;gap:var(--sp-1);min-width:0}',
    '.me-bar{height:8px;border-radius:4px;background:var(--c-border);overflow:hidden}',
    '.me-bar__fill{height:100%;background:var(--c-primary)}',
    '.me-nav{display:flex;align-items:center;gap:var(--sp-2)}',
    '.me-nav__mid{flex:1 1 auto;text-align:center;font-weight:var(--fw-strong)}',
    '.me-nav .md-btn{flex:0 0 auto}',
    '.me-nav__sp{flex:0 0 96px}',
    '.me-tl{background:var(--c-surface);border-radius:var(--radius-m);box-shadow:var(--shadow-1);padding:var(--sp-3) var(--sp-4)}',
    '@media (prefers-reduced-motion:reduce){.me-bar__fill{transition:none}}'
  ].join('\n');
  function injectCss() {
    try {
      if (document.querySelector('style[data-piece="me"]')) return;
      var s = document.createElement('style');
      s.setAttribute('data-piece', 'me');
      s.textContent = CSS;
      document.head.appendChild(s);
    } catch (e) { /* styles are optional for the logic */ }
  }
  injectCss();

  /* ---------------------------------------------------------------- data helpers */
  function data(ctx) { return (ctx && ctx.data) || window.MD_FFI; }
  function view(ctx, id, params) {
    try {
      var v = data(ctx).query(id, params || {});
      return v && typeof v === 'object' ? v : null;
    } catch (e) { return null; }
  }
  /* one command; resolves to the envelope, or null when it failed (a toast says so) */
  function send(ctx, cmd) {
    var r;
    try { r = data(ctx).handle(cmd); } catch (e) { r = { ok: false, error: String(e && e.message) }; }
    return Promise.resolve(r).then(function (res) {
      if (!res || res.ok === false) { MD.toast(S.failed); return null; }
      return res;
    }, function () { MD.toast(S.failed); return null; });
  }
  function okToast(res, text) { MD.toast(res && res.queued ? S.savedQueued : text); }

  /* K-D3 device acts: the shell's entry if it has one, else the bridge's, else MDNative with MD_actDone */
  var waiters = {};
  var hooked = false;
  function hookActDone() {
    if (hooked) return;
    hooked = true;
    var prev = window.MD_actDone;
    window.MD_actDone = function (id, json) {
      var w = waiters[id];
      if (w) {
        delete waiters[id];
        var r;
        try { r = typeof json === 'string' ? JSON.parse(json) : json; } catch (e) { r = { ok: false }; }
        w(r || { ok: false });
        return;
      }
      if (typeof prev === 'function') prev(id, json);
    };
  }
  function callAct(a) {
    try {
      if (typeof MD.act === 'function') return Promise.resolve(MD.act(a));
      var F = window.MD_FFI;
      if (F && typeof F.act === 'function') return Promise.resolve(F.act(a));
      var N = window.MDNative;
      if (N && typeof N.act === 'function') {
        return new Promise(function (resolve) {
          hookActDone();
          var id = N.act(JSON.stringify(a));
          waiters[id] = resolve;
        });
      }
    } catch (e) { /* fall through */ }
    return Promise.resolve({ ok: false, error: 'no_act' });
  }
  function actOk(r) { return !!r && r.ok !== false; }

  /* ---------------------------------------------------------------- small builders */
  function bdi(x) { return h('bdi', null, x); }
  function strong(x) { return h('span', { class: 'me-strong' }, x); }
  function muted(x) { return h('div', { class: 'me-muted' }, x); }
  function xs(x) { return h('div', { class: 'me-xs' }, x); }
  function note(x) { return h('div', { class: 'me-note' }, x); }
  function entry(el, name) { el.setAttribute('data-me-entry', name); return el; }
  function eq(btn) { btn.classList.add('me-eq'); return btn; }
  function neutralPage(retry) {
    return ui().emptyState({ title: S.notKnown, body: S.notKnownBody, action: retry ? { label: S.tryAgain, onTap: retry } : null });
  }
  function num(n) { return n == null ? '–' : String(n); }
  function plural(n, en1, enN, ur) { return n === 1 ? n + ' ' + en1 : n + ' ' + (MD.lang === 'ur' ? ur : enN); }
  function bar(done, total, label) {
    var pct = total > 0 && done != null ? Math.max(0, Math.min(100, Math.round(done / total * 100))) : 0;
    var w = h('div', { class: 'me-bar', role: 'progressbar', 'aria-valuemin': '0', 'aria-valuemax': String(total || 0), 'aria-valuenow': String(done == null ? 0 : done), 'aria-label': label || '' });
    var f = h('div', { class: 'me-bar__fill' });
    f.setAttribute('style', 'width:' + pct + '%');
    w.appendChild(f);
    return w;
  }
  function deltaText(d) {
    if (d == null) return '–';
    if (d > 0) return '+' + d;
    if (d < 0) return '−' + Math.abs(d);
    return '0';
  }
  function kindLabel(k) { return k === 'sick' ? S.sick : S.casual; }
  /* "Fri 3 – Sat 4 Jan" for a run in one month, else the days joined */
  function rangeText(days) {
    if (!days || !days.length) return '–';
    var f = fmt();
    var list = days.slice().sort();
    if (list.length === 1) return f.dateShort(list[0]);
    var run = true, i;
    for (i = 1; i < list.length; i++) {
      var a = new Date(list[i - 1] + 'T00:00:00Z'), b = new Date(list[i] + 'T00:00:00Z');
      if (Math.round((b - a) / 86400000) !== 1) { run = false; break; }
    }
    var first = f.dateShort(list[0]), last = f.dateShort(list[list.length - 1]);
    if (run && list[0].slice(0, 7) === list[list.length - 1].slice(0, 7)) {
      var parts = first.split(' ');
      parts.pop();
      return parts.join(' ') + ' – ' + last;
    }
    return list.map(function (d) { return f.dateShort(d); }).join(', ');
  }
  function leaveStatusMark(status) {
    if (status === 'approved') return ui().statusMark('ok', S.approved);
    if (status === 'notApproved') return ui().statusMark('daily', S.notApproved);
    return ui().statusMark('neutral', S.waitingOwner);
  }

  /* ================================================================ me */
  function answerGoal(ctx, g, answer, done) {
    return send(ctx, { cmd: 'goal_answer', id: g.id, answer: answer }).then(function (res) {
      if (!res) return;
      okToast(res, answer === 'accept' ? S.goalAccepted : S.goalLater);
      done();
    });
  }
  function goalTarget(g) {
    return L('Target ' + num(g.daysTarget) + ' of ' + num(g.daysScheduled) + ' scheduled days',
      'ہدف: ' + num(g.daysScheduled) + ' مقررہ دنوں میں سے ' + num(g.daysTarget));
  }
  function rewardLine(g) { return L('Reward if reached ', 'ہدف پورا ہونے پر انعام ') + fmt().money(g.reward); }

  function goalButtons(ctx, g, done) {
    return h('div', { class: 'me-btnrow' }, [
      eq(ui().button({ label: S.accept, kind: 'primary', onTap: function () { return answerGoal(ctx, g, 'accept', done); } })),
      eq(ui().button({ label: S.notNow, kind: 'secondary', onTap: function () { return answerGoal(ctx, g, 'not_now', done); } }))
    ]);
  }
  function baselineLine(p) {
    if (!p || !p.baseline || p.baseline.value == null) return S.baselineNone;
    return L('Your baseline ' + p.baseline.value + (p.baseline.state === 'provisional' ? ' · provisional' : ''),
      'آپ کا بنیادی معیار ' + p.baseline.value + (p.baseline.state === 'provisional' ? ' · عارضی' : ''));
  }
  function goalEntry(ctx, v, repaint) {
    var g = v.goal, p = v.progress;
    if (g && g.state === 'offered') {
      var body = [
        strong(tx(g.title)),
        muted(goalTarget(g)),
        muted(rewardLine(g)),
        goalButtons(ctx, g, repaint),
        ui().button({ label: S.rulesDetails, kind: 'tertiary', onTap: function () { MD.go('goal', {}); } })
      ];
      return entry(ui().card({ title: S.goalFromOwner, body: body }), 'goal');
    }
    if (g && g.state === 'snoozed') {
      return entry(ui().card({ title: S.goalFromOwner, body: [strong(tx(g.title)), muted(S.snoozedLine)], onTap: function () { MD.go('goal', {}); } }), 'goal');
    }
    var body2;
    if (!p) {
      body2 = [muted(S.notKnown)];
    } else {
      body2 = [
        h('div', null, [h('span', { class: 'me-muted' }, tx(S.thisWeek) + ' '), strong(bdi(num(p.score)))]),
        muted(baselineLine(p) + ' · ' + L('Against your baseline ', 'بنیادی معیار کے مقابلے میں ') + deltaText(p.delta))
      ];
      if (p.goalTarget != null) {
        body2.push(bar(p.goalDone, p.goalTarget, tx(S.goalT)));
        body2.push(xs(p.goalState === 'reached' ? tx(S.goalReached) : L(num(p.goalDone) + ' of ' + num(p.goalTarget) + ' days', num(p.goalDone) + ' از ' + num(p.goalTarget) + ' دن')));
      }
    }
    return entry(ui().card({ title: S.myProgress, body: body2, onTap: function () { MD.go('progress', {}); } }), 'goal');
  }
  function rewardsEntry(v) {
    var r = v.rewards, line;
    if (!r) line = tx(S.notKnown);
    else if (!r.count) line = tx(S.noRewards);
    else {
      var bits = [];
      if (r.payableN > 0) bits.push(fmt().money(r.payableSum) + ' ' + L('payable', 'قابل ادائیگی'));
      if (r.pendingN > 0) bits.push(r.pendingN + ' ' + L('pending', 'زیر التوا'));
      line = bits.length ? bits.join(' · ') : plural(r.count, 'reward', 'rewards', 'انعامات');
    }
    return entry(ui().card({ title: S.rewards, body: [muted(line)], onTap: function () { MD.go('rewards', {}); } }), 'rewards');
  }
  function leaveEntry(v) {
    var l = v.leave || {}, line;
    if (l.open) line = rangeText(l.open.days) + ' · ' + tx(S.waitingOwner);
    else if (l.last) line = rangeText(l.last.days) + ' · ' + tx(l.last.status === 'approved' ? S.approved : S.notApproved);
    else line = tx(S.askDays);
    return entry(ui().card({ title: S.leave, body: [muted(line)], onTap: function () { MD.go('leave', {}); } }), 'leave');
  }
  function moreEntry(v) {
    var f = fmt(), d = v.details || {}, drvSub, recSub, detSub, detMark = null;
    if (!v.driving) drvSub = tx(S.notKnown);
    else if (v.driving.offCount > 0) drvSub = plural(v.driving.offCount, 'figure is off your average', 'figures are off your average', 'اعداد آپ کی اوسط سے ہٹے ہیں');
    else drvSub = L('All figures within your average', 'تمام اعداد آپ کی اوسط کے اندر ہیں');
    recSub = v.records ? L('Today · ' + plural(v.records.todayN, 'entry', 'entries', 'اندراجات'), 'آج · ' + v.records.todayN + ' اندراجات') : tx(S.notKnown);
    if (d.licenceState === 'valid') detSub = L('Licence valid until ', 'لائسنس کی میعاد ') + f.date(d.expiry);
    else if (d.licenceState === 'expiring') { detSub = L('Licence expires in ' + plural(d.daysLeft, 'day', 'days', 'دن'), 'لائسنس ' + d.daysLeft + ' دن میں ختم ہو رہا ہے'); detMark = { tone: 'daily', label: '' }; }
    else if (d.licenceState === 'expired') { detSub = L('Licence expired', 'لائسنس ختم ہو چکا'); detMark = { tone: 'urgent', label: '' }; }
    else detSub = L('Profile, pay details, language, consent', 'پروفائل، تنخواہ کی تفصیل، زبان، رضامندی');
    var rows = ui().rows([
      ui().listRow({ title: S.myDriving, sub: drvSub, onTap: function () { MD.go('driving', {}); } }),
      ui().listRow({ title: S.myRecords, sub: recSub, onTap: function () { MD.go('records', {}); } }),
      ui().listRow({ title: S.myDetails, sub: detSub, mark: detMark, onTap: function () { MD.go('details', {}); } })
    ]);
    return entry(rows, 'more');
  }
  function renderMe(params, ctx) {
    var root = h('div', { class: 'me-page' });
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'me');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      root.appendChild(goalEntry(ctx, v, paint));
      root.appendChild(rewardsEntry(v));
      root.appendChild(leaveEntry(v));
      root.appendChild(moreEntry(v));
    }
    paint();
    return root;
  }

  /* ================================================================ goal */
  function showRules(rules) {
    var box = h('div', { class: 'me-stack' }, (rules || []).map(function (r) { return h('p', null, tx(r)); }));
    return MD.notice({ title: S.rulesT, body: box, confirmLabel: S.close });
  }
  function renderGoal(params, ctx) {
    var root = h('div', { class: 'me-page' });
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'goal');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      var g = v.goal;
      if (!g) {
        root.appendChild(ui().emptyState({ title: S.noGoalT, body: S.noGoalB }));
        return;
      }
      if (g.state === 'accepted') {
        root.appendChild(ui().card({ title: S.goalIsAccepted, tone: 'ok', body: [strong(tx(g.title)), muted(goalTarget(g)), muted(rewardLine(g))] }));
        root.appendChild(ui().button({ label: S.myProgress, kind: 'primary', full: true, onTap: function () { MD.go('progress', {}); } }));
        return;
      }
      var body = [strong(tx(g.title)), muted(goalTarget(g)), muted(rewardLine(g)), xs(S.paidAfter), goalButtons(ctx, g, paint)];
      root.appendChild(ui().card({ title: S.goalFromOwner, body: body }));
      if (g.state === 'snoozed') root.appendChild(note(S.goalNotNowNote));
      root.appendChild(ui().button({ label: S.readRules, kind: 'secondary', full: true, onTap: function () { return showRules(v.rules); } }));
    }
    paint();
    return root;
  }

  /* ================================================================ progress */
  function ring(score) {
    var known = score != null;
    var el = h('div', { class: 'me-ring' + (known ? '' : ' me-ring--neutral'), role: 'img', 'aria-label': tx(S.thisWeek) + ' ' + (known ? score : tx(S.notKnown)) });
    el.setAttribute('style', '--p:' + (known ? Math.max(0, Math.min(100, score)) : 0));
    el.appendChild(h('div', { class: 'me-ring__in' }, [
      h('div', { class: 'me-ring__num' }, bdi(num(score))),
      h('div', { class: 'me-ring__cap' }, S.thisWeek)
    ]));
    return el;
  }
  function renderProgress(params, ctx) {
    var root = h('div', { class: 'me-page' });
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'progress');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      var b = v.baseline;
      var lines = [strong(baselineLine(v)), null, null];
      if (b && b.value != null) lines[1] = muted(L('Against your baseline ', 'بنیادی معیار کے مقابلے میں ') + deltaText(v.delta));
      if (b && b.state === 'provisional') lines[2] = xs(S.provisionalHelp);
      root.appendChild(ui().card({ body: [h('div', { class: 'me-hero' }, [ring(v.score), h('div', { class: 'me-hero__txt' }, lines)])] }));
      var g = v.goal;
      if (g) {
        var gb = [muted(rewardLine(g)), bar(g.daysDone, g.daysTarget, tx(g.title)),
          xs(L(num(g.daysDone) + ' of ' + num(g.daysTarget) + ' days · target ' + num(g.daysTarget) + ' of ' + num(g.daysScheduled) + ' scheduled',
            num(g.daysDone) + ' از ' + num(g.daysTarget) + ' دن · ہدف ' + num(g.daysScheduled) + ' میں سے ' + num(g.daysTarget)))];
        if (g.state === 'reached') {
          gb.push(ui().statusMark('ok', S.goalReached));
          gb.push(muted(tx(S.reviewWait) + ' · ' + fmt().money(g.reward) + ' · ' + L('Pending', 'زیر التوا')));
          gb.push(ui().button({ label: S.seeRewards, kind: 'secondary', full: true, onTap: function () { MD.go('rewards', {}); } }));
        }
        root.appendChild(ui().card({ title: g.title, body: gb }));
      } else if (v.offered) {
        root.appendChild(ui().card({ title: S.goalFromOwner, body: [muted(S.snoozedLine)], onTap: function () { MD.go('goal', {}); } }));
      }
      var st = v.streak, sl;
      if (!st) sl = tx(S.notKnown);
      else {
        sl = L(plural(st.days, 'day', 'days', 'دن') + ' in a row', 'لگاتار ' + st.days + ' دن');
        if (st.freezeLeft != null) sl += ' · ' + L(plural(st.freezeLeft, 'freeze day', 'freeze days', 'فریز دن') + ' left this month', 'اس مہینے ' + st.freezeLeft + ' فریز دن باقی');
      }
      root.appendChild(ui().card({ body: [strong(sl)] }));
    }
    paint();
    return root;
  }

  /* ================================================================ rewards */
  var REWARD_ORDER = ['payable', 'pending', 'paid', 'cancelled'];
  var REWARD_WORD = {
    payable: { en: 'Payable', ur: 'قابل ادائیگی' },
    pending: { en: 'Pending', ur: 'زیر التوا' },
    paid: { en: 'Paid', ur: 'ادا شدہ' },
    cancelled: { en: 'Cancelled', ur: 'منسوخ' }
  };
  var REWARD_TONE = { payable: 'record', pending: 'neutral', paid: 'ok', cancelled: 'neutral' };
  function rewardSub(it) {
    if (it.state === 'pending') return tx(S.reviewWait);
    if (it.state === 'payable') return L('Review window closed · Paid in the pay run', 'ریویو مدت ختم · تنخواہ کی ادائیگی میں ملے گا');
    if (it.state === 'paid') return it.kind === 'thanks' ? L('From your owner', 'آپ کے مالک کی طرف سے') : L('Approved · Paid in the pay run', 'منظور · تنخواہ کی ادائیگی میں ادا');
    return it.reason ? tx(it.reason) : '';
  }
  function renderRewards(params, ctx) {
    var root = h('div', { class: 'me-page' });
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'rewards');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      var items = v.items || [];
      if (!items.length) root.appendChild(ui().emptyState({ title: S.noRewards, body: S.noRewardsBody }));
      REWARD_ORDER.forEach(function (st) {
        var list = items.filter(function (i) { return i.state === st; });
        if (!list.length) return;
        var sum = list.reduce(function (s, i) { return s + (i.amount || 0); }, 0);
        var title = tx(REWARD_WORD[st]) + ' · ' + list.length + (st === 'cancelled' ? '' : ' · ' + fmt().money(sum));
        var sec = ui().section(title, [ui().rows(list.map(function (it) {
          var row = ui().listRow({ title: it.title, sub: rewardSub(it), value: fmt().money(it.amount), mark: { tone: REWARD_TONE[it.state], label: REWARD_WORD[it.state] } });
          row.setAttribute('data-reward-state', st);
          return row;
        }))]);
        sec.setAttribute('data-reward-group', st);
        root.appendChild(sec);
      });
      root.appendChild(ui().button({ label: S.readRules, kind: 'secondary', full: true, onTap: function () { return showRules(v.rules); } }));
    }
    paint();
    return root;
  }

  /* ================================================================ leave */
  function renderLeave(params, ctx) {
    var root = h('div', { class: 'me-page' });
    var st = { days: {}, kind: 'casual' };
    function statusCard(req) {
      var body = [muted(kindLabel(req.kind)), leaveStatusMark(req.status)];
      if (req.status === 'approved') body.push(note(S.leaveApprovedNote));
      if (req.status === 'notApproved') body.push(note(S.leaveDeclinedNote));
      if (req.status === 'waiting') body.push(xs(S.leaveWaitNote));
      if (req.queued) body.push(xs(S.savedQueued));
      var c = ui().card({ title: L('Leave · ' + rangeText(req.days), 'چھٹی · ' + rangeText(req.days)), body: body });
      c.setAttribute('data-leave-status', req.status);
      return c;
    }
    function chip(label, pressed, onTap, disabled) {
      var b = h('button', { type: 'button', class: 'me-chip', 'aria-pressed': pressed ? 'true' : 'false', disabled: disabled ? true : null }, label);
      if (!disabled) b.addEventListener('click', onTap);
      return b;
    }
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'leave');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      var reqs = v.requests || [];
      var open = null, last = null;
      reqs.forEach(function (r) { if (r.status === 'waiting') { if (!open) open = r; } else if (!last) last = r; });
      if (open) { root.appendChild(statusCard(open)); return; }
      if (last) root.appendChild(statusCard(last));
      var days = (v.days || []).map(function (d) {
        var label = fmt().dateShort(d.date) + (d.rest ? ' · ' + tx(S.restDay) : '');
        return chip(label, !!st.days[d.date], function () { if (st.days[d.date]) delete st.days[d.date]; else st.days[d.date] = true; paint(); }, d.rest);
      });
      root.appendChild(ui().section(S.whichDays, [h('div', { class: 'me-chips' }, days)]));
      var kinds = (v.kinds || ['casual', 'sick']).map(function (k) {
        return chip(tx(kindLabel(k)), st.kind === k, function () { st.kind = k; paint(); }, false);
      });
      root.appendChild(ui().section(S.kindQ, [h('div', { class: 'me-chips' }, kinds)]));
      var picked = Object.keys(st.days).filter(function (d) { return st.days[d]; }).sort();
      root.appendChild(ui().button({
        label: S.send, kind: 'primary', full: true, disabled: !picked.length, reason: S.pickDay,
        onTap: function () {
          return send(ctx, { cmd: 'leave_request', days: picked, kind: st.kind }).then(function (res) {
            if (!res) return;
            st.days = {};
            okToast(res, S.leaveSent);
            paint();
          });
        }
      }));
    }
    paint();
    return root;
  }

  /* ================================================================ driving */
  function figure(x) {
    if (x == null) return '–';
    if (typeof x === 'object') return tx(x);
    return String(x);
  }
  function renderDriving(params, ctx) {
    var root = h('div', { class: 'me-page' });
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'driving');
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      root.appendChild(h('div', { class: 'me-lead' }, S.thisWeekOwn));
      var rows = (v.metrics || []).map(function (m) {
        var unit = m.unit ? ' ' + m.unit : '';
        var avg = m.avg4w == null ? '–' : (m.avgText != null ? m.avgText : figure(m.avg4w) + unit);
        var val = m.value == null ? '–' : (m.valueText != null ? m.valueText : figure(m.value) + unit);
        var mk;
        if (m.off === 'within') mk = { tone: 'ok', label: S.withinAvg };
        else if (m.off === 'above' || m.off === 'below') mk = { tone: m.higherIsWorse && m.off === 'above' ? 'daily' : 'record', label: m.off === 'above' ? S.aboveAvg : S.belowAvg };
        else mk = { tone: 'neutral', label: S.notKnown };
        var row = ui().listRow({
          title: m.label, sub: tx(S.yourAvg) + ' ' + avg, value: val, mark: mk
        });
        row.setAttribute('data-metric', m.key);
        return row;
      });
      root.appendChild(ui().rows(rows));
      root.appendChild(muted(S.drivingNote));
      if (v.neutral) root.appendChild(note(S.notKnownBody));
    }
    paint();
    return root;
  }

  /* ================================================================ records */
  var MARK_TONE = { ok: 'ok', warn: 'daily', urgent: 'urgent', info: 'record', neutral: 'neutral' };
  function renderRecords(params, ctx) {
    var root = h('div', { class: 'me-page' });
    var cur = params && params.date ? params.date : null;
    function doExport(v, format) {
      return send(ctx, { cmd: 'export', format: format, from: v.range && v.range.from, to: v.range && v.range.to }).then(function (res) {
        if (!res) return;
        var path = res.path || res.id;
        return callAct({ act: 'share_file', path: path }).then(function (r) {
          MD.toast(actOk(r) ? S.exportReady : S.exportSaved);
        });
      });
    }
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'records', cur ? { date: cur } : {});
      if (!v) { root.appendChild(neutralPage(paint)); return; }
      var prev = v.prev ? ui().button({ label: S.earlier, kind: 'secondary', onTap: function () { cur = v.prev; paint(); } }) : h('span', { class: 'me-nav__sp' });
      var next = v.next ? ui().button({ label: S.later, kind: 'secondary', onTap: function () { cur = v.next; paint(); } }) : h('span', { class: 'me-nav__sp' });
      root.appendChild(h('div', { class: 'me-nav' }, [prev, h('div', { class: 'me-nav__mid' }, bdi(fmt().dateShort(v.date))), next]));
      var ev = v.events || [];
      if (!ev.length) {
        root.appendChild(ui().emptyState({ title: S.nothingThatDay, body: S.nothingThatDayB }));
      } else {
        root.appendChild(h('div', { class: 'me-tl', 'data-records': 'list' }, ev.map(function (e) {
          return ui().timelineRow({
            time: fmt().time(e.time), title: e.title, sub: e.sub || null, mark: MARK_TONE[e.mark] || 'neutral',
            onTap: e.go ? function () { MD.go(e.go[0], e.go[1] || {}); } : null
          });
        })));
      }
      root.appendChild(ui().section(S.exportT, [
        muted(S.exportHelp),
        ui().button({ label: S.exportJson, kind: 'secondary', full: true, onTap: function () { return doExport(v, 'json'); } }),
        ui().button({ label: S.exportCsv, kind: 'secondary', full: true, onTap: function () { return doExport(v, 'csv'); } }),
        ui().button({ label: S.exportSummary, kind: 'secondary', full: true, onTap: function () { return doExport(v, 'summary'); } })
      ]));
    }
    paint();
    return root;
  }

  /* ================================================================ details */
  var METHODS = ['bank', 'raast', 'wallet', 'cash'];
  function profileSub(p) {
    var sub, tone = null;
    if (!p) return { sub: tx(S.notKnown), mark: null };
    if (p.state === 'notSent') sub = tx(S.profNotSent);
    else if (p.state === 'waiting') sub = tx(S.profWaiting);
    else if (p.state === 'declined') { sub = tx(S.profDeclined); tone = 'daily'; }
    else {
      var l = p.licence;
      if (!l) sub = tx(S.notKnown);
      else if (l.state === 'expired') { sub = L('Licence expired', 'لائسنس ختم ہو چکا'); tone = 'urgent'; }
      else if (l.state === 'expiring') { sub = L('Licence expires in ' + plural(l.daysLeft, 'day', 'days', 'دن'), 'لائسنس ' + l.daysLeft + ' دن میں ختم ہو رہا ہے'); tone = 'daily'; }
      else sub = L('Licence valid until ', 'لائسنس کی میعاد ') + fmt().date(l.expiry);
    }
    return { sub: sub + ' · ' + tx(S.sendAgain), mark: tone ? { tone: tone, label: '' } : null };
  }
  function consentLine(c) {
    if (c.state === 'on') return tx(S.consentOn);
    if (c.state === 'withdrawing') return tx(S.consentWithdrawing);
    if (c.state === 'off') return tx(S.consentOff);
    return tx(S.consentNotGiven);
  }
  function renderDetails(params, ctx) {
    var root = h('div', { class: 'me-page' });
    var st = { open: false, method: 'bank', account: '', error: '' };
    function withdraw(c) {
      var body = tx(c.purpose) + '. ' + tx(S.withdrawTakes) + (c.id === 'location' ? ' ' + tx(S.withdrawLoc) : '');
      return MD.confirm({ title: S.withdrawT, body: body, confirmLabel: S.withdraw, cancelLabel: S.cancel, destructive: false }).then(function (ok) {
        if (!ok) return;
        return send(ctx, { cmd: 'consent_withdraw', purpose: c.id }).then(function (res) {
          if (!res) return;
          okToast(res, S.withdrawn);
          paint();
        });
      });
    }
    function savePayout() {
      var acct = String(st.account || '').replace(/\s+/g, '');
      if (st.method !== 'cash' && acct.length < 6) { st.error = tx(S.accountBad); paint(); return null; }
      st.error = '';
      return MD.confirm({ title: S.payoutConfirmT, body: S.payoutConfirmB, confirmLabel: S.save, cancelLabel: S.cancel, money: true }).then(function (ok) {
        if (!ok) return;
        return send(ctx, { cmd: 'payout_set', method: st.method, account: st.method === 'cash' ? null : acct }).then(function (res) {
          if (!res) return;
          st.open = false; st.account = '';
          okToast(res, S.payoutSaved);
          paint();
        });
      });
    }
    function payoutEditor() {
      var box = h('div', { class: 'me-stack', 'data-details': 'payout-editor' });
      box.appendChild(h('div', { class: 'me-chips' }, METHODS.map(function (m) {
        var b = h('button', { type: 'button', class: 'me-chip', 'aria-pressed': st.method === m ? 'true' : 'false' }, S[m]);
        b.addEventListener('click', function () { st.method = m; st.error = ''; paint(); });
        return b;
      })));
      if (st.method !== 'cash') {
        var input = h('input', { class: 'me-input', name: 'account', type: 'text', inputmode: 'text', autocomplete: 'off', spellcheck: 'false', placeholder: '0300 1234567…', 'aria-invalid': st.error ? 'true' : 'false' });
        input.value = st.account;
        input.addEventListener('input', function () { st.account = input.value; });
        box.appendChild(h('label', { class: 'me-label' }, [tx(S.accountQ), input]));
        if (st.error) box.appendChild(h('div', { class: 'me-error', role: 'alert' }, st.error));
      }
      box.appendChild(h('div', { class: 'me-btnrow' }, [
        eq(ui().button({ label: S.save, kind: 'primary', onTap: savePayout })),
        eq(ui().button({ label: S.cancel, kind: 'secondary', onTap: function () { st.open = false; st.error = ''; paint(); } }))
      ]));
      return box;
    }
    function newPhone() {
      var body = h('ol', { class: 'me-stack' }, [S.newPhone1, S.newPhone2, S.newPhone3, S.newPhone4].map(function (s) { return h('li', null, tx(s)); }));
      return MD.notice({ title: S.newPhoneT, body: body, confirmLabel: S.gotIt });
    }
    function contact(act) {
      return function () {
        return callAct({ act: act }).then(function (r) { if (!actOk(r)) MD.toast(S.actFailed); });
      };
    }
    function paint() {
      root.textContent = '';
      var v = view(ctx, 'details');
      if (!v) { root.appendChild(neutralPage(paint)); return; }

      // 1. profile and pay
      var ps = profileSub(v.profile);
      var pay = v.payout;
      var paySub = !pay ? tx(S.payoutNone) : (pay.method === 'cash' ? tx(S.cash) : tx(S[pay.method]) + (pay.masked ? ' · ' + pay.masked : ''));
      var a = [
        ui().listRow({ title: S.myProfile, sub: ps.sub, mark: ps.mark, onTap: function () { MD.go('profile', { resubmit: true }); } }),
        ui().listRow({ title: S.payoutT, sub: paySub, onTap: function () { st.open = !st.open; if (pay && pay.method && !st.account) st.method = pay.method; paint(); } })
      ];
      var blockA = [ui().rows(a)];
      if (st.open) blockA.push(payoutEditor());
      root.appendChild(entry(h('div', { class: 'me-stack' }, blockA), 'profile-pay'));

      // 2. language
      var langs = [['en', 'English'], ['ur', 'اردو']].map(function (l) {
        var b = h('button', { type: 'button', class: 'me-chip', lang: l[0], 'aria-pressed': MD.lang === l[0] ? 'true' : 'false' }, l[1]);
        b.addEventListener('click', function () { if (MD.lang !== l[0] && MD.setLang) MD.setLang(l[0]); });
        return b;
      });
      root.appendChild(entry(ui().section(S.language, [h('div', { class: 'me-chips' }, langs)]), 'language'));

      // 3. consents
      var cards = (v.consents || []).map(function (c) {
        var body = [muted(consentLine(c))];
        if (c.state === 'on') body.push(ui().button({ label: S.withdraw, kind: 'secondary', onTap: function () { return withdraw(c); } }));
        var card = ui().card({ title: c.purpose, body: body });
        card.setAttribute('data-consent', c.id);
        card.setAttribute('data-consent-state', c.state);
        return card;
      });
      root.appendChild(entry(ui().section(S.consents, cards), 'consents'));

      // 4. phone and owner
      var o = v.owner || {};
      var callBtn = ui().button({ label: S.callOwner, kind: 'secondary', full: true, disabled: o.hasPhone === false, reason: S.noPhone, onTap: contact('call_owner') });
      var waBtn = ui().button({ label: S.whatsappOwner, kind: 'secondary', full: true, disabled: o.hasWhatsapp === false, reason: S.noWhatsapp, onTap: contact('whatsapp_owner') });
      var phoneRow = ui().listRow({ title: S.newPhone, sub: v.phone ? tx(S.newPhoneSub) + ' · ' + v.phone.name : S.newPhoneSub, onTap: newPhone });
      root.appendChild(entry(ui().section(S.phoneOwner, [ui().rows([phoneRow]), callBtn, waBtn]), 'phone-owner'));
    }
    paint();
    return root;
  }

  /* ---------------------------------------------------------------- registration */
  MD.registerPage('me', { tab: 'me', title: S.me, render: renderMe });
  MD.registerPage('goal', { tab: 'me', title: S.goalT, render: renderGoal });
  MD.registerPage('progress', { tab: 'me', title: S.myProgress, render: renderProgress });
  MD.registerPage('rewards', { tab: 'me', title: S.myRewards, render: renderRewards });
  MD.registerPage('leave', { tab: 'me', title: S.leave, render: renderLeave });
  MD.registerPage('driving', { tab: 'me', title: S.myDriving, render: renderDriving });
  MD.registerPage('records', { tab: 'me', title: S.myRecords, render: renderRecords });
  MD.registerPage('details', { tab: 'me', title: S.myDetails, render: renderDetails });
})();

/* My Driver owner prototype: home piece (P45-home).
 * Pages: home, inbox, flag, evidence, decision, find, errand.
 * Built against UI-PLAN B4.3 / B5.1 contracts only. Classic script, globals, no modules.
 * Urdu strings are a draft. */
(function () {
  'use strict';

  /* ---------- strings ({en, ur}) ---------- */
  var S = {
    homeTitle: { en: 'Home', ur: 'ہوم' },
    inboxTitle: { en: 'Needs you', ur: 'آپ کے لیے' },
    flagTitle: { en: 'Flag', ur: 'نشاندہی' },
    evidenceTitle: { en: 'Evidence', ur: 'ثبوت' },
    decisionTitle: { en: 'Decision', ur: 'فیصلہ' },
    findTitle: { en: 'Find my driver', ur: 'ڈرائیور کو ڈھونڈیں' },
    errandTitle: { en: 'Errand', ur: 'کام' },
    today: { en: 'Today', ur: 'آج' },
    needsYou: { en: 'Needs you', ur: 'آپ کے لیے' },
    driver: { en: 'Driver', ur: 'ڈرائیور' },
    money: { en: 'Money', ur: 'رقم' },
    emergency: { en: 'Emergency', ur: 'ہنگامی صورتحال' },
    nothingWaiting: { en: 'Nothing is waiting for you. Enjoy the day.', ur: 'کوئی کام باقی نہیں۔ آپ کا دن اچھا گزرے۔' },
    urgent: { en: 'Urgent', ur: 'فوری' },
    daily: { en: 'Daily', ur: 'روزانہ' },
    record: { en: 'Record', ur: 'ریکارڈ' },
    open: { en: 'Open', ur: 'کھولیں' },
    call: { en: 'Call', ur: 'کال' },
    whatsapp: { en: 'WhatsApp', ur: 'واٹس ایپ' },
    find: { en: 'Find', ur: 'ڈھونڈیں' },
    sendErrand: { en: 'Send errand', ur: 'کام بھیجیں' },
    calling: { en: 'Calling the driver (simulated)', ur: 'ڈرائیور کو کال (نقلی)' },
    openingWa: { en: 'Opening WhatsApp (simulated)', ur: 'واٹس ایپ کھل رہا ہے (نقلی)' },
    setupProgress: { en: 'steps done', ur: 'مراحل مکمل' },
    of: { en: 'of', ur: 'میں سے' },
    seeAllSteps: { en: 'See all steps', ur: 'تمام مراحل دیکھیں' },
    setupFirst: { en: "Let's set up your account", ur: 'آئیں اکاؤنٹ تیار کریں' },
    setupFirstBody: { en: 'It takes a few minutes. One step at a time.', ur: 'چند منٹ لگیں گے۔ ایک وقت میں ایک قدم۔' },
    start: { en: 'Start', ur: 'شروع کریں' },
    allDoneSetup: { en: 'Setup is complete.', ur: 'سیٹ اپ مکمل ہے۔' },
    waitingPayments: { en: 'waiting payments', ur: 'ادائیگیاں منتظر' },
    noWaitingPayments: { en: 'No payments waiting.', ur: 'کوئی ادائیگی منتظر نہیں۔' },
    nextStep: { en: 'Next step', ur: 'اگلا قدم' },
    lastSynced: { en: 'Last synced', ur: 'آخری ہم آہنگی' },
    minAgo: { en: 'min ago', ur: 'منٹ پہلے' },
    unknownState: { en: 'Status not known yet', ur: 'حالت ابھی معلوم نہیں' },
    // today states
    st_off: { en: 'Off duty', ur: 'ڈیوٹی ختم' },
    st_rest: { en: 'Rest day', ur: 'چھٹی کا دن' },
    st_moving: { en: 'On duty, moving', ur: 'ڈیوٹی پر، چل رہا ہے' },
    st_stopped: { en: 'On duty, stopped', ur: 'ڈیوٹی پر، رکا ہوا' },
    st_waiting: { en: 'On duty, waiting', ur: 'ڈیوٹی پر، انتظار' },
    st_notStarted: { en: 'Not started yet', ur: 'ابھی شروع نہیں' },
    st_open: { en: 'Duty open too long', ur: 'ڈیوٹی بہت دیر سے کھلی' },
    st_unknown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    vd_present: { en: 'On time', ur: 'وقت پر' },
    vd_late: { en: 'Late', ur: 'دیر سے' },
    vd_none: { en: '', ur: '' },
    min: { en: 'min', ur: 'منٹ' },
    // payday
    pd_hours: { en: 'Approve hours', ur: 'گھنٹے منظور کریں' },
    pd_run: { en: 'Run pay', ur: 'تنخواہ تیار کریں' },
    pd_release: { en: 'Release', ur: 'جاری کریں' },
    pd_record: { en: 'Record payment', ur: 'ادائیگی درج کریں' },
    pd_answer: { en: 'Driver answers', ur: 'ڈرائیور کا جواب' },
    wm_past: { en: 'Driver has not answered in time', ur: 'ڈرائیور نے وقت پر جواب نہیں دیا' },
    wm_within: { en: 'Waiting for the driver', ur: 'ڈرائیور کا انتظار' },
    wm_notReceived: { en: 'Driver says: not received', ur: 'ڈرائیور: نہیں ملی' },
    // inbox
    inboxEmptyT: { en: 'All clear', ur: 'سب ٹھیک ہے' },
    inboxEmptyB: { en: 'Nothing needs you right now.', ur: 'ابھی کسی کام کی ضرورت نہیں۔' },
    groupEmpty: { en: 'Nothing here', ur: 'یہاں کچھ نہیں' },
    // flag
    grade_hard: { en: 'Firm evidence', ur: 'پکا ثبوت' },
    grade_soft: { en: 'Soft evidence', ur: 'ہلکا ثبوت' },
    lv_L_hardware: { en: 'Hardware-backed proof', ur: 'ہارڈ ویئر سے تصدیق شدہ' },
    lv_L_unlocked: { en: 'Phone unlocked proof', ur: 'فون کھلا ہونے کا ثبوت' },
    lv_L_software: { en: 'Software-only proof', ur: 'صرف سافٹ ویئر ثبوت' },
    lv_L_none: { en: 'No proof level', ur: 'ثبوت کی سطح نہیں' },
    amount: { en: 'Amount', ur: 'رقم' },
    infoOnly: { en: 'For your information only. No deduction is possible.', ur: 'صرف معلومات کے لیے۔ کٹوتی ممکن نہیں۔' },
    seeEvidence: { en: 'See the evidence', ur: 'ثبوت دیکھیں' },
    evidenceSub: { en: 'Records, proofs, photos and a plain explanation', ur: 'ریکارڈ، ثبوت، تصاویر اور سادہ وضاحت' },
    confirmDeduction: { en: 'Confirm deduction', ur: 'کٹوتی کی تصدیق' },
    dismiss: { en: 'Dismiss flag', ur: 'نشاندہی مسترد کریں' },
    gotIt: { en: 'Mark as seen', ur: 'دیکھ لیا' },
    confirmBody: { en: 'This will deduct from the next pay. You can withdraw it later from the ledger.', ur: 'یہ اگلی تنخواہ سے کٹوتی ہوگی۔ آپ اسے بعد میں لیجر سے واپس لے سکتے ہیں۔' },
    dismissBody: { en: 'No deduction will be made. The flag is closed.', ur: 'کوئی کٹوتی نہیں ہوگی۔ نشاندہی بند ہو جائے گی۔' },
    deductionConfirmed: { en: 'Deduction confirmed', ur: 'کٹوتی کی تصدیق ہو گئی' },
    flagDismissed: { en: 'Flag dismissed', ur: 'نشاندہی مسترد' },
    flagClosed: { en: 'This flag is already closed.', ur: 'یہ نشاندہی پہلے ہی بند ہے۔' },
    appNote: { en: 'The app only shows evidence. The decision is yours.', ur: 'ایپ صرف ثبوت دکھاتی ہے۔ فیصلہ آپ کا ہے۔' },
    cancel: { en: 'Cancel', ur: 'منسوخ' },
    notFound: { en: 'Not available', ur: 'دستیاب نہیں' },
    notFoundB: { en: 'We could not load this yet. Try again in a moment.', ur: 'ابھی لوڈ نہیں ہو سکا۔ تھوڑی دیر بعد کوشش کریں۔' },
    // evidence
    ev_records: { en: 'Records and timeline', ur: 'ریکارڈ اور ٹائم لائن' },
    ev_proofs: { en: 'Proofs and integrity', ur: 'ثبوت اور سالمیت' },
    ev_photos: { en: 'Photos and readings', ur: 'تصاویر اور ریڈنگز' },
    ev_plain: { en: 'In plain words', ur: 'سادہ الفاظ میں' },
    ev_witnessed: { en: 'Witnessed by a second device', ur: 'دوسرے آلے سے تصدیق شدہ' },
    ev_chain: { en: 'Record chain unbroken', ur: 'ریکارڈ کی زنجیر برقرار' },
    yes: { en: 'Yes', ur: 'ہاں' },
    no: { en: 'No', ur: 'نہیں' },
    typed: { en: 'Typed', ur: 'درج کردہ' },
    readV: { en: 'Read from photo', ur: 'تصویر سے پڑھا' },
    noRecords: { en: 'No records yet', ur: 'ابھی کوئی ریکارڈ نہیں' },
    noPhotos: { en: 'No photos or readings', ur: 'کوئی تصویر یا ریڈنگ نہیں' },
    showUrdu: { en: 'Show in Urdu', ur: 'انگریزی میں دکھائیں' },
    fuelGap: { en: 'Fuel gap', ur: 'پٹرول کا فرق' },
    litres: { en: 'L', ur: 'لیٹر' },
    baseline_provisional: { en: 'Baseline provisional (info only)', ur: 'بنیاد عارضی ہے (صرف معلومات)' },
    baseline_established: { en: 'Baseline established', ur: 'بنیاد قائم' },
    tapFull: { en: 'Tap to enlarge', ur: 'بڑا کرنے کے لیے دبائیں' },
    // decision
    dc_who: { en: 'From', ur: 'کی طرف سے' },
    dc_evidence: { en: 'What to check', ur: 'کیا دیکھنا ہے' },
    newVersion: { en: 'New', ur: 'نیا' },
    changedVersion: { en: 'Changed', ur: 'تبدیل شدہ' },
    decided: { en: 'Done', ur: 'ہو گیا' },
    approve: { en: 'Approve', ur: 'منظور' },
    decline: { en: 'Decline', ur: 'مسترد' },
    // find
    fd_title_live: { en: 'Your driver is nearby', ur: 'آپ کا ڈرائیور قریب ہے' },
    fd_live: { en: 'Live', ur: 'براہ راست' },
    fd_close: { en: 'Close', ur: 'قریب' },
    fd_low: { en: 'Low accuracy', ur: 'کم درستگی' },
    fd_nofix: { en: 'Finding position', ur: 'جگہ تلاش ہو رہی ہے' },
    fd_ended: { en: 'Session ended', ur: 'سیشن ختم' },
    fd_nofix_b: { en: 'Waiting for a first position. This can take a moment.', ur: 'پہلی لوکیشن کا انتظار۔ تھوڑا وقت لگ سکتا ہے۔' },
    fd_ended_b: { en: 'The find session ended after 15 minutes.', ur: '15 منٹ بعد ڈھونڈنے کا سیشن ختم ہو گیا۔' },
    fd_low_b: { en: 'The position is rough. Treat the distance as a wide range.', ur: 'جگہ اندازاً ہے۔ فاصلے کو وسیع حد سمجھیں۔' },
    fd_again: { en: 'Find again', ur: 'دوبارہ ڈھونڈیں' },
    fd_closeMode: { en: 'Switch to close view', ur: 'قریب کا منظر' },
    fd_liveMode: { en: 'Switch to normal view', ur: 'عام منظر' },
    fd_notice_t: { en: 'Share your location for a moment', ur: 'ایک لمحے کے لیے اپنی لوکیشن شیئر کریں' },
    fd_notice_b: { en: 'To show direction and distance, the app uses your phone location for up to 15 minutes. Nothing is stored.', ur: 'سمت اور فاصلہ دکھانے کے لیے ایپ 15 منٹ تک آپ کے فون کی لوکیشن استعمال کرتی ہے۔ کچھ محفوظ نہیں ہوتا۔' },
    fd_away: { en: 'away', ur: 'دور' },
    fd_timeLeft: { en: 'left', ur: 'باقی' },
    fd_parked: { en: 'Parked here', ur: 'یہاں کھڑی ہے' },
    fd_you: { en: 'You', ur: 'آپ' },
    fd_drv: { en: 'Driver', ur: 'ڈرائیور' },
    // errand
    er_where: { en: 'Where to?', ur: 'کہاں جانا ہے؟' },
    er_when: { en: 'When?', ur: 'کب؟' },
    er_now: { en: 'Now', ur: 'ابھی' },
    er_30: { en: 'In 30 min', ur: '30 منٹ میں' },
    er_60: { en: 'In 1 hour', ur: '1 گھنٹے میں' },
    er_send: { en: 'Send errand', ur: 'کام بھیجیں' },
    er_sent: { en: 'Errand sent', ur: 'کام بھیج دیا گیا' },
    er_cancelled: { en: 'Errand cancelled', ur: 'کام منسوخ' },
    er_cancel: { en: 'Cancel errand', ur: 'کام منسوخ کریں' },
    er_cancelBody: { en: 'The driver will be told that the errand is cancelled.', ur: 'ڈرائیور کو بتا دیا جائے گا کہ کام منسوخ ہے۔' },
    er_keep: { en: 'Keep it', ur: 'رہنے دیں' },
    er_another: { en: 'Send another errand', ur: 'ایک اور کام بھیجیں' },
    er_noPlaces: { en: 'No places saved yet. Add one in Household.', ur: 'ابھی کوئی جگہ محفوظ نہیں۔ ہاؤس ہولڈ میں شامل کریں۔' },
    er_status: { en: 'Status', ur: 'حالت' },
    er_requested: { en: 'Requested', ur: 'درخواست بھیجی' },
    er_accepted: { en: 'Accepted', ur: 'قبول' },
    er_en_route: { en: 'On the way', ur: 'راستے میں' },
    er_at_place: { en: 'At the place', ur: 'جگہ پر پہنچ گیا' },
    er_waiting: { en: 'Waiting there', ur: 'وہاں انتظار' },
    er_done: { en: 'Done', ur: 'مکمل' },
    er_abandoned: { en: 'Abandoned', ur: 'ادھورا چھوڑا' },
    er_cancelled_s: { en: 'Cancelled', ur: 'منسوخ' },
    er_none: { en: 'No errand yet', ur: 'ابھی کوئی کام نہیں' },
    er_at: { en: 'At', ur: 'وقت' }
  };

  /* ---------- small helpers ---------- */
  function T(key) { var d = S[key]; return d ? MD.t(d) : key; }
  function el(tag, cls, kids) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (kids != null) add(e, kids);
    return e;
  }
  function add(parent, kids) {
    if (kids == null || kids === false) return parent;
    if (!Array.isArray(kids)) kids = [kids];
    kids.forEach(function (k) {
      if (k == null || k === false) return;
      if (Array.isArray(k)) { add(parent, k); return; }
      parent.appendChild(typeof k === 'string' || typeof k === 'number' ? document.createTextNode(String(k)) : k);
    });
    return parent;
  }
  function txt(tag, cls, s) { var e = el(tag, cls); e.textContent = s == null ? '' : String(s); return e; }
  function tt(v) { // {en,ur} | string | null -> string
    if (v == null) return '';
    if (typeof v === 'object' && (v.en != null || v.ur != null)) return MD.t(v);
    return String(v);
  }
  function rs(n) {
    if (n == null || isNaN(Number(n))) return '—';
    return 'Rs ' + Number(n).toLocaleString('en-US');
  }
  function hhmm(iso) {
    if (iso == null) return '';
    var s = String(iso);
    var m = s.match(/T(\d\d:\d\d)/);
    return m ? m[1] : s;
  }
  function q(ctx, id, params) {
    try { return ctx.data.query(id, params) || null; } catch (e) { return null; }
  }
  function cmd(ctx, name, args) {
    // The contract names commands but not the object key; carry the name under every plausible key.
    var c = { command: name, cmd: name, type: name, name: name };
    Object.keys(args || {}).forEach(function (k) { c[k] = args[k]; });
    var out;
    try { out = ctx.data.handle(c); } catch (e) { out = { ok: false, error: String(e) }; }
    return out || { ok: true };
  }
  function ok(res) { return !res || res.ok !== false; }
  function go(pair) { if (pair && pair[0]) MD.go(pair[0], pair[1]); }
  function wrap(cls) { return el('div', 'home-page' + (cls ? ' ' + cls : '')); }
  function unavailable() {
    var w = wrap();
    w.appendChild(MD.ui.emptyState({ title: T('notFound'), body: T('notFoundB') }));
    return w;
  }
  function safe(fn) {
    return function (params, ctx) {
      try { return fn(params || {}, ctx); } catch (e) {
        if (window.console) console.error('[home.js]', e);
        return unavailable();
      }
    };
  }
  function btn(label, kind, onTap, extraCls) {
    var b = MD.ui.button({ label: label, kind: kind, onTap: onTap });
    if (extraCls) b.classList.add(extraCls);
    return b;
  }
  function kv(label, value) {
    return el('div', 'home-kv', [txt('span', 'home-kv-l', label), txt('span', 'home-kv-v', value)]);
  }
  function heading(text, badge) {
    var h = el('div', 'home-head', [txt('h3', 'home-h3', text)]);
    if (badge != null) h.appendChild(badge);
    return h;
  }
  function block(cls, kids) { return el('section', 'home-block' + (cls ? ' ' + cls : ''), kids); }

  /* ---------- CSS (tokens only) ---------- */
  function injectCss() {
    if (document.querySelector('style[data-piece="home"]')) return;
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'home');
    s.textContent = [
      '.home-page{display:flex;flex-direction:column;gap:var(--sp-3);padding:var(--sp-3);animation:home-in var(--dur-base) var(--ease-out)}',
      '@keyframes home-in{from{opacity:0;transform:translateY(var(--sp-2))}to{opacity:1;transform:none}}',
      '@media (prefers-reduced-motion:reduce){.home-page{animation:none}}',
      '.home-block{background:var(--c-surface);border:1px solid var(--c-border);border-radius:var(--radius-m);padding:var(--sp-3);display:flex;flex-direction:column;gap:var(--sp-2)}',
      '.home-block.home-urgent{border-color:var(--c-urgent);border-width:2px}',
      '.home-head{display:flex;align-items:center;justify-content:space-between;gap:var(--sp-2)}',
      '.home-h3{margin:0;font-size:var(--fs-m);font-weight:var(--fw-strong);color:var(--c-text)}',
      '.home-p{margin:0;font-size:var(--fs-m);line-height:var(--lh-body);color:var(--c-text)}',
      '.home-muted{color:var(--c-text-muted);font-size:var(--fs-s)}',
      '.home-row{display:flex;flex-wrap:wrap;align-items:center;gap:var(--sp-2)}',
      '.home-big{font-size:var(--fs-xl);font-weight:var(--fw-strong);color:var(--c-text);line-height:var(--lh-tight)}',
      '.home-num{font-size:var(--fs-num);font-weight:var(--fw-strong);color:var(--c-text)}',
      '.home-kv{display:flex;justify-content:space-between;gap:var(--sp-3);font-size:var(--fs-s);padding:var(--sp-1) 0}',
      '.home-kv-l{color:var(--c-text-muted)}.home-kv-v{color:var(--c-text);font-weight:var(--fw-strong);text-align:end}',
      '.home-tap{cursor:pointer;min-height:var(--tap-min);text-align:start;background:transparent;border:0;padding:0;font:inherit;color:inherit;width:100%}',
      '.home-tap:focus-visible,.home-choice:focus-visible,.home-act:focus-visible{outline:2px solid var(--c-focus);outline-offset:2px}',
      '.home-acts{display:grid;grid-template-columns:repeat(2,1fr);gap:var(--sp-2)}',
      '.home-acts>*{min-height:var(--tap-min)}',
      '.home-stack{display:flex;flex-direction:column;gap:var(--sp-2)}',
      '.home-note{background:var(--c-surface-2);border-radius:var(--radius-s);padding:var(--sp-2) var(--sp-3);font-size:var(--fs-s);color:var(--c-text-muted)}',
      '.home-note.home-warn{border-inline-start:4px solid var(--c-warn)}',
      '.home-note.home-info{border-inline-start:4px solid var(--c-info)}',
      '.home-progress{height:8px;border-radius:var(--radius-s);background:var(--c-surface-2);overflow:hidden}',
      '.home-progress>i{display:block;height:100%;background:var(--c-primary);transition:width var(--dur-slow) var(--ease-out)}',
      '.home-photo{display:flex;align-items:center;justify-content:center;background:var(--c-surface-2);border:1px solid var(--c-border);border-radius:var(--radius-s);color:var(--c-text-muted);font-size:var(--fs-s);min-height:var(--tap-min);width:100%;padding:var(--sp-3);cursor:pointer;transition:min-height var(--dur-base) var(--ease-out)}',
      '.home-photo.home-big-photo{min-height:200px;border-color:var(--c-primary)}',
      '.home-choice{display:flex;align-items:center;justify-content:space-between;gap:var(--sp-2);min-height:var(--tap-min);padding:var(--sp-2) var(--sp-3);border-radius:var(--radius-m);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font:inherit;font-size:var(--fs-m);cursor:pointer;text-align:start;transition:background var(--dur-fast) var(--ease-out),border-color var(--dur-fast) var(--ease-out)}',
      '.home-choice[aria-pressed="true"]{border-color:var(--c-primary);background:var(--c-surface-2);font-weight:var(--fw-strong)}',
      '.home-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
      '.home-chips .home-choice{flex:1 1 auto;justify-content:center}',
      '.home-time{min-height:var(--tap-min);padding:var(--sp-2) var(--sp-3);border-radius:var(--radius-m);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font:inherit;font-size:var(--fs-l);width:100%;box-sizing:border-box}',
      '.home-find{display:flex;flex-direction:column;align-items:center;gap:var(--sp-2);padding:var(--sp-3) 0}',
      '.home-dial{position:relative;width:160px;height:160px;border-radius:50%;border:2px solid var(--c-border);background:var(--c-surface-2);display:flex;align-items:center;justify-content:center;transition:width var(--dur-base) var(--ease-out),height var(--dur-base) var(--ease-out)}',
      '.home-dial.home-closeview{width:200px;height:200px;border-color:var(--c-ok);border-width:4px}',
      '.home-dial.home-dim{opacity:.45}',
      '.home-arrow{width:0;height:0;border-inline-start:18px solid transparent;border-inline-end:18px solid transparent;border-bottom:64px solid var(--c-primary);transition:transform var(--dur-slow) var(--ease-out)}',
      '.home-dial.home-closeview .home-arrow{border-bottom-color:var(--c-ok)}',
      '.home-map{width:100%;height:120px;background:var(--c-surface-2);border:1px solid var(--c-border);border-radius:var(--radius-m)}',
      '.home-dot-you{fill:var(--c-info)}.home-dot-drv{fill:var(--c-primary)}.home-link{stroke:var(--c-text-muted)}',
      '.home-tl{display:flex;flex-direction:column;gap:var(--sp-1);margin:0;padding:0;list-style:none}',
      '.home-tl li{display:flex;gap:var(--sp-3);align-items:flex-start;padding:var(--sp-2) 0;border-inline-start:3px solid var(--c-border);padding-inline-start:var(--sp-3)}',
      '.home-tl li.home-now{border-inline-start-color:var(--c-primary)}',
      '.home-tl-t{font-size:var(--fs-s);color:var(--c-text-muted);min-width:44px}',
      '.home-tl-l{font-size:var(--fs-m);color:var(--c-text)}',
      '.home-emerg-body{display:flex;flex-direction:column;gap:var(--sp-2)}',
      '.home-pulse{animation:home-pulse 1.6s var(--ease-in-out) infinite}',
      '@keyframes home-pulse{50%{box-shadow:0 0 0 var(--sp-1) var(--c-urgent)}}',
      '@media (prefers-reduced-motion:reduce){.home-pulse{animation:none}}'
    ].join('\n');
    document.head.appendChild(s);
  }

  /* ---------- today status (fusion) ---------- */
  var STATE_TONE = { off: 'neutral', rest: 'neutral', moving: 'ok', stopped: 'ok', waiting: 'ok', notStarted: 'daily', open: 'urgent', unknown: 'neutral' };

  function todayLine(today) {
    var box = el('div', 'home-stack');
    if (!today || today.state == null) {
      box.appendChild(txt('div', 'home-big', T('unknownState')));
      return box;
    }
    var neutral = !!today.neutral;
    var st = String(today.state);
    var stKey = 'st_' + st;
    var label = S[stKey] ? T(stKey) : st;
    var row = el('div', 'home-row');
    row.appendChild(MD.ui.statusMark(neutral ? 'neutral' : (STATE_TONE[st] || 'neutral'), label));
    if (today.place) row.appendChild(txt('span', 'home-p', tt(today.place)));
    if (!neutral && today.verdict && today.verdict !== 'none') {
      var vk = 'vd_' + today.verdict;
      var vl = S[vk] ? T(vk) : String(today.verdict);
      if (today.lateMin) vl += ' · ' + today.lateMin + ' ' + T('min');
      row.appendChild(MD.ui.statusMark(today.verdict === 'late' ? 'daily' : 'ok', vl));
    }
    box.appendChild(row);
    if (neutral || today.lastSyncMin != null) {
      var ago = today.lastSyncMin != null ? T('lastSynced') + ' ' + today.lastSyncMin + ' ' + T('minAgo') : T('unknownState');
      box.appendChild(txt('div', 'home-muted', ago));
    }
    return box;
  }

  function todayCard(h) {
    var today = h.today || null;
    var onDuty = today && /^(moving|stopped|waiting)$/.test(String(today.state)) && !today.neutral;
    return MD.ui.card({
      title: T('today'),
      body: todayLine(today),
      tone: today && today.neutral ? 'neutral' : 'none',
      onTap: function () { MD.go(onDuty ? 'live' : 'day'); }
    });
  }

  /* ---------- needs / emergency ---------- */
  var DECISION_KINDS = /^(profile|phone|errand|leave|waiver|driverItem|advance|expense|reward|presence|decision)/;
  function itemTarget(top) {
    if (!top) return ['inbox'];
    if (top.go) return top.go;
    if (top.kind && DECISION_KINDS.test(String(top.kind))) return ['decision', { id: top.id }];
    if (top.id != null) return ['flag', { id: top.id }];
    return ['inbox'];
  }

  function needsCard(h) {
    var n = h.needs || {};
    var urgent = n.urgent || 0, daily = n.daily || 0, record = n.record || 0;
    var total = urgent + daily + record;
    var body = el('div', 'home-stack');
    if (total === 0) {
      body.appendChild(txt('p', 'home-p', T('nothingWaiting')));
    } else {
      var counts = el('div', 'home-row');
      [['urgent', urgent, 'urgent'], ['daily', daily, 'daily'], ['record', record, 'record']].forEach(function (c) {
        var cell = el('span', 'home-row');
        cell.appendChild(MD.ui.countBadge(c[1], c[1] ? c[2] : 'neutral'));
        cell.appendChild(txt('span', 'home-muted', T(c[0])));
        counts.appendChild(cell);
      });
      body.appendChild(counts);
      if (n.top) {
        body.appendChild(txt('p', 'home-p', tt(n.top.text)));
        if (urgent > 0 && n.top.tier === 'urgent') {
          body.appendChild(btn(T('open'), 'primary', function () { go(itemTarget(n.top)); }));
        }
      }
    }
    return MD.ui.card({
      title: T('needsYou'), body: body,
      tone: urgent > 0 ? 'urgent' : 'none',
      onTap: function () { MD.go('inbox'); }
    });
  }

  function emergencyCard(e, driver) {
    var body = el('div', 'home-emerg-body');
    body.appendChild(txt('div', 'home-big', tt(e.kind)));
    body.appendChild(kv(T('today'), hhmm(e.time)));
    if (e.place) body.appendChild(kv('📍', tt(e.place)));
    body.appendChild(btn(T('call') + (driver && driver.name ? ' ' + driver.name : ''), 'primary', function () { MD.toast(T('calling')); }));
    var c = MD.ui.card({ title: T('emergency'), body: body, tone: 'urgent' });
    c.classList.add('home-pulse');
    return c;
  }

  /* ---------- driver card ---------- */
  function driverCard(h) {
    var d = h.driver || {};
    var body = el('div', 'home-stack');
    body.appendChild(txt('div', 'home-big', d.name || '—'));
    var acts = el('div', 'home-acts');
    acts.appendChild(btn('📞 ' + T('call'), 'secondary', function () { MD.toast(T('calling')); }));
    if (d.whatsapp) acts.appendChild(btn('💬 ' + T('whatsapp'), 'secondary', function () { MD.toast(T('openingWa')); }));
    acts.appendChild(btn('📍 ' + T('find'), 'secondary', function () { MD.go('find'); }));
    acts.appendChild(btn('🚗 ' + T('sendErrand'), 'secondary', function () { MD.go('errand', { fresh: true }); }));
    body.appendChild(acts);
    return MD.ui.card({ title: T('driver'), body: body, tone: 'none' });
  }

  /* ---------- money card ---------- */
  var PAYDAY_KEYS = ['pd_hours', 'pd_run', 'pd_release', 'pd_record', 'pd_answer'];
  function moneyCard(h) {
    var m = h.money || {};
    var body = el('div', 'home-stack');
    var pd = m.payday;
    if (pd) {
      var steps = Array.isArray(pd.steps) && pd.steps.length ? pd.steps.map(tt) : PAYDAY_KEYS.map(T);
      var cur = Math.max(0, Math.min(steps.length - 1, Number(pd.step) || 0));
      body.appendChild(MD.ui.stepper(steps, cur));
      body.appendChild(btn(steps[cur], 'primary', function () { MD.go('payrun'); }));
    }
    var waiting = m.waiting == null ? 0 : m.waiting;
    var row = el('div', 'home-row');
    row.appendChild(MD.ui.countBadge(waiting, waiting ? (m.worst === 'notReceived' || m.worst === 'past' ? 'urgent' : 'daily') : 'neutral'));
    row.appendChild(txt('span', 'home-p', waiting ? T('waitingPayments') : T('noWaitingPayments')));
    body.appendChild(row);
    if (m.worst && m.worst !== 'none') {
      var wk = 'wm_' + m.worst;
      if (S[wk]) body.appendChild(MD.ui.statusMark(m.worst === 'within' ? 'neutral' : 'urgent', T(wk)));
    }
    return MD.ui.card({
      title: T('money'), body: body,
      tone: m.worst === 'past' || m.worst === 'notReceived' ? 'urgent' : 'none',
      onTap: function () { MD.go(pd ? 'payrun' : 'money'); }
    });
  }

  /* ---------- setup chain ---------- */
  function setupBlocks(h, ctx, page) {
    var s = q(ctx, 'setup');
    var steps = (s && s.steps) || [];
    var total = s && s.total != null ? s.total : steps.length;
    var done = s && s.done != null ? s.done : steps.filter(function (x) { return x.state === 'done'; }).length;
    var avail = steps.filter(function (x) { return x.state !== 'done' && x.state !== 'blocked'; }).slice(0, 3);
    if (!steps.length) {
      page.appendChild(MD.ui.card({
        title: T('setupFirst'),
        body: [txt('p', 'home-p', T('setupFirstBody')), btn(T('start'), 'primary', function () { MD.go('setup-signup'); })],
        tone: 'none'
      }));
      return;
    }
    var chain = block('', [heading(T('setupFirst'))]);
    if (!avail.length) chain.appendChild(txt('p', 'home-p', T('allDoneSetup')));
    avail.forEach(function (st) {
      chain.appendChild(MD.ui.chainStep({
        title: tt(st.title), sub: st.state === 'waiting' ? T('st_waiting') : '', state: st.state,
        onTap: function () { MD.go(st.page, { setup: true }); }
      }));
    });
    page.appendChild(chain);
    // progress line (aggregation)
    var pct = total ? Math.round(done * 100 / total) : 0;
    var bar = el('div', 'home-progress', [(function () { var i = document.createElement('i'); i.style.width = pct + '%'; return i; })()]);
    bar.setAttribute('role', 'progressbar');
    bar.setAttribute('aria-valuenow', String(done));
    bar.setAttribute('aria-valuemax', String(total));
    page.appendChild(MD.ui.card({
      title: done + ' ' + T('of') + ' ' + total + ' ' + T('setupProgress'),
      body: [bar, txt('div', 'home-muted', T('seeAllSteps'))],
      tone: 'none', onTap: function () { MD.go('setup-all'); }
    }));
    if (h.driver && h.driver.joined) page.appendChild(driverCard(h));
  }

  /* ---------- HOME ---------- */
  function renderHome(params, ctx) {
    injectCss();
    var h = q(ctx, 'home');
    var page = wrap();
    if (!h) return unavailable();
    if (h.mode === 'setup') { setupBlocks(h, ctx, page); return page; }
    var urgentOpen = h.needs && h.needs.urgent > 0;
    var payday = h.money && h.money.payday;
    var today = todayCard(h), needs = h.emergency ? emergencyCard(h.emergency, h.driver) : needsCard(h);
    var drv = driverCard(h), mon = moneyCard(h);
    var order;
    if (h.emergency || urgentOpen) order = [needs, today, drv, mon];
    else if (payday) order = [today, mon, needsCard(h), drv];
    else order = [today, needs, drv, mon];
    // with an emergency, the Needs card is dropped (it is replaced, B2): keep 4 things
    order.forEach(function (c) { page.appendChild(c); });
    return page;
  }

  /* ---------- INBOX ---------- */
  function renderInbox(params, ctx) {
    injectCss();
    var v = q(ctx, 'inbox');
    if (!v) return unavailable();
    var page = wrap();
    var groups = [['urgent', 'urgent'], ['daily', 'daily'], ['record', 'record']];
    var total = 0;
    groups.forEach(function (g) { total += (v[g[0]] || []).length; });
    if (!total) { page.appendChild(MD.ui.emptyState({ title: T('inboxEmptyT'), body: T('inboxEmptyB') })); return page; }
    groups.forEach(function (g) {
      var items = v[g[0]] || [];
      var blk = block(g[0] === 'urgent' && items.length ? 'home-urgent' : '', [
        heading(T(g[1]), MD.ui.countBadge(items.length, items.length ? g[1] : 'neutral'))
      ]);
      if (!items.length) blk.appendChild(txt('div', 'home-muted', T('groupEmpty')));
      items.forEach(function (it) {
        blk.appendChild(MD.ui.listRow({
          title: tt(it.title), sub: hhmm(it.time),
          mark: it.status ? MD.ui.statusMark(g[1], String(it.status)) : null,
          onTap: function () { go(it.go); }
        }));
      });
      page.appendChild(blk);
    });
    return page;
  }

  /* ---------- FLAG ---------- */
  function renderFlag(params, ctx) {
    injectCss();
    var f = q(ctx, 'flag', { id: params.id });
    if (!f) return unavailable();
    var page = wrap();
    var closed = f.status && /^(confirmed|dismissed|closed|resolved|withdrawn)/i.test(String(f.status));
    var lvKey = 'lv_' + String(f.level || 'L-none').replace('-', '_');
    var sum = block('', [
      txt('div', 'home-big', tt(f.title)),
      el('div', 'home-row', [
        MD.ui.statusMark(f.grade === 'hard' ? 'urgent' : 'daily', T('grade_' + (f.grade === 'hard' ? 'hard' : 'soft'))),
        MD.ui.statusMark(f.level === 'L-none' || !f.level ? 'neutral' : 'info', S[lvKey] ? T(lvKey) : String(f.level))
      ]),
      txt('div', 'home-note', T('appNote'))
    ]);
    page.appendChild(sum);
    var amt = block('', [
      f.eligible ? kv(T('amount'), rs(f.amount)) : null,
      txt('p', 'home-p', tt(f.rule)),
      f.eligible ? null : txt('div', 'home-note home-info', T('infoOnly'))
    ]);
    page.appendChild(amt);
    page.appendChild(MD.ui.listRow({
      title: T('seeEvidence'), sub: T('evidenceSub'),
      onTap: function () { MD.go('evidence', { id: f.id }); }
    }));
    var acts = el('div', 'home-acts');
    if (closed) {
      page.appendChild(txt('div', 'home-note', T('flagClosed') + ' (' + f.status + ')'));
    } else {
      if (f.eligible) {
        acts.appendChild(btn(T('confirmDeduction'), 'primary', function () {
          MD.confirm({ title: T('confirmDeduction') + ' · ' + rs(f.amount), body: tt(f.title) + '. ' + T('confirmBody'), confirmLabel: T('confirmDeduction'), money: true })
            .then(function (yes) {
              if (!yes) return;
              var r = cmd(ctx, 'confirm_deduction', { flagId: f.id, amount: f.amount });
              if (ok(r)) { MD.toast(T('deductionConfirmed')); MD.back(); } else MD.toast(String(r.error || ''));
            });
        }));
      }
      acts.appendChild(btn(f.eligible ? T('dismiss') : T('gotIt'), 'secondary', function () {
        MD.confirm({ title: f.eligible ? T('dismiss') : T('gotIt'), body: T('dismissBody'), confirmLabel: f.eligible ? T('dismiss') : T('gotIt'), money: false })
          .then(function (yes) {
            if (!yes) return;
            var r = cmd(ctx, 'dismiss_flag', { flagId: f.id });
            if (ok(r)) { MD.toast(T('flagDismissed')); MD.back(); } else MD.toast(String(r.error || ''));
          });
      }));
      page.appendChild(acts);
    }
    return page;
  }

  /* ---------- EVIDENCE ---------- */
  function renderEvidence(params, ctx) {
    injectCss();
    var e = q(ctx, 'evidence', { flagId: params.id });
    if (!e) return unavailable();
    var page = wrap();
    // 1 records and timeline
    var recs = block('', [heading(T('ev_records'))]);
    var list = e.records || [];
    if (!list.length) recs.appendChild(txt('div', 'home-muted', T('noRecords')));
    list.forEach(function (r) { recs.appendChild(MD.ui.timelineRow({ time: hhmm(r.time), title: tt(r.label), sub: r.value == null ? '' : String(r.value) })); });
    page.appendChild(recs);
    // 2 proofs and integrity
    var p = e.proofs || {};
    var lvKey = 'lv_' + String(p.integrity || 'L-none').replace('-', '_');
    page.appendChild(block('', [
      heading(T('ev_proofs')),
      el('div', 'home-row', [MD.ui.statusMark(p.integrity && p.integrity !== 'L-none' ? 'info' : 'neutral', S[lvKey] ? T(lvKey) : String(p.integrity || '—'))]),
      kv(T('ev_witnessed'), p.witnessed == null ? '—' : T(p.witnessed ? 'yes' : 'no')),
      kv(T('ev_chain'), p.chainOk == null ? '—' : T(p.chainOk ? 'yes' : 'no'))
    ]));
    // 3 photos and readings (fuel bundle first when present)
    var ph = block('', [heading(T('ev_photos'))]);
    if (e.fuel) {
      var fu = e.fuel;
      ph.appendChild(kv(T('fuelGap'), (fu.gapLitres != null ? fu.gapLitres + ' ' + T('litres') : '—') + ' · ' + rs(fu.gapRs)));
      ph.appendChild(MD.ui.statusMark(fu.baseline === 'established' ? 'ok' : 'daily', T('baseline_' + (fu.baseline === 'established' ? 'established' : 'provisional'))));
    }
    var photos = e.photos || [], readings = e.readings || [];
    if (!photos.length && !readings.length && !e.fuel) ph.appendChild(txt('div', 'home-muted', T('noPhotos')));
    photos.forEach(function (x) {
      var box = txt('div', 'home-photo', '🖼 ' + tt(x.label));
      box.setAttribute('role', 'button'); box.tabIndex = 0;
      box.title = T('tapFull');
      var toggle = function () { box.classList.toggle('home-big-photo'); };
      box.addEventListener('click', toggle);
      box.addEventListener('keydown', function (ev) { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); toggle(); } });
      ph.appendChild(box);
    });
    readings.forEach(function (r) {
      var differ = r.typed != null && r.read != null && String(r.typed) !== String(r.read);
      ph.appendChild(el('div', 'home-stack', [
        txt('div', 'home-p', tt(r.label)),
        kv(T('typed'), r.typed == null ? '—' : String(r.typed)),
        kv(T('readV'), r.read == null ? '—' : String(r.read)),
        differ ? MD.ui.statusMark('daily', '≠') : null
      ]));
    });
    page.appendChild(ph);
    // 4 plain explanation, English / Urdu toggle
    var other = false;
    var ex = e.explanation;
    var body = txt('p', 'home-p', '');
    var tog = btn('', 'secondary', function () { other = !other; paint(); });
    function paint() {
      var cur = MD.lang;
      var lang = other ? (cur === 'ur' ? 'en' : 'ur') : cur;
      var s = ex && typeof ex === 'object' ? (ex[lang] || ex.en || '') : (ex || '');
      body.textContent = s;
      body.setAttribute('dir', lang === 'ur' ? 'rtl' : 'ltr');
      tog.textContent = other ? (lang === 'ur' ? 'عام زبان' : 'Back') : (cur === 'ur' ? S.showUrdu.ur : S.showUrdu.en);
      if (cur !== 'ur' && !other) tog.textContent = 'اردو';
      if (cur === 'ur' && !other) tog.textContent = 'English';
    }
    paint();
    page.appendChild(block('', [heading(T('ev_plain')), body, tog]));
    return page;
  }

  /* ---------- DECISION ---------- */
  var MONEY_TYPES = /^(advance|expense|reward)$/;
  function renderDecision(params, ctx) {
    injectCss();
    var d = q(ctx, 'decision', { id: params.id });
    if (!d) return unavailable();
    var page = wrap();
    var head = block('', [txt('div', 'home-big', tt(d.title))]);
    var meta = el('div', 'home-row');
    if (d.who) meta.appendChild(txt('span', 'home-muted', T('dc_who') + ': ' + tt(d.who)));
    if (d.time) meta.appendChild(txt('span', 'home-muted', hhmm(d.time)));
    if (d.version) meta.appendChild(MD.ui.statusMark(d.version === 'changed' ? 'daily' : 'info', d.version === 'changed' ? T('changedVersion') : T('newVersion')));
    if (d.level) {
      var lk = 'lv_' + String(d.level).replace('-', '_');
      meta.appendChild(MD.ui.statusMark('info', S[lk] ? T(lk) : String(d.level)));
    }
    head.appendChild(meta);
    page.appendChild(head);
    var ev = block('', [heading(T('dc_evidence'))]);
    (d.evidence || []).forEach(function (x) {
      if (x.photo) {
        var box = txt('div', 'home-photo', '🖼 ' + tt(x.label));
        box.setAttribute('role', 'button'); box.tabIndex = 0;
        box.title = T('tapFull');
        var tg = function () { box.classList.toggle('home-big-photo'); };
        box.addEventListener('click', tg);
        box.addEventListener('keydown', function (k) { if (k.key === 'Enter' || k.key === ' ') { k.preventDefault(); tg(); } });
        ev.appendChild(box);
      } else {
        ev.appendChild(kv(tt(x.label), x.value == null ? '—' : String(x.value)));
      }
    });
    page.appendChild(ev);
    var acts = el('div', 'home-acts');
    var list = d.acts && d.acts.length ? d.acts : [
      { outcome: 'approve', label: S.approve, kind: 'primary' },
      { outcome: 'decline', label: S.decline, kind: 'secondary' }
    ];
    list.forEach(function (a) {
      acts.appendChild(btn(tt(a.label), a.kind === 'primary' ? 'primary' : 'secondary', function () {
        var isMoney = MONEY_TYPES.test(String(d.type)) && a.kind === 'primary';
        MD.confirm({ title: tt(a.label), body: tt(d.title), confirmLabel: tt(a.label), money: isMoney }).then(function (yes) {
          if (!yes) return;
          var r = cmd(ctx, 'decide', { id: d.id, outcome: a.outcome });
          if (ok(r)) { MD.toast(T('decided') + ' · ' + tt(a.label)); MD.back(); } else MD.toast(String(r.error || ''));
        });
      }));
    });
    page.appendChild(acts);
    return page;
  }

  /* ---------- FIND ---------- */
  var findTimer = null;
  function renderFind(params, ctx) {
    injectCss();
    if (findTimer) { clearInterval(findTimer); findTimer = null; }
    var f = q(ctx, 'find');
    if (!f) return unavailable();
    var page = wrap();
    var mode = f.mode || 'noFix';
    var closeView = mode === 'close';
    var modeKey = { live: 'fd_live', close: 'fd_close', lowAccuracy: 'fd_low', noFix: 'fd_nofix', ended: 'fd_ended' }[mode] || 'fd_nofix';
    var hasFix = mode === 'live' || mode === 'close' || mode === 'lowAccuracy';
    // 1 arrow and range
    var dial = el('div', 'home-dial' + (closeView ? ' home-closeview' : '') + (hasFix ? '' : ' home-dim'));
    var arrow = el('div', 'home-arrow');
    arrow.style.transform = 'rotate(' + (hasFix && f.bearingDeg != null ? Number(f.bearingDeg) : 0) + 'deg)';
    dial.appendChild(arrow);
    var range = hasFix && f.distanceMin != null && f.distanceMax != null
      ? f.distanceMin + '–' + f.distanceMax + ' m ' + T('fd_away') : '—';
    var top = block('', [
      el('div', 'home-find', [
        dial,
        txt('div', 'home-big', range),
        MD.ui.statusMark(mode === 'live' || mode === 'close' ? 'ok' : (mode === 'lowAccuracy' ? 'daily' : 'neutral'), T(modeKey))
      ])
    ]);
    if (mode === 'lowAccuracy') top.appendChild(txt('div', 'home-note home-warn', T('fd_low_b')));
    if (mode === 'noFix') top.appendChild(txt('div', 'home-note', T('fd_nofix_b')));
    if (mode === 'ended') top.appendChild(txt('div', 'home-note', T('fd_ended_b')));
    if (hasFix && f.secondsLeft != null) {
      var left = Number(f.secondsLeft);
      var tl = txt('div', 'home-muted', '');
      var tick = function () {
        if (!tl.isConnected && tl.__seen) { clearInterval(findTimer); findTimer = null; return; }
        if (tl.isConnected) tl.__seen = true;
        var m = Math.floor(Math.max(0, left) / 60), s = Math.max(0, left) % 60;
        tl.textContent = m + ':' + (s < 10 ? '0' : '') + s + ' ' + T('fd_timeLeft');
        left -= 1;
      };
      tick();
      findTimer = setInterval(tick, 1000);
      top.appendChild(tl);
    }
    if (f.parked) top.appendChild(txt('div', 'home-note home-info', '🅿 ' + T('fd_parked')));
    var startFind = function () {
      MD.notice({ title: T('fd_notice_t'), body: T('fd_notice_b') }).then(function () {
        cmd(ctx, 'start_find', {});
        MD.rerender();
      });
    };
    if (mode === 'ended' || mode === 'noFix') {
      top.appendChild(btn(T('fd_again'), 'primary', startFind));
    }
    if (mode === 'live' || mode === 'close') {
      var mb = btn(closeView ? T('fd_liveMode') : T('fd_closeMode'), 'secondary', function () {
        f.mode = closeView ? 'live' : 'close';
        // local view switch only: re-draw dial class
        dial.classList.toggle('home-closeview'); closeView = !closeView;
        mb.textContent = closeView ? T('fd_liveMode') : T('fd_closeMode');
      });
      top.appendChild(mb);
    }
    page.appendChild(top);
    // 2 map with both points
    var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 200 100'); svg.setAttribute('class', 'home-map');
    svg.setAttribute('role', 'img'); svg.setAttribute('aria-label', T('fd_you') + ' / ' + T('fd_drv'));
    var cx = 70, cy = 50, dx = 130, dy = 50;
    if (hasFix && f.bearingDeg != null) {
      var rad = Number(f.bearingDeg) * Math.PI / 180, r = closeView ? 28 : 55;
      dx = cx + Math.sin(rad) * r; dy = cy - Math.cos(rad) * r;
    }
    var ns = 'http://www.w3.org/2000/svg';
    function node(n, a) { var x = document.createElementNS(ns, n); Object.keys(a).forEach(function (k) { x.setAttribute(k, a[k]); }); return x; }
    /* md-x-int-maps-pack: tile layer (FIND-004). When the view carries both points ({lat,lng}: ownPoint, driverPoint) and the phone
       holds the roads there, both dots are placed at true scale on them; without, the sketch above stays. */
    var pa = f.ownPoint, pb = f.driverPoint;
    if (hasFix && window.MDTiles && pa && pb && isFinite(pa.lat) && isFinite(pa.lng) && isFinite(pb.lat) && isFinite(pb.lng)) {
      var mid = { lat: (pa.lat + pb.lat) / 2, lng: (pa.lng + pb.lng) / 2 }, cosLat = Math.cos(mid.lat * Math.PI / 180);
      var spanLat = Math.max(0.004, Math.abs(pa.lat - pb.lat) / 0.6, Math.abs(pa.lng - pb.lng) * cosLat / 1.2), spanLng = spanLat * 2 / cosLat;
      var roads = MDTiles.layer({ lat: mid.lat, lng: mid.lng, spanLat: spanLat, spanLng: spanLng, width: 200, height: 100 });
      if (roads) {
        svg.appendChild(roads);
        cx = 100 + (pa.lng - mid.lng) / spanLng * 200; cy = 50 - (pa.lat - mid.lat) / spanLat * 100;
        dx = 100 + (pb.lng - mid.lng) / spanLng * 200; dy = 50 - (pb.lat - mid.lat) / spanLat * 100;
      }
    }
    svg.appendChild(node('circle', { cx: cx, cy: cy, r: 6, 'class': 'home-dot-you' }));
    if (hasFix) {
      svg.appendChild(node('line', { x1: cx, y1: cy, x2: dx, y2: dy, 'class': 'home-link', 'stroke-dasharray': '3 3' }));
      svg.appendChild(node('circle', { cx: dx, cy: dy, r: 6, 'class': 'home-dot-drv' }));
    }
    page.appendChild(block('', [svg, el('div', 'home-row', [MD.ui.statusMark('info', T('fd_you')), MD.ui.statusMark('neutral', T('fd_drv'))])]));
    // 3 call / WhatsApp
    var acts = el('div', 'home-acts');
    acts.appendChild(btn('📞 ' + T('call'), 'secondary', function () { MD.toast(T('calling')); }));
    if (f.whatsapp) acts.appendChild(btn('💬 ' + T('whatsapp'), 'secondary', function () { MD.toast(T('openingWa')); }));
    page.appendChild(acts);
    return page;
  }

  /* ---------- ERRAND (B5.1) ---------- */
  var ERRAND_KEY = { requested: 'er_requested', accepted: 'er_accepted', en_route: 'er_en_route', at_place: 'er_at_place', waiting: 'er_waiting', done: 'er_done', abandoned: 'er_abandoned', cancelled: 'er_cancelled_s' };
  var ERRAND_TONE = { requested: 'daily', accepted: 'info', en_route: 'info', at_place: 'ok', waiting: 'ok', done: 'ok', abandoned: 'urgent', cancelled: 'neutral' };
  var newErrandMode = false;

  function pktTime(addMin) {
    return new Date(Date.now() + 5 * 3600000 + addMin * 60000).toISOString().slice(11, 16);
  }
  function pktIso(hm) {
    return new Date(Date.now() + 5 * 3600000).toISOString().slice(0, 10) + 'T' + hm + ':00+05:00';
  }

  function renderErrand(params, ctx) {
    injectCss();
    var e = q(ctx, 'errand', { id: params.id == null ? null : params.id });
    var page = wrap();
    var active = e && e.id != null && e.state != null && !newErrandMode;
    if (active) {
      var st = String(e.state);
      var placeName = '';
      (e.places || []).forEach(function (p) { if (String(p.id) === String(e.placeId)) placeName = p.name; });
      var head = block('', [
        txt('div', 'home-big', placeName || tt(e.place) || T('errandTitle')),
        el('div', 'home-row', [
          MD.ui.statusMark(ERRAND_TONE[st] || 'neutral', ERRAND_KEY[st] ? T(ERRAND_KEY[st]) : st),
          e.at ? txt('span', 'home-muted', T('er_at') + ' ' + hhmm(e.at)) : null
        ])
      ]);
      page.appendChild(head);
      var tl = el('ol', 'home-tl');
      var steps = e.steps || [];
      if (!steps.length) tl.appendChild(txt('li', 'home-muted', T('er_none')));
      steps.forEach(function (s, i) {
        var li = el('li', i === steps.length - 1 ? 'home-now' : '', [
          txt('span', 'home-tl-t', hhmm(s.at)),
          txt('span', 'home-tl-l', ERRAND_KEY[s.state] ? T(ERRAND_KEY[s.state]) : String(s.state))
        ]);
        tl.appendChild(li);
      });
      page.appendChild(block('', [heading(T('er_status')), tl]));
      var final = /^(done|abandoned|cancelled)$/.test(st);
      if (!final) {
        var acts = el('div', 'home-acts');
        acts.appendChild(btn(T('er_cancel'), 'secondary', function () {
          MD.confirm({ title: T('er_cancel'), body: T('er_cancelBody'), confirmLabel: T('er_cancel'), money: false }).then(function (yes) {
            if (!yes) return;
            var r = cmd(ctx, 'cancel_errand', { id: e.id });
            if (ok(r)) { MD.toast(T('er_cancelled')); MD.rerender(); } else MD.toast(String(r.error || ''));
          });
        }));
        page.appendChild(acts);
      } else {
        page.appendChild(btn(T('er_another'), 'primary', function () { newErrandMode = true; MD.rerender(); }));
      }
      return page;
    }
    // request form
    var places = (e && e.places) || [];
    var chosen = places.length ? places[0].id : null;
    var time = pktTime(0);
    var form = block('', [heading(T('er_where'))]);
    if (!places.length) form.appendChild(txt('div', 'home-note', T('er_noPlaces')));
    var choiceBtns = [];
    places.forEach(function (p) {
      var b = el('button', 'home-choice', [txt('span', '', p.name), txt('span', '', '')]);
      b.type = 'button';
      b.setAttribute('aria-pressed', String(p.id === chosen));
      b.addEventListener('click', function () {
        chosen = p.id;
        choiceBtns.forEach(function (x) { x.b.setAttribute('aria-pressed', String(x.id === chosen)); x.b.lastChild.textContent = x.id === chosen ? '✓' : ''; });
      });
      if (p.id === chosen) b.lastChild.textContent = '✓';
      choiceBtns.push({ b: b, id: p.id });
      form.appendChild(b);
    });
    page.appendChild(form);
    var input = el('input', 'home-time'); input.type = 'time'; input.value = time;
    input.addEventListener('input', function () { time = input.value || time; });
    var chips = el('div', 'home-chips');
    [['er_now', 0], ['er_30', 30], ['er_60', 60]].forEach(function (c) {
      var b = el('button', 'home-choice', T(c[0])); b.type = 'button';
      b.addEventListener('click', function () { time = pktTime(c[1]); input.value = time; });
      chips.appendChild(b);
    });
    page.appendChild(block('', [heading(T('er_when')), chips, input]));
    var send = btn(T('er_send'), 'primary', function () {
      if (chosen == null) { MD.toast(T('er_noPlaces')); return; }
      var r = cmd(ctx, 'request_errand', { placeId: chosen, at: pktIso(time) });
      if (ok(r)) { newErrandMode = false; MD.toast(T('er_sent')); MD.rerender(); } else MD.toast(String(r.error || ''));
    });
    page.appendChild(send);
    return page;
  }

  /* ---------- register ---------- */
  function reg(id, title, fn) {
    MD.registerPage(id, { tab: 'home', title: title, render: safe(fn) });
  }
  reg('home', S.homeTitle, renderHome);
  reg('inbox', S.inboxTitle, renderInbox);
  reg('flag', S.flagTitle, renderFlag);
  reg('evidence', S.evidenceTitle, renderEvidence);
  reg('decision', S.decisionTitle, renderDecision);
  reg('find', S.findTitle, renderFind);
  // errand: reset the "send another" mode when entered fresh from a card
  reg('errand', S.errandTitle, function (params, ctx) {
    if (params && params.fresh) newErrandMode = false;
    return renderErrand(params, ctx);
  });
})();

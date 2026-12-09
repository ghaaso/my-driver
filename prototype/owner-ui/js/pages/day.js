/* My Driver owner prototype: Day tab pages (piece "day").
   Pages: day, month, trip, live, driving, face-checks, checklist-run.
   Classic script, globals only. Styles injected below, classes prefixed day-.
   Urdu text is a draft. */
(function () {
  'use strict';

  /* ---------- strings ({en, ur}) ---------- */
  var S = {
    day: { en: 'Day', ur: 'دن' },
    today: { en: 'Today', ur: 'آج' },
    month: { en: 'Month', ur: 'مہینہ' },
    trip: { en: 'Trip', ur: 'سفر' },
    live: { en: 'Live position', ur: 'موجودہ مقام' },
    driving: { en: 'Driving', ur: 'ڈرائیونگ' },
    face: { en: 'Face checks', ur: 'چہرے کی جانچ' },
    checklist: { en: 'Checklist', ur: 'چیک لسٹ' },
    prev: { en: 'Previous', ur: 'پچھلا' },
    next: { en: 'Next', ur: 'اگلا' },
    timeline: { en: 'Timeline', ur: 'دن کی ترتیب' },
    noEvents: { en: 'Nothing recorded yet for this day', ur: 'اس دن کا ابھی کچھ ریکارڈ نہیں' },
    noEventsBody: { en: 'Records appear here as the driver works. Nothing is guessed.', ur: 'ڈرائیور کے کام کے ساتھ ریکارڈ یہاں آتے ہیں۔ کوئی اندازہ نہیں لگایا جاتا۔' },
    evidence: { en: 'Day evidence', ur: 'دن کا ثبوت' },
    evidenceHide: { en: 'Hide day evidence', ur: 'ثبوت چھپائیں' },
    evidenceNote: { en: 'Every record of this day, in order', ur: 'اس دن کے تمام ریکارڈ، ترتیب سے' },
    correct: { en: 'Correct this day', ur: 'دن درست کریں' },
    correctWhy: { en: 'Reason for the correction', ur: 'درستی کی وجہ' },
    correctWhat: { en: 'What should it say? (for example, duty ended 18:30)', ur: 'کیا لکھا جائے؟ (مثلاً ڈیوٹی 18:30 پر ختم)' },
    correctStart: { en: 'Duty started at', ur: 'ڈیوٹی شروع' },
    correctEnd: { en: 'Duty ended at', ur: 'ڈیوٹی ختم' },
    correctSave: { en: 'Save correction', ur: 'درستی محفوظ کریں' },
    cancel: { en: 'Cancel', ur: 'منسوخ' },
    correctNeed: { en: 'Please write a reason and a start or end time', ur: 'براہ کرم وجہ اور شروع یا ختم کا وقت لکھیں' },
    correctTitle: { en: 'Add this correction?', ur: 'یہ درستی شامل کریں؟' },
    correctBody: { en: 'The original record stays. Your correction is added beside it with your reason.', ur: 'اصل ریکارڈ رہتا ہے۔ آپ کی درستی وجہ کے ساتھ اس کے ساتھ شامل ہوگی۔' },
    correctDone: { en: 'Correction added', ur: 'درستی شامل ہو گئی' },
    correctionBy: { en: 'Correction by owner', ur: 'مالک کی درستی' },
    original: { en: 'Original stays on record', ur: 'اصل ریکارڈ محفوظ ہے' },
    openLive: { en: 'See live position', ur: 'موجودہ مقام دیکھیں' },
    openMonth: { en: 'Month', ur: 'مہینہ' },
    openDriving: { en: 'Driving', ur: 'ڈرائیونگ' },
    openFace: { en: 'Face checks', ur: 'چہرے کی جانچ' },
    offDutyNoLive: { en: 'Live position is not offered off duty', ur: 'ڈیوٹی کے بعد موجودہ مقام نہیں دکھایا جاتا' },
    neutralStatus: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    synced: { en: 'Last synced', ur: 'آخری ہم آہنگی' },
    minAgo: { en: 'min ago', ur: 'منٹ پہلے' },
    late: { en: 'late', ur: 'تاخیر' },
    min: { en: 'min', ur: 'منٹ' },
    on: { en: 'On duty', ur: 'ڈیوٹی پر' },
    off: { en: 'Off duty', ur: 'ڈیوٹی پر نہیں' },
    rest: { en: 'Rest day', ur: 'چھٹی کا دن' },
    moving: { en: 'moving', ur: 'چل رہی ہے' },
    stopped: { en: 'stopped', ur: 'رکی ہوئی' },
    waiting: { en: 'waiting', ur: 'انتظار' },
    present: { en: 'present', ur: 'حاضر' },
    notStarted: { en: 'Not started past grace', ur: 'مہلت کے بعد بھی شروع نہیں' },
    openCap: { en: 'Duty open past the cap', ur: 'ڈیوٹی حد سے زیادہ کھلی' },
    unknown: { en: 'Unknown (offline)', ur: 'نامعلوم (آف لائن)' },
    /* month */
    monthTitle: { en: 'Month', ur: 'مہینہ' },
    legend: { en: 'Days by kind', ur: 'دنوں کی اقسام' },
    lateData: { en: 'Late data: the day may change when the phone syncs', ur: 'دیر سے آیا ڈیٹا: فون سنک ہونے پر دن بدل سکتا ہے' },
    archiveTitle: { en: 'This month is in the archive', ur: 'یہ مہینہ آرکائیو میں ہے' },
    archiveBody: { en: 'Records older than 90 days are not on this phone.', ur: '90 دن سے پرانے ریکارڈ اس فون پر نہیں ہیں۔' },
    archiveFetch: { en: 'Fetch from archive', ur: 'آرکائیو سے منگوائیں' },
    archiveFetching: { en: 'Fetching…', ur: 'منگوا رہے ہیں…' },
    archiveFetched: { en: 'Fetched. This month is now on this phone.', ur: 'منگوا لیا۔ یہ مہینہ اب اس فون پر ہے۔' },
    archiveOnPhone: { en: 'On this phone', ur: 'اس فون پر' },
    archiveIn: { en: 'In archive', ur: 'آرکائیو میں' },
    noMonth: { en: 'No month data yet', ur: 'مہینے کا ڈیٹا ابھی نہیں' },
    /* trip */
    route: { en: 'Route', ur: 'راستہ' },
    distance: { en: 'Distance', ur: 'فاصلہ' },
    partial: { en: 'Partial', ur: 'ادھورا' },
    full: { en: 'Full', ur: 'مکمل' },
    partialNote: { en: 'Some of the route was not recorded, so the distance is a minimum.', ur: 'راستے کا کچھ حصہ ریکارڈ نہیں ہوا، اس لیے فاصلہ کم از کم ہے۔' },
    matched: { en: 'Matched to road', ur: 'سڑک سے ملایا گیا' },
    interpolated: { en: 'Filled in between points', ur: 'نقطوں کے درمیان بھرا گیا' },
    unmatched: { en: 'Not matched', ur: 'نہیں ملایا گیا' },
    purpose: { en: 'Purpose', ur: 'مقصد' },
    passengers: { en: 'Passengers', ur: 'مسافر' },
    started: { en: 'Started', ur: 'آغاز' },
    ended: { en: 'Ended', ur: 'اختتام' },
    waitedMin: { en: 'waited', ur: 'انتظار' },
    notSaid: { en: 'Not recorded', ur: 'درج نہیں' },
    noTrip: { en: 'Trip not found', ur: 'سفر نہیں ملا' },
    /* live */
    liveNow: { en: 'Live', ur: 'براہ راست' },
    liveStale: { en: 'Stale', ur: 'پرانا' },
    liveNotOffered: { en: 'Not offered', ur: 'دستیاب نہیں' },
    liveNoFix: { en: 'No position yet', ur: 'ابھی مقام نہیں' },
    liveNoFixBody: { en: 'Waiting for the driver\'s phone to send a position.', ur: 'ڈرائیور کے فون سے مقام کا انتظار ہے۔' },
    liveOffBody: { en: 'The driver is off duty. Position is only shared while on duty.', ur: 'ڈرائیور ڈیوٹی پر نہیں۔ مقام صرف ڈیوٹی کے دوران شیئر ہوتا ہے۔' },
    accuracy: { en: 'Accuracy', ur: 'درستگی' },
    ageLabel: { en: 'Last position', ur: 'آخری مقام' },
    sAgo: { en: 's ago', ur: 'سیکنڈ پہلے' },
    call: { en: 'Call driver', ur: 'ڈرائیور کو کال کریں' },
    calling: { en: 'Calling the driver…', ur: 'ڈرائیور کو کال ہو رہی ہے…' },
    liveStaleNote: { en: 'This position is old. The driver may have moved.', ur: 'یہ مقام پرانا ہے۔ ڈرائیور آگے جا چکا ہوگا۔' },
    /* driving */
    weekScore: { en: 'This week', ur: 'اس ہفتے' },
    outOf: { en: 'out of 100', ur: '100 میں سے' },
    last4: { en: 'Last 4 weeks', ur: 'پچھلے 4 ہفتے' },
    biggest: { en: 'Moved the most', ur: 'سب سے زیادہ بدلا' },
    allMetrics: { en: 'All 9 metrics', ur: 'تمام 9 پیمانے' },
    avg4w: { en: '4-week average', ur: '4 ہفتے کی اوسط' },
    thisWeek: { en: 'this week', ur: 'اس ہفتے' },
    higher: { en: 'higher than usual', ur: 'معمول سے زیادہ' },
    lower: { en: 'lower than usual', ur: 'معمول سے کم' },
    same: { en: 'about usual', ur: 'تقریباً معمول' },
    noDriving: { en: 'No driving record yet', ur: 'ڈرائیونگ کا ریکارڈ ابھی نہیں' },
    noDrivingBody: { en: 'A score appears after the first full week of driving.', ur: 'ڈرائیونگ کے پہلے مکمل ہفتے کے بعد اسکور آئے گا۔' },
    drivingNote: { en: 'Driving is evidence, not a verdict.', ur: 'ڈرائیونگ ثبوت ہے، فیصلہ نہیں۔' },
    /* face */
    todayCheck: { en: 'Today\'s check', ur: 'آج کی جانچ' },
    verified: { en: 'Verified', ur: 'تصدیق شدہ' },
    verifiedByEmployer: { en: 'Verified by you', ur: 'آپ نے تصدیق کی' },
    flag: { en: 'Flag', ur: 'نشان' },
    notYet: { en: 'No check yet today', ur: 'آج ابھی جانچ نہیں ہوئی' },
    history: { en: 'Recent checks', ur: 'حالیہ جانچیں' },
    gaps: { en: 'Gaps in 14 days', ur: '14 دن میں خالی' },
    gapsNone: { en: 'No gaps in the last 14 days', ur: 'پچھلے 14 دن میں کوئی خالی نہیں' },
    gapsSome: { en: 'days without a check in the last 14', ur: 'پچھلے 14 دن میں بغیر جانچ کے دن' },
    noFace: { en: 'No face checks yet', ur: 'چہرے کی جانچ ابھی نہیں' },
    noFaceBody: { en: 'They start once face checks are switched on for the driver.', ur: 'ڈرائیور کے لیے جانچ چالو ہونے پر شروع ہوں گی۔' },
    flagHelp: { en: 'A flag is evidence only. You decide what it means.', ur: 'نشان صرف ثبوت ہے۔ مطلب آپ طے کرتے ہیں۔' },
    /* checklist-run */
    stepsAnswered: { en: 'Steps answered', ur: 'جوابات' },
    photos: { en: 'Photos', ur: 'تصاویر' },
    missing: { en: 'Missing required steps', ur: 'رہ جانے والے ضروری مراحل' },
    missingNone: { en: 'All required steps answered', ur: 'تمام ضروری مراحل مکمل' },
    required: { en: 'Required', ur: 'ضروری' },
    notAnswered: { en: 'Not answered', ur: 'جواب نہیں' },
    stDone: { en: 'Done', ur: 'مکمل' },
    stGaps: { en: 'Done with gaps', ur: 'کمی کے ساتھ مکمل' },
    stMissed: { en: 'Missed', ur: 'رہ گئی' },
    stProg: { en: 'In progress', ur: 'جاری' },
    noChecklist: { en: 'Checklist not found', ur: 'چیک لسٹ نہیں ملی' },
    photoOf: { en: 'Photo', ur: 'تصویر' },
    pausePoint: { en: 'Pause point', ur: 'وقفے کا مقام' },
    /* generic */
    errTitle: { en: 'This page could not be shown', ur: 'یہ صفحہ نہیں دکھایا جا سکا' },
    errBody: { en: 'Go back and try again.', ur: 'واپس جائیں اور دوبارہ کوشش کریں۔' },
    back: { en: 'Back', ur: 'واپس' },
    fuelFill: { en: 'Fuel fill', ur: 'ایندھن' },
    openVehicle: { en: 'Open car', ur: 'گاڑی کھولیں' }
  };

  /* day-class marks: glyph + label + tone (never colour alone) */
  var CLS = {
    present: { g: '✓', tone: 'ok', l: { en: 'Present', ur: 'حاضر' } },
    late: { g: '◔', tone: 'warn', l: { en: 'Late', ur: 'تاخیر' } },
    presentLate: { g: '✓◔', tone: 'warn', l: { en: 'Present, late', ur: 'حاضر، دیر سے' } },
    noShow: { g: '✕', tone: 'urgent', l: { en: 'No-show', ur: 'غیر حاضر (بغیر اطلاع)' } },
    rest: { g: '–', tone: 'neutral', l: { en: 'Rest day', ur: 'چھٹی' } },
    holiday: { g: '★', tone: 'info', l: { en: 'Holiday', ur: 'تعطیل' } },
    leave: { g: 'L', tone: 'info', l: { en: 'Leave', ur: 'رخصت' } },
    absent: { g: 'A', tone: 'urgent', l: { en: 'Absent', ur: 'غیر حاضر' } },
    half: { g: '½', tone: 'warn', l: { en: 'Half day', ur: 'آدھا دن' } },
    orderViolation: { g: '!', tone: 'urgent', l: { en: 'Order broken', ur: 'ترتیب ٹوٹی' } }
  };
  var CLS_ORDER = ['present', 'late', 'presentLate', 'noShow', 'absent', 'half', 'leave', 'holiday', 'rest', 'orderViolation'];

  var KIND = {
    duty: { g: '●', l: { en: 'Duty', ur: 'ڈیوٹی' } },
    trip: { g: '➜', l: { en: 'Trip', ur: 'سفر' } },
    stop: { g: '■', l: { en: 'Stop', ur: 'ٹھہراؤ' } },
    checklist: { g: '☑', l: { en: 'Checklist', ur: 'چیک لسٹ' } },
    errand: { g: '✉', l: { en: 'Errand', ur: 'کام' } },
    fuel: { g: '⛽', l: { en: 'Fuel', ur: 'ایندھن' } },
    face: { g: '☺', l: { en: 'Face check', ur: 'چہرے کی جانچ' } },
    flag: { g: '⚑', l: { en: 'Flag', ur: 'نشان' } },
    correction: { g: '✎', l: { en: 'Correction', ur: 'درستی' } }
  };

  /* ---------- helpers ---------- */
  function T(d) {
    if (d == null) return '';
    if (typeof d === 'string' || typeof d === 'number') return String(d);
    if (window.MD && typeof MD.t === 'function') { try { return MD.t(d) || ''; } catch (e) { /* fall through */ } }
    var lang = (window.MD && MD.lang) || 'en';
    return d[lang] || d.en || '';
  }
  function st(k) { return T(S[k]); }
  function el(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null && text !== '') n.textContent = text;
    return n;
  }
  function add(parent) {
    for (var i = 1; i < arguments.length; i++) { if (arguments[i]) parent.appendChild(arguments[i]); }
    return parent;
  }
  function num(n) {
    if (n == null || isNaN(n)) return '–';
    return String(Math.round(n * 10) / 10).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }
  function hhmm(t) {
    if (t == null) return '';
    var s = String(t);
    var i = s.indexOf('T');
    if (i >= 0) return s.slice(i + 1, i + 6);
    return s.length > 5 && /^\d{2}:\d{2}/.test(s) ? s.slice(0, 5) : s;
  }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function isoDate(d) { return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()); }
  function parseDate(s) {
    var m = /^(\d{4})-(\d{2})-(\d{2})/.exec(s || '');
    return m ? new Date(+m[1], +m[2] - 1, +m[3]) : null;
  }
  var MONTHS = {
    en: ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'],
    ur: ['جنوری', 'فروری', 'مارچ', 'اپریل', 'مئی', 'جون', 'جولائی', 'اگست', 'ستمبر', 'اکتوبر', 'نومبر', 'دسمبر']
  };
  var WDAYS = {
    en: ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'],
    ur: ['پیر', 'منگل', 'بدھ', 'جمعرات', 'جمعہ', 'ہفتہ', 'اتوار']
  };
  function lang() { return (window.MD && MD.lang) || 'en'; }
  function dateLabel(s) {
    var d = parseDate(s);
    if (!d) return s || '';
    var wd = WDAYS[lang()][(d.getDay() + 6) % 7];
    return wd + ' ' + d.getDate() + ' ' + MONTHS[lang()][d.getMonth()];
  }
  function monthLabel(ym) {
    var m = /^(\d{4})-(\d{2})/.exec(ym || '');
    return m ? MONTHS[lang()][+m[2] - 1] + ' ' + m[1] : (ym || '');
  }
  function shiftDay(s, delta) {
    var d = parseDate(s);
    if (!d) return s;
    d.setDate(d.getDate() + delta);
    return isoDate(d);
  }
  function shiftMonth(ym, delta) {
    var m = /^(\d{4})-(\d{2})/.exec(ym || '');
    if (!m) return ym;
    var d = new Date(+m[1], +m[2] - 1 + delta, 1);
    return d.getFullYear() + '-' + pad(d.getMonth() + 1);
  }
  function go(id, params) { if (window.MD && MD.go) MD.go(id, params || {}); }
  function toast(t) { if (window.MD && MD.toast) MD.toast(t); }
  function query(ctx, id, params) {
    try {
      var d = (ctx && ctx.data) || window.MD_FFI;
      return d && d.query ? d.query(id, params || {}) : null;
    } catch (e) { return null; }
  }
  function mark(tone, glyph, label) {
    var m = el('span', 'day-mark day-tone-' + (tone || 'neutral'));
    add(m, el('span', 'day-mark-g', glyph), el('span', 'day-mark-l', label));
    m.setAttribute('aria-label', label);
    return m;
  }
  function btn(label, kind, onTap, extra) {
    var b = el('button', 'day-btn day-btn-' + (kind || 'secondary') + (extra ? ' ' + extra : ''), label);
    b.type = 'button';
    b.addEventListener('click', function (e) { e.stopPropagation(); if (onTap) onTap(); });
    return b;
  }
  function card(children, tone) {
    var c = el('section', 'day-card' + (tone ? ' day-card-' + tone : ''));
    (children || []).forEach(function (x) { if (x) c.appendChild(x); });
    return c;
  }
  function heading(text, right) {
    var h = el('div', 'day-h');
    add(h, el('h2', 'day-h-t', text));
    if (right) h.appendChild(right);
    return h;
  }
  function page() { var p = el('div', 'day-page'); return p; }
  function empty(title, body) {
    if (window.MD && MD.ui && MD.ui.emptyState) {
      try { return MD.ui.emptyState({ title: title, body: body }); } catch (e) { /* use own */ }
    }
    var e = el('div', 'day-empty');
    add(e, el('div', 'day-empty-t', title), el('div', 'day-empty-b', body));
    return e;
  }
  function navBar(label, onPrev, onNext) {
    var n = el('div', 'day-nav');
    var p = el('button', 'day-nav-b', '‹'); p.type = 'button'; p.setAttribute('aria-label', st('prev'));
    var x = el('button', 'day-nav-b', '›'); x.type = 'button'; x.setAttribute('aria-label', st('next'));
    p.addEventListener('click', onPrev); x.addEventListener('click', onNext);
    var rtl = lang() === 'ur';
    add(n, rtl ? x : p, el('div', 'day-nav-l', label), rtl ? p : x);
    return n;
  }
  function linkChip(label, onTap) {
    var b = el('button', 'day-chip', label);
    b.type = 'button';
    b.addEventListener('click', function (e) { e.stopPropagation(); onTap(); });
    return b;
  }
  function safe(fn) {
    return function (params, ctx) {
      try { return fn(params || {}, ctx || {}); } catch (e) {
        if (window.console) console.error('[day.js]', e);
        var p = page();
        p.appendChild(empty(st('errTitle'), st('errBody')));
        return p;
      }
    };
  }

  /* ---------- fused today status (OW-20) ---------- */
  function fuse(today) {
    if (!today || today.neutral || today.state == null) {
      var neutral = { tone: 'neutral', g: '…', label: st('neutralStatus') };
      var n = today && today.lastSyncMin != null ? ' · ' + st('synced') + ' ' + today.lastSyncMin + ' ' + st('minAgo') : '';
      neutral.sub = (today && today.place ? T(today.place) : '') + n;
      return neutral;
    }
    var s = String(today.state);
    var tone = 'ok', g = '●', label = s;
    var map = {
      off: ['neutral', '○', st('off')], offDuty: ['neutral', '○', st('off')],
      rest: ['neutral', '–', st('rest')], restDay: ['neutral', '–', st('rest')],
      moving: ['ok', '➜', st('on') + ' · ' + st('moving')],
      stopped: ['ok', '■', st('on') + ' · ' + st('stopped')],
      waiting: ['info', '◷', st('on') + ' · ' + st('waiting')],
      notStarted: ['urgent', '!', st('notStarted')],
      openPastCap: ['urgent', '!', st('openCap')],
      unknown: ['neutral', '…', st('unknown')]
    };
    if (map[s]) { tone = map[s][0]; g = map[s][1]; label = map[s][2]; }
    else if (/^on/i.test(s)) { label = st('on'); }
    var sub = [];
    if (today.place) sub.push(T(today.place));
    if (today.verdict === 'late' || (today.lateMin && today.lateMin > 0)) {
      tone = tone === 'ok' ? 'warn' : tone;
      sub.push((today.lateMin != null ? today.lateMin + ' ' + st('min') + ' ' : '') + st('late'));
    } else if (today.verdict === 'present') { sub.push(st('present')); }
    if (today.lastSyncMin != null) sub.push(st('synced') + ' ' + today.lastSyncMin + ' ' + st('minAgo'));
    return { tone: tone, g: g, label: label, sub: sub.join(' · ') };
  }
  function statusCard(today) {
    var f = fuse(today);
    var c = el('div', 'day-status day-tone-' + f.tone);
    var g = el('div', 'day-status-g', f.g);
    var tx = el('div', 'day-status-tx');
    add(tx, el('div', 'day-status-l', f.label), f.sub ? el('div', 'day-status-s', f.sub) : null);
    add(c, g, tx);
    return c;
  }

  /* ---------- local corrections (prototype: kept in memory per date) ---------- */
  var corrections = {};

  /* ================= PAGE: day ================= */
  function renderDay(params, ctx) {
    var v = query(ctx, 'day', params.date ? { date: params.date } : {});
    var date = params.date || (v && v.date) || isoDate(new Date());
    var p = page();
    var showDate = (v && v.date) || date;

    p.appendChild(navBar(dateLabel(showDate),
      function () { go('day', { date: shiftDay(showDate, -1) }); },
      function () { go('day', { date: shiftDay(showDate, 1) }); }));

    /* thing 1: fused status + cross-links */
    var today = v ? v.today : null;
    var chips = el('div', 'day-chips');
    var onDuty = today && !today.neutral && /^(moving|stopped|waiting|on|openPastCap)/i.test(String(today.state || ''));
    var liveChip = linkChip(onDuty ? st('openLive') : st('live'), function () { go('live', {}); });
    if (!onDuty) liveChip.classList.add('day-chip-dim');
    add(chips, liveChip,
      linkChip(st('openMonth'), function () { go('month', { month: showDate.slice(0, 7) }); }),
      linkChip(st('openDriving'), function () { go('driving', {}); }),
      linkChip(st('openFace'), function () { go('face-checks', {}); }));
    p.appendChild(card([statusCard(today), chips]));

    /* thing 2: timeline */
    var events = (v && v.events ? v.events.slice() : []);
    (corrections[showDate] || []).forEach(function (c) { events.push(c); });
    events.sort(function (a, b) { return hhmm(a.time) < hhmm(b.time) ? -1 : hhmm(a.time) > hhmm(b.time) ? 1 : 0; });
    var tl = el('div', 'day-tl');
    if (!events.length) {
      tl.appendChild(empty(st('noEvents'), st('noEventsBody')));
    } else {
      events.forEach(function (ev) { tl.appendChild(timelineRow(ev)); });
    }
    var corrBtn = btn(st('correct'), 'secondary', function () { openCorrection(p, showDate, ctx); }, 'day-btn-small');
    p.appendChild(card([heading(st('timeline')), tl, el('div', 'day-corr-slot'), corrBtn]));

    /* thing 3: day evidence link */
    var evCount = v && v.evidenceCount != null ? v.evidenceCount : events.length;
    var evBody = el('div', 'day-evidence');
    evBody.hidden = true;
    var evBtn = btn(st('evidence') + ' (' + evCount + ')', 'secondary', function () {
      evBody.hidden = !evBody.hidden;
      evBtn.textContent = evBody.hidden ? st('evidence') + ' (' + evCount + ')' : st('evidenceHide');
      if (!evBody.hidden && !evBody.firstChild) fillEvidence(evBody, events);
    });
    evBtn.classList.add('day-btn-block');
    p.appendChild(card([evBtn, evBody]));
    return p;
  }

  function eventTarget(ev) {
    var go_ = ev.go;
    if (go_ && go_[0]) return go_;
    var id = ev.id || ev.refId || (ev.go && ev.go[1] && ev.go[1].id);
    if (ev.kind === 'checklist') return ['checklist-run', { id: id || 'c1' }];
    if (ev.kind === 'fuel') return ['vehicle', { id: ev.vehicleId || id || 'v1' }];
    if (ev.kind === 'trip') return ['trip', { id: id || 't1' }];
    if (ev.kind === 'flag') return ['flag', { id: id }];
    if (ev.kind === 'face') return ['face-checks', {}];
    return null;
  }
  function routeFor(ev) {
    var t = eventTarget(ev);
    if (!t) return null;
    /* B5: checklist rows open checklist-run; fuel rows open vehicle */
    if (ev.kind === 'checklist' && t[0] !== 'checklist-run') t = ['checklist-run', t[1] || { id: ev.id }];
    if (ev.kind === 'fuel' && t[0] !== 'vehicle') t = ['vehicle', t[1] || { id: ev.vehicleId || 'v1' }];
    return t;
  }
  function timelineRow(ev) {
    var k = KIND[ev.kind] || KIND.duty;
    var route = routeFor(ev);
    var row = el(route ? 'button' : 'div', 'day-row' + (route ? ' day-row-tap' : '') + (ev.kind === 'correction' ? ' day-row-corr' : ''));
    if (route) { row.type = 'button'; row.addEventListener('click', function () { go(route[0], route[1]); }); }
    var tm = el('div', 'day-row-time', hhmm(ev.time));
    var dot = el('div', 'day-row-dot', k.g);
    var body = el('div', 'day-row-body');
    add(body, el('div', 'day-row-title', T(ev.title) || T(k.l)));
    if (ev.sub) body.appendChild(el('div', 'day-row-sub', T(ev.sub)));
    if (ev.mark) {
      var tone = ev.mark.tone || ev.markTone || 'neutral';
      var lbl = typeof ev.mark === 'object' ? T(ev.mark.label || ev.mark) : T(ev.mark);
      if (typeof ev.mark === 'string' && /^(ok|warn|urgent|info|neutral)$/.test(ev.mark)) { tone = ev.mark; lbl = T(k.l); }
      body.appendChild(mark(tone, k.g, lbl));
    }
    add(row, tm, dot, body);
    if (route) row.appendChild(el('div', 'day-row-chev', lang() === 'ur' ? '‹' : '›'));
    return row;
  }
  function fillEvidence(host, events) {
    host.appendChild(el('div', 'day-note', st('evidenceNote')));
    if (!events.length) { host.appendChild(el('div', 'day-note', st('noEvents'))); return; }
    events.forEach(function (ev) {
      var k = KIND[ev.kind] || KIND.duty;
      var r = el('div', 'day-ev');
      add(r, el('span', 'day-ev-t', hhmm(ev.time)), el('span', 'day-ev-k', T(k.l)),
        el('span', 'day-ev-v', [T(ev.title), ev.sub ? T(ev.sub) : ''].filter(Boolean).join(' · ')));
      host.appendChild(r);
    });
  }
  function openCorrection(pageEl, date, ctx) {
    var slot = pageEl.querySelector('.day-corr-slot');
    if (!slot || slot.firstChild) return;
    var f = el('div', 'day-form');
    var why = el('textarea', 'day-input'); why.rows = 2; why.placeholder = st('correctWhy'); why.setAttribute('aria-label', st('correctWhy'));
    var from = el('input', 'day-input'); from.type = 'time'; from.setAttribute('aria-label', st('correctStart'));
    var to = el('input', 'day-input'); to.type = 'time'; to.setAttribute('aria-label', st('correctEnd'));
    var err = el('div', 'day-err'); err.hidden = true;
    var actions = el('div', 'day-actions');
    add(actions,
      btn(st('correctSave'), 'primary', function () {
        var w = (why.value || '').trim(), x = { start: from.value || '', end: to.value || '' };
        if (!w || (!x.start && !x.end)) { err.textContent = st('correctNeed'); err.hidden = false; return; }
        var done = function () {
          /* the owner's correction is a command: the core writes it as a new record beside the original (WF-04) */
          var cmd = { cmd: 'correct_day', date: date, reason: w };
          if (x.start) cmd.start = x.start;
          if (x.end) cmd.end = x.end;
          var r = null;
          try { r = ctx && ctx.data && ctx.data.handle ? ctx.data.handle(cmd) : null; } catch (e) { r = { ok: false, error: String(e) }; }
          if (r && r.ok === false) { err.textContent = String(r.error || st('correctNeed')); err.hidden = false; return; }
          toast(st('correctDone'));
          if (window.MD && MD.rerender) MD.rerender();
        };
        if (window.MD && MD.confirm) {
          Promise.resolve(MD.confirm({ title: st('correctTitle'), body: st('correctBody'), confirmLabel: st('correctSave'), money: false }))
            .then(function (ok) { if (ok) done(); });
        } else { done(); }
      }),
      btn(st('cancel'), 'secondary', function () { slot.innerHTML = ''; }));
    add(f, why, from, to, err, actions);
    slot.appendChild(f);
    why.focus();
  }
  S.correction = { en: 'Correction', ur: 'درستی' };

  /* ================= PAGE: month ================= */
  var fetched = {};
  function renderMonth(params, ctx) {
    var v = query(ctx, 'month', params.month ? { month: params.month } : {});
    var ym = params.month || (v && v.month) || isoDate(new Date()).slice(0, 7);
    var p = page();
    p.appendChild(navBar(monthLabel(ym),
      function () { go('month', { month: shiftMonth(ym, -1) }); },
      function () { go('month', { month: shiftMonth(ym, 1) }); }));
    if (!v || !v.days) { p.appendChild(empty(st('noMonth'), st('noEventsBody'))); return p; }

    var archived = !!v.archived && !fetched[ym];

    /* thing 1: grid */
    var grid = el('div', 'day-grid');
    WDAYS[lang()].forEach(function (w) { grid.appendChild(el('div', 'day-grid-h', w)); });
    var first = parseDate(v.days[0] && v.days[0].date) || parseDate(ym + '-01');
    var lead = first ? (first.getDay() + 6) % 7 : 0;
    for (var i = 0; i < lead; i++) grid.appendChild(el('div', 'day-cell-gap'));
    v.days.forEach(function (d) {
      var c = d.cls ? CLS[d.cls] : null;
      var dn = parseDate(d.date);
      var cell = el('button', 'day-cell day-tone-' + (c ? c.tone : 'neutral') + (c ? '' : ' day-cell-none'));
      cell.type = 'button';
      var label = (dn ? dn.getDate() : '') + ' ' + (c ? T(c.l) : st('neutralStatus')) + (d.lateData ? ' · ' + st('lateData') : '');
      cell.setAttribute('aria-label', label);
      add(cell, el('span', 'day-cell-n', dn ? String(dn.getDate()) : ''),
        el('span', 'day-cell-g', c ? c.g : '·'),
        d.lateData ? el('span', 'day-cell-late', '◷') : null);
      cell.addEventListener('click', function () { go('day', { date: d.date }); });
      grid.appendChild(cell);
    });
    var gridCard = card([grid]);
    if (archived) gridCard.classList.add('day-card-archived');
    p.appendChild(gridCard);

    /* thing 2: legend counts */
    var counts = v.counts || {};
    var lg = el('div', 'day-legend');
    var keys = CLS_ORDER.filter(function (k) { return counts[k] != null && counts[k] > 0 || (k === 'present' && counts[k] != null); });
    Object.keys(counts).forEach(function (k) { if (keys.indexOf(k) < 0 && CLS[k]) keys.push(k); });
    keys.forEach(function (k) {
      var c = CLS[k]; if (!c) return;
      var it = el('div', 'day-legend-i day-tone-' + c.tone);
      add(it, el('span', 'day-legend-g', c.g), el('span', 'day-legend-l', T(c.l)), el('span', 'day-legend-n', num(counts[k])));
      lg.appendChild(it);
    });
    var anyLate = v.days.some(function (d) { return d.lateData; });
    p.appendChild(card([heading(st('legend')), lg,
      anyLate ? el('div', 'day-note', '◷ ' + st('lateData')) : null]));

    /* thing 3: archive fetch */
    if (v.archived) {
      var box = el('div', 'day-archive');
      var stateMark = mark(archived ? 'neutral' : 'ok', archived ? '▣' : '✓', archived ? st('archiveIn') : st('archiveOnPhone'));
      if (archived) {
        var fb = btn(st('archiveFetch'), 'primary', function () {
          fb.disabled = true; fb.textContent = st('archiveFetching');
          setTimeout(function () { fetched[ym] = true; toast(st('archiveFetched')); if (window.MD && MD.rerender) MD.rerender(); }, 700);
        });
        add(box, el('div', 'day-archive-t', st('archiveTitle')), el('div', 'day-note', st('archiveBody')), stateMark, fb);
      } else {
        add(box, stateMark, el('div', 'day-note', st('archiveFetched')));
      }
      p.appendChild(card([box]));
    }
    return p;
  }

  /* ================= PAGE: trip ================= */
  function renderTrip(params, ctx) {
    var v = query(ctx, 'trip', { id: params.id });
    var p = page();
    if (!v) { p.appendChild(empty(st('noTrip'), st('errBody'))); return p; }

    /* thing 1: route / stops */
    var list = el('div', 'day-stops');
    var stops = v.stops || [];
    add(list, stopRow('◉', hhmm(v.start), st('started'), null));
    stops.forEach(function (s) {
      list.appendChild(stopRow('■', hhmm(s.time), T(s.place), s.waitingMin));
    });
    add(list, stopRow('◎', hhmm(v.end), st('ended'), null));
    p.appendChild(card([heading(st('route')), list]));

    /* thing 2: distance, partial, method */
    var dist = el('div', 'day-dist');
    add(dist, el('div', 'day-big', v.km != null ? num(v.km) + ' km' : '–'),
      v.partial == null ? mark('neutral', '…', st('neutralStatus')) :
        v.partial ? mark('warn', '◐', st('partial')) : mark('ok', '●', st('full')));
    var kids = [heading(st('distance')), dist];
    if (v.partial) kids.push(el('div', 'day-note', st('partialNote')));
    var m = v.method || {};
    var total = (m.matched || 0) + (m.interpolated || 0) + (m.unmatched || 0);
    if (total > 0) {
      var bar = el('div', 'day-bar');
      [['matched', 'ok'], ['interpolated', 'warn'], ['unmatched', 'neutral']].forEach(function (x) {
        var n = m[x[0]] || 0;
        if (!n) return;
        var seg = el('div', 'day-bar-s day-bar-' + x[1]);
        seg.style.flexGrow = String(n);
        bar.appendChild(seg);
      });
      kids.push(bar);
      [['matched', 'ok', '●'], ['interpolated', 'warn', '◐'], ['unmatched', 'neutral', '○']].forEach(function (x) {
        var r = el('div', 'day-kv');
        add(r, mark(x[1], x[2], st(x[0])), el('span', 'day-kv-v', num(m[x[0]] || 0)));
        kids.push(r);
      });
    }
    p.appendChild(card(kids));

    /* thing 3: purpose / passengers */
    var pp = el('div', 'day-kvs');
    pp.appendChild(kv(st('purpose'), v.purpose != null && v.purpose !== '' ? T(v.purpose) : st('notSaid')));
    var pax = v.passengers;
    pp.appendChild(kv(st('passengers'), pax == null || pax === '' ? st('notSaid') : (Array.isArray(pax) ? pax.map(T).join(', ') : T(pax))));
    p.appendChild(card([pp]));
    return p;
  }
  function stopRow(g, time, title, waiting) {
    var r = el('div', 'day-stop');
    var body = el('div', 'day-stop-b');
    add(body, el('div', 'day-stop-t', title));
    if (waiting) body.appendChild(el('div', 'day-row-sub', st('waitedMin') + ' ' + waiting + ' ' + st('min')));
    add(r, el('div', 'day-row-time', time), el('div', 'day-row-dot', g), body);
    return r;
  }
  function kv(k, val) {
    var r = el('div', 'day-kv');
    add(r, el('span', 'day-kv-k', k), el('span', 'day-kv-v', val));
    return r;
  }

  /* ================= PAGE: live ================= */
  function renderLive(params, ctx) {
    var v = query(ctx, 'live', {});
    var p = page();
    var onDuty = v && v.onDuty;
    var hasPoint = v && v.point && v.point.lat != null;
    var stale = hasPoint && v.ageSec != null && v.ageSec > 120;

    /* thing 1: map with point and ring */
    var mapBox = el('div', 'day-map');
    if (!v) {
      mapBox.appendChild(empty(st('neutralStatus'), st('noEventsBody')));
    } else if (!onDuty) {
      mapBox.classList.add('day-map-off');
      mapBox.appendChild(empty(st('liveNotOffered'), st('liveOffBody')));
    } else if (!hasPoint) {
      mapBox.classList.add('day-map-off');
      mapBox.appendChild(empty(st('liveNoFix'), st('liveNoFixBody')));
    } else {
      var acc = v.accM != null ? v.accM : 30;
      var r = Math.max(14, Math.min(70, 14 + acc / 3));
      var ns = 'http://www.w3.org/2000/svg';
      var svg = document.createElementNS(ns, 'svg');
      svg.setAttribute('viewBox', '0 0 200 140'); svg.setAttribute('class', 'day-map-svg');
      svg.setAttribute('role', 'img'); svg.setAttribute('aria-label', st('live'));
      var i, ln;
      /* md-x-int-maps-pack: tile layer (MOV-038): the roads round the point from the phone's own disk; without them the sketch grid stays. */
      var tileLayer = window.MDTiles ? MDTiles.layer({ lat: v.point.lat, lng: v.point.lng, spanLat: 0.012, width: 200, height: 140 }) : null;
      if (tileLayer) svg.appendChild(tileLayer);
      for (i = 1; i < 6 && !tileLayer; i++) {
        ln = document.createElementNS(ns, 'line');
        ln.setAttribute('x1', String(i * 33)); ln.setAttribute('x2', String(i * 33)); ln.setAttribute('y1', '0'); ln.setAttribute('y2', '140'); ln.setAttribute('class', 'day-map-grid');
        svg.appendChild(ln);
      }
      for (i = 1; i < 4 && !tileLayer; i++) {
        ln = document.createElementNS(ns, 'line');
        ln.setAttribute('y1', String(i * 35)); ln.setAttribute('y2', String(i * 35)); ln.setAttribute('x1', '0'); ln.setAttribute('x2', '200'); ln.setAttribute('class', 'day-map-grid');
        svg.appendChild(ln);
      }
      var ring = document.createElementNS(ns, 'circle');
      ring.setAttribute('cx', '100'); ring.setAttribute('cy', '70'); ring.setAttribute('r', String(r));
      ring.setAttribute('class', 'day-map-ring' + (stale ? ' day-map-ring-stale' : ''));
      var dot = document.createElementNS(ns, 'circle');
      dot.setAttribute('cx', '100'); dot.setAttribute('cy', '70'); dot.setAttribute('r', '6');
      dot.setAttribute('class', 'day-map-dot' + (stale ? ' day-map-dot-stale' : ''));
      add(svg, ring, dot);
      mapBox.appendChild(svg);
    }
    p.appendChild(card([mapBox]));

    /* thing 2: staleness */
    var m;
    if (!v) m = mark('neutral', '…', st('neutralStatus'));
    else if (!onDuty) m = mark('neutral', '○', st('liveNotOffered'));
    else if (!hasPoint) m = mark('neutral', '…', st('liveNoFix'));
    else if (stale) m = mark('warn', '◔', st('liveStale'));
    else m = mark('ok', '●', st('liveNow'));
    var info = [m];
    if (onDuty && hasPoint) {
      info.push(kv(st('ageLabel'), v.ageSec != null ? (v.ageSec >= 120 ? Math.round(v.ageSec / 60) + ' ' + st('min') + ' ' + st('minAgo') : v.ageSec + ' ' + st('sAgo')) : st('notSaid')));
      info.push(kv(st('accuracy'), v.accM != null ? '± ' + num(v.accM) + ' m' : st('notSaid')));
      if (stale) info.push(el('div', 'day-note', st('liveStaleNote')));
      /* md-x-int-maps-pack: "Near X, on Y road" from the phone's own place index (MOV-048); nothing when the phone has none. */
      var near = window.MDTiles && v.point ? MDTiles.describe(v.point.lat, v.point.lng) : '';
      if (near) info.push(el('div', 'day-note', near));
    }
    p.appendChild(card(info));

    /* thing 3: call */
    var callRow = el('div', 'day-actions');
    callRow.appendChild(btn(st('call'), 'primary', function () { toast(st('calling')); }));
    p.appendChild(card([callRow]));
    return p;
  }

  /* ================= PAGE: driving ================= */
  function renderDriving(params, ctx) {
    var v = query(ctx, 'driving', {});
    var p = page();
    if (!v || v.score == null || !v.metrics || !v.metrics.length) {
      p.appendChild(empty(st('noDriving'), st('noDrivingBody')));
      return p;
    }
    /* thing 1: weekly score */
    var sc = el('div', 'day-score');
    add(sc, el('div', 'day-big', num(v.score)), el('div', 'day-score-s', st('outOf')));
    var prev = el('div', 'day-prev');
    (v.prevScores || []).forEach(function (x) {
      var b = el('div', 'day-prev-b');
      var bar = el('div', 'day-prev-bar');
      bar.style.height = Math.max(4, Math.min(100, x == null ? 4 : x)) + '%';
      add(b, bar, el('div', 'day-prev-n', x == null ? '–' : num(x)));
      prev.appendChild(b);
    });
    p.appendChild(card([heading(st('weekScore') + (v.week ? ' · ' + v.week : '')), sc,
      (v.prevScores && v.prevScores.length) ? el('div', 'day-note', st('last4')) : null, prev,
      el('div', 'day-note', st('drivingNote'))]));

    /* thing 2: biggest change */
    var metrics = v.metrics;
    var big = null;
    metrics.forEach(function (m) {
      if (m.key === v.biggest) big = m;
    });
    if (!big) {
      var best = -1;
      metrics.forEach(function (m) {
        if (m.value != null && m.avg4w != null) {
          var d = Math.abs(m.value - m.avg4w) / (Math.abs(m.avg4w) || 1);
          if (d > best) { best = d; big = m; }
        }
      });
    }
    if (big) p.appendChild(card([heading(st('biggest')), metricRow(big, true)], 'highlight'));

    /* thing 3: all 9 */
    var all = el('div', 'day-metrics');
    metrics.forEach(function (m) { all.appendChild(metricRow(m, false)); });
    p.appendChild(card([heading(st('allMetrics')), all]));
    return p;
  }
  function metricRow(m, large) {
    var r = el('div', 'day-metric' + (large ? ' day-metric-l' : ''));
    var dirKey = 'same', glyph = '=', tone = 'neutral';
    if (m.value != null && m.avg4w != null) {
      var diff = m.value - m.avg4w;
      var th = Math.abs(m.avg4w) * 0.1 || 0.5;
      if (diff > th) { dirKey = 'higher'; glyph = '▲'; tone = 'warn'; }
      else if (diff < -th) { dirKey = 'lower'; glyph = '▼'; tone = 'info'; }
    }
    var top = el('div', 'day-metric-top');
    add(top, el('span', 'day-metric-k', T(m.label)), mark(tone, glyph, st(dirKey)));
    var vals = el('div', 'day-metric-vals');
    var unit = m.unit ? ' ' + T(m.unit) : '';
    add(vals,
      el('span', 'day-metric-v', m.value != null ? num(m.value) + unit : '–'),
      el('span', 'day-metric-a', st('avg4w') + ': ' + (m.avg4w != null ? num(m.avg4w) + unit : '–')));
    var maxv = Math.max(m.value || 0, m.avg4w || 0) || 1;
    var bars = el('div', 'day-metric-bars');
    var b1 = el('div', 'day-metric-bar day-metric-bar-now'); b1.style.width = Math.round(((m.value || 0) / maxv) * 100) + '%';
    var b2 = el('div', 'day-metric-bar day-metric-bar-avg'); b2.style.width = Math.round(((m.avg4w || 0) / maxv) * 100) + '%';
    add(bars, b1, b2);
    add(r, top, vals, bars);
    return r;
  }

  /* ================= PAGE: face-checks ================= */
  var FACE = {
    verified: { g: '✓', tone: 'ok', k: 'verified' },
    verifiedByEmployer: { g: '✓✓', tone: 'info', k: 'verifiedByEmployer' },
    flag: { g: '⚑', tone: 'urgent', k: 'flag' }
  };
  function faceMark(s) {
    var f = FACE[s];
    return f ? mark(f.tone, f.g, st(f.k)) : mark('neutral', '…', st('notYet'));
  }
  function renderFace(params, ctx) {
    var v = query(ctx, 'face-checks', {});
    var p = page();
    if (!v) { p.appendChild(empty(st('noFace'), st('noFaceBody'))); return p; }
    var today = v.today || {};
    var kids = [heading(st('todayCheck')), faceMark(today.state)];
    if (today.state === 'flag') kids.push(el('div', 'day-note', st('flagHelp')));
    p.appendChild(card(kids, today.state === 'flag' ? 'urgent' : null));

    var list = el('div', 'day-list');
    var items = v.list || [];
    if (!items.length) list.appendChild(empty(st('noFace'), st('noFaceBody')));
    items.forEach(function (it) {
      var r = el('div', 'day-facerow');
      add(r, el('div', 'day-facerow-d', dateLabel(it.date) + (it.time ? ' · ' + hhmm(it.time) : '')), faceMark(it.state));
      list.appendChild(r);
    });
    p.appendChild(card([heading(st('history')), list]));

    var g = v.gaps14;
    var gk = [heading(st('gaps'))];
    if (g == null) gk.push(mark('neutral', '…', st('neutralStatus')));
    else gk.push(g === 0 ? mark('ok', '✓', st('gapsNone')) : mark('warn', '◔', num(g) + ' ' + st('gapsSome')));
    p.appendChild(card(gk));
    return p;
  }

  /* ================= PAGE: checklist-run (B5) ================= */
  function renderChecklist(params, ctx) {
    var v = query(ctx, 'checklist-run', { id: params.id });
    var p = page();
    if (!v) { p.appendChild(empty(st('noChecklist'), st('errBody'))); return p; }
    var stMap = {
      done: ['ok', '✓', 'stDone'], done_with_gaps: ['warn', '◔', 'stGaps'],
      missed: ['urgent', '✕', 'stMissed'], in_progress: ['info', '◷', 'stProg']
    };
    var s = stMap[v.state] || ['neutral', '…', null];
    var steps = v.steps || [];
    var missing = steps.filter(function (x) { return x.missing || (x.required && (x.answer == null || x.answer === '') && !x.photo); });
    var photos = steps.filter(function (x) { return x.photo; });

    /* thing 1: steps answered */
    var head = el('div', 'day-dist');
    add(head, mark(s[0], s[1], s[2] ? st(s[2]) : st('neutralStatus')));
    if (v.pausePoint) head.appendChild(el('span', 'day-note', st('pausePoint') + ': ' + T(v.pausePoint)));
    var list = el('div', 'day-list');
    steps.forEach(function (x, i) {
      var isMiss = missing.indexOf(x) >= 0;
      var r = el('div', 'day-step' + (isMiss ? ' day-step-miss' : ''));
      var ans = x.answer == null || x.answer === '' ? (x.photo ? '📷' : st('notAnswered')) : (typeof x.answer === 'boolean' ? (x.answer ? '✓' : '✕') : T(x.answer));
      add(r, el('div', 'day-step-n', String(i + 1)),
        (function () {
          var b = el('div', 'day-step-b');
          add(b, el('div', 'day-row-title', T(x.label)), el('div', 'day-row-sub', ans + (x.required ? ' · ' + st('required') : '')));
          return b;
        })(),
        isMiss ? mark('urgent', '!', st('notAnswered')) : null);
      list.appendChild(r);
    });
    p.appendChild(card([heading(T(v.title) || st('checklist')), head, list, el('div', 'day-note', st('stepsAnswered') + ': ' + (steps.length - missing.length) + ' / ' + steps.length)]));

    /* thing 2: photos */
    var ph = el('div', 'day-photos');
    if (!photos.length) ph.appendChild(el('div', 'day-note', st('noEventsBody')));
    photos.forEach(function (x) {
      var f = el('div', 'day-photo');
      if (typeof x.photo === 'string' && /^(data:|https?:|\.|\/|[\w-]+\.(png|jpe?g|webp|svg))/i.test(x.photo)) {
        var im = el('img', 'day-photo-i'); im.src = x.photo; im.alt = T(x.label);
        im.addEventListener('error', function () { im.remove(); f.insertBefore(el('div', 'day-photo-ph', '📷'), f.firstChild); });
        f.appendChild(im);
      } else { f.appendChild(el('div', 'day-photo-ph', '📷')); }
      f.appendChild(el('div', 'day-photo-c', T(x.label)));
      ph.appendChild(f);
    });
    p.appendChild(card([heading(st('photos') + ' (' + photos.length + ')'), ph]));

    /* thing 3: missing required steps */
    var mk = [heading(st('missing'))];
    if (!missing.length) mk.push(mark('ok', '✓', st('missingNone')));
    else missing.forEach(function (x) { mk.push(el('div', 'day-miss-row', '! ' + T(x.label))); });
    p.appendChild(card(mk, missing.length ? 'urgent' : null));
    return p;
  }

  /* ---------- CSS ---------- */
  var css = [
    '.day-page{display:flex;flex-direction:column;gap:var(--sp-3);padding:var(--sp-3);color:var(--c-text);font-family:var(--font-ui);font-size:var(--fs-m);line-height:var(--lh-body)}',
    '[dir=rtl] .day-page{font-family:var(--font-urdu),var(--font-ui)}',
    '.day-card{background:var(--c-surface);border:1px solid var(--c-border);border-radius:var(--radius-m);padding:var(--sp-3);display:flex;flex-direction:column;gap:var(--sp-2);box-shadow:var(--shadow-1)}',
    '.day-card-urgent{border-color:var(--c-urgent);border-width:2px}',
    '.day-card-highlight{border-color:var(--c-primary);border-width:2px}',
    '.day-card-archived .day-grid{opacity:.55}',
    '.day-h{display:flex;justify-content:space-between;align-items:center;gap:var(--sp-2)}',
    '.day-h-t{margin:0;font-size:var(--fs-l);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.day-nav{display:flex;align-items:center;justify-content:space-between;gap:var(--sp-2)}',
    '.day-nav-l{font-size:var(--fs-l);font-weight:var(--fw-strong);text-align:center;flex:1}',
    '.day-nav-b{min-width:var(--tap-min);min-height:var(--tap-min);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);border-radius:var(--radius-m);font-size:var(--fs-xl);cursor:pointer}',
    '.day-nav-b:active{background:var(--c-surface-2)}',
    '.day-btn,.day-chip,.day-row-tap,.day-cell,.day-nav-b{font-family:inherit}',
    '.day-btn,.day-chip,.day-row-tap,.day-cell,.day-nav-b{transition:background var(--dur-fast) var(--ease-out),transform var(--dur-fast) var(--ease-out)}',
    '.day-btn:focus-visible,.day-chip:focus-visible,.day-row-tap:focus-visible,.day-cell:focus-visible,.day-nav-b:focus-visible,.day-input:focus-visible{outline:2px solid var(--c-focus);outline-offset:2px}',
    '.day-btn{min-height:var(--tap-min);padding:0 var(--sp-4);border-radius:var(--radius-m);border:1px solid var(--c-border);font-size:var(--fs-m);font-weight:var(--fw-strong);cursor:pointer}',
    '.day-btn-primary{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary)}',
    '.day-btn-secondary{background:var(--c-surface);color:var(--c-text)}',
    '.day-btn:active{transform:scale(.98)}',
    '.day-btn:disabled{opacity:.6;cursor:default}',
    '.day-btn-block{width:100%}',
    '.day-btn-small{align-self:flex-start}',
    '.day-actions{display:flex;gap:var(--sp-2);flex-wrap:wrap}',
    '.day-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.day-chip{min-height:var(--tap-min);padding:0 var(--sp-3);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface-2);color:var(--c-text);font-size:var(--fs-s);cursor:pointer}',
    '.day-chip-dim{color:var(--c-text-muted)}',
    '.day-status{display:flex;gap:var(--sp-3);align-items:center;padding:var(--sp-3);border-radius:var(--radius-m);background:var(--c-surface-2);border-inline-start:6px solid var(--c-neutral)}',
    '.day-status.day-tone-ok{border-inline-start-color:var(--c-ok)}',
    '.day-status.day-tone-warn{border-inline-start-color:var(--c-warn)}',
    '.day-status.day-tone-urgent{border-inline-start-color:var(--c-urgent)}',
    '.day-status.day-tone-info{border-inline-start-color:var(--c-info)}',
    '.day-status-g{font-size:var(--fs-xl);min-width:32px;text-align:center}',
    '.day-status-l{font-size:var(--fs-l);font-weight:var(--fw-strong)}',
    '.day-status-s{font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.day-mark{display:inline-flex;align-items:center;gap:var(--sp-1);padding:2px var(--sp-2);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface);font-size:var(--fs-s);align-self:flex-start;max-width:100%}',
    '.day-mark-g{font-weight:var(--fw-strong)}',
    '.day-mark.day-tone-ok{border-color:var(--c-ok)}.day-mark.day-tone-warn{border-color:var(--c-warn)}.day-mark.day-tone-urgent{border-color:var(--c-urgent)}.day-mark.day-tone-info{border-color:var(--c-info)}.day-mark.day-tone-neutral{border-color:var(--c-neutral)}',
    '.day-note{font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.day-err{font-size:var(--fs-s);color:var(--c-urgent);font-weight:var(--fw-strong)}',
    '.day-tl{display:flex;flex-direction:column}',
    '.day-row,.day-stop,.day-step{display:flex;gap:var(--sp-2);align-items:flex-start;padding:var(--sp-2) 0;border-bottom:1px solid var(--c-border);background:none;border-left:0;border-right:0;border-top:0;text-align:start;color:var(--c-text);width:100%}',
    '.day-row:last-child,.day-stop:last-child,.day-step:last-child{border-bottom:0}',
    '.day-row-tap{min-height:var(--tap-min);cursor:pointer;font-size:var(--fs-m);font-family:inherit}',
    '.day-row-tap:active{background:var(--c-surface-2)}',
    '.day-row-corr{background:var(--c-surface-2);padding-inline:var(--sp-2);border-radius:var(--radius-s)}',
    '.day-row-time{min-width:48px;font-size:var(--fs-s);color:var(--c-text-muted);padding-top:2px;font-variant-numeric:tabular-nums}',
    '.day-row-dot{min-width:24px;text-align:center}',
    '.day-row-body,.day-stop-b,.day-step-b{flex:1;display:flex;flex-direction:column;gap:2px;min-width:0}',
    '.day-row-title,.day-stop-t{font-weight:var(--fw-strong)}',
    '.day-row-sub{font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.day-row-chev{color:var(--c-text-muted);align-self:center;font-size:var(--fs-l)}',
    '.day-evidence{display:flex;flex-direction:column;gap:var(--sp-1);margin-top:var(--sp-2)}',
    '.day-ev{display:flex;gap:var(--sp-2);font-size:var(--fs-s);padding:var(--sp-1) 0;border-bottom:1px dashed var(--c-border)}',
    '.day-ev-t{min-width:44px;color:var(--c-text-muted)}.day-ev-k{min-width:64px;font-weight:var(--fw-strong)}.day-ev-v{flex:1}',
    '.day-form{display:flex;flex-direction:column;gap:var(--sp-2);margin:var(--sp-2) 0}',
    '.day-input{width:100%;box-sizing:border-box;padding:var(--sp-2) var(--sp-3);min-height:var(--tap-min);border:1px solid var(--c-border);border-radius:var(--radius-m);background:var(--c-surface);color:var(--c-text);font:inherit;font-size:var(--fs-m)}',
    '.day-grid{display:grid;grid-template-columns:repeat(7,1fr);gap:var(--sp-1)}',
    '.day-grid-h{text-align:center;font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '.day-cell{position:relative;min-height:var(--tap-min);display:flex;flex-direction:column;align-items:center;justify-content:center;border:1px solid var(--c-border);border-radius:var(--radius-s);background:var(--c-surface-2);color:var(--c-text);cursor:pointer;padding:2px}',
    '.day-cell.day-tone-ok{border-color:var(--c-ok)}.day-cell.day-tone-warn{border-color:var(--c-warn)}.day-cell.day-tone-urgent{border-color:var(--c-urgent)}.day-cell.day-tone-info{border-color:var(--c-info)}',
    '.day-cell-none{border-style:dashed}',
    '.day-cell:active{background:var(--c-surface)}',
    '.day-cell-n{font-size:var(--fs-xs);color:var(--c-text-muted)}.day-cell-g{font-size:var(--fs-m);font-weight:var(--fw-strong)}',
    '.day-cell-late{position:absolute;top:0;inset-inline-end:2px;font-size:var(--fs-xs)}',
    '.day-legend{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.day-legend-i{display:flex;gap:var(--sp-1);align-items:center;padding:2px var(--sp-2);border:1px solid var(--c-border);border-radius:var(--radius-l);font-size:var(--fs-s)}',
    '.day-legend-i.day-tone-ok{border-color:var(--c-ok)}.day-legend-i.day-tone-warn{border-color:var(--c-warn)}.day-legend-i.day-tone-urgent{border-color:var(--c-urgent)}.day-legend-i.day-tone-info{border-color:var(--c-info)}',
    '.day-legend-n{font-weight:var(--fw-strong)}',
    '.day-archive{display:flex;flex-direction:column;gap:var(--sp-2)}.day-archive-t{font-weight:var(--fw-strong)}',
    '.day-big{font-size:var(--fs-num);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.day-dist{display:flex;align-items:center;gap:var(--sp-3);flex-wrap:wrap}',
    '.day-bar{display:flex;height:12px;border-radius:var(--radius-s);overflow:hidden;background:var(--c-surface-2);gap:2px}',
    '.day-bar-s{min-width:4px}.day-bar-ok{background:var(--c-ok)}.day-bar-warn{background:var(--c-warn)}.day-bar-neutral{background:var(--c-neutral)}',
    '.day-kv{display:flex;justify-content:space-between;align-items:center;gap:var(--sp-2);padding:var(--sp-1) 0}',
    '.day-kv-k{color:var(--c-text-muted)}.day-kv-v{font-weight:var(--fw-strong)}',
    '.day-map{border-radius:var(--radius-m);overflow:hidden;background:var(--c-surface-2);min-height:160px;display:flex;align-items:center;justify-content:center}',
    '.day-map-svg{width:100%;height:auto;display:block}',
    '.day-map-grid{stroke:var(--c-border);stroke-width:1}',
    '.day-map-ring{fill:var(--c-info);fill-opacity:.2;stroke:var(--c-info);stroke-width:2}',
    '.day-map-ring-stale{stroke-dasharray:5 4;fill-opacity:.08;stroke:var(--c-neutral)}',
    '.day-map-dot{fill:var(--c-primary);stroke:var(--c-surface);stroke-width:2}',
    '.day-map-dot-stale{fill:var(--c-neutral)}',
    '@media (prefers-reduced-motion:no-preference){.day-map-ring:not(.day-map-ring-stale){animation:day-pulse 2s var(--ease-in-out) infinite;transform-origin:100px 70px}}',
    '@keyframes day-pulse{0%,100%{opacity:1}50%{opacity:.5}}',
    '.day-score{display:flex;align-items:baseline;gap:var(--sp-2)}.day-score-s{color:var(--c-text-muted);font-size:var(--fs-s)}',
    '.day-prev{display:flex;gap:var(--sp-3);align-items:flex-end;height:80px}',
    '.day-prev-b{flex:1;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;height:100%;gap:2px}',
    '.day-prev-bar{width:100%;background:var(--c-primary);border-radius:var(--radius-s) var(--radius-s) 0 0;min-height:4px}',
    '.day-prev-n{font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '.day-metrics{display:flex;flex-direction:column}',
    '.day-metric{display:flex;flex-direction:column;gap:var(--sp-1);padding:var(--sp-2) 0;border-bottom:1px solid var(--c-border)}',
    '.day-metric:last-child{border-bottom:0}',
    '.day-metric-top{display:flex;justify-content:space-between;align-items:center;gap:var(--sp-2)}',
    '.day-metric-k{font-weight:var(--fw-strong)}',
    '.day-metric-vals{display:flex;justify-content:space-between;font-size:var(--fs-s)}',
    '.day-metric-v{font-weight:var(--fw-strong)}.day-metric-a{color:var(--c-text-muted)}',
    '.day-metric-bars{display:flex;flex-direction:column;gap:2px}',
    '.day-metric-bar{height:6px;border-radius:var(--radius-s)}.day-metric-bar-now{background:var(--c-primary)}.day-metric-bar-avg{background:var(--c-neutral)}',
    '.day-metric-l .day-metric-v{font-size:var(--fs-xl)}',
    '.day-list{display:flex;flex-direction:column}',
    '.day-facerow{display:flex;justify-content:space-between;align-items:center;gap:var(--sp-2);padding:var(--sp-2) 0;border-bottom:1px solid var(--c-border)}',
    '.day-facerow:last-child{border-bottom:0}.day-facerow-d{font-size:var(--fs-s)}',
    '.day-step-n{min-width:24px;height:24px;border-radius:50%;background:var(--c-surface-2);text-align:center;font-size:var(--fs-s);line-height:24px}',
    '.day-step-miss{border-inline-start:4px solid var(--c-urgent);padding-inline-start:var(--sp-2)}',
    '.day-photos{display:grid;grid-template-columns:repeat(2,1fr);gap:var(--sp-2)}',
    '.day-photo{display:flex;flex-direction:column;gap:var(--sp-1)}',
    '.day-photo-i,.day-photo-ph{width:100%;aspect-ratio:4/3;object-fit:cover;border-radius:var(--radius-s);background:var(--c-surface-2);border:1px solid var(--c-border);display:flex;align-items:center;justify-content:center;font-size:var(--fs-xl)}',
    '.day-photo-c{font-size:var(--fs-xs);color:var(--c-text-muted)}',
    '.day-miss-row{font-weight:var(--fw-strong);color:var(--c-urgent)}',
    '.day-empty{padding:var(--sp-4);text-align:center;display:flex;flex-direction:column;gap:var(--sp-1)}',
    '.day-empty-t{font-weight:var(--fw-strong)}.day-empty-b{font-size:var(--fs-s);color:var(--c-text-muted)}'
  ].join('\n');

  function injectCss() {
    if (document.querySelector('style[data-piece="day"]')) return;
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'day');
    s.textContent = css;
    (document.head || document.documentElement).appendChild(s);
  }

  /* ---------- register ---------- */
  function register() {
    if (!window.MD || typeof MD.registerPage !== 'function') {
      if (window.console) console.error('[day.js] MD.registerPage is not available');
      return;
    }
    injectCss();
    MD.registerPage('day', { tab: 'day', title: S.day, render: safe(renderDay) });
    MD.registerPage('month', { tab: 'day', title: S.month, render: safe(renderMonth) });
    MD.registerPage('trip', { tab: 'day', title: S.trip, render: safe(renderTrip) });
    MD.registerPage('live', { tab: 'day', title: S.live, render: safe(renderLive) });
    MD.registerPage('driving', { tab: 'day', title: S.driving, render: safe(renderDriving) });
    MD.registerPage('face-checks', { tab: 'day', title: S.face, render: safe(renderFace) });
    MD.registerPage('checklist-run', { tab: 'day', title: S.checklist, render: safe(renderChecklist) });
  }
  register();
})();

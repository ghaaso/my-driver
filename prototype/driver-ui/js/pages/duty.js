/* My Driver driver-UI prototype: Duty tab pages (piece "duty").
   Pages: duty, trip, errand, fuel, checklist, face-check, emergency.
   Classic script, globals only. Builds against the shell's MD API (registerPage with an optional
   action() for the top bar, go, rerender, toast, push, act, ui, fmt) and the md-d-* pieces of
   css/driver.css; it owns no CSS. Reads the views of data/stand-in-duty.js (shapes in its header)
   through MD_FFI.query and sends commands through MD_FFI.handle (K-D1, K-D2). Device acts (camera,
   maps, dialer, permission) go through MD.act (K-D3) and answer {ok, ...}; a refused or cancelled
   act changes nothing. Urdu text is a draft. */
(function () {
  'use strict';

  var MD = window.MD;
  if (!MD || !MD.registerPage) return;
  var h = MD.h;

  function T(en, ur) { return { en: en, ur: ur }; }

  /* ---------------------------------------------------------------- strings ({en, ur}; Urdu is a draft) */
  var S = {
    duty: T('Duty', 'ڈیوٹی'),
    trip: T('Trip', 'سفر'),
    errand: T('Errand', 'کام'),
    fuelFill: T('Fuel fill', 'فیول بھرائی'),
    odometer: T('Odometer', 'اوڈومیٹر'),
    checklistT: T('Checklist', 'چیک لسٹ'),
    faceCheck: T('Face check', 'چہرے کی جانچ'),
    emergency: T('Emergency', 'ہنگامی صورتحال'),
    shift: T('Shift', 'شفٹ'),
    off: T('Off duty', 'ڈیوٹی پر نہیں'),
    on: T('On duty', 'ڈیوٹی پر'),
    notifTitle: T('My Driver · On duty', 'My Driver · ڈیوٹی پر'),
    restDay: T('Rest day', 'چھٹی کا دن'),
    leaveDay: T('Leave day', 'رخصت کا دن'),
    restNote: T('Today is your rest day. If you start duty, it is recorded as a rest day worked.', 'آج آپ کی چھٹی ہے۔ ڈیوٹی شروع کریں گے تو یہ چھٹی کے دن کام کے طور پر درج ہوگا۔'),
    leaveNote: T('Today is approved leave. If you start duty, it is recorded as a day worked on leave.', 'آج منظور شدہ رخصت ہے۔ ڈیوٹی شروع کریں گے تو یہ رخصت کے دن کام کے طور پر درج ہوگا۔'),
    startDuty: T('Start duty', 'ڈیوٹی شروع کریں'),
    endDuty: T('End duty', 'ڈیوٹی ختم کریں'),
    since: T('Since', 'سے'),
    locationRecorded: T('Location is being recorded', 'لوکیشن ریکارڈ ہو رہی ہے'),
    locationOff: T('Location is off', 'لوکیشن بند ہے'),
    locationOffBody: T('Your owner cannot see where you are. Turn location on.', 'آپ کے مالک کو آپ کی جگہ نظر نہیں آ رہی۔ لوکیشن آن کریں۔'),
    turnOnLocation: T('Turn on location', 'لوکیشن آن کریں'),
    locationStill: T('Location stays off. You can turn it on any time.', 'لوکیشن بند ہی رہی۔ آپ جب چاہیں آن کر سکتے ہیں۔'),
    openTooLong: T('On duty · open too long', 'ڈیوٹی پر · بہت دیر سے کھلی'),
    openTooLongBody: T('Your duty has been open for', 'آپ کی ڈیوٹی کھلی ہوئی ہے'),
    openTooLongEnd: T('If you are finished, end it.', 'اگر آپ فارغ ہیں تو ختم کر دیں۔'),
    consentNeeded: T('Consent needed', 'رضامندی درکار ہے'),
    consentBody: T('Location consent is off, so duty cannot start. Give consent to start.', 'لوکیشن کی رضامندی بند ہے، اس لیے ڈیوٹی شروع نہیں ہو سکتی۔ شروع کرنے کے لیے رضامندی دیں۔'),
    giveConsent: T('Give consent', 'رضامندی دیں'),
    neutralTitle: T('Duty', 'ڈیوٹی'),
    neutralBody: T('Your phone has not loaded your duty yet. Nothing is wrong; it shows here when it is ready.', 'آپ کے فون نے ابھی ڈیوٹی لوڈ نہیں کی۔ کوئی خرابی نہیں؛ تیار ہوتے ہی یہاں نظر آئے گی۔'),
    notKnown: T('Not known yet', 'ابھی معلوم نہیں'),
    hours: T('Hours', 'گھنٹے'),
    distance: T('Distance', 'فاصلہ'),
    hShort: T('h', 'گھ'),
    savedOffline: T('Saved · sends when online', 'محفوظ · آن لائن ہونے پر بھیجا جائے گا'),
    nothingTitle: T('Nothing to do now', 'ابھی کوئی کام نہیں'),
    nothingBody: T('New errands, checklists and checks show here.', 'نئے کام، چیک لسٹیں اور جانچیں یہاں نظر آئیں گی۔'),
    more: T('more', 'اور'),
    showLess: T('Show less', 'کم دکھائیں'),
    alertEnds: T('Until', 'تک'),
    finding: T('Your owner is finding you', 'آپ کا مالک آپ کو ڈھونڈ رہا ہے'),
    findingSub: T('Shown the whole time', 'پورے وقت دکھایا جاتا ہے'),
    min: T('min', 'منٹ'),
    phoneStopped: T('Your phone stopped duty at', 'آپ کے فون نے ڈیوٹی روک دی، وقت'),
    keepRunning: T('Let it keep running', 'اسے چلتا رہنے دیں'),
    proto: T('Prototype only · simulate', 'صرف پروٹوٹائپ · نقل'),
    couldNot: T('Couldn’t save that. Try again.', 'یہ محفوظ نہیں ہو سکا۔ دوبارہ کوشش کریں۔'),
    couldNotOpen: T('Couldn’t open that. Try again.', 'یہ نہیں کھل سکا۔ دوبارہ کوشش کریں۔'),
    backToDuty: T('Back to duty', 'ڈیوٹی پر واپس'),
    /* trip */
    leavingFrom: T('Leaving', 'روانگی'),
    startTrip: T('Start a trip?', 'سفر شروع کریں؟'),
    startTripBtn: T('Start trip', 'سفر شروع کریں'),
    notATrip: T('Not a trip', 'یہ سفر نہیں'),
    driving: T('Driving', 'گاڑی چل رہی ہے'),
    directions: T('Directions', 'راستہ'),
    arrived: T('Arrived', 'پہنچ گئے'),
    parkPhoto: T('Add a parking photo', 'پارکنگ کی تصویر لگائیں'),
    parkPhotoDone: T('Parking photo saved', 'پارکنگ کی تصویر محفوظ'),
    parkOptional: T('Optional. It helps you find the car and settles questions later.', 'اختیاری۔ گاڑی ڈھونڈنے اور بعد کے سوالوں میں مدد دیتی ہے۔'),
    parkGuide: T('Take a photo of where you parked', 'جہاں گاڑی کھڑی کی اس کی تصویر لیں'),
    savePlace: T('Save this place', 'یہ جگہ محفوظ کریں'),
    placeSaved: T('Saved · your owner reviews new places', 'محفوظ · نئی جگہیں آپ کا مالک دیکھتا ہے'),
    farFromPlace: T('You are far from the place you chose. This is only a note; nothing is blocked.', 'آپ منتخب جگہ سے دور ہیں۔ یہ صرف نوٹ ہے؛ کچھ بند نہیں ہوا۔'),
    noTrip: T('No trip right now', 'ابھی کوئی سفر نہیں'),
    noTripBody: T('When you leave a named place, the app asks if you are starting a trip.', 'جب آپ کسی نام والی جگہ سے نکلیں گے تو ایپ پوچھے گی کہ سفر شروع کر رہے ہیں؟'),
    routeAria: T('Route on a map', 'نقشے پر راستہ'),
    mapSample: T('Map (sample)', 'نقشہ (نمونہ)'),
    /* errand */
    errandRequested: T('Requested', 'درخواست'),
    errandAccepted: T('Accepted', 'قبول'),
    errandEnRoute: T('On the way', 'راستے میں'),
    errandAtPlace: T('At the place', 'جگہ پر'),
    errandWaiting: T('Waiting', 'انتظار'),
    errandDone: T('Done', 'مکمل'),
    stepWord: T('Step', 'مرحلہ'),
    accept: T('Accept', 'قبول کریں'),
    onMyWay: T('On my way', 'میں راستے میں ہوں'),
    iArrived: T('I have arrived', 'میں پہنچ گیا'),
    done: T('Done', 'مکمل'),
    waitingBtn: T('Waiting', 'انتظار میں'),
    cantDo: T('Can’t do it', 'یہ نہیں ہو سکتا'),
    whyCant: T('Why can’t you do it?', 'آپ یہ کیوں نہیں کر سکتے؟'),
    reasonCar: T('Car problem', 'گاڑی کا مسئلہ'),
    reasonTime: T('No time', 'وقت نہیں'),
    reasonClosed: T('The place is closed', 'جگہ بند ہے'),
    reasonOther: T('Other', 'کوئی اور وجہ'),
    cancel: T('Back', 'پیچھے'),
    finishedMark: T('Finished', 'مکمل ہو گیا'),
    closedDone: T('This errand is finished. Thank you.', 'یہ کام مکمل ہو گیا۔ شکریہ۔'),
    closedAbandoned: T('You told your owner you could not do this errand.', 'آپ نے مالک کو بتایا کہ آپ یہ کام نہیں کر سکتے۔'),
    closedCancelled: T('Your owner cancelled this errand. Nothing more to do.', 'آپ کے مالک نے یہ کام منسوخ کر دیا۔ مزید کچھ کرنا نہیں۔'),
    cancelledTitle: T('Cancelled', 'منسوخ'),
    noErrand: T('No errand right now', 'ابھی کوئی کام نہیں'),
    noErrandBody: T('A new errand from your owner shows here.', 'مالک کا نیا کام یہاں نظر آئے گا۔'),
    /* fuel and odometer */
    fuelFrom: T('Confirm · from the photos', 'تصدیق · تصاویر سے'),
    photoPump: T('Pump display', 'پمپ کی ڈسپلے'),
    photoOdo: T('Odometer', 'اوڈومیٹر'),
    photoReceipt: T('Receipt', 'رسید'),
    guidePump: T('Fill the frame with the pump display', 'فریم میں پمپ کی ڈسپلے بھر لیں'),
    guideOdo: T('Show all the digits of the odometer', 'اوڈومیٹر کے سارے ہندسے دکھائیں'),
    guideReceipt: T('Lay the receipt flat and fill the frame', 'رسید سیدھی رکھ کر فریم بھر لیں'),
    takePhoto: T('Take photo', 'تصویر لیں'),
    photoOf: T('of', 'از'),
    taken: T('Taken', 'لے لی'),
    notTaken: T('Not taken yet', 'ابھی نہیں لی'),
    tapRetake: T('Tap to retake', 'دوبارہ لینے کے لیے دبائیں'),
    litres: T('Litres', 'لیٹر'),
    price: T('Price per litre (Rs)', 'قیمت فی لیٹر (روپے)'),
    amount: T('Amount (Rs)', 'رقم (روپے)'),
    odoKm: T('Odometer (km)', 'اوڈومیٹر (کلومیٹر)'),
    fromPhoto: T('Read from the', 'پڑھا گیا'),
    fromPhotoEnd: T('photo', 'تصویر سے'),
    notRead: T('Not read. Type it or leave it empty.', 'پڑھا نہیں گیا۔ لکھ دیں یا خالی چھوڑ دیں۔'),
    fullTank: T('Full tank', 'ٹینک فل'),
    confirm: T('Confirm', 'تصدیق کریں'),
    confirmAnyway: T('Confirm anyway', 'پھر بھی تصدیق کریں'),
    photoMissing: T('Photo missing', 'تصویر باقی ہے'),
    photoMissingBody: T('Take this photo first, then confirm:', 'پہلے یہ تصویر لیں، پھر تصدیق کریں:'),
    duplicate: T('This looks like a fill you already recorded. Confirm only if it is a new one.', 'یہ آپ کی پہلے درج کی ہوئی بھرائی جیسی لگتی ہے۔ نئی ہو تو ہی تصدیق کریں۔'),
    recorded: T('Recorded', 'درج ہو گیا'),
    odoRecorded: T('Odometer recorded', 'اوڈومیٹر درج ہو گیا'),
    odoStart: T('Start of duty', 'ڈیوٹی کا آغاز'),
    odoEnd: T('End of duty', 'ڈیوٹی کا اختتام'),
    lastReading: T('Last reading', 'پچھلی ریڈنگ'),
    emptyFig: T('left empty', 'خالی چھوڑا'),
    /* checklist */
    stepOf: T('Step', 'مرحلہ'),
    yes: T('Yes', 'جی ہاں'),
    no: T('No', 'نہیں'),
    saveNumber: T('Save', 'محفوظ کریں'),
    typeNumber: T('Type a number, or skip this step.', 'نمبر لکھیں، یا یہ مرحلہ چھوڑ دیں۔'),
    skip: T('Skip this step', 'یہ مرحلہ چھوڑیں'),
    finish: T('Finish', 'مکمل کریں'),
    typeCheck: T('Check', 'جانچ'),
    typeChoice: T('Choice', 'انتخاب'),
    typeNumberW: T('Number', 'نمبر'),
    typePhoto: T('Photo', 'تصویر'),
    answered: T('Answered', 'جواب دیا'),
    open: T('Not answered', 'جواب نہیں'),
    finishedAll: T('Finished', 'مکمل'),
    finishedGaps: T('Finished with gaps', 'ادھورا مکمل'),
    gapsBody: T('These steps were not answered. Your owner can see this.', 'ان مرحلوں کا جواب نہیں دیا گیا۔ آپ کا مالک یہ دیکھ سکتا ہے۔'),
    allAnswered: T('Every step is answered.', 'ہر مرحلے کا جواب دیا گیا۔'),
    noChecklist: T('No checklist right now', 'ابھی کوئی چیک لسٹ نہیں'),
    noChecklistBody: T('A checklist your owner set shows here when it is due.', 'مالک کی مقرر کردہ چیک لسٹ وقت پر یہاں آئے گی۔'),
    /* face check */
    faceIntro: T('Look at the camera and follow the moves.', 'کیمرے کی طرف دیکھیں اور حرکات کریں۔'),
    faceStart: T('Start', 'شروع کریں'),
    faceAgain: T('Try again', 'دوبارہ کوشش کریں'),
    faceChecking: T('Checking…', 'جانچ ہو رہی ہے…'),
    moveLeft: T('Turn your head left', 'سر بائیں گھمائیں'),
    moveRight: T('Turn your head right', 'سر دائیں گھمائیں'),
    moveUp: T('Look up', 'اوپر دیکھیں'),
    moveBlink: T('Blink twice', 'دو بار پلک جھپکیں'),
    verified: T('Verified', 'تصدیق ہو گئی'),
    faceRetryBody: T('We could not match your face. Try again.', 'ہم آپ کا چہرہ نہیں ملا سکے۔ دوبارہ کوشش کریں۔'),
    triesLeft: T('tries left', 'کوششیں باقی'),
    faceLocked: T('Check not passed', 'جانچ پاس نہیں ہوئی'),
    faceLockedBody: T('Your owner has been told. You can keep working.', 'آپ کے مالک کو بتا دیا گیا ہے۔ آپ کام جاری رکھ سکتے ہیں۔'),
    noFace: T('No face check due', 'ابھی چہرے کی جانچ نہیں'),
    noFaceBody: T('When one is due, it shows on your Duty page.', 'جب ضرورت ہوگی تو ڈیوٹی کے صفحے پر آئے گی۔'),
    /* emergency */
    whatHappened: T('What happened?', 'کیا ہوا؟'),
    accident: T('Accident', 'حادثہ'),
    breakdown: T('Breakdown', 'گاڑی خراب'),
    other: T('Other', 'کچھ اور'),
    told: T('Your owner has been told', 'آپ کے مالک کو بتا دیا گیا'),
    toldBody: T('Time and position were sent', 'وقت اور جگہ بھیج دی گئی'),
    savedPhone: T('Saved on your phone', 'آپ کے فون پر محفوظ'),
    savedPhoneBody: T('It sends when you are online. You can still call your owner now.', 'آن لائن ہوتے ہی بھیجا جائے گا۔ آپ ابھی بھی مالک کو کال کر سکتے ہیں۔'),
    callOwner: T('Call owner', 'مالک کو کال کریں'),
    emergencyOff: T('Emergency is for duty time', 'ہنگامی بٹن ڈیوٹی کے وقت کے لیے ہے'),
    emergencyOffBody: T('Start duty to use it. You can always call your owner.', 'استعمال کے لیے ڈیوٹی شروع کریں۔ آپ مالک کو ہمیشہ کال کر سکتے ہیں۔')
  };
  MD.dutyStrings = S;

  /* ---------------------------------------------------------------- helpers */
  var ON = { on: 1, onLocationOff: 1, onPastCap: 1 };

  function ui() { return MD.ui; }
  function ffi() { return window.MD_FFI; }
  function txt(x) { return MD.t(x); }

  function q(view, params) {
    try {
      var r = ffi() && ffi().query ? ffi().query(view, params || {}) : null;
      return r && !r.notBuilt ? r : null;
    } catch (e) { return null; }
  }

  function run(cmd) {
    var res;
    try { res = ffi() && ffi().handle ? ffi().handle(cmd) : null; } catch (e) { res = { ok: false, error: 'exception' }; }
    if (!res || typeof res !== 'object') res = { ok: false, error: 'no_answer' };
    if (res.ok && res.queued) MD.toast(S.savedOffline);
    return res;
  }
  function fail(res) { MD.toast(S.couldNot); return res; }
  function rerender() { if (typeof MD.rerender === 'function') MD.rerender(); }
  function go(g) { if (g && g[0]) MD.go(g[0], g[1] || {}); }

  function hhmm(s) { var m = /(\d\d:\d\d)/.exec(String(s || '')); return m ? m[1] : null; }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function hmText(min) { return min == null ? '–' : Math.floor(min / 60) + ' ' + txt(S.hShort) + ' ' + pad(Math.round(min % 60)); }
  function num(n) { return n == null || isNaN(n) ? '–' : (MD.fmt && MD.fmt.number ? MD.fmt.number(n) : String(n)); }
  function parseNum(s) {
    if (s == null) return null;
    var t = String(s).replace(/,/g, '').trim();
    if (t === '') return null;
    var n = parseFloat(t);
    return isNaN(n) || !isFinite(n) ? null : n;
  }
  function lineOf(parts) {
    return parts.filter(function (x) { return x != null && x !== ''; }).map(function (x) { return typeof x === 'object' ? txt(x) : String(x); }).join(' · ');
  }

  function page(kids) {
    var root = h('div', { 'data-dd': '1' });
    MD.append(root, kids);
    return root;
  }
  function p(text, cls) { return h('p', cls ? { class: cls } : null, text); }
  function savedLine(v) { return v && v.queued ? ui().statusMark('neutral', S.savedOffline) : null; }
  function backBtn() { return ui().button({ label: S.backToDuty, kind: 'tertiary', full: true, onTap: function () { MD.go('duty'); } }); }
  function emptyPage(title, body, withBack) {
    var kids = [ui().emptyState({ title: title, body: body })];
    if (withBack) kids.push(backBtn());
    return page(kids);
  }
  /* a finished screen: one big mark, a headline, one line (driver.css md-d-hero) */
  function hero(title, body) {
    return h('div', { class: 'md-d-hero' }, [
      h('span', { class: 'md-tone-ok' }, [MD.icon('tick')]),
      h('div', { class: 'md-d-hero__title' }, title),
      body != null ? h('div', { class: 'md-d-hero__body' }, body) : null
    ]);
  }
  function kv(label, value) { return h('div', { class: 'md-d-kv__line' }, [h('span', null, label), h('span', null, [h('bdi', null, value)])]); }

  /* device act (K-D3): resolves {ok, ...}; never rejects */
  function act(spec) {
    return new Promise(function (resolve) {
      function fin(r) { resolve(r && typeof r === 'object' ? r : { ok: false, error: 'no_answer' }); }
      try {
        if (typeof MD.act === 'function') { Promise.resolve(MD.act(spec)).then(fin, function () { fin({ ok: false, error: 'act_failed' }); }); return; }
      } catch (e) { /* fall through */ }
      fin({ ok: false, error: 'no_device' });
    });
  }
  function photoIdOf(r) { return r && (r.photoId || r.uri || r.hash) || null; }
  function openAct(spec) {
    return act(spec).then(function (r) {
      if (!r || !r.ok) MD.toast(S.couldNotOpen);
      return r;
    });
  }
  function callOwner() { return openAct({ act: 'call_owner' }); }

  /* Emergency leads the Duty top bar on duty only (the shell's page action slot) */
  function onDuty() { var v = q('duty'); return !!v && !!ON[v.status]; }
  function emergencyAction() {
    return onDuty() ? ui().button({ label: S.emergency, destructive: true, onTap: function () { MD.go('emergency'); } }) : null;
  }

  /* ================================================================ duty */
  var showAll = false;

  function neutralDuty() {
    return ui().card({ title: S.neutralTitle, tone: 'neutral', body: [ui().statusMark('neutral', S.notKnown), p(S.neutralBody, 'md-muted')] });
  }

  function startDuty() {
    var r = run({ cmd: 'duty_start' });
    if (r.ok || r.error === 'consent_needed') { rerender(); return; }
    fail(r);
  }
  function endDuty() {
    var r = run({ cmd: 'duty_end' });
    if (r.ok) rerender(); else fail(r);
  }
  function turnOnLocation() {
    act({ act: 'ask_permission', which: 'location' }).then(function (r) {
      if (r && r.ok && (r.granted || r.allowed)) run({ cmd: 'permission_answer', which: 'location', allowed: true });
      else MD.toast(S.locationStill);
      rerender();
    });
  }

  function statusBlock(v) {
    var st = v.status, body = [], tone = 'neutral', title = S.off, btn = null, extra = null;
    var who = lineOf([v.driver && v.driver.name, v.shift && v.shift.start ? txt(S.shift) + ' ' + v.shift.start : null]);
    if (who) body.push(p(who, 'md-muted'));
    var since = hhmm(v.since) ? txt(S.since) + ' ' + hhmm(v.since) : null;
    var startBtn = h('div', { class: 'md-vstack' }, [h('button', { type: 'button', class: 'md-d-bigbtn', onclick: startDuty }, [MD.icon('duty'), h('span', null, S.startDuty)])]);
    var endBtn = function (kind) { return ui().button({ label: S.endDuty, kind: kind, full: true, onTap: endDuty }); };
    var notif = function () {
      return h('div', { class: 'md-d-notif', role: 'status' }, [MD.icon('pin'), h('div', null, [h('div', { class: 'md-d-notif__title' }, S.notifTitle), h('div', null, S.locationRecorded)])]);
    };
    if (st === 'off') { btn = startBtn; }
    else if (st === 'offRest') {
      tone = 'record';
      body.push(ui().statusMark('record', v.dayKind === 'leave' ? S.leaveDay : S.restDay));
      body.push(p(v.dayKind === 'leave' ? S.leaveNote : S.restNote));
      btn = startBtn;
    } else if (st === 'on') {
      tone = 'ok'; title = S.on;
      if (since) body.push(p(since));
      body.push(notif());
      btn = endBtn('primary');
    } else if (st === 'onLocationOff') {
      tone = 'daily'; title = S.on;
      if (since) body.push(p(since));
      body.push(ui().statusMark('daily', S.locationOff));
      body.push(p(S.locationOffBody));
      btn = ui().button({ label: S.turnOnLocation, kind: 'primary', full: true, onTap: turnOnLocation });
      extra = endBtn('tertiary');
    } else if (st === 'onPastCap') {
      tone = 'daily'; title = S.openTooLong;
      body.push(p(lineOf([since, v.hoursOpen != null ? txt(S.openTooLongBody) + ' ' + v.hoursOpen + ' ' + txt(S.hShort) : null])));
      body.push(p(S.openTooLongEnd));
      btn = endBtn('primary');
    } else if (st === 'consentNeeded') {
      tone = 'daily'; title = S.consentNeeded;
      body.push(p(S.consentBody));
      btn = ui().button({ label: S.giveConsent, kind: 'primary', full: true, onTap: function () { MD.go('consent'); } });
    }
    if (v.today && (st === 'off' || st === 'offRest')) {
      body.push(h('div', { class: 'md-hstack' }, [
        h('div', { class: 'md-vstack' }, [h('div', { class: 'md-big' }, [h('bdi', null, hmText(v.today.min))]), p(S.hours, 'md-muted md-xs')]),
        h('div', { class: 'md-vstack' }, [h('div', { class: 'md-big' }, [h('bdi', null, num(v.today.km) + ' km')]), p(S.distance, 'md-muted md-xs')])
      ]));
    }
    var sl = savedLine(v);
    if (sl) body.push(sl);
    if (btn) body.push(btn);
    if (extra) body.push(extra);
    return ui().card({ title: title, tone: tone, body: body });
  }

  function sortTasks(tasks) {
    return (tasks || []).map(function (t, i) { return { t: t, i: i }; }).sort(function (a, b) {
      var x = a.t.urgency == null ? 99 : a.t.urgency, y = b.t.urgency == null ? 99 : b.t.urgency;
      return x - y || a.i - b.i;
    }).map(function (o) { return o.t; });
  }

  function taskBlock(v) {
    var tasks = sortTasks(v.tasks);
    if (!tasks.length) return ui().card({ title: S.nothingTitle, tone: 'none', body: p(S.nothingBody, 'md-muted') });
    var top = tasks[0];
    var out = [ui().card({ title: top.title, tone: top.kind === 'face' ? 'daily' : null, body: top.sub != null ? p(top.sub, 'md-muted') : null, onTap: function () { go(top.go); } })];
    var n = tasks.length - 1;
    if (n > 0) {
      out.push(ui().button({
        label: showAll ? S.showLess : ['+' + n + ' ', S.more], kind: 'tertiary', full: true,
        onTap: function () { showAll = !showAll; rerender(); }
      }));
      if (showAll) out.push(ui().rows(tasks.map(function (t) { return ui().listRow({ title: t.title, sub: t.sub, onTap: function () { go(t.go); } }); })));
    } else { showAll = false; }
    return h('div', { class: 'md-vstack' }, out);
  }

  function latestNotice(list) {
    var best = null;
    (list || []).forEach(function (n) { if (!best || (n.at || 0) >= (best.at || 0)) best = n; });
    return best;
  }
  function noticeCard(n) {
    if (n.kind === 'finding') {
      return ui().card({ title: S.finding, tone: 'record', body: p(lineOf([S.findingSub, n.minutes != null ? n.minutes + ' ' + txt(S.min) : null]), 'md-muted') });
    }
    return ui().card({ title: n.title, tone: 'daily', body: [n.body ? p(n.body) : null, n.until ? ui().statusMark('daily', txt(S.alertEnds) + ' ' + n.until) : null] });
  }
  function phoneRow(ph) {
    return ui().card({
      title: [S.phoneStopped, ' ', hhmm(ph.stoppedAt) || '–'], tone: 'daily',
      body: ui().button({ label: S.keepRunning, kind: 'secondary', full: true, onTap: function () { openAct({ act: 'open_vendor_battery' }); } })
    });
  }
  /* stub only: a collapsed strip that makes each state of the piece appear (not part of the product) */
  function protoStrip() {
    var proto = window.MD_DUTY_PROTO, f = ffi();
    if (!proto || !f || f.live || typeof f.setState !== 'function') return null;
    var btns = proto.kinds.map(function (k) {
      return h('button', { type: 'button', class: 'md-btn md-btn--tertiary', onclick: function () { proto.event(k); rerender(); } }, k);
    });
    return h('details', { class: 'md-card' }, [h('summary', null, S.proto), h('div', { class: 'md-hstack' }, btns)]);
  }

  function renderDuty() {
    var v = q('duty');
    var kids = [];
    if (!v || v.status == null) kids.push(neutralDuty());
    else {
      kids.push(statusBlock(v));
      kids.push(taskBlock(v));
      var n = latestNotice(v.notices);
      if (n) kids.push(noticeCard(n));
      if (v.phone) kids.push(phoneRow(v.phone));
    }
    var dev = protoStrip();
    if (dev) kids.push(dev);
    return page(kids);
  }

  /* ================================================================ trip */
  function routeMap() {
    var box = h('div', { class: 'md-d-map', role: 'img', 'aria-label': txt(S.routeAria) });
    box.innerHTML = '<svg viewBox="0 0 300 140" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">' +
      '<path class="md-d-map__route" d="M30 108 C 90 108, 110 40, 170 56 S 240 36, 270 30"/>' +
      '<circle cx="30" cy="108" r="8" style="fill:var(--c-primary)"/>' +
      '<circle cx="270" cy="30" r="8" style="fill:var(--c-surface);stroke:var(--c-primary);stroke-width:4"/></svg>';
    return h('div', { class: 'md-vstack' }, [box, p(S.mapSample, 'md-muted md-xs')]);
  }
  function placeName(x) { return x && x.name != null ? x.name : null; }
  function routeLine(v) { return [placeName(v.from) || '–', MD.lang === 'ur' ? ' ← ' : ' → ', placeName(v.to) || '–']; }

  function renderTrip(params) {
    var v = q('trip', params);
    if (!v || !v.state) return emptyPage(S.noTrip, S.noTripBody, true);
    var kids = [];
    if (v.state === 'prompt') {
      kids.push(ui().card({ title: [S.leavingFrom, ' ', placeName(v.from) || ''], tone: 'record', body: p(S.startTrip) }));
      kids.push(ui().button({ label: S.startTripBtn, kind: 'primary', full: true, onTap: function () {
        var r = run({ cmd: 'trip_answer', id: v.id, answer: 'start' });
        if (r.ok) rerender(); else fail(r);
      } }));
      kids.push(ui().button({ label: S.notATrip, kind: 'secondary', full: true, onTap: function () {
        var r = run({ cmd: 'trip_answer', id: v.id, answer: 'not_trip' });
        if (r.ok) MD.go('duty'); else fail(r);
      } }));
    } else if (v.state === 'running') {
      kids.push(routeMap());
      kids.push(ui().card({ title: routeLine(v), body: ui().statusMark('record', S.driving) }));
      kids.push(ui().button({ label: S.directions, kind: 'secondary', full: true, onTap: function () {
        var f = v.fix || {};
        openAct({ act: 'open_maps', lat: f.lat, lng: f.lng, label: f.label });
      } }));
    } else {
      var place = v.arrivedPlace || {};
      kids.push(ui().card({
        title: [S.arrived, ' · ', placeName(place) || placeName(v.to) || ''], tone: 'ok',
        body: p([v.km != null ? v.km + ' km' : '–', ' · ', v.min != null ? v.min + ' ' + txt(S.min) : '–'])
      }));
      if (v.far) kids.push(ui().statusMark('daily', S.farFromPlace));
      if (v.parked && v.parked.photo) kids.push(ui().statusMark('ok', S.parkPhotoDone));
      else {
        kids.push(ui().button({ label: S.parkPhoto, kind: 'primary', full: true, onTap: function () {
          act({ act: 'photo', kind: 'parking', guide: txt(S.parkGuide) }).then(function (r) {
            var id = photoIdOf(r);
            if (!r || !r.ok || !id) { if (r && !r.cancelled) MD.toast(S.couldNotOpen); return; }
            var c = run({ cmd: 'parking_photo', tripId: v.id, photoId: id });
            if (c.ok) rerender(); else fail(c);
          });
        } }));
        kids.push(p(S.parkOptional, 'md-muted md-xs'));
      }
      if (place.known !== true) {
        if (v.placeSaved === 'pending') kids.push(ui().statusMark('neutral', S.placeSaved));
        else {
          kids.push(ui().button({ label: S.savePlace, kind: 'secondary', full: true, onTap: function () {
            var f = v.fix || {};
            var c = run({ cmd: 'place_add', tripId: v.id, name: placeName(place), lat: f.lat, lng: f.lng });
            if (c.ok) rerender(); else fail(c);
          } }));
        }
      }
      kids.push(ui().button({ label: S.done, kind: 'tertiary', full: true, onTap: function () { MD.go('duty'); } }));
    }
    var sl = savedLine(v);
    if (sl) kids.push(sl);
    return page(kids);
  }

  /* ================================================================ errand */
  var ERRAND_LABEL = { requested: S.errandRequested, accepted: S.errandAccepted, en_route: S.errandEnRoute, at_place: S.errandAtPlace, waiting: S.errandWaiting, done: S.errandDone };
  var ERRAND_IDX = { requested: 0, accepted: 1, en_route: 2, at_place: 3, waiting: 3, done: 5 };
  var ERRAND_ACT = {
    requested: { to: 'accepted', label: S.accept },
    accepted: { to: 'en_route', label: S.onMyWay },
    en_route: { to: 'at_place', label: S.iArrived },
    at_place: { to: 'done', label: S.done, second: { to: 'waiting', label: S.waitingBtn } },
    waiting: { to: 'done', label: S.done }
  };
  var REASONS = [['car', S.reasonCar], ['time', S.reasonTime], ['closed', S.reasonClosed], ['other', S.reasonOther]];
  var reasonsOpen = false;

  function errandStep(v, to, reason) {
    var cmd = { cmd: 'errand_step', id: v.id, to: to };
    if (reason) cmd.reason = reason;
    var r = run(cmd);
    reasonsOpen = false;
    if (r.ok || r.error === 'bad_transition') rerender(); else fail(r);
  }
  function stepDots(state) {
    var cur = ERRAND_IDX[state], items = [];
    for (var i = 0; i < 5; i++) items.push(h('span', { class: 'md-d-dot' + (i < cur ? ' is-done' : '') + (i === cur ? ' is-current' : '') }));
    return h('div', { class: 'md-d-dots', role: 'img', 'aria-label': txt(S.stepWord) + ' ' + Math.min(cur + 1, 5) + ' ' + txt(S.photoOf) + ' 5: ' + txt(ERRAND_LABEL[state] || '') }, items);
  }

  function renderErrand(params) {
    var v = q('errand', params);
    if (!v || !v.state) return emptyPage(S.noErrand, S.noErrandBody, true);
    var kids = [];
    var closed = !ERRAND_ACT[v.state];
    var head = [h('div', { class: 'md-big' }, [v.place && v.place.name != null ? v.place.name : S.errand])];
    if (v.at) head.push(p(hhmm(v.at) || v.at, 'md-muted'));
    kids.push(ui().card({ title: S.errand, body: head }));
    if (!closed || v.state === 'done') {
      kids.push(stepDots(v.state));
      kids.push(h('div', { class: 'md-hstack' }, [ui().statusMark(v.state === 'waiting' ? 'neutral' : 'record', ERRAND_LABEL[v.state])]));
    }
    if (closed) {
      if (v.state === 'done') kids.push(hero(S.finishedMark, S.closedDone));
      else kids.push(ui().card({ title: v.state === 'abandoned' ? S.cantDo : S.cancelledTitle, tone: 'neutral', body: p(v.state === 'abandoned' ? S.closedAbandoned : S.closedCancelled) }));
      kids.push(backBtn());
    } else {
      var a = ERRAND_ACT[v.state];
      kids.push(ui().button({ label: a.label, kind: 'primary', full: true, onTap: function () { errandStep(v, a.to); } }));
      if (a.second) kids.push(ui().button({ label: a.second.label, kind: 'secondary', full: true, onTap: function () { errandStep(v, a.second.to); } }));
      if (v.state === 'requested') {
        if (!reasonsOpen) {
          kids.push(ui().button({ label: S.cantDo, kind: 'secondary', full: true, onTap: function () { reasonsOpen = true; rerender(); } }));
        } else {
          kids.push(ui().section(S.whyCant, [
            ui().rows(REASONS.map(function (r) { return ui().listRow({ title: r[1], onTap: function () { errandStep(v, 'abandoned', r[0]); } }); })),
            ui().button({ label: S.cancel, kind: 'tertiary', full: true, onTap: function () { reasonsOpen = false; rerender(); } })
          ]));
        }
      }
      if ((v.state === 'accepted' || v.state === 'en_route') && v.place) {
        kids.push(ui().button({ label: S.directions, kind: 'secondary', full: true, onTap: function () {
          openAct({ act: 'open_maps', lat: v.place.lat, lng: v.place.lng, label: txt(v.place.name) });
        } }));
      }
    }
    var sl = savedLine(v);
    if (sl) kids.push(sl);
    return page(kids);
  }

  /* ================================================================ fuel and odometer */
  var SHOT = {
    pump: { label: S.photoPump, guide: S.guidePump },
    odometer: { label: S.photoOdo, guide: S.guideOdo },
    receipt: { label: S.photoReceipt, guide: S.guideReceipt }
  };
  var FIGS = [
    { k: 'litres', label: S.litres, from: 'pump' },
    { k: 'price', label: S.price, from: 'pump' },
    { k: 'amount', label: S.amount, from: 'receipt' },
    { k: 'odometerKm', label: S.odoKm, from: 'odometer' }
  ];
  var READ_KEY = { litres: 'litres', price: 'price', amount: 'amount', odometer: 'odometerKm', odometerKm: 'odometerKm' };
  var FS = null;

  function fuelState(mode, when) {
    var key = mode + '|' + (when || '');
    if (!FS || FS.key !== key) FS = { key: key, mode: mode, shots: {}, figs: { litres: '', price: '', amount: '', odometerKm: '' }, src: {}, touched: {}, full: true, miss: null, dup: false, done: null };
    return FS;
  }
  function missingShots(fs, need) { return need.filter(function (k) { return !fs.shots[k]; }); }

  function takeShot(fs, kind) {
    act({ act: 'photo', kind: kind, guide: txt(SHOT[kind].guide) }).then(function (r) {
      var id = photoIdOf(r);
      if (!r || !r.ok || !id) { if (r && !r.cancelled) MD.toast(S.couldNotOpen); return; }
      fs.shots[kind] = { photoId: id };
      fs.miss = null;
      var read = r.read || {};
      Object.keys(read).forEach(function (key) {
        var fig = READ_KEY[key];
        if (fig && read[key] != null && !fs.touched[fig] && !(fs.mode === 'odometer' && fig !== 'odometerKm')) { fs.figs[fig] = String(read[key]); fs.src[fig] = kind; }
      });
      rerender();
    });
  }

  function figField(fs, f) {
    var id = 'dd-fig-' + f.k;
    var input = h('input', {
      id: id, name: f.k, type: 'text', inputmode: 'decimal', autocomplete: 'off', spellcheck: 'false', value: fs.figs[f.k] == null ? '' : String(fs.figs[f.k]),
      oninput: function (ev) { fs.figs[f.k] = ev.target.value; fs.touched[f.k] = true; delete fs.src[f.k]; }
    });
    var cap = null;
    if (fs.src[f.k]) cap = p([S.fromPhoto, ' ', SHOT[fs.src[f.k]].label, ' ', S.fromPhotoEnd], 'md-d-hint');
    else if (fs.shots[f.from]) cap = p(S.notRead, 'md-d-hint');
    return h('div', { class: 'md-d-field' }, [h('label', { class: 'md-d-label', for: id }, f.label), input, cap]);
  }
  function shotTile(fs, k) {
    var taken = !!fs.shots[k];
    return h('button', { type: 'button', class: 'md-d-tile' + (taken ? ' is-done' : ''), onclick: function () { takeShot(fs, k); } }, [
      MD.icon(taken ? 'tick' : 'camera'),
      h('span', { class: 'md-d-tile__lbl' }, SHOT[k].label),
      h('span', { class: 'md-d-tile__sub' }, taken ? [S.taken, ' · ', S.tapRetake] : S.notTaken)
    ]);
  }

  function confirmFuel(fs, v) {
    var need = v.shots || [];
    var miss = missingShots(fs, need);
    if (miss.length) { fs.miss = miss; rerender(); return; }
    var figs = {};
    FIGS.forEach(function (f) { figs[f.k] = parseNum(fs.figs[f.k]); });
    var r;
    if (fs.mode === 'odometer') {
      r = run({ cmd: 'odometer_record', when: v.when, km: figs.odometerKm, photoId: fs.shots.odometer.photoId });
    } else {
      var shots = {};
      need.forEach(function (k) { shots[k] = fs.shots[k].photoId; });
      var cmd = { cmd: 'fuel_record', shots: shots, figures: figs, full: !!fs.full };
      if (fs.dup) cmd.confirmDuplicate = true;
      r = run(cmd);
    }
    if (r.ok) { fs.done = { figs: figs, queued: !!r.queued }; rerender(); return; }
    if (r.error === 'duplicate') { fs.dup = true; rerender(); return; }
    if (r.error === 'photo_missing') { fs.miss = need; rerender(); return; }
    fail(r);
  }

  function renderFuel(params) {
    var mode = params && params.mode === 'odometer' ? 'odometer' : 'fuel';
    var v = q('fuel', { mode: mode, when: params && params.when });
    if (!v) return emptyPage(S.notKnown, S.neutralBody, true);
    var fs = fuelState(mode, v.when);
    var kids = [];
    if (fs.done) {
      var lines = [];
      FIGS.forEach(function (f) {
        if (mode === 'odometer' && f.k !== 'odometerKm') return;
        var val = fs.done.figs[f.k];
        lines.push(kv(f.label, val == null ? txt(S.emptyFig) : num(val)));
      });
      kids.push(hero(mode === 'odometer' ? S.odoRecorded : S.recorded, mode === 'odometer' && v.when ? (v.when === 'end' ? S.odoEnd : S.odoStart) : null));
      kids.push(ui().card({ body: h('div', { class: 'md-d-kv' }, lines) }));
      if (fs.done.queued) kids.push(ui().statusMark('neutral', S.savedOffline));
      kids.push(ui().button({ label: S.backToDuty, kind: 'primary', full: true, onTap: function () { FS = null; MD.go('duty'); } }));
      return page(kids);
    }
    var need = v.shots || [];
    var miss = missingShots(fs, need);
    var next = miss[0];
    if (next) {
      kids.push(ui().button({
        label: [S.takePhoto, ' · ', SHOT[next].label, '  (', String(need.indexOf(next) + 1), ' ', S.photoOf, ' ', String(need.length), ')'],
        kind: 'primary', full: true, onTap: function () { takeShot(fs, next); }
      }));
    }
    kids.push(h('div', { class: 'md-d-tiles' }, need.map(function (k) { return shotTile(fs, k); })));
    var fields = [];
    FIGS.forEach(function (f) { if (mode === 'odometer' && f.k !== 'odometerKm') return; fields.push(figField(fs, f)); });
    if (mode === 'odometer' && v.lastOdometerKm != null) fields.push(p([S.lastReading, ': ', num(v.lastOdometerKm), ' km'], 'md-d-hint'));
    if (mode === 'fuel') {
      fields.push(h('div', { class: 'md-d-switchrow' }, [
        h('span', { id: 'dd-full-l' }, S.fullTank),
        h('button', { type: 'button', class: 'md-d-switch', role: 'switch', 'aria-checked': fs.full ? 'true' : 'false', 'aria-labelledby': 'dd-full-l', onclick: function () { fs.full = !fs.full; rerender(); } })
      ]));
    }
    kids.push(ui().section(S.fuelFrom, fields));
    if (fs.miss && fs.miss.length) {
      kids.push(h('div', { role: 'alert', class: 'md-vstack' }, [
        ui().statusMark('daily', S.photoMissing),
        p([S.photoMissingBody, ' ', fs.miss.map(function (k) { return txt(SHOT[k].label); }).join(', ')])
      ]));
    }
    if (fs.dup) kids.push(h('div', { role: 'alert' }, [ui().statusMark('daily', S.duplicate)]));
    kids.push(ui().button({ label: fs.dup ? S.confirmAnyway : S.confirm, kind: next ? 'secondary' : 'primary', full: true, onTap: function () { confirmFuel(fs, v); } }));
    var sl = savedLine(v);
    if (sl) kids.push(sl);
    return page(kids);
  }

  /* ================================================================ checklist */
  var CL = { id: null, cursor: 0, err: null };
  var STEP_TYPE = { check: S.typeCheck, choice: S.typeChoice, number: S.typeNumberW, photo: S.typePhoto };

  function answerStep(v, step, answer, photoId) {
    var cmd = { cmd: 'checklist_answer', id: v.id, stepId: step.id, answer: answer };
    if (photoId) cmd.photoId = photoId;
    var r = run(cmd);
    CL.err = null;
    if (r.ok) rerender(); else fail(r);
  }
  function finishChecklist(v) {
    var r = run({ cmd: 'checklist_finish', id: v.id });
    if (r.ok) rerender(); else fail(r);
  }

  function stepInput(v, step) {
    var t = step.type, out = [];
    if (t === 'check') {
      out.push(ui().button({ label: S.yes, kind: 'primary', full: true, onTap: function () { answerStep(v, step, true); } }));
      out.push(ui().button({ label: S.no, kind: 'secondary', full: true, onTap: function () { answerStep(v, step, false); } }));
    } else if (t === 'choice') {
      (step.options || []).forEach(function (o, i) {
        out.push(ui().button({ label: o.label, kind: i === 0 ? 'primary' : 'secondary', full: true, onTap: function () { answerStep(v, step, o.id); } }));
      });
    } else if (t === 'number') {
      var id = 'dd-step-' + step.id;
      var input = h('input', { id: id, name: 'step-number', type: 'text', inputmode: 'decimal', autocomplete: 'off', spellcheck: 'false', value: '' });
      out.push(h('div', { class: 'md-d-field' }, [h('label', { class: 'md-d-label', for: id }, [step.label, step.unit ? ' (' + step.unit + ')' : '']), input]));
      if (CL.err) out.push(h('div', { role: 'alert' }, [ui().statusMark('daily', S.typeNumber)]));
      out.push(ui().button({ label: S.saveNumber, kind: 'primary', full: true, onTap: function () {
        var n = parseNum(input.value);
        if (n == null) { CL.err = true; rerender(); return; }
        answerStep(v, step, n);
      } }));
    } else if (t === 'photo') {
      out.push(ui().button({ label: [S.takePhoto, ' · ', step.label], kind: 'primary', full: true, onTap: function () {
        act({ act: 'photo', kind: 'checklist', guide: txt(step.label) }).then(function (r) {
          var pid = photoIdOf(r);
          if (!r || !r.ok || !pid) { if (r && !r.cancelled) MD.toast(S.couldNotOpen); return; }
          answerStep(v, step, pid, pid);
        });
      } }));
    }
    return out;
  }

  function renderChecklist(params) {
    var v = q('checklist', params);
    if (!v || !v.state) return emptyPage(S.noChecklist, S.noChecklistBody, true);
    if (MD.setTitle && v.title) MD.setTitle(v.title);
    var steps = v.steps || [];
    var gaps = steps.filter(function (s) { return s.answer == null; });
    var kids = [];
    if (v.state === 'done' || v.state === 'done_with_gaps') {
      if (v.state === 'done') kids.push(hero(S.finishedAll, S.allAnswered));
      else kids.push(ui().card({
        title: S.finishedGaps, tone: 'daily',
        body: [p(S.gapsBody), ui().rows(gaps.map(function (s) { return ui().listRow({ title: s.label, sub: STEP_TYPE[s.type], mark: ui().statusMark('neutral', S.open) }); }))]
      }));
      var sl0 = savedLine(v);
      if (sl0) kids.push(sl0);
      kids.push(backBtn());
      return page(kids);
    }
    if (CL.id !== v.id) { CL.id = v.id; CL.cursor = 0; CL.err = null; }
    while (CL.cursor < steps.length && steps[CL.cursor].answer != null) CL.cursor += 1;
    var cur = steps[CL.cursor];
    if (cur) {
      kids.push(ui().card({
        title: [S.stepOf, ' ', String(CL.cursor + 1), ' ', S.photoOf, ' ', String(steps.length)],
        body: [h('div', { class: 'md-big' }, [cur.label]), h('div', { class: 'md-vstack' }, stepInput(v, cur))]
      }));
      kids.push(ui().button({ label: S.skip, kind: 'tertiary', full: true, onTap: function () { CL.cursor += 1; CL.err = null; rerender(); } }));
    } else {
      kids.push(ui().card({ title: S.finishedAll, tone: gaps.length ? 'daily' : 'ok', body: p(gaps.length ? S.gapsBody : S.allAnswered) }));
    }
    kids.push(ui().rows(steps.map(function (s, i) {
      var answered = s.answer != null;
      return ui().listRow({
        title: s.label, sub: STEP_TYPE[s.type],
        mark: ui().statusMark(answered ? 'ok' : 'neutral', answered ? S.answered : (i === CL.cursor ? S.stepOf : S.open))
      });
    })));
    kids.push(ui().button({ label: S.finish, kind: cur ? 'secondary' : 'primary', full: true, onTap: function () { finishChecklist(v); } }));
    var sl = savedLine(v);
    if (sl) kids.push(sl);
    return page(kids);
  }

  /* ================================================================ face check */
  var MOVE = { left: S.moveLeft, right: S.moveRight, up: S.moveUp, blink: S.moveBlink };
  var faceBusy = false;

  function startFace(v) {
    if (faceBusy) return;
    faceBusy = true; rerender();
    act({ act: 'face_frames', moves: v.moves }).then(function (r) {
      faceBusy = false;
      if (!r || !r.ok) { if (r && !r.cancelled) MD.toast(S.couldNotOpen); rerender(); return; }
      var c = run({ cmd: 'face_check', moves: v.moves, frames: r.frames, ref: r.ref });
      if (!c.ok) fail(c);
      rerender();
    });
  }

  function renderFace() {
    var v = q('face-check');
    if (!v || !v.state) return emptyPage(S.noFace, S.noFaceBody, true);
    var kids = [];
    if (v.state === 'passed') {
      kids.push(hero(S.verified, S.faceCheck));
      kids.push(backBtn());
    } else if (v.state === 'locked') {
      kids.push(ui().card({ title: S.faceLocked, tone: 'daily', body: p(S.faceLockedBody) }));
      kids.push(ui().button({ label: S.callOwner, kind: 'secondary', full: true, onTap: callOwner }));
      kids.push(backBtn());
    } else {
      var retry = v.state === 'tryAgain';
      var steps = (v.moves || []).map(function (m, i) { return ui().listRow({ title: MOVE[m] || m, mark: ui().statusMark('neutral', String(i + 1)) }); });
      kids.push(ui().card({
        title: retry ? S.faceRetryBody : S.faceIntro, tone: retry ? 'daily' : null,
        body: retry && v.attemptsLeft != null ? ui().statusMark('daily', v.attemptsLeft + ' ' + txt(S.triesLeft)) : null
      }));
      kids.push(ui().rows(steps));
      if (faceBusy) kids.push(h('div', { role: 'status' }, [ui().statusMark('neutral', S.faceChecking)]));
      else kids.push(ui().button({ label: retry ? S.faceAgain : S.faceStart, kind: 'primary', full: true, onTap: function () { startFace(v); } }));
    }
    var sl = savedLine(v);
    if (sl) kids.push(sl);
    return page(kids);
  }

  /* ================================================================ emergency */
  var KINDS = [['accident', S.accident], ['breakdown', S.breakdown], ['other', S.other]];

  function sendEmergency(kind) {
    var r = run({ cmd: 'emergency', kind: kind });
    if (r.ok) rerender(); else fail(r);
  }
  function kindWord(kind) {
    var k = KINDS.filter(function (x) { return x[0] === kind; })[0];
    return k ? txt(k[1]) : txt(S.other);
  }

  function renderEmergency() {
    var v = q('emergency');
    var kids = [];
    if (v && v.last) {
      var queued = !!v.last.queued;
      if (queued) {
        kids.push(ui().card({ title: S.savedPhone, tone: 'neutral', body: [p(S.savedPhoneBody), p(lineOf([kindWord(v.last.kind), v.last.at]), 'md-muted')] }));
        kids.push(ui().statusMark('neutral', S.savedOffline));
      } else {
        kids.push(hero(S.told, S.toldBody));
        kids.push(p(lineOf([kindWord(v.last.kind), v.last.at]), 'md-muted'));
      }
      kids.push(ui().button({ label: S.callOwner, kind: 'primary', full: true, onTap: callOwner }));
      kids.push(backBtn());
      return page(kids);
    }
    if (!v || !v.onDuty) {
      kids.push(ui().emptyState({ title: S.emergencyOff, body: S.emergencyOffBody }));
      kids.push(ui().button({ label: S.callOwner, kind: 'secondary', full: true, onTap: callOwner }));
      kids.push(backBtn());
      return page(kids);
    }
    kids.push(h('div', { class: 'md-big' }, [S.whatHappened]));
    KINDS.forEach(function (k) {
      kids.push(ui().button({ label: k[1], destructive: true, full: true, onTap: function () { sendEmergency(k[0]); } }));
    });
    kids.push(ui().button({ label: S.callOwner, kind: 'secondary', full: true, onTap: callOwner }));
    return page(kids);
  }

  /* ================================================================ register */
  MD.registerPage('duty', { tab: 'duty', title: S.duty, render: renderDuty, action: emergencyAction });
  MD.registerPage('trip', { tab: 'duty', title: S.trip, render: renderTrip, action: emergencyAction });
  MD.registerPage('errand', { tab: 'duty', title: S.errand, render: renderErrand, action: emergencyAction });
  MD.registerPage('fuel', { tab: 'duty', title: function (params) { return params && params.mode === 'odometer' ? S.odometer : S.fuelFill; }, render: renderFuel, action: emergencyAction });
  MD.registerPage('checklist', { tab: 'duty', title: S.checklistT, render: renderChecklist, action: emergencyAction });
  MD.registerPage('face-check', { tab: 'duty', title: S.faceCheck, render: renderFace, action: emergencyAction });
  MD.registerPage('emergency', { tab: 'duty', title: S.emergency, render: renderEmergency });
})();

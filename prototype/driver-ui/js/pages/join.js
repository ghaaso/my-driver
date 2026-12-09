/* My Driver driver-UI prototype: pairing pages (md-x-dui-join).
   Pages (tab null, no tab bar): join, profile, status, allow (which = notifications | location | battery),
   consent, contract, face-enrol.
   Design: docs/design/DRIVER-UI.md section 3 A and section 4 rows 1-6; texts: docs/design/DEMO-VIDEO-FLOW.md steps 1-9.
   Classic script, no modules. Needs shell.js (MD.registerPage, MD.go, MD.h, MD.t, MD.ui) loaded first.
   Reads views and sends commands through MD_FFI.query / MD_FFI.handle (K-D1, K-D2, shapes in data/stand-in-join.js);
   device acts (K-D3) go through MDNative.act with the answer on window.MD_actDone(id, resultJson).
   The code length is never written here: it is MD_STANDIN.CODE_LEN (stand-in.js). Urdu text is a DRAFT. */
(function () {
  'use strict';

  var MD = window.MD;
  if (!MD || typeof MD.registerPage !== 'function') { if (window.console) console.warn('join.js: MD shell is not loaded'); return; }
  var h = MD.h;

  /* ---------------------------------------------------------------- strings ({en, ur}; Urdu is a draft) */
  var S = {
    joinTitle: { en: 'Join a household', ur: 'گھر میں شامل ہوں' },
    enterCode: { en: 'Enter the owner’s code', ur: 'مالک کا کوڈ لکھیں' },
    inPerson: { en: 'The owner shows it in person', ur: 'مالک یہ آپ کو روبرو دکھاتا ہے' },
    join: { en: 'Join', ur: 'شامل ہوں' },
    scanQr: { en: 'Scan QR', ur: 'کیو آر اسکین کریں' },
    digitLabel: { en: 'Digit {i} of {n}', ur: 'ہندسہ {i} از {n}' },
    codeGroup: { en: 'Code', ur: 'کوڈ' },
    stIncomplete: { en: 'Type the {n} digits your owner shows you.', ur: 'مالک کے دکھائے ہوئے {n} ہندسے لکھیں۔' },
    stReady: { en: 'Ready. Tap Join.', ur: 'تیار ہے۔ “شامل ہوں” دبائیں۔' },
    stChecking: { en: 'Checking the code…', ur: 'کوڈ دیکھا جا رہا ہے…' },
    stWrong: { en: 'This code is not right. {n} tries left. Check the digits.', ur: 'یہ کوڈ درست نہیں۔ {n} کوششیں باقی ہیں۔ ہندسے دیکھیں۔' },
    stWrongOne: { en: 'This code is not right. 1 try left. Check the digits.', ur: 'یہ کوڈ درست نہیں۔ 1 کوشش باقی ہے۔ ہندسے دیکھیں۔' },
    stDead: { en: 'This code no longer works. Ask your owner for a new one.', ur: 'یہ کوڈ اب نہیں چلتا۔ اپنے مالک سے نیا مانگیں۔' },
    stOffline: { en: 'No network. Your digits are kept. This joins by itself when you are online.', ur: 'نیٹ ورک نہیں ہے۔ آپ کے ہندسے محفوظ ہیں۔ آن لائن ہوتے ہی یہ خود شامل ہو جائے گا۔' },
    scanFailed: { en: 'Could not scan. Type the code instead.', ur: 'اسکین نہیں ہو سکا۔ کوڈ خود لکھیں۔' },
    demoCodes: { en: 'Demo codes', ur: 'ڈیمو کوڈ' },
    langEn: { en: 'English', ur: 'English' },
    langUr: { en: 'اردو', ur: 'اردو' },
    language: { en: 'Language', ur: 'زبان' },

    profileTitle: { en: 'Your profile', ur: 'آپ کا پروفائل' },
    photosHead: { en: 'Photos', ur: 'تصاویر' },
    of: { en: 'of', ur: 'از' },
    detailsHead: { en: 'Your details', ur: 'آپ کی تفصیل' },
    nicFront: { en: 'NIC front', ur: 'شناختی کارڈ سامنے' },
    nicBack: { en: 'NIC back', ur: 'شناختی کارڈ پیچھے' },
    licence: { en: 'Licence', ur: 'لائسنس' },
    selfie: { en: 'Selfie', ur: 'سیلفی' },
    photo: { en: 'Photo', ur: 'تصویر' },
    takePhoto: { en: 'Take photo', ur: 'تصویر لیں' },
    taken: { en: 'Taken', ur: 'لے لی' },
    retakeAdvised: { en: 'Retake advised', ur: 'دوبارہ لینا بہتر ہے' },
    retakeWhy: { en: 'The photo looks blurred. A clear one helps your owner.', ur: 'تصویر دھندلی لگتی ہے۔ صاف تصویر سے مالک کو آسانی ہوگی۔' },
    keepIt: { en: 'Keep it', ur: 'یہی رکھیں' },
    fNic: { en: 'NIC', ur: 'شناختی کارڈ نمبر' },
    fLicence: { en: 'Licence', ur: 'لائسنس نمبر' },
    fExpiry: { en: 'Expiry', ur: 'میعاد ختم' },
    fmtNic: { en: 'Format: 35202-1234567-1', ur: 'طریقہ: 35202-1234567-1' },
    fmtLicence: { en: 'Format: LHR-0425-8891', ur: 'طریقہ: LHR-0425-8891' },
    fmtExpiry: { en: 'Format: 14 Mar 2029', ur: 'طریقہ: 14 Mar 2029' },
    fmtRefused: { en: 'Not understood, so it is left empty. {fmt}', ur: 'سمجھ نہیں آیا، اس لیے خالی چھوڑا گیا۔ {fmt}' },
    fromPhoto: { en: 'Read from your photo. Check it.', ur: 'تصویر سے پڑھا گیا۔ دیکھ لیں۔' },
    sendOwner: { en: 'Send to owner', ur: 'مالک کو بھیجیں' },
    stillToTake: { en: 'Still to take: {list}', ur: 'ابھی لینا باقی ہے: {list}' },
    notSent: { en: 'Not sent. Try again.', ur: 'نہیں بھیجا جا سکا۔ دوبارہ کوشش کریں۔' },
    cameraOff: { en: 'The camera did not open. Allow the camera and try again.', ur: 'کیمرا نہیں کھلا۔ کیمرے کی اجازت دے کر دوبارہ کوشش کریں۔' },
    declinedHead: { en: 'Your owner asked you to send it again', ur: 'آپ کے مالک نے دوبارہ بھیجنے کو کہا ہے' },
    declinedBody: { en: 'Your photos are kept. Check them and send again.', ur: 'آپ کی تصاویر محفوظ ہیں۔ دیکھ کر دوبارہ بھیجیں۔' },
    callOwner: { en: 'Call owner', ur: 'مالک کو کال کریں' },

    statusTitle: { en: 'Profile', ur: 'پروفائل' },
    stWaitingHead: { en: 'Waiting for the owner', ur: 'مالک کا انتظار ہے' },
    stWaitingBody: { en: 'Nothing to do. This page checks by itself.', ur: 'آپ کو کچھ نہیں کرنا۔ یہ صفحہ خود دیکھتا رہتا ہے۔' },
    stPhoneHead: { en: 'Waiting for the owner to approve your new phone', ur: 'مالک کی طرف سے نئے فون کی منظوری کا انتظار' },
    stPhoneBody: { en: 'Your owner has been asked. Nothing to do.', ur: 'آپ کے مالک سے پوچھ لیا گیا ہے۔ آپ کو کچھ نہیں کرنا۔' },
    stAcceptedHead: { en: 'Accepted', ur: 'قبول ہو گیا' },
    stAcceptedBody: { en: 'Your owner accepted your profile.', ur: 'آپ کے مالک نے آپ کا پروفائل قبول کر لیا۔' },
    waiting: { en: 'Waiting', ur: 'انتظار' },
    notKnown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    stUnknownHead: { en: 'Checking with your owner', ur: 'مالک سے پوچھا جا رہا ہے' },
    stUnknownBody: { en: 'Not known yet. Nothing to do.', ur: 'ابھی معلوم نہیں۔ آپ کو کچھ نہیں کرنا۔' },
    savedOffline: { en: 'Saved · sends when online', ur: 'محفوظ · آن لائن ہوتے ہی بھیجا جائے گا' },
    sendAgain: { en: 'Send again', ur: 'دوبارہ بھیجیں' },
    demoAccept: { en: 'Owner accepts (demo)', ur: 'مالک قبول کرتا ہے (ڈیمو)' },
    demoDecline: { en: 'Owner declines (demo)', ur: 'مالک رد کرتا ہے (ڈیمو)' },
    demoFace: { en: 'Face checks are on (demo)', ur: 'چہرے کی جانچ آن ہے (ڈیمو)' },

    allowHead: { en: 'Allow', ur: 'اجازت' },
    allow: { en: 'Allow', ur: 'اجازت دیں' },
    notNow: { en: 'Not now', ur: 'ابھی نہیں' },
    notifTitle: { en: 'Notifications', ur: 'اطلاعات' },
    notifBody: { en: 'Reminders and notices', ur: 'یاد دہانیاں اور نوٹس' },
    locTitle: { en: 'Location', ur: 'لوکیشن' },
    locBody: { en: 'Only while you are on duty, even when the app is closed', ur: 'صرف ڈیوٹی کے دوران، ایپ بند ہونے پر بھی' },
    locNote: { en: 'If you choose Not now, we ask again when you start duty.', ur: 'اگر “ابھی نہیں” چنیں تو ڈیوٹی شروع کرتے وقت دوبارہ پوچھیں گے۔' },
    batTitle: { en: 'Keep running', ur: 'چلتی رہے' },
    batBody: { en: 'So duty is not stopped by the phone', ur: 'تاکہ فون ڈیوٹی کو بند نہ کر دے' },
    batNote: { en: 'If you choose Not now, nothing stops. We tell you only if the phone ever stops duty.', ur: 'اگر “ابھی نہیں” چنیں تو کچھ نہیں رکتا۔ فون ڈیوٹی روکے تو ہی بتائیں گے۔' },
    stepOfN: { en: 'Step {i} of {n}', ur: 'مرحلہ {i} از {n}' },

    consentTitle: { en: 'Your consent', ur: 'آپ کی رضامندی' },
    consentLead: { en: 'Switch on what you agree to. Each one starts off.', ur: 'جس پر آپ راضی ہیں اسے آن کریں۔ ہر ایک شروع میں آف ہے۔' },
    pLocation: { en: 'Location during duty', ur: 'ڈیوٹی کے دوران لوکیشن' },
    pLocationSub: { en: 'Your position while you are on duty', ur: 'ڈیوٹی کے دوران آپ کی جگہ' },
    pPhotos: { en: 'Photos for fuel and expenses', ur: 'ایندھن اور اخراجات کی تصاویر' },
    pPhotosSub: { en: 'Pump, odometer and receipts', ur: 'پمپ، اوڈومیٹر اور رسیدیں' },
    pPay: { en: 'Pay records', ur: 'تنخواہ کا ریکارڈ' },
    pPaySub: { en: 'Your pay, deductions and statements', ur: 'آپ کی تنخواہ، کٹوتیاں اور گوشوارے' },
    contractRow: { en: 'Monitoring contract', ur: 'نگرانی کا معاہدہ' },
    contractRowSub: { en: 'Read and accept', ur: 'پڑھیں اور قبول کریں' },
    contractDone: { en: 'Accepted', ur: 'قبول کیا' },
    accept: { en: 'Accept', ur: 'قبول کریں' },
    locOffNote: { en: 'Without Location, duty cannot start. You can switch it on later in Me.', ur: 'لوکیشن کے بغیر ڈیوٹی شروع نہیں ہو سکتی۔ آپ بعد میں “میں” میں اسے آن کر سکتے ہیں۔' },
    acceptHint: { en: 'Accept also accepts the monitoring contract.', ur: '“قبول کریں” سے نگرانی کا معاہدہ بھی قبول ہوتا ہے۔' },
    consentNotSaved: { en: 'Could not save. Try again.', ur: 'محفوظ نہیں ہو سکا۔ دوبارہ کوشش کریں۔' },
    contractTitle: { en: 'Monitoring contract', ur: 'نگرانی کا معاہدہ' },
    contractLead: { en: 'What is recorded and what is not. Read it, or accept now and read it later in Me.', ur: 'کیا ریکارڈ ہوتا ہے اور کیا نہیں۔ ابھی پڑھیں یا قبول کر کے بعد میں “میں” میں پڑھیں۔' },
    contractAccept: { en: 'Accept the contract', ur: 'معاہدہ قبول کریں' },
    contractBack: { en: 'Back to your consent', ur: 'رضامندی پر واپس' },

    faceTitle: { en: 'Face check setup', ur: 'چہرے کی جانچ کی ترتیب' },
    faceLead: { en: 'Your owner gave you a 4-digit code. Type it, then follow the moves on the screen.', ur: 'آپ کے مالک نے 4 ہندسوں کا کوڈ دیا ہے۔ اسے لکھیں، پھر اسکرین کی ہدایت پر سر ہلائیں۔' },
    faceCode: { en: 'Face code', ur: 'چہرے کا کوڈ' },
    faceStart: { en: 'Start', ur: 'شروع کریں' },
    faceNeedCode: { en: 'Type the 4 digits first.', ur: 'پہلے 4 ہندسے لکھیں۔' },
    faceCapturing: { en: 'Capturing…', ur: 'تصویر لی جا رہی ہے…' },
    faceCapturingBody: { en: 'Follow the moves. Keep your face in the oval.', ur: 'ہدایت پر عمل کریں۔ چہرہ بیضوی میں رکھیں۔' },
    moveStraight: { en: 'Look straight', ur: 'سیدھا دیکھیں' },
    moveLeft: { en: 'Turn your head left', ur: 'سر بائیں گھمائیں' },
    moveRight: { en: 'Turn your head right', ur: 'سر دائیں گھمائیں' },
    moveUp: { en: 'Tilt your head up', ur: 'سر اوپر کریں' },
    moveDown: { en: 'Tilt your head down', ur: 'سر نیچے کریں' },
    faceTryBad: { en: 'It did not work. Try again in good light. {n} tries left.', ur: 'نہیں ہو سکا۔ اچھی روشنی میں دوبارہ کوشش کریں۔ {n} کوششیں باقی ہیں۔' },
    faceTryBadOne: { en: 'It did not work. Try again in good light. 1 try left.', ur: 'نہیں ہو سکا۔ اچھی روشنی میں دوبارہ کوشش کریں۔ 1 کوشش باقی ہے۔' },
    faceTryCodeOne: { en: 'That code is not right. Check it with your owner. 1 try left.', ur: 'یہ کوڈ درست نہیں۔ مالک سے پوچھ لیں۔ 1 کوشش باقی ہے۔' },
    faceTryCode: { en: 'That code is not right. Check it with your owner. {n} tries left.', ur: 'یہ کوڈ درست نہیں۔ مالک سے پوچھ لیں۔ {n} کوششیں باقی ہیں۔' },
    faceDoneHead: { en: 'Face saved on your phone', ur: 'چہرہ آپ کے فون میں محفوظ ہو گیا' },
    faceDoneBody: { en: 'Nothing more to do here.', ur: 'یہاں مزید کچھ نہیں کرنا۔' },
    faceFailHead: { en: 'Face check could not be set up', ur: 'چہرے کی جانچ نہیں بن سکی' },
    faceFailBody: { en: 'Your owner has been told. You check in by hand instead. It costs you nothing.', ur: 'آپ کے مالک کو بتا دیا گیا ہے۔ آپ ہاتھ سے حاضری لگائیں گے۔ اس سے آپ پر کوئی بوجھ نہیں۔' },
    cont: { en: 'Continue', ur: 'جاری رکھیں' }
  };

  /* ---------------------------------------------------------------- small helpers */
  function t(d) { return MD.t(d); }
  function fmt(d, vars) {
    var s = t(d);
    for (var k in vars) { if (Object.prototype.hasOwnProperty.call(vars, k)) s = s.split('{' + k + '}').join(String(vars[k])); }
    return s;
  }
  function isThenable(x) { return !!x && typeof x.then === 'function'; }

  /* CODE_LEN is the one named value in stand-in.js (md-x-dui-shell). Never typed here. */
  function codeLen() {
    var n = window.MD_STANDIN && window.MD_STANDIN.CODE_LEN;
    if (typeof n !== 'number' || !isFinite(n) || n < 1 || Math.floor(n) !== n) throw new Error('join.js: MD_STANDIN.CODE_LEN is missing (stand-in.js)');
    return n;
  }
  var GROUP = 4;          /* the code is shown and typed as groups of four ("4719 2058") */
  var FACE_CODE_DIGITS = 4;  /* the owner's face code: the video and the owner page say 4 digits */
  var FACE_TRIES = 3;

  function q(view, params) {
    try { return (window.MD_FFI && window.MD_FFI.query) ? (window.MD_FFI.query(view, params || {}) || null) : null; } catch (e) { return null; }
  }
  /* K-D2 envelope {cmd, ...}; returns the envelope or a promise of it */
  function cmd(name, extra) {
    var c = { cmd: name };
    if (extra) { for (var k in extra) { if (Object.prototype.hasOwnProperty.call(extra, k)) c[k] = extra[k]; } }
    try {
      if (window.MD_FFI && window.MD_FFI.handle) { var r = window.MD_FFI.handle(c); return r == null ? { ok: false, error: 'no_answer' } : r; }
    } catch (e) { /* fall through */ }
    return { ok: false, error: 'bridge' };
  }
  function settle(fn, done) {
    var r;
    try { r = fn(); } catch (e) { r = { ok: false, error: 'bridge' }; }
    if (isThenable(r)) r.then(done, function () { done({ ok: false, error: 'bridge' }); }); else done(r);
  }

  /* K-D3 device acts: MDNative.act(actJson) -> id, answered later by window.MD_actDone(id, resultJson).
     Falls back to MD_FFI.act, then to the stand-in's own sample answer (data/stand-in-join.js). */
  var pendingActs = {};
  function ensureActDone() {
    var cur = window.MD_actDone;
    if (cur && cur.__mdJoin) return;
    var prev = typeof cur === 'function' ? cur : null;
    var fn = function (id, json) {
      var cb = pendingActs[id];
      if (cb) {
        delete pendingActs[id];
        var res;
        try { res = typeof json === 'string' ? JSON.parse(json) : json; } catch (e) { res = { ok: false, error: 'bad_answer' }; }
        cb(res || { ok: false });
        return;
      }
      if (prev) prev(id, json);
    };
    fn.__mdJoin = true;
    window.MD_actDone = fn;
  }
  function deviceAct(act, cb) {
    var done = false;
    function fin(r) { if (done) return; done = true; cb(r && typeof r === 'object' ? r : { ok: false }); }
    function route(rv) {
      if (isThenable(rv)) { rv.then(fin, function () { fin({ ok: false, error: 'act_failed' }); }); return; }
      if (rv && typeof rv === 'object') { fin(rv); return; }
      if (rv != null) { ensureActDone(); pendingActs[rv] = fin; return; }
      fin({ ok: false, error: 'act_failed' });
    }
    try {
      if (window.MDNative && typeof window.MDNative.act === 'function') { ensureActDone(); route(window.MDNative.act(JSON.stringify(act))); return; }
      if (window.MD_FFI && typeof window.MD_FFI.act === 'function') { ensureActDone(); route(window.MD_FFI.act(act)); return; }
      if (typeof MD.act === 'function') { ensureActDone(); route(MD.act(act)); return; }
      var sim = window.MD_STANDIN_JOIN && window.MD_STANDIN_JOIN.actSample;
      if (sim) { setTimeout(function () { fin(sim(act)); }, 300); return; }
    } catch (e) { /* fall through */ }
    fin({ ok: false, error: 'no_device' });
  }

  function toast(d) { try { MD.toast(d); } catch (e) { /* ignore */ } }

  /* A page-local timer stops once its root has been on screen and then left it. */
  function watch(root, fn, ms) {
    var ticks = 0;
    var id = setInterval(function () {
      ticks++;
      if (root.isConnected) root.__seen = true;
      if (root.__seen && !root.isConnected) { clearInterval(id); return; }
      if (!root.__seen) { if (ticks > 3) clearInterval(id); return; }
      fn();
    }, ms);
    return id;
  }
  function later(root, fn, ms) {
    return setTimeout(function () { if (root.isConnected) fn(); }, ms);
  }

  var ICONS = {
    camera: '<path d="M4 8h3l2-3h6l2 3h3v11H4z"/><circle cx="12" cy="13" r="3.5"/>',
    tick: '<path d="M5 12.5l4.5 4.5L19 7"/>',
    warn: '<path d="M12 4l9 16H3z"/><path d="M12 10v5M12 17.5v.1"/>',
    hourglass: '<path d="M7 3h10M7 21h10M8 3c0 5 4 5 4 9s-4 4-4 9M16 3c0 5-4 5-4 9s4 4 4 9"/>',
    bell: '<path d="M6 17V11a6 6 0 0 1 12 0v6l2 2H4z"/><path d="M10 21h4"/>',
    pin: '<path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11z"/><circle cx="12" cy="10" r="2.2"/>',
    battery: '<rect x="3" y="8" width="16" height="9" rx="2"/><path d="M21 11v3M7 10.5v4M11 10.5v4"/>',
    scan: '<path d="M4 8V5h3M17 5h3v3M20 16v3h-3M7 19H4v-3"/><path d="M4 12h16"/>',
    face: '<ellipse cx="12" cy="12" rx="6.5" ry="8.5" stroke-dasharray="3 2.5"/><path d="M9.5 10.5v.1M14.5 10.5v.1M9.5 15c1.5 1.5 3.5 1.5 5 0"/>',
    phone: '<path d="M6 4h4l1.5 4-2 1.5a11 11 0 0 0 5 5l1.5-2 4 1.5v4a2 2 0 0 1-2 2A15 15 0 0 1 4 6a2 2 0 0 1 2-2z"/>'
  };
  function icon(name, cls) {
    var s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('aria-hidden', 'true');
    s.setAttribute('focusable', 'false');
    s.setAttribute('class', 'md-ico dj-ico' + (cls ? ' ' + cls : ''));
    s.innerHTML = ICONS[name] || '';
    return s;
  }

  function button(label, kind, onTap, extra) {
    var o = { label: label, kind: kind, onTap: onTap, full: true };
    if (extra) { for (var k in extra) { if (Object.prototype.hasOwnProperty.call(extra, k)) o[k] = extra[k]; } }
    return MD.ui.button(o);
  }
  function mark(tone, label) { return MD.ui.statusMark(tone, label); }
  function digitsOf(s) { return String(s == null ? '' : s).replace(/[^0-9]/g, ''); }
  function focusEl(el, select) {
    if (!el) return;
    try { if (el.focus) el.focus({ preventScroll: true }); if (select && el.select) el.select(); } catch (e) { /* ignore */ }
  }

  /* ---------------------------------------------------------------- CSS (class names prefixed dj-) */
  var cssDone = false;
  function injectCss() {
    if (cssDone) return;
    cssDone = true;
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'join');
    s.textContent = [
      '.dj-page{display:flex;flex-direction:column;gap:var(--sp-4);padding:var(--sp-4);color:var(--c-text);}',
      '.dj-h{font-size:var(--fs-l);font-weight:var(--fw-strong);line-height:var(--lh-tight);text-wrap:balance;}',
      '.dj-sub{font-size:var(--fs-s);color:var(--c-text-muted);line-height:var(--lh-body);}',
      '.dj-lang{display:flex;gap:var(--sp-2);justify-content:flex-end;align-items:center;}',
      '.dj-lang button{min-height:var(--tap-min);min-width:var(--tap-min);padding:var(--sp-2) var(--sp-3);background:transparent;border:2px solid var(--c-border);border-radius:var(--radius-m);color:var(--c-text);}',
      '.dj-lang button[aria-pressed="true"]{border-color:var(--c-primary);color:var(--c-primary);font-weight:var(--fw-strong);}',
      '.dj-codeRow{display:flex;align-items:center;gap:var(--sp-1);direction:ltr;}',
      '.dj-gap{flex:0 0 var(--sp-3);}',
      'body .dj-page input.dj-box[type="text"]{flex:1 1 0;min-width:var(--sp-5);max-width:var(--tap-min);width:auto;height:calc(var(--tap-min) + var(--sp-2));min-height:var(--tap-min);padding:0;text-align:center;font-size:var(--fs-l);font-weight:var(--fw-strong);font-variant-numeric:tabular-nums;border-radius:var(--radius-s);}',
      'body .dj-page input.dj-box[aria-invalid="true"]{border-color:var(--c-urgent);}',
      '.dj-status{min-height:var(--tap-min);display:flex;align-items:center;font-size:var(--fs-s);}',
      '.dj-actions{display:flex;flex-direction:column;gap:var(--sp-3);}',
      '.dj-demo{font-size:var(--fs-xs);color:var(--c-text-muted);background:var(--c-surface-2);border-radius:var(--radius-m);padding:var(--sp-3);}',
      '.dj-demo bdi{font-weight:var(--fw-strong);color:var(--c-text);}',
      '.dj-tiles{display:grid;grid-template-columns:1fr 1fr;gap:var(--sp-3);}',
      '.dj-tilewrap{display:flex;flex-direction:column;gap:var(--sp-1);}',
      '.dj-tile{min-height:calc(var(--tap-min) * 2);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--sp-1);padding:var(--sp-3);background:var(--c-surface);border:2px dashed var(--c-border);border-radius:var(--radius-m);color:var(--c-text);text-align:center;}',
      '.dj-tile--taken{border-style:solid;border-color:var(--c-ok);}',
      '.dj-tile--retake{border-style:solid;border-color:var(--c-warn);}',
      '.dj-tile__lbl{font-weight:var(--fw-strong);}',
      '.dj-tile__st{font-size:var(--fs-xs);color:var(--c-text-muted);}',
      '.dj-tile--taken .dj-ico{color:var(--c-ok);}',
      '.dj-tile--retake .dj-ico{color:var(--c-warn);}',
      '.dj-ico{width:var(--md-icon,24px);height:var(--md-icon,24px);fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round;}',
      '.dj-field{display:flex;flex-direction:column;gap:var(--sp-1);}',
      '.dj-field label{font-weight:var(--fw-strong);}',
      '.dj-help{font-size:var(--fs-xs);color:var(--c-text-muted);}',
      '.dj-err{font-size:var(--fs-xs);color:var(--c-urgent);}',
      '.dj-banner{background:var(--c-surface);border-radius:var(--radius-m);box-shadow:var(--shadow-1);padding:var(--sp-4);border-inline-start:4px solid var(--c-warn);display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.dj-big{display:flex;flex-direction:column;align-items:center;gap:var(--sp-3);text-align:center;padding:var(--sp-5) var(--sp-2);}',
      '.dj-disc{width:96px;height:96px;border-radius:50%;display:flex;align-items:center;justify-content:center;background:var(--c-surface-2);color:var(--c-neutral);}',
      '.dj-disc .dj-ico{width:48px;height:48px;}',
      '.dj-disc--ok{background:var(--c-ok);color:var(--c-on-primary);}',
      '.dj-disc--wait .dj-ico{animation:dj-turn 2.4s var(--ease-in-out) infinite;transform-origin:center;transform-box:fill-box;}',
      '@keyframes dj-turn{0%,40%{transform:rotate(0);}60%,100%{transform:rotate(180deg);}}',
      '@media (prefers-reduced-motion:reduce){.dj-disc--wait .dj-ico{animation:none;}}',
      '.dj-switch{display:flex;align-items:center;gap:var(--sp-3);min-height:calc(var(--tap-min) + var(--sp-2));padding:var(--sp-2) var(--sp-4);background:var(--c-surface);border-radius:var(--radius-m);box-shadow:var(--shadow-1);cursor:pointer;}',
      '.dj-switch input{flex:0 0 auto;width:var(--sp-6);height:var(--sp-6);}',
      '.dj-switch__txt{flex:1 1 auto;min-width:0;display:flex;flex-direction:column;}',
      '.dj-switch__t{font-weight:var(--fw-strong);font-size:var(--fs-m);}',
      '.dj-clauses{margin:0;padding:0;list-style:none;display:flex;flex-direction:column;gap:var(--sp-3);}',
      '.dj-clauses li{display:flex;gap:var(--sp-3);background:var(--c-surface);border-radius:var(--radius-m);padding:var(--sp-3) var(--sp-4);box-shadow:var(--shadow-1);}',
      '.dj-clauses b{flex:0 0 auto;color:var(--c-primary);}',
      '.dj-dots{display:flex;gap:var(--sp-2);justify-content:center;}',
      '.dj-dots i{width:var(--sp-3);height:var(--sp-3);border-radius:50%;background:var(--c-border);}',
      '.dj-dots i.is-on{background:var(--c-primary);}',
      '.dj-faceCode{direction:ltr;text-align:center;font-size:var(--fs-xl);letter-spacing:0.3em;}'
    ].join('\n');
    (document.head || document.documentElement).appendChild(s);
  }

  /* ---------------------------------------------------------------- memory kept across a re-render (language switch) */
  var mem = {
    n: 0, digits: [], status: { kind: 'incomplete' }, busy: false, invite: null, inviteDigits: '', linkSeen: null,
    draft: { photos: {}, retake: {}, fields: { nic: '', licence: '', expiry: '' }, fromPhoto: {}, busy: false },
    contractSigned: false,
    consentOn: null,
    face: { attempts: 0, state: 'code', code: '', error: null, busy: false }
  };

  /* ================================================================ join */
  function blank(n) { var a = []; for (var i = 0; i < n; i++) a.push(''); return a; }
  function setDigitsFrom(str) {
    var d = digitsOf(str).slice(0, mem.n);
    mem.digits = blank(mem.n);
    for (var i = 0; i < d.length; i++) mem.digits[i] = d.charAt(i);
  }
  function digitsStr() { return mem.digits.join(''); }
  function isFull() { return digitsStr().length === mem.n; }
  /* a scanned QR, an invite link or a paste: "mdinv1.<hex>.<digits>", ".../join/<code>" or plain digits */
  function applyText(text) {
    var s = String(text == null ? '' : text);
    var link = s.indexOf('/join/');
    if (link >= 0) { s = s.slice(link + 6); try { s = decodeURIComponent(s); } catch (e) { /* keep */ } }
    var m = /mdinv1\.[0-9a-fA-F]+\.([0-9 ]+)/.exec(s);
    var d = m ? digitsOf(m[1]) : digitsOf(s);
    if (!d) return false;
    setDigitsFrom(d);
    mem.invite = m ? m[0].replace(/\s+/g, '') : null;
    mem.inviteDigits = digitsStr();
    return true;
  }

  function renderJoin(params) {
    injectCss();
    var N = codeLen();
    if (mem.n !== N) { mem.n = N; mem.digits = blank(N); mem.status = { kind: 'incomplete' }; mem.invite = null; mem.busy = false; }
    params = params || {};
    var view = q('join', {}) || {};
    if (params.code && params.code !== mem.linkSeen) {
      mem.linkSeen = params.code;
      if (applyText(params.code)) mem.status = { kind: isFull() ? 'ready' : 'incomplete' };
    } else if (view.pendingCode && digitsStr() === '') {
      setDigitsFrom(view.pendingCode);
      mem.status = { kind: 'offline' };
    }

    var inputs = [];
    var statusEl = h('div', { class: 'dj-status', id: 'dj-join-status', role: 'status', 'aria-live': 'polite' });
    var joinBtn = button(S.join, 'primary', function () { attempt(); });
    joinBtn.classList.add('dj-join');
    joinBtn.setAttribute('aria-describedby', 'dj-join-status');
    var rowId = 'dj-code-label';
    var codeRow = h('div', { class: 'dj-codeRow', role: 'group', 'aria-labelledby': rowId, dir: 'ltr' });

    function paintBoxes() { for (var i = 0; i < inputs.length; i++) inputs[i].value = mem.digits[i] || ''; }
    function paintStatus() {
      var st = mem.status || { kind: 'incomplete' };
      var tone = 'neutral', text;
      switch (st.kind) {
        case 'ready': tone = 'ok'; text = t(S.stReady); break;
        case 'checking': text = t(S.stChecking); break;
        case 'wrong': tone = 'urgent'; text = st.triesLeft === 1 ? t(S.stWrongOne) : fmt(S.stWrong, { n: st.triesLeft }); break;
        case 'dead': tone = 'urgent'; text = t(S.stDead); break;
        case 'offline': text = t(S.stOffline); break;
        default: text = fmt(S.stIncomplete, { n: N }); break;
      }
      statusEl.textContent = '';
      statusEl.setAttribute('data-state', st.kind);
      statusEl.appendChild(mark(tone, text));
      var bad = st.kind === 'wrong' || st.kind === 'dead';
      for (var i = 0; i < inputs.length; i++) inputs[i].setAttribute('aria-invalid', bad ? 'true' : 'false');
    }
    function paintButton() {
      var off = !isFull() || mem.busy;
      joinBtn.disabled = off;
      if (off) joinBtn.setAttribute('aria-disabled', 'true'); else joinBtn.removeAttribute('aria-disabled');
    }
    function refresh() { paintStatus(); paintButton(); }
    function recalc() { if (!mem.busy) mem.status = { kind: isFull() ? 'ready' : 'incomplete' }; }

    function setDigit(i, v) {
      mem.digits[i] = v;
      if (mem.invite && digitsStr() !== mem.inviteDigits) mem.invite = null;
    }
    function fillFrom(i, str) {
      var d = digitsOf(str);
      for (var k = 0; k < d.length && i + k < N; k++) setDigit(i + k, d.charAt(k));
      paintBoxes();
      recalc(); refresh();
      var next = Math.min(i + d.length, N - 1);
      if (isFull()) focusEl(joinBtn);
      else focusEl(inputs[next], true);
    }

    function attempt() {
      if (mem.busy || !isFull()) return;
      mem.busy = true;
      mem.status = { kind: 'checking' };
      refresh();
      var c = { code: digitsStr() };
      if (mem.invite && mem.inviteDigits === c.code) c.invite = mem.invite;
      settle(function () { return cmd('join', c); }, function (res) {
        mem.busy = false;
        res = res || {};
        if (res.ok) {
          mem.digits = blank(N); mem.invite = null; mem.status = { kind: 'incomplete' };
          MD.go('profile');
          return;
        }
        var e = String(res.error || '');
        if (e === 'wrong_code' && res.triesLeft > 0) mem.status = { kind: 'wrong', triesLeft: res.triesLeft };
        else if (e === 'wrong_code' || e === 'code_dead' || e === 'expired' || e === 'used' || e === 'replaced' || e === 'locked' || e === 'no_longer_works') mem.status = { kind: 'dead' };
        else mem.status = { kind: 'offline' };   /* offline, bridge errors: never guess, keep the digits, try again by itself */
        refresh();
      });
    }

    for (var i = 0; i < N; i++) {
      (function (i) {
        var inp = h('input', {
          type: 'text', class: 'dj-box', inputmode: 'numeric', pattern: '[0-9]*', autocomplete: i === 0 ? 'one-time-code' : 'off',
          spellcheck: 'false', name: 'code' + (i + 1), enterkeyhint: i === N - 1 ? 'go' : 'next',
          'aria-label': fmt(S.digitLabel, { i: i + 1, n: N })
        });
        inp.value = mem.digits[i] || '';
        inp.addEventListener('focus', function () { try { if (inp.select) inp.select(); } catch (e) { /* ignore */ } });
        inp.addEventListener('input', function () {
          var v = digitsOf(inp.value);
          if (v.length === 2 && mem.digits[i]) { var nv = v.replace(mem.digits[i], ''); if (nv.length === 1) v = nv; }   /* typed over a filled box */
          if (v.length > 1) { fillFrom(i, v); return; }
          if (inp.value !== v) inp.value = v;
          setDigit(i, v);
          recalc(); refresh();
          if (v && i < N - 1) focusEl(inputs[i + 1], true);
          else if (v && isFull()) focusEl(joinBtn);
        });
        inp.addEventListener('keydown', function (ev) {
          var k = ev && ev.key;
          if (k === 'Backspace' && !mem.digits[i] && i > 0) {
            if (ev.preventDefault) ev.preventDefault();
            setDigit(i - 1, ''); inputs[i - 1].value = '';
            recalc(); refresh(); focusEl(inputs[i - 1], true);
          } else if (k === 'ArrowLeft' && i > 0) { if (ev.preventDefault) ev.preventDefault(); focusEl(inputs[i - 1], true); }
          else if (k === 'ArrowRight' && i < N - 1) { if (ev.preventDefault) ev.preventDefault(); focusEl(inputs[i + 1], true); }
          else if (k === 'Enter') { if (ev.preventDefault) ev.preventDefault(); attempt(); }
        });
        inp.addEventListener('paste', function (ev) {
          var data = ev && ev.clipboardData && ev.clipboardData.getData ? ev.clipboardData.getData('text') : '';
          if (!digitsOf(data)) return;
          if (ev.preventDefault) ev.preventDefault();   /* handled here: the whole code fills the boxes */
          var d = digitsOf(data);
          if (/mdinv1\./.test(data) || d.length >= N) { applyText(data); paintBoxes(); recalc(); refresh(); focusEl(isFull() ? joinBtn : inputs[Math.min(d.length, N - 1)], true); }
          else fillFrom(i, d);
        });
        inputs.push(inp);
        codeRow.appendChild(inp);
        if ((i + 1) % GROUP === 0 && i < N - 1) codeRow.appendChild(h('span', { class: 'dj-gap', 'aria-hidden': 'true' }));
      })(i);
    }

    var scanBtn = button(S.scanQr, 'secondary', function () {
      deviceAct({ act: 'scan_qr' }, function (res) {
        var txt = res && res.ok !== false ? (res.code || res.text || res.value) : null;
        if (txt && applyText(txt)) { mem.status = { kind: isFull() ? 'ready' : 'incomplete' }; paintBoxes(); refresh(); focusEl(isFull() ? joinBtn : inputs[0]); }
        else toast(S.scanFailed);
      });
    });
    scanBtn.classList.add('dj-scan');

    function langBtn(code, label) {
      return h('button', { type: 'button', lang: code, 'aria-pressed': MD.lang === code ? 'true' : 'false', onclick: function () { if (MD.lang !== code) MD.setLang(code); } }, label);
    }
    var langRow = h('div', { class: 'dj-lang', role: 'group', 'aria-label': t(S.language) }, [langBtn('en', 'English'), langBtn('ur', 'اردو')]);

    var kids = [
      langRow,
      h('h2', { class: 'dj-h', id: rowId }, S.enterCode),
      codeRow,
      statusEl,
      h('p', { class: 'dj-sub' }, S.inPerson),
      h('div', { class: 'dj-actions' }, [joinBtn, scanBtn])
    ];
    if (view.demo && view.demo.length) {
      var demo = h('div', { class: 'dj-demo' }, [h('div', { class: 'md-strong' }, S.demoCodes)]);
      view.demo.forEach(function (d) { demo.appendChild(h('div', null, [h('bdi', null, d.code), ' · ', d.what])); });
      kids.push(demo);
    }
    var root = h('div', { class: 'dj-page dj-join' }, kids);
    if (mem.status.kind === 'checking') mem.status = { kind: isFull() ? 'ready' : 'incomplete' };
    mem.busy = false;
    refresh();
    watch(root, function () { if (mem.status && mem.status.kind === 'offline' && !mem.busy && isFull()) attempt(); }, 4000);
    return root;
  }

  /* ================================================================ profile */
  var KINDS = ['nicFront', 'nicBack', 'licence', 'selfie', 'photo'];
  var GUIDE = { nicFront: 'card', nicBack: 'card', licence: 'card', selfie: 'face', photo: 'portrait' };
  var FIELDS = [
    { id: 'nic', label: S.fNic, help: S.fmtNic },
    { id: 'licence', label: S.fLicence, help: S.fmtLicence },
    { id: 'expiry', label: S.fExpiry, help: S.fmtExpiry }
  ];
  var MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

  function normField(id, raw) {
    var s = String(raw == null ? '' : raw).replace(/^\s+|\s+$/g, '');
    if (!s) return '';
    if (id === 'nic') {
      var d = digitsOf(s);
      return d.length === 13 ? d.slice(0, 5) + '-' + d.slice(5, 12) + '-' + d.slice(12) : '';
    }
    if (id === 'licence') {
      var u = s.toUpperCase().replace(/\s+/g, '-');
      return /^[A-Z0-9][A-Z0-9-]{3,19}$/.test(u) ? u : '';
    }
    var y, mo, da, m;
    if ((m = /^(\d{1,2})\s+([A-Za-z]{3})[a-z]*\s+(\d{4})$/.exec(s))) { da = +m[1]; mo = MON.indexOf(m[2].charAt(0).toUpperCase() + m[2].slice(1, 3).toLowerCase()) + 1; y = +m[3]; }
    else if ((m = /^(\d{1,2})[\/.-](\d{1,2})[\/.-](\d{4})$/.exec(s))) { da = +m[1]; mo = +m[2]; y = +m[3]; }
    else if ((m = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(s))) { y = +m[1]; mo = +m[2]; da = +m[3]; }
    else return '';
    if (!mo || mo > 12 || !da || da > 31 || y < 1900 || y > 2200) return '';
    var dt = new Date(Date.UTC(y, mo - 1, da));
    if (dt.getUTCMonth() !== mo - 1 || dt.getUTCDate() !== da) return '';
    return da + ' ' + MON[mo - 1] + ' ' + y;
  }

  function tileState(kind) {
    if (!mem.draft.photos[kind]) return 'empty';
    return mem.draft.retake[kind] ? 'retake' : 'taken';
  }
  function takenCount() { var n = 0; KINDS.forEach(function (k) { if (mem.draft.photos[k]) n++; }); return n; }

  function renderProfile(params) {
    injectCss();
    params = params || {};
    var view = q('profile', {}) || {};
    var d = mem.draft;
    /* the phone's saved draft comes back with the view (tiles kept after a decline or a restart) */
    if (view.tiles) KINDS.forEach(function (k) { if (!d.photos[k] && view.tiles[k] && view.tiles[k] !== 'empty') { d.photos[k] = 'saved'; if (view.tiles[k] === 'retake') d.retake[k] = true; } });
    if (view.fields) FIELDS.forEach(function (f) { if (!d.fields[f.id] && view.fields[f.id]) d.fields[f.id] = view.fields[f.id]; });
    var declined = !!(params.declined || view.declined);

    var tilesEl = h('div', { class: 'dj-tiles' });
    var countEl = h('span', { class: 'dj-h' });
    var missEl = h('p', { class: 'dj-sub', role: 'status', 'aria-live': 'polite' });
    var inputs = {}, errs = {}, helps = {};

    function paintCount() {
      countEl.textContent = '';
      countEl.appendChild(document.createTextNode(t(S.photosHead) + ' · '));
      countEl.appendChild(h('bdi', null, takenCount() + ' ' + t(S.of) + ' ' + KINDS.length));
    }
    function paintTiles() {
      tilesEl.textContent = '';
      KINDS.forEach(function (k) {
        var st = tileState(k);
        var word = st === 'taken' ? S.taken : (st === 'retake' ? S.retakeAdvised : S.takePhoto);
        var tile = h('button', {
          type: 'button', class: 'dj-tile dj-tile--' + st, 'data-kind': k, 'data-state': st,
          'aria-label': t(S[k]) + ', ' + t(word),
          onclick: function () { takePhoto(k); }
        }, [icon(st === 'taken' ? 'tick' : (st === 'retake' ? 'warn' : 'camera')), h('span', { class: 'dj-tile__lbl' }, S[k]), h('span', { class: 'dj-tile__st' }, word)]);
        var wrap = h('div', { class: 'dj-tilewrap' }, [tile]);
        if (st === 'retake') {
          wrap.appendChild(h('p', { class: 'dj-help' }, S.retakeWhy));
          wrap.appendChild(button(S.keepIt, 'tertiary', function () { d.retake[k] = false; paintTiles(); }, { full: true }));
        }
        tilesEl.appendChild(wrap);
      });
    }
    function paintAll() { paintCount(); paintTiles(); }

    function setField(id, val, fromPhoto) {
      d.fields[id] = val;
      if (inputs[id]) inputs[id].value = val;
      d.fromPhoto[id] = !!fromPhoto && !!val;
      if (helps[id]) helps[id].textContent = d.fromPhoto[id] ? t(S.fromPhoto) : '';
      if (errs[id]) errs[id].textContent = '';
    }
    function takePhoto(kind) {
      if (d.busy) return;
      d.busy = true;
      deviceAct({ act: 'photo', kind: kind, guide: GUIDE[kind] }, function (res) {
        d.busy = false;
        if (!res || res.ok === false) { if (res && (res.error === 'denied' || res.error === 'camera_off')) toast(S.cameraOff); return; }
        d.photos[kind] = res.id || res.photo || res.photoId || 'taken';
        d.retake[kind] = res.advice === 'retake';
        missEl.textContent = '';
        var read = res.read || {};
        FIELDS.forEach(function (f) {
          var v = read[f.id] ? normField(f.id, read[f.id]) : '';
          if (v && !d.fields[f.id]) setField(f.id, v, true);
        });
        paintAll();
      });
    }
    function commitField(id) {
      var raw = inputs[id] ? inputs[id].value : d.fields[id];
      var v = normField(id, raw);
      if (raw && String(raw).replace(/\s+/g, '') && !v) {
        setField(id, '', false);
        var f = FIELDS.filter(function (x) { return x.id === id; })[0];
        if (errs[id]) errs[id].textContent = fmt(S.fmtRefused, { fmt: t(f.help) });
        return;
      }
      if (v !== d.fields[id]) d.fromPhoto[id] = false;
      d.fields[id] = v;
      if (inputs[id]) inputs[id].value = v;
      if (helps[id]) helps[id].textContent = d.fromPhoto[id] ? t(S.fromPhoto) : '';
      if (errs[id]) errs[id].textContent = '';
    }

    function onSend() {
      FIELDS.forEach(function (f) { commitField(f.id); });
      var missing = KINDS.filter(function (k) { return !d.photos[k]; });
      if (missing.length) {
        missEl.textContent = fmt(S.stillToTake, { list: missing.map(function (k) { return t(S[k]); }).join(', ') });
        var firstTile = tilesEl.querySelector ? tilesEl.querySelector('[data-kind="' + missing[0] + '"]') : null;
        focusEl(firstTile);
        return;
      }
      missEl.textContent = '';
      var fields = {};
      FIELDS.forEach(function (f) { if (d.fields[f.id]) fields[f.id] = d.fields[f.id]; });
      var photos = {};
      KINDS.forEach(function (k) { photos[k] = d.photos[k]; });
      settle(function () { return cmd('send_profile', { photos: photos, fields: fields }); }, function (res) {
        if (res && res.ok) { d.retake = {}; MD.go('status'); return; }
        missEl.textContent = t(S.notSent);
      });
    }

    var kids = [];
    if (declined) {
      kids.push(h('div', { class: 'dj-banner', role: 'status' }, [
        h('div', { class: 'md-strong' }, S.declinedHead),
        h('div', { class: 'dj-sub' }, S.declinedBody),
        button(S.callOwner, 'secondary', function () { deviceAct({ act: 'call_owner' }, function () { /* the shell opens the dialer */ }); })
      ]));
    }
    paintAll();
    kids.push(h('section', { class: 'dj-vstack md-vstack', 'aria-label': t(S.photosHead) }, [countEl, tilesEl]));

    var fieldsBox = h('section', { class: 'md-vstack', 'aria-label': t(S.detailsHead) }, [h('h2', { class: 'dj-h' }, S.detailsHead)]);
    FIELDS.forEach(function (f) {
      var id = 'dj-f-' + f.id;
      var inp = h('input', { type: 'text', id: id, name: f.id, autocomplete: 'off', spellcheck: 'false', inputmode: f.id === 'nic' ? 'numeric' : 'text', 'aria-describedby': id + '-h' });
      inp.value = d.fields[f.id] || '';
      inp.addEventListener('change', function () { commitField(f.id); });
      inp.addEventListener('blur', function () { commitField(f.id); });
      var help = h('div', { class: 'dj-help', id: id + '-h' });
      var err = h('div', { class: 'dj-err', role: 'alert' });
      help.textContent = d.fromPhoto[f.id] ? t(S.fromPhoto) : '';
      inputs[f.id] = inp; errs[f.id] = err; helps[f.id] = help;
      fieldsBox.appendChild(h('div', { class: 'dj-field' }, [
        h('label', { for: id }, f.label),
        inp, h('div', { class: 'dj-help' }, f.help), help, err
      ]));
    });
    kids.push(fieldsBox);
    kids.push(missEl);
    var send = button(S.sendOwner, 'primary', onSend);
    send.classList.add('dj-send');
    kids.push(send);
    return h('div', { class: 'dj-page dj-profile' }, kids);
  }

  /* ================================================================ status */
  function renderStatus() {
    injectCss();
    var shown = null, continued = false;
    var box = h('div', { class: 'dj-big', 'aria-live': 'polite' });
    var root = h('div', { class: 'dj-page dj-status-page' }, [box]);

    function disc(name, cls) { return h('div', { class: 'dj-disc ' + (cls || ''), 'aria-hidden': 'true' }, [icon(name)]); }
    function paint(view) {
      var state = view && view.state ? view.state : 'unknown';
      var key = state + '|' + (view && view.queued ? 'q' : '') + '|' + (view && view.demo ? 'd' : '');
      if (key === shown) return;
      shown = key;
      box.textContent = '';
      var head, body, tone = 'neutral', glyph = disc('hourglass', 'dj-disc--wait'), extra = [];
      if (state === 'accepted') { head = S.stAcceptedHead; body = S.stAcceptedBody; tone = 'ok'; glyph = disc('tick', 'dj-disc--ok'); }
      else if (state === 'declined') { head = S.declinedHead; body = S.declinedBody; tone = 'urgent'; glyph = disc('warn'); }
      else if (state === 'new_phone') { head = S.stPhoneHead; body = S.stPhoneBody; glyph = disc('phone', 'dj-disc--wait'); }
      else if (state === 'waiting') { head = S.stWaitingHead; body = S.stWaitingBody; }
      else { head = S.stUnknownHead; body = S.stUnknownBody; glyph = disc('hourglass'); }
      box.appendChild(glyph);
      box.appendChild(h('h2', { class: 'dj-h', 'data-state': state }, head));
      box.appendChild(mark(tone, state === 'accepted' ? S.stAcceptedHead : (state === 'declined' ? S.declinedHead : (state === 'unknown' ? S.notKnown : S.waiting))));
      box.appendChild(h('p', { class: 'dj-sub' }, body));
      if (view && view.queued) box.appendChild(mark('neutral', S.savedOffline));
      if (state === 'waiting' || state === 'new_phone' || state === 'declined') extra.push(button(S.callOwner, 'secondary', function () { deviceAct({ act: 'call_owner' }, function () { /* dialer */ }); }));
      if (state === 'declined') extra.unshift(button(S.sendAgain, 'primary', function () { MD.go('profile', { declined: true }); }));
      if (view && view.demo) {
        extra.push(button(S.demoAccept, 'tertiary', function () { settle(function () { return cmd('demo_owner_decision', { to: 'accepted' }); }, function () { poll(); }); }));
        extra.push(button(S.demoDecline, 'tertiary', function () { settle(function () { return cmd('demo_owner_decision', { to: 'declined' }); }, function () { poll(); }); }));
      }
      if (extra.length) box.appendChild(h('div', { class: 'dj-actions', style: 'width:100%' }, extra));

      if (state === 'accepted' && !continued) {
        continued = true;
        mem.draft = { photos: {}, retake: {}, fields: { nic: '', licence: '', expiry: '' }, fromPhoto: {}, busy: false };
        later(root, function () { MD.go('allow', { which: 'notifications' }); }, 1500);
      } else if (state === 'declined' && !continued) {
        continued = true;
        later(root, function () { MD.go('profile', { declined: true }); }, 1500);
      }
    }
    function poll() { if (!continued) paint(q('status', {})); }
    paint(q('status', {}));
    watch(root, poll, 3000);
    return root;
  }

  /* ================================================================ allow */
  var ALLOW = {
    notifications: { icon: 'bell', title: S.notifTitle, body: S.notifBody, note: null, next: ['allow', { which: 'location' }] },
    location: { icon: 'pin', title: S.locTitle, body: S.locBody, note: S.locNote, next: ['allow', { which: 'battery' }] },
    battery: { icon: 'battery', title: S.batTitle, body: S.batBody, note: S.batNote, next: ['consent', {}] }
  };
  var ALLOW_ORDER = ['notifications', 'location', 'battery'];

  function renderAllow(params) {
    injectCss();
    var which = params && ALLOW[params.which] ? params.which : 'notifications';
    var spec = ALLOW[which];
    var busy = false;
    function proceed(allowed) {
      settle(function () { return cmd('permission_answer', { which: which, allowed: allowed }); }, function () {
        busy = false;
        MD.go(spec.next[0], spec.next[1]);   /* never blocks: the next page opens whatever the answer or the answer's fate */
      });
    }
    var allowBtn = button(S.allow, 'secondary', function () {
      if (busy) return;
      busy = true;
      deviceAct({ act: 'ask_permission', which: which }, function (res) {
        var granted = !!res && res.ok !== false && res.granted !== false;
        proceed(granted);
      });
    });
    allowBtn.classList.add('dj-allow');
    var notNowBtn = button(S.notNow, 'secondary', function () { if (busy) return; busy = true; proceed(false); });
    notNowBtn.classList.add('dj-notnow');
    var kids = [
      h('div', { class: 'dj-sub', 'data-step': which }, fmt(S.stepOfN, { i: ALLOW_ORDER.indexOf(which) + 1, n: ALLOW_ORDER.length })),
      h('div', { class: 'dj-big' }, [
        h('div', { class: 'dj-disc', 'aria-hidden': 'true' }, [icon(spec.icon)]),
        h('h2', { class: 'dj-h' }, spec.title),
        h('p', { class: 'dj-sub' }, spec.body)
      ])
    ];
    if (spec.note) kids.push(h('p', { class: 'dj-help' }, spec.note));
    kids.push(h('div', { class: 'dj-actions' }, [allowBtn, notNowBtn]));
    return h('div', { class: 'dj-page dj-allow-page', 'data-which': which }, kids);
  }

  /* ================================================================ consent and contract */
  var PURPOSES = [
    { id: 'location', title: S.pLocation, sub: S.pLocationSub },
    { id: 'photos', title: S.pPhotos, sub: S.pPhotosSub },
    { id: 'pay', title: S.pPay, sub: S.pPaySub }
  ];

  function consentView() { return q('consent', {}) || {}; }
  function consentOn(view) {
    if (!mem.consentOn) {
      mem.consentOn = {};
      PURPOSES.forEach(function (p) {
        var on = false;
        if (view.purposes) view.purposes.forEach(function (x) { if (x && x.id === p.id) on = !!x.on; });
        mem.consentOn[p.id] = on;
      });
    }
    return mem.consentOn;
  }

  function renderConsent() {
    injectCss();
    var view = consentView();
    var on = consentOn(view);
    var signed = mem.contractSigned || !!view.contractSigned;
    var locNote = h('p', { class: 'dj-help', role: 'status', 'aria-live': 'polite' });
    var msg = h('p', { class: 'dj-err', role: 'alert' });
    function paintNote() { locNote.textContent = on.location ? '' : t(S.locOffNote); }

    var kids = [h('p', { class: 'dj-sub' }, S.consentLead)];
    PURPOSES.forEach(function (p) {
      var cb = h('input', { type: 'checkbox', role: 'switch', 'data-purpose': p.id, name: p.id, 'aria-checked': on[p.id] ? 'true' : 'false' });
      cb.checked = !!on[p.id];
      cb.addEventListener('change', function () { on[p.id] = !!cb.checked; cb.setAttribute('aria-checked', on[p.id] ? 'true' : 'false'); paintNote(); });
      kids.push(h('label', { class: 'dj-switch' }, [
        cb,
        h('span', { class: 'dj-switch__txt' }, [h('span', { class: 'dj-switch__t' }, p.title), h('span', { class: 'dj-help' }, p.sub)])
      ]));
    });
    paintNote();
    kids.push(locNote);
    kids.push(MD.ui.rows([MD.ui.listRow({
      title: S.contractRow, sub: signed ? S.contractDone : S.contractRowSub,
      mark: signed ? { tone: 'ok', label: '' } : null,
      onTap: function () { MD.go('contract'); }
    })]));
    kids.push(h('p', { class: 'dj-help' }, S.acceptHint));
    kids.push(msg);
    var busy = false;
    var accept = button(S.accept, 'primary', function () {
      if (busy) return;
      busy = true;
      var purposes = PURPOSES.filter(function (p) { return on[p.id]; }).map(function (p) { return p.id; });
      settle(function () { return cmd('consent_decide', { purposes: purposes }); }, function (res) {
        if (!res || !res.ok) { busy = false; msg.textContent = t(S.consentNotSaved); return; }
        function next() {
          busy = false;
          var v = consentView();
          MD.go(v.needFace ? 'face-enrol' : 'duty');
        }
        if (signed) { next(); return; }
        settle(function () { return cmd('contract_sign'); }, function (r2) {
          if (r2 && r2.ok) mem.contractSigned = true;
          next();
        });
      });
    });
    accept.classList.add('dj-accept');
    kids.push(accept);
    if (view.demo) {
      kids.push(button(S.demoFace, 'tertiary', function () { settle(function () { return cmd('demo_face_checks', { on: true }); }, function () { toast(S.demoFace); }); }));
    }
    return h('div', { class: 'dj-page dj-consent' }, kids);
  }

  function renderContract() {
    injectCss();
    var view = consentView();
    var c = view.contract || {};
    var clauses = c.clauses || [];
    var signed = mem.contractSigned || !!view.contractSigned;
    var kids = [h('p', { class: 'dj-sub' }, S.contractLead)];
    if (clauses.length) {
      var ol = h('ol', { class: 'dj-clauses' });
      clauses.forEach(function (cl, i) { ol.appendChild(h('li', null, [h('b', null, String(i + 1) + '.'), h('span', null, cl)])); });
      kids.push(ol);
    } else {
      kids.push(MD.ui.emptyState({ title: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' }, body: { en: 'The contract text has not loaded. Nothing is wrong.', ur: 'معاہدے کا متن لوڈ نہیں ہوا۔ کوئی خرابی نہیں۔' } }));
    }
    if (signed) {
      kids.push(mark('ok', S.contractDone));
      kids.push(button(S.contractBack, 'secondary', function () { MD.go('consent'); }));
    } else {
      var busy = false;
      var b = button(S.contractAccept, 'primary', function () {
        if (busy) return;
        busy = true;
        settle(function () { return cmd('contract_sign'); }, function (res) {
          busy = false;
          if (res && res.ok) { mem.contractSigned = true; MD.go('consent'); } else toast(S.consentNotSaved);
        });
      });
      b.classList.add('dj-contract-accept');
      kids.push(b);
    }
    return h('div', { class: 'dj-page dj-contract' }, kids);
  }

  /* ================================================================ face-enrol (only when the owner turned face checks on) */
  var MOVES = [['straight', S.moveStraight], ['left', S.moveLeft], ['right', S.moveRight], ['up', S.moveUp], ['down', S.moveDown]];

  function renderFace() {
    injectCss();
    var f = mem.face;
    var box = h('div', { class: 'dj-page dj-face', 'data-state': f.state });
    var codeInp = null;

    function fail(kind) {
      f.attempts++;
      f.busy = false;
      if (f.attempts >= FACE_TRIES) { f.state = 'failed'; }
      else {
        f.state = 'code';
        var left = FACE_TRIES - f.attempts;
        var msg = kind === 'code' ? (left === 1 ? S.faceTryCodeOne : S.faceTryCode) : (left === 1 ? S.faceTryBadOne : S.faceTryBad);
        f.error = fmt(msg, { n: left });
      }
      paint();
    }
    function start() {
      var code = codeInp ? digitsOf(codeInp.value).slice(0, FACE_CODE_DIGITS) : f.code;
      f.code = code;
      if (code.length !== FACE_CODE_DIGITS) { f.error = t(S.faceNeedCode); paint(); return; }
      if (f.busy) return;
      f.busy = true; f.error = null; f.state = 'capturing';
      paint();
      var moves = MOVES.slice(0, 3).map(function (m) { return m[0]; });
      deviceAct({ act: 'face_frames', moves: moves }, function (res) {
        if (!res || res.ok === false) { fail('capture'); return; }
        var frames = res.frames || [];
        function enrol(allFrames) {
          settle(function () { return cmd('face_enrol', { code: code, frames: allFrames.length }); }, function (r) {
            if (r && r.ok) { f.busy = false; f.state = 'enrolled'; paint(); }
            else fail(r && r.error === 'bad_code' ? 'code' : 'capture');
          });
        }
        if (res.more && res.more > 0 && frames.length < 5) {
          var extra = MOVES.slice(3, 3 + Math.min(res.more, 5 - frames.length)).map(function (m) { return m[0]; });
          deviceAct({ act: 'face_frames', moves: extra }, function (r2) {
            if (!r2 || r2.ok === false) { fail('capture'); return; }
            enrol(frames.concat(r2.frames || []));
          });
        } else enrol(frames);
      });
    }
    function done() { MD.go('duty'); }

    function paint() {
      box.textContent = '';
      box.setAttribute('data-state', f.state);
      codeInp = null;
      if (f.state === 'code') {
        box.appendChild(h('p', { class: 'dj-sub' }, S.faceLead));
        codeInp = h('input', { type: 'text', id: 'dj-face-code', name: 'faceCode', class: 'dj-faceCode', inputmode: 'numeric', pattern: '[0-9]*', autocomplete: 'off', spellcheck: 'false', maxlength: String(FACE_CODE_DIGITS) });
        codeInp.value = f.code || '';
        box.appendChild(h('div', { class: 'dj-field' }, [h('label', { for: 'dj-face-code' }, S.faceCode), codeInp]));
        if (f.error) box.appendChild(h('div', { class: 'dj-status', role: 'alert' }, [mark('urgent', f.error)]));
        var go = button(S.faceStart, 'primary', start);
        go.classList.add('dj-face-start');
        box.appendChild(go);
      } else if (f.state === 'capturing') {
        var dots = h('div', { class: 'dj-dots', 'aria-hidden': 'true' });
        MOVES.slice(0, 3).forEach(function (m, i) { dots.appendChild(h('i', { class: i === 0 ? 'is-on' : '' })); });
        box.appendChild(h('div', { class: 'dj-big', role: 'status', 'aria-live': 'polite' }, [
          h('div', { class: 'dj-disc dj-disc--wait', 'aria-hidden': 'true' }, [icon('face')]),
          h('h2', { class: 'dj-h' }, S.faceCapturing),
          h('p', { class: 'dj-sub' }, S.faceCapturingBody),
          h('p', { class: 'dj-help' }, MOVES.slice(0, 3).map(function (m, i) { return (i ? ' · ' : '') + t(m[1]); }).join('')),
          dots
        ]));
      } else if (f.state === 'enrolled') {
        box.appendChild(h('div', { class: 'dj-big' }, [
          h('div', { class: 'dj-disc dj-disc--ok', 'aria-hidden': 'true' }, [icon('tick')]),
          h('h2', { class: 'dj-h' }, S.faceDoneHead),
          mark('ok', S.faceDoneHead),
          h('p', { class: 'dj-sub' }, S.faceDoneBody)
        ]));
        var c1 = button(S.cont, 'primary', done); c1.classList.add('dj-face-continue'); box.appendChild(c1);
      } else {
        box.appendChild(h('div', { class: 'dj-big' }, [
          h('div', { class: 'dj-disc', 'aria-hidden': 'true' }, [icon('warn')]),
          h('h2', { class: 'dj-h' }, S.faceFailHead),
          h('p', { class: 'dj-sub' }, S.faceFailBody)
        ]));
        var c2 = button(S.cont, 'primary', done); c2.classList.add('dj-face-continue'); box.appendChild(c2);
      }
    }
    if (f.state === 'capturing') { f.state = 'code'; f.busy = false; }   /* a re-render during a capture starts the step again */
    paint();
    return box;
  }

  /* ================================================================ registration */
  MD.registerPage('join', { tab: null, title: S.joinTitle, render: renderJoin });
  MD.registerPage('profile', { tab: null, title: S.profileTitle, render: renderProfile });
  MD.registerPage('status', { tab: null, title: S.statusTitle, render: renderStatus });
  MD.registerPage('allow', { tab: null, title: S.allowHead, render: renderAllow });
  MD.registerPage('consent', { tab: null, title: S.consentTitle, render: renderConsent });
  MD.registerPage('contract', { tab: null, title: S.contractTitle, render: renderContract });
  MD.registerPage('face-enrol', { tab: null, title: S.faceTitle, render: renderFace });

  /* test and stand-in hook: forget what the pages remember (a fresh install) */
  window.MD_JOIN = {
    reset: function () {
      mem.n = 0; mem.digits = []; mem.status = { kind: 'incomplete' }; mem.busy = false; mem.invite = null; mem.inviteDigits = ''; mem.linkSeen = null;
      mem.draft = { photos: {}, retake: {}, fields: { nic: '', licence: '', expiry: '' }, fromPhoto: {}, busy: false };
      mem.contractSigned = false; mem.consentOn = null;
      mem.face = { attempts: 0, state: 'code', code: '', error: null, busy: false };
    }
  };
})();

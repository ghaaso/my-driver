/* setup.js — owner-UI prototype, setup piece (P45-setup).
   Pages: setup-signup, setup-invite, setup-face, setup-all (tab null).
   Built against UI-PLAN B4.3 only. Classic script, globals, no modules. */
(function () {
  'use strict';

  /* ---------- strings ({en, ur}; Urdu is a draft) ---------- */
  var S = {
    signupTitle: { en: 'Welcome', ur: 'خوش آمدید' },
    signupHead: { en: 'Let’s set up your household', ur: 'آئیں اپنا گھر ترتیب دیں' },
    signupSub: { en: 'It takes a few minutes. You can stop and come back any time.', ur: 'چند منٹ لگتے ہیں۔ آپ کسی بھی وقت رک کر واپس آ سکتے ہیں۔' },
    roleLabel: { en: 'I am the…', ur: 'میں ہوں…' },
    owner: { en: 'Owner', ur: 'مالک' },
    ownerSub: { en: 'I employ a driver', ur: 'میں نے ڈرائیور رکھا ہے' },
    driver: { en: 'Driver', ur: 'ڈرائیور' },
    driverSub: { en: 'I work for a household', ur: 'میں گھر کے لیے کام کرتا ہوں' },
    driverOnly: { en: 'The driver app is a separate app. This prototype shows the owner side.', ur: 'ڈرائیور ایپ الگ ہے۔ یہ نمونہ مالک کا حصہ دکھاتا ہے۔' },
    passkeyHead: { en: 'Your passkey', ur: 'آپ کی پاس کی' },
    passkeyBody: { en: 'Your phone’s screen lock is your key. No password to remember.', ur: 'آپ کے فون کا اسکرین لاک ہی آپ کی چابی ہے۔ کوئی پاس ورڈ یاد رکھنے کی ضرورت نہیں۔' },
    passkeyBtn: { en: 'Create passkey', ur: 'پاس کی بنائیں' },
    passkeyWork: { en: 'Creating…', ur: 'بنا رہے ہیں…' },
    passkeyDone: { en: 'Passkey created', ur: 'پاس کی بن گئی' },
    pickFirst: { en: 'Choose your role first', ur: 'پہلے اپنا کردار چنیں' },

    inviteTitle: { en: 'Invite your driver', ur: 'ڈرائیور کو مدعو کریں' },
    inviteHead: { en: 'Your driver’s code', ur: 'ڈرائیور کا کوڈ' },
    inviteHow: { en: 'Your driver opens the app, taps “I am the driver” and types this code or scans it.', ur: 'ڈرائیور ایپ کھول کر “میں ڈرائیور ہوں” دبائے اور یہ کوڈ لکھے یا اسکین کرے۔' },
    liveFor: { en: 'Valid for', ur: 'باقی وقت' },
    expired: { en: 'Code expired', ur: 'کوڈ ختم ہو گیا' },
    expiredBody: { en: 'Codes work for 10 minutes. Make a new one.', ur: 'کوڈ 10 منٹ چلتا ہے۔ نیا کوڈ بنائیں۔' },
    newCode: { en: 'New code', ur: 'نیا کوڈ' },
    shareCode: { en: 'Send by WhatsApp', ur: 'واٹس ایپ پر بھیجیں' },
    noticeShareTitle: { en: 'Before you send', ur: 'بھیجنے سے پہلے' },
    noticeShareBody: { en: 'The app will open WhatsApp so you can pick your driver. It reads no contacts and sends nothing by itself.', ur: 'ایپ واٹس ایپ کھولے گی تاکہ آپ ڈرائیور چنیں۔ یہ کوئی رابطہ نہیں پڑھتی اور خود کچھ نہیں بھیجتی۔' },
    sent: { en: 'Ready to send. Waiting for your driver.', ur: 'بھیجنے کے لیے تیار۔ ڈرائیور کا انتظار ہے۔' },
    waitingDriver: { en: 'Waiting for your driver’s profile', ur: 'ڈرائیور کے پروفائل کا انتظار' },
    waitingBody: { en: 'Nothing to do. We’ll tell you when it arrives.', ur: 'آپ کو کچھ نہیں کرنا۔ آنے پر ہم بتائیں گے۔' },
    simArrive: { en: 'Show the driver’s profile (demo)', ur: 'ڈرائیور کا پروفائل دکھائیں (ڈیمو)' },
    profileHead: { en: 'Ahmed Raza sent their profile', ur: 'احمد رضا نے اپنا پروفائل بھیجا' },
    profileBody: { en: 'Photo, ID card, licence. Check them, then accept.', ur: 'تصویر، شناختی کارڈ، لائسنس۔ دیکھیں، پھر قبول کریں۔' },
    accept: { en: 'Accept profile', ur: 'پروفائل قبول کریں' },
    acceptConfirmTitle: { en: 'Accept this profile?', ur: 'یہ پروفائل قبول کریں؟' },
    acceptConfirmBody: { en: 'Ahmed Raza joins your household. You can still end employment later.', ur: 'احمد رضا آپ کے گھر میں شامل ہو جائیں گے۔ بعد میں ملازمت ختم بھی کی جا سکتی ہے۔' },
    accepted: { en: 'Profile accepted', ur: 'پروفائل قبول ہو گیا' },
    next: { en: 'Continue', ur: 'آگے بڑھیں' },
    toHome: { en: 'Back to home', ur: 'ہوم پر جائیں' },
    codeUsed: { en: 'Code used. Your driver has joined.', ur: 'کوڈ استعمال ہو گیا۔ ڈرائیور شامل ہو گیا۔' },

    faceTitle: { en: 'Face check setup', ur: 'چہرے کی جانچ کی ترتیب' },
    faceHead: { en: 'Enrolment code', ur: 'اندراج کا کوڈ' },
    faceNotNeeded: { en: 'Not needed', ur: 'ضرورت نہیں' },
    faceNotNeededBody: { en: 'Your face-check mode doesn’t need enrolment. Nothing to do here.', ur: 'آپ کے چہرے کی جانچ کے طریقے میں اندراج کی ضرورت نہیں۔ یہاں کچھ نہیں کرنا۔' },
    faceEnrolled: { en: 'Enrolled', ur: 'اندراج مکمل' },
    faceEnrolledBody: { en: 'Your driver’s face is saved on their phone. Nothing more to do.', ur: 'ڈرائیور کا چہرہ ان کے فون میں محفوظ ہے۔ مزید کچھ نہیں کرنا۔' },
    faceFailed: { en: 'Enrolment did not work', ur: 'اندراج نہیں ہو سکا' },
    faceFailedBody: { en: 'The photo was too dark or blurred. Make a new code and try again in good light.', ur: 'تصویر اندھیری یا دھندلی تھی۔ نیا کوڈ بنائیں اور روشنی میں دوبارہ کوشش کریں۔' },
    faceWhatHead: { en: 'What your driver does', ur: 'ڈرائیور کیا کرتا ہے' },
    faceStep1: { en: 'Opens the app and taps “Set up face check”.', ur: 'ایپ کھول کر “چہرے کی جانچ” دباتا ہے۔' },
    faceStep2: { en: 'Types this code.', ur: 'یہ کوڈ لکھتا ہے۔' },
    faceStep3: { en: 'Takes one clear selfie in good light.', ur: 'روشنی میں ایک صاف سیلفی لیتا ہے۔' },
    faceDemoOk: { en: 'Driver enrolled (demo)', ur: 'ڈرائیور کا اندراج ہو گیا (ڈیمو)' },
    faceDemoFail: { en: 'Enrolment failed (demo)', ur: 'اندراج ناکام (ڈیمو)' },
    faceDemoLabel: { en: 'Demo only', ur: 'صرف ڈیمو' },

    allTitle: { en: 'Setup', ur: 'ترتیب' },
    allProgress: { en: 'done', ur: 'مکمل' },
    allOf: { en: 'of', ur: 'میں سے' },
    allEmpty: { en: 'Setup steps will show here once you sign up.', ur: 'سائن اپ کے بعد ترتیب کے مراحل یہاں نظر آئیں گے۔' },
    allAllDone: { en: 'All set. Your driver can start duty.', ur: 'سب تیار ہے۔ ڈرائیور ڈیوٹی شروع کر سکتا ہے۔' },
    subDone: { en: 'Done', ur: 'مکمل' },
    subWaiting: { en: 'Waiting', ur: 'انتظار' },
    subAvail: { en: 'Ready', ur: 'تیار' },
    subBlocked: { en: 'Needs an earlier step first', ur: 'پہلے پچھلا مرحلہ ضروری ہے' },
    systemHead: { en: 'Offline maps', ur: 'آف لائن نقشے' },
    mapNot: { en: 'Not downloaded', ur: 'ڈاؤن لوڈ نہیں' },
    mapGoing: { en: 'Downloading', ur: 'ڈاؤن لوڈ ہو رہا ہے' },
    mapReady: { en: 'Ready', ur: 'تیار' },
    mapBody: { en: 'Lahore map pack, about 40 MB. Works without internet.', ur: 'لاہور کا نقشہ، تقریباً 40 ایم بی۔ انٹرنیٹ کے بغیر چلتا ہے۔' },
    mapBtn: { en: 'Download', ur: 'ڈاؤن لوڈ' },
    mapNoticeTitle: { en: 'Download the map?', ur: 'نقشہ ڈاؤن لوڈ کریں؟' },
    mapNoticeBody: { en: 'About 40 MB of mobile data. Best on Wi-Fi.', ur: 'تقریباً 40 ایم بی موبائل ڈیٹا۔ وائی فائی پر بہتر ہے۔' },
    mapOk: { en: 'Download', ur: 'ڈاؤن لوڈ' },
    mapToast: { en: 'Map pack ready', ur: 'نقشہ تیار ہے' },
    // fallback chain when the data piece gives no setup view
    stepSignup: { en: 'Sign up', ur: 'سائن اپ' },
    stepInvite: { en: 'Invite your driver', ur: 'ڈرائیور کو مدعو کریں' },
    stepProfile: { en: 'Accept driver’s profile', ur: 'ڈرائیور کا پروفائل قبول کریں' },
    stepPlaces: { en: 'Places', ur: 'جگہیں' },
    stepShifts: { en: 'Shifts', ur: 'شفٹیں' },
    stepVehicle: { en: 'Vehicle', ur: 'گاڑی' },
    stepPay: { en: 'Pay settings', ur: 'تنخواہ کی ترتیب' },
    stepFace: { en: 'Face check code', ur: 'چہرے کی جانچ کا کوڈ' },
    stepContract: { en: 'Driver accepts contract', ur: 'ڈرائیور معاہدہ قبول کرے' }
  };

  /* ---------- helpers ---------- */
  function t(d) {
    if (typeof MD !== 'undefined' && MD.t) return MD.t(d);
    return d && (d.en || '');
  }
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  function q(view, params) {
    try {
      if (window.MD_FFI && MD_FFI.query) return MD_FFI.query(view, params) || null;
    } catch (e) { /* neutral */ }
    return null;
  }
  // Command shape is fixed only by name in the contract; pass the name under common keys.
  function cmd(name, extra) {
    var c = { type: name, cmd: name, name: name };
    if (extra) for (var k in extra) c[k] = extra[k];
    try {
      if (window.MD_FFI && MD_FFI.handle) return MD_FFI.handle(c);
    } catch (e) { /* ignore: stand-in may be missing */ }
    return null;
  }
  function btn(label, kind, onTap) {
    if (window.MD && MD.ui && MD.ui.button) return MD.ui.button({ label: label, kind: kind, onTap: onTap });
    var b = el('button', 'setup-fallback-btn setup-fallback-' + kind, label);
    b.type = 'button';
    b.addEventListener('click', onTap);
    return b;
  }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function fmt(sec) { return pad(Math.floor(sec / 60)) + ':' + pad(sec % 60); }
  function newCode() {
    var a = '';
    for (var i = 0; i < 6; i++) a += Math.floor(Math.random() * 10);
    return a;
  }
  function spaced(c) { return c.slice(0, 3) + ' ' + c.slice(3); }

  // A page-local timer is cleared as soon as its root leaves the document.
  function watch(root, fn, ms) {
    var h = setInterval(function () {
      if (!root.isConnected && root.__seen) { clearInterval(h); return; }
      if (root.isConnected) root.__seen = true;
      fn();
    }, ms || 1000);
    return h;
  }

  // Session memory kept per page load only (prototype).
  var mem = {
    role: null,
    passkey: false,
    invite: { code: null, id: null, left: 0, sent: false, arrived: false },
    face: { code: null, left: 0, demo: null },
    map: 'none'
  };

  /* ---------- CSS (class names prefixed setup-) ---------- */
  function injectCss() {
    if (document.querySelector('style[data-piece="setup"]')) return;
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'setup');
    s.textContent = [
      '.setup-page{display:flex;flex-direction:column;gap:var(--sp-4);padding:var(--sp-4);color:var(--c-text);font-family:var(--font-ui);}',
      '.setup-hero{display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-h{font-size:var(--fs-xl);font-weight:var(--fw-strong);line-height:var(--lh-tight);margin:0;}',
      '.setup-p{font-size:var(--fs-m);line-height:var(--lh-body);color:var(--c-text-muted);margin:0;}',
      '.setup-card{background:var(--c-surface);border:1px solid var(--c-border);border-radius:var(--radius-l);padding:var(--sp-4);display:flex;flex-direction:column;gap:var(--sp-3);box-shadow:var(--shadow-1);}',
      '.setup-label{font-size:var(--fs-s);color:var(--c-text-muted);font-weight:var(--fw-strong);}',
      '.setup-roles{display:grid;grid-template-columns:1fr 1fr;gap:var(--sp-3);}',
      '.setup-role{min-height:calc(var(--tap-min) * 2);background:var(--c-surface);border:2px solid var(--c-border);border-radius:var(--radius-m);padding:var(--sp-3);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--sp-1);cursor:pointer;color:var(--c-text);font-family:inherit;transition:border-color var(--dur-fast) var(--ease-out),background var(--dur-fast) var(--ease-out),transform var(--dur-fast) var(--ease-out);}',
      '.setup-role:active{transform:scale(0.97);}',
      '.setup-role:focus-visible,.setup-fallback-btn:focus-visible{outline:3px solid var(--c-focus);outline-offset:2px;}',
      '.setup-role[aria-pressed="true"]{border-color:var(--c-primary);background:var(--c-surface-2);}',
      '.setup-role-ic{font-size:var(--fs-xl);line-height:1;}',
      '.setup-role-name{font-size:var(--fs-l);font-weight:var(--fw-strong);}',
      '.setup-role-sub{font-size:var(--fs-xs);color:var(--c-text-muted);text-align:center;}',
      '.setup-note{font-size:var(--fs-s);color:var(--c-text-muted);background:var(--c-surface-2);border-radius:var(--radius-m);padding:var(--sp-3);}',
      '.setup-ok{display:flex;align-items:center;gap:var(--sp-2);color:var(--c-ok);font-weight:var(--fw-strong);font-size:var(--fs-m);}',
      '.setup-code{font-size:var(--fs-num);font-weight:var(--fw-strong);letter-spacing:0.18em;text-align:center;direction:ltr;font-variant-numeric:tabular-nums;color:var(--c-text);padding:var(--sp-3) 0;}',
      '.setup-code-dim{color:var(--c-text-muted);text-decoration:line-through;opacity:0.55;}',
      '.setup-qr{align-self:center;width:128px;height:128px;border-radius:var(--radius-m);background:var(--c-surface-2);border:1px solid var(--c-border);display:grid;grid-template-columns:repeat(9,1fr);padding:var(--sp-2);gap:1px;direction:ltr;}',
      '.setup-qr i{display:block;background:var(--c-text);border-radius:1px;}',
      '.setup-qr i.o{background:transparent;}',
      '.setup-qr-dim{opacity:0.25;}',
      '.setup-bar{height:8px;border-radius:var(--radius-s);background:var(--c-surface-2);overflow:hidden;}',
      '.setup-bar>b{display:block;height:100%;background:var(--c-primary);border-radius:var(--radius-s);transition:width var(--dur-slow) var(--ease-out);}',
      '.setup-bar-warn>b{background:var(--c-warn);}',
      '.setup-bar-bad>b{background:var(--c-urgent);}',
      '.setup-time{display:flex;justify-content:space-between;font-size:var(--fs-s);color:var(--c-text-muted);direction:ltr;}',
      '.setup-actions{display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-steps{margin:0;padding:0;list-style:none;display:flex;flex-direction:column;gap:var(--sp-3);}',
      '.setup-steps li{display:flex;gap:var(--sp-3);align-items:flex-start;font-size:var(--fs-m);line-height:var(--lh-body);}',
      '.setup-num{flex:none;width:28px;height:28px;border-radius:50%;background:var(--c-primary);color:var(--c-on-primary);display:flex;align-items:center;justify-content:center;font-size:var(--fs-s);font-weight:var(--fw-strong);}',
      '.setup-big{display:flex;flex-direction:column;align-items:center;gap:var(--sp-2);text-align:center;padding:var(--sp-3) 0;}',
      '.setup-big-ic{font-size:var(--fs-num);line-height:1;}',
      '.setup-wait-dots{display:inline-flex;gap:6px;}',
      '.setup-wait-dots i{width:8px;height:8px;border-radius:50%;background:var(--c-neutral);animation:setup-pulse 1.2s var(--ease-in-out) infinite;}',
      '.setup-wait-dots i:nth-child(2){animation-delay:.2s;}',
      '.setup-wait-dots i:nth-child(3){animation-delay:.4s;}',
      '@keyframes setup-pulse{0%,100%{opacity:.25;transform:scale(.8);}50%{opacity:1;transform:scale(1);}}',
      '@media (prefers-reduced-motion:reduce){.setup-wait-dots i{animation:none;opacity:.6;}.setup-role,.setup-bar>b{transition:none;}}',
      '.setup-prog{display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-prog-num{font-size:var(--fs-l);font-weight:var(--fw-strong);}',
      '.setup-list{display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-sys{display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-demo{border:1px dashed var(--c-border);border-radius:var(--radius-m);padding:var(--sp-3);display:flex;flex-direction:column;gap:var(--sp-2);}',
      '.setup-demo-tag{font-size:var(--fs-xs);color:var(--c-text-muted);text-transform:uppercase;letter-spacing:0.06em;}',
      '.setup-fallback-btn{min-height:var(--tap-min);border-radius:var(--radius-m);border:1px solid var(--c-border);padding:0 var(--sp-4);font-family:inherit;font-size:var(--fs-m);font-weight:var(--fw-strong);cursor:pointer;}',
      '.setup-fallback-primary{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary);}',
      '.setup-fallback-secondary{background:var(--c-surface);color:var(--c-text);}',
      '.setup-pop{animation:setup-pop var(--dur-base) var(--ease-out);}',
      '@keyframes setup-pop{from{transform:scale(.85);opacity:0;}to{transform:scale(1);opacity:1;}}'
    ].join('\n');
    document.head.appendChild(s);
  }

  function page() { var d = el('div', 'setup-page'); return d; }
  function hero(h, p) {
    var d = el('div', 'setup-hero');
    d.appendChild(el('h2', 'setup-h', t(h)));
    if (p) d.appendChild(el('p', 'setup-p', t(p)));
    return d;
  }
  function progressBar(frac) {
    var bar = el('div', 'setup-bar');
    var b = document.createElement('b');
    b.style.width = Math.max(0, Math.min(100, frac * 100)) + '%';
    bar.appendChild(b);
    return bar;
  }
  // Decorative QR-like grid; derived from the whole text (the invite id) so it changes with it.
  function qrGrid(code, dim) {
    var g = el('div', 'setup-qr' + (dim ? ' setup-qr-dim' : ''));
    g.setAttribute('aria-hidden', 'true');
    g.setAttribute('data-qr', String(code));
    var seed = 1;
    for (var k = 0; k < String(code).length; k++) seed = (seed * 31 + String(code).charCodeAt(k)) & 0x7fffffff;
    seed = seed || 1;
    for (var i = 0; i < 81; i++) {
      seed = (seed * 1103515245 + 12345) & 0x7fffffff;
      var corner = (i % 9 < 3 && Math.floor(i / 9) < 3) || (i % 9 > 5 && Math.floor(i / 9) < 3) || (i % 9 < 3 && Math.floor(i / 9) > 5);
      var c = document.createElement('i');
      if (!(corner || (seed >> 8) % 2 === 0)) c.className = 'o';
      g.appendChild(c);
    }
    return g;
  }

  // Countdown block shared by invite and face pages: returns {root, refresh}.
  function countdownBlock(store, opts) {
    var root = el('div', 'setup-card');
    var codeEl = el('div', 'setup-code');
    codeEl.setAttribute('aria-live', 'polite');
    var qrHost = el('div');
    var bar = el('div');
    var timeRow = el('div', 'setup-time');
    var leftEl = el('span');
    var totalEl = el('span');
    timeRow.appendChild(leftEl); timeRow.appendChild(totalEl);
    var msg = el('p', 'setup-p');
    root.appendChild(el('div', 'setup-label', t(opts.label)));
    if (opts.qr) root.appendChild(qrHost);
    root.appendChild(codeEl);
    root.appendChild(bar);
    root.appendChild(timeRow);
    root.appendChild(msg);
    function paint() {
      var live = store.left > 0;
      codeEl.textContent = opts.show ? opts.show(store) : spaced(store.code);
      codeEl.className = 'setup-code' + (live ? '' : ' setup-code-dim');
      if (opts.qr) { qrHost.textContent = ''; qrHost.style.display = 'flex'; qrHost.style.justifyContent = 'center'; qrHost.appendChild(qrGrid(opts.qrText ? opts.qrText(store) : store.code, !live)); }
      var frac = store.left / opts.total;
      var nb = el('div', 'setup-bar' + (frac < 0.15 ? ' setup-bar-bad' : frac < 0.4 ? ' setup-bar-warn' : ''));
      var b = document.createElement('b'); b.style.width = (frac * 100) + '%'; nb.appendChild(b);
      bar.replaceWith(nb); bar = nb;
      leftEl.textContent = live ? t(S.liveFor) + ' ' + fmt(store.left) : t(S.expired);
      totalEl.textContent = fmt(opts.total);
      msg.textContent = live ? '' : t(S.expiredBody);
      msg.style.display = live ? 'none' : '';
    }
    paint();
    watch(root, function () {
      if (store.left > 0) { store.left--; paint(); }
    }, 1000);
    return { root: root, refresh: paint };
  }

  /* ---------- page: setup-signup ---------- */
  function renderSignup() {
    injectCss();
    var root = page();
    root.appendChild(hero(S.signupHead, S.signupSub));

    var roleCard = el('div', 'setup-card');
    roleCard.appendChild(el('div', 'setup-label', t(S.roleLabel)));
    var roles = el('div', 'setup-roles');
    roles.setAttribute('role', 'group');
    function roleBtn(key, ic, name, sub) {
      var b = el('button', 'setup-role');
      b.type = 'button';
      b.setAttribute('aria-pressed', String(mem.role === key));
      b.appendChild(el('span', 'setup-role-ic', ic));
      b.appendChild(el('span', 'setup-role-name', t(name)));
      b.appendChild(el('span', 'setup-role-sub', t(sub)));
      b.addEventListener('click', function () { mem.role = key; mem.passkey = false; redraw(); });
      return b;
    }
    roles.appendChild(roleBtn('owner', '🏠', S.owner, S.ownerSub));
    roles.appendChild(roleBtn('driver', '🚗', S.driver, S.driverSub));
    roleCard.appendChild(roles);
    root.appendChild(roleCard);

    var passHost = el('div');
    root.appendChild(passHost);

    function redraw() {
      var i;
      var btns = roles.querySelectorAll('.setup-role');
      btns[0].setAttribute('aria-pressed', String(mem.role === 'owner'));
      btns[1].setAttribute('aria-pressed', String(mem.role === 'driver'));
      passHost.textContent = '';
      if (mem.role === 'driver') {
        passHost.appendChild(el('div', 'setup-note', t(S.driverOnly)));
        return;
      }
      if (mem.role !== 'owner') {
        passHost.appendChild(el('div', 'setup-note', t(S.pickFirst)));
        return;
      }
      var card = el('div', 'setup-card setup-pop');
      card.appendChild(el('div', 'setup-label', t(S.passkeyHead)));
      card.appendChild(el('p', 'setup-p', t(S.passkeyBody)));
      var acts = el('div', 'setup-actions');
      if (mem.passkey) {
        card.appendChild(el('div', 'setup-ok', '✓ ' + t(S.passkeyDone)));
        acts.appendChild(btn(t(S.next), 'primary', function () {
          cmd('sign_up', { role: 'owner' });
          MD.go('home');
        }));
      } else {
        var pk = btn(t(S.passkeyBtn), 'primary', function () {
          if (pk.dataset.busy) return;
          pk.dataset.busy = '1';
          pk.textContent = t(S.passkeyWork);
          pk.disabled = true;
          setTimeout(function () { mem.passkey = true; redraw(); }, 700);
        });
        acts.appendChild(pk);
      }
      card.appendChild(acts);
      passHost.appendChild(card);
    }
    redraw();
    return root;
  }

  /* ---------- page: setup-invite ---------- */
  // The code comes only from the answer's id (mdinv1.<32 hex>.<8 digits>); none is made up here.
  function ensureInvite(force) {
    if (force || !mem.invite.code) {
      var r = cmd('invite_driver');
      var id = r && r.ok !== false && typeof r.id === 'string' ? r.id : null;
      var m = id && /^mdinv1\.[0-9a-f]{32}\.(\d{8})$/.exec(id);
      mem.invite.id = m ? id : null;
      mem.invite.code = m ? m[1] : '';
      mem.invite.left = m ? 600 : 0;
      mem.invite.sent = false;
    }
  }
  function inviteShow(s) { return s.code ? s.code.slice(0, 4) + ' ' + s.code.slice(4) : '—'; }
  function renderInvite() {
    injectCss();
    ensureInvite(false);
    var inv = mem.invite;
    var root = page();
    root.appendChild(hero(S.inviteHead, S.inviteHow));

    var codeBlock = countdownBlock(inv, { label: S.inviteHead, total: 600, qr: true, show: inviteShow, qrText: function (s) { return s.id || ''; } });
    root.appendChild(codeBlock.root);

    var acts = el('div', 'setup-actions');
    acts.appendChild(btn(t(S.shareCode), 'primary', function () {
      if (inv.left <= 0) { MD.toast(t(S.expiredBody)); return; }
      MD.notice({ title: t(S.noticeShareTitle), body: t(S.noticeShareBody) }).then(function () {
        inv.sent = true;
        MD.toast(t(S.sent));
        draw();
      });
    }));
    acts.appendChild(btn(t(S.newCode), 'secondary', function () {
      ensureInvite(true);
      inv.arrived = false;
      codeBlock.refresh();
      draw();
    }));
    root.appendChild(acts);

    var status = el('div');
    root.appendChild(status);

    function draw() {
      status.textContent = '';
      if (inv.arrived) {
        var c = el('div', 'setup-card setup-pop');
        c.appendChild(el('div', 'setup-ok', '✓ ' + t(S.codeUsed)));
        c.appendChild(el('div', 'setup-label', t(S.profileHead)));
        c.appendChild(el('p', 'setup-p', t(S.profileBody)));
        var a = el('div', 'setup-actions');
        a.appendChild(btn(t(S.accept), 'primary', function () {
          MD.confirm({ title: t(S.acceptConfirmTitle), body: t(S.acceptConfirmBody), confirmLabel: t(S.accept), money: false }).then(function (ok) {
            if (!ok) return;
            cmd('accept_profile');
            MD.toast(t(S.accepted));
            MD.go('home');
          });
        }));
        c.appendChild(a);
        status.appendChild(c);
        return;
      }
      var w = el('div', 'setup-card');
      var big = el('div', 'setup-big');
      var dots = el('span', 'setup-wait-dots');
      dots.appendChild(el('i')); dots.appendChild(el('i')); dots.appendChild(el('i'));
      big.appendChild(dots);
      big.appendChild(el('div', 'setup-label', inv.sent ? t(S.sent) : t(S.waitingDriver)));
      big.appendChild(el('p', 'setup-p', t(S.waitingBody)));
      w.appendChild(big);
      var demo = el('div', 'setup-demo');
      demo.appendChild(el('div', 'setup-demo-tag', t(S.faceDemoLabel)));
      demo.appendChild(btn(t(S.simArrive), 'secondary', function () {
        if (inv.left <= 0) { MD.toast(t(S.expiredBody)); return; }
        inv.arrived = true;
        draw();
      }));
      w.appendChild(demo);
      status.appendChild(w);
    }
    draw();
    return root;
  }

  /* ---------- page: setup-face ---------- */
  function faceNeeded() {
    var v = q('hh-driver');
    if (v && v.face && v.face.mode === 'off') return false;
    var s = q('setup');
    if (s && s.steps) {
      for (var i = 0; i < s.steps.length; i++) {
        if (s.steps[i].page === 'setup-face') return true;
      }
      return false;
    }
    return true;
  }
  function renderFace() {
    injectCss();
    var f = mem.face;
    if (!f.code) { f.code = newCode(); f.left = 600; }
    var root = page();
    root.appendChild(hero(S.faceHead));
    var body = el('div', 'setup-page');
    body.style.padding = '0';
    root.appendChild(body);

    function draw() {
      body.textContent = '';
      if (!faceNeeded()) {
        var n = el('div', 'setup-card');
        var big = el('div', 'setup-big');
        big.appendChild(el('div', 'setup-big-ic', '—'));
        big.appendChild(el('div', 'setup-label', t(S.faceNotNeeded)));
        big.appendChild(el('p', 'setup-p', t(S.faceNotNeededBody)));
        n.appendChild(big);
        body.appendChild(n);
        body.appendChild(btn(t(S.toHome), 'secondary', function () { MD.back(); }));
        return;
      }
      if (f.demo === 'ok') {
        var c = el('div', 'setup-card setup-pop');
        var b2 = el('div', 'setup-big');
        b2.appendChild(el('div', 'setup-big-ic', '✅'));
        b2.appendChild(el('div', 'setup-label', t(S.faceEnrolled)));
        b2.appendChild(el('p', 'setup-p', t(S.faceEnrolledBody)));
        c.appendChild(b2);
        body.appendChild(c);
        body.appendChild(btn(t(S.toHome), 'primary', function () { MD.go('home'); }));
        return;
      }
      if (f.demo === 'fail') {
        var fc = el('div', 'setup-card setup-pop');
        var b3 = el('div', 'setup-big');
        b3.appendChild(el('div', 'setup-big-ic', '⚠️'));
        b3.appendChild(el('div', 'setup-label', t(S.faceFailed)));
        b3.appendChild(el('p', 'setup-p', t(S.faceFailedBody)));
        fc.appendChild(b3);
        body.appendChild(fc);
        body.appendChild(btn(t(S.newCode), 'primary', function () {
          f.code = newCode(); f.left = 600; f.demo = null; draw();
        }));
        return;
      }
      var cb = countdownBlock(f, { label: S.faceHead, total: 600, qr: false });
      body.appendChild(cb.root);
      var what = el('div', 'setup-card');
      what.appendChild(el('div', 'setup-label', t(S.faceWhatHead)));
      var ol = el('ol', 'setup-steps');
      [S.faceStep1, S.faceStep2, S.faceStep3].forEach(function (s, i) {
        var li = document.createElement('li');
        li.appendChild(el('span', 'setup-num', String(i + 1)));
        li.appendChild(el('span', '', t(s)));
        ol.appendChild(li);
      });
      what.appendChild(ol);
      body.appendChild(what);
      body.appendChild(btn(t(S.newCode), 'secondary', function () {
        f.code = newCode(); f.left = 600; draw();
      }));
      var demo = el('div', 'setup-demo');
      demo.appendChild(el('div', 'setup-demo-tag', t(S.faceDemoLabel)));
      demo.appendChild(btn(t(S.faceDemoOk), 'secondary', function () { f.demo = 'ok'; draw(); }));
      demo.appendChild(btn(t(S.faceDemoFail), 'secondary', function () { f.demo = 'fail'; draw(); }));
      body.appendChild(demo);
    }
    draw();
    return root;
  }

  /* ---------- page: setup-all ---------- */
  function fallbackSteps() {
    return {
      steps: [
        { id: 'signup', title: S.stepSignup, state: 'done', page: 'setup-signup' },
        { id: 'invite', title: S.stepInvite, state: 'available', page: 'setup-invite' },
        { id: 'profile', title: S.stepProfile, state: 'blocked', page: 'setup-invite' },
        { id: 'places', title: S.stepPlaces, state: 'blocked', page: 'hh-places' },
        { id: 'shifts', title: S.stepShifts, state: 'blocked', page: 'hh-places' },
        { id: 'vehicle', title: S.stepVehicle, state: 'blocked', page: 'hh-car' },
        { id: 'pay', title: S.stepPay, state: 'blocked', page: 'hh-rules' },
        { id: 'contract', title: S.stepContract, state: 'blocked', page: 'hh-driver' }
      ],
      done: 1, total: 8
    };
  }
  function renderAll(params, ctx) {
    injectCss();
    var v = q('setup') || (ctx && ctx.data && ctx.data.query && ctx.data.query('setup')) || null;
    var root = page();
    root.appendChild(hero(S.allTitle));
    if (!v || !v.steps) {
      v = fallbackSteps();
    }
    var steps = v.steps;
    var done = 0, i;
    for (i = 0; i < steps.length; i++) if (steps[i].state === 'done') done++;
    var total = steps.length;
    if (typeof v.total === 'number' && v.total > 0 && typeof v.done === 'number') { done = v.done; total = v.total; }

    var prog = el('div', 'setup-card setup-prog');
    prog.appendChild(el('div', 'setup-prog-num', done + ' ' + t(S.allOf) + ' ' + total + ' ' + t(S.allProgress)));
    prog.appendChild(progressBar(total ? done / total : 0));
    if (done >= total && total > 0) prog.appendChild(el('p', 'setup-p', t(S.allAllDone)));
    root.appendChild(prog);

    var list = el('div', 'setup-list');
    steps.forEach(function (s) {
      var st = s.state === 'done' ? 'done' : s.state === 'waiting' ? 'waiting' : 'available';
      var sub = s.state === 'done' ? t(S.subDone) : s.state === 'waiting' ? t(S.subWaiting) : s.state === 'blocked' ? t(S.subBlocked) : t(S.subAvail);
      var open = s.state !== 'blocked' && s.page;
      var onTap = open ? function () {
        var p = (s.page.indexOf('edit-') === 0) ? { setup: true } : undefined;
        try { MD.go(s.page, p); } catch (e) { MD.toast(t(s.title)); }
      } : null;
      var node;
      if (window.MD && MD.ui && MD.ui.chainStep) {
        node = MD.ui.chainStep({ title: t(s.title), sub: sub, state: st, onTap: onTap || function () { MD.toast(t(S.subBlocked)); } });
      } else {
        node = el('div', 'setup-card', t(s.title) + ' — ' + sub);
      }
      list.appendChild(node);
    });
    root.appendChild(list);

    // Map pack: the one system step (OW-57), with its notice before download.
    var sys = el('div', 'setup-card setup-sys');
    sys.appendChild(el('div', 'setup-label', t(S.systemHead)));
    var sysBody = el('div', 'setup-sys');
    sys.appendChild(sysBody);
    function drawMap() {
      sysBody.textContent = '';
      if (mem.map === 'none') {
        sysBody.appendChild(el('p', 'setup-p', t(S.mapNot) + '. ' + t(S.mapBody)));
        sysBody.appendChild(btn(t(S.mapBtn), 'secondary', function () {
          MD.notice({ title: t(S.mapNoticeTitle), body: t(S.mapNoticeBody) }).then(function () {
            mem.map = 'going';
            mem.mapPct = 0;
            drawMap();
            var h = setInterval(function () {
              if (!sys.isConnected && sys.__seen) { clearInterval(h); return; }
              if (sys.isConnected) sys.__seen = true;
              mem.mapPct += 10;
              if (mem.mapPct >= 100) { clearInterval(h); mem.map = 'ready'; if (sys.isConnected) { MD.toast(t(S.mapToast)); drawMap(); } return; }
              if (sys.isConnected) drawMap();
            }, 300);
          });
        }));
      } else if (mem.map === 'going') {
        sysBody.appendChild(el('p', 'setup-p', t(S.mapGoing) + ' ' + (mem.mapPct || 0) + '%'));
        sysBody.appendChild(progressBar((mem.mapPct || 0) / 100));
      } else {
        sysBody.appendChild(el('div', 'setup-ok', '✓ ' + t(S.mapReady)));
      }
    }
    drawMap();
    root.appendChild(sys);
    return root;
  }

  /* ---------- register ---------- */
  function register() {
    if (typeof MD === 'undefined' || !MD.registerPage) return false;
    MD.registerPage('setup-signup', { tab: null, title: S.signupTitle, render: renderSignup });
    MD.registerPage('setup-invite', { tab: null, title: S.inviteTitle, render: renderInvite });
    MD.registerPage('setup-face', { tab: null, title: S.faceTitle, render: renderFace });
    MD.registerPage('setup-all', { tab: null, title: S.allTitle, render: renderAll });
    return true;
  }
  register();
})();

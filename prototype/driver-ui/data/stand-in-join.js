/* =====================================================================
   My Driver driver-UI prototype: stand-in data for the pairing pages (md-x-dui-join).
   PROTOTYPE ONLY. Urdu text is a DRAFT. Classic script. Loaded after data/stand-in.js and the ffi stub.
   Registers its own views and commands in the shell's stub registries (DRIVER-UI section 5, K-D1/K-D2):
     MD_STUB_VIEWS[id] = function (W, params)      -> view object (or null = not known yet)
     MD_STUB_CMDS[name] = function (command, W)    -> K2 envelope {ok, error?, effects, queued?, ...}
   W is the shell's world snapshot. This file keeps its state in W.join, created on first use
   (a snapshot may preset W.join = {...} with any field below to start a page at a later step).
   W.offline === true makes every command answer with queued:true ("Saved · sends when online").
   The code length is MD_STANDIN.CODE_LEN (stand-in.js); nothing here types 4 or 8.

   VIEWS (query ids)
   join     {pendingCode: string|null,                       digits kept while offline (the page prefills them)
             demo: [{code:'4719 2058', what:{en,ur}}]}        stand-in only: the sample codes and what each does
   profile  {tiles:{nicFront|nicBack|licence|selfie|photo: 'empty'|'taken'|'retake'},
             fields:{nic, licence, expiry}, declined: bool}     tiles and fields are kept after a decline
   status   {state:'waiting'|'new_phone'|'accepted'|'declined', queued: bool, owner: string, demo: true}
   consent  {purposes:[{id:'location'|'photos'|'pay', on: bool}], contractSigned: bool, needFace: bool,
             contract:{version, clauses:[{en,ur}]}, demo: true}
   Any field may be null = not known yet: the page renders neutral, never a guess.

   COMMANDS (K2 envelope, key `cmd`)
   join {code, invite?}              ok | {error:'wrong_code', triesLeft} | {error:'code_dead'} (expired, used, replaced
                                     and locked are ONE value) | {error:'offline'}; effects ['join','profile']
   send_profile {photos, fields}     ok (queued:true when offline) | {error:'missing', missing:[kind...]}
   permission_answer {which, allowed}   which = notifications | location | battery
   consent_decide {purposes:[id...]}    only the switched-on purposes
   contract_sign {}
   face_enrol {code, frames}         ok | {error:'bad_code'} (code 0000) | {error:'bad_capture'} (code 9999)
   stand-in only: demo_owner_decision {to:'accepted'|'declined'|'new_phone'}, demo_face_checks {on}

   SAMPLE CODES (length CODE_LEN; the page shows them under the boxes in the stand-in)
   the live code 4719 2058 (the video's code) joins; all zeros = expired; all ones = used; all twos = replaced;
   all threes = locked; all fives = no network on the first try, joins on the next; any other code is wrong:
   5 tries, then the code is locked. The owner accepts the profile by itself on the 3rd check (about 9 s).

   DEVICE ACTS (K-D3): the shell answers them. If the shell has no act answer, window.MD_STANDIN_JOIN.actSample(act)
   is the stand-in's own sample answer, used by the page after 300 ms: scan_qr -> the live invite,
   photo -> a taken photo (the NIC front reads the NIC, the licence reads number and expiry; the very first
   licence photo advises a retake), ask_permission -> granted, face_frames -> 3 frames, call_owner -> ok.
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};
  var FALLBACK_WORLD = {};
  var BASE = '47192058';          /* the video's code, "4719 2058": cut or repeated to CODE_LEN */
  var TRIES = 5;                  /* PROF-009 / D-48: refused after 5 wrong tries */
  var ACCEPT_AFTER_POLLS = 3;
  var GROUP = 4;

  function T(en, ur) { return { en: en, ur: ur }; }
  function codeLen() {
    var n = window.MD_STANDIN && window.MD_STANDIN.CODE_LEN;
    if (typeof n !== 'number' || !isFinite(n) || n < 1 || Math.floor(n) !== n) throw new Error('stand-in-join.js: MD_STANDIN.CODE_LEN is missing (stand-in.js)');
    return n;
  }
  function cycle(pattern, n) { var s = ''; for (var i = 0; i < n; i++) s += pattern.charAt(i % pattern.length); return s; }
  function same(d, n) { var s = ''; for (var i = 0; i < n; i++) s += d; return s; }
  function grouped(code) { var out = [], i; for (i = 0; i < code.length; i += GROUP) out.push(code.slice(i, i + GROUP)); return out.join(' '); }

  function fresh() {
    return {
      triesLeft: TRIES, locked: false, joined: false, netBack: false, pending: null,
      tiles: { nicFront: 'empty', nicBack: 'empty', licence: 'empty', selfie: 'empty', photo: 'empty' },
      fields: { nic: '', licence: '', expiry: '' },
      declined: false, sent: false,
      status: { state: 'waiting', polls: 0 },
      purposes: { location: false, photos: false, pay: false },
      contractSigned: false, needFace: false, faceEnrolled: false, permissions: {},
      licenceTaken: false
    };
  }
  function J(W) {
    var w = W || FALLBACK_WORLD;
    if (!w.join) w.join = fresh();
    else { var f = fresh(); for (var k in f) { if (!(k in w.join)) w.join[k] = f[k]; } }
    return w.join;
  }
  function env(W, ok, extra) {
    var r = { ok: ok, effects: [] };
    for (var k in extra) { if (Object.prototype.hasOwnProperty.call(extra, k)) r[k] = extra[k]; }
    if (ok && W && W.offline) r.queued = true;
    return r;
  }

  /* ---------------------------------------------------------------- views */
  VIEWS.join = function (W) {
    var j = J(W), n = codeLen();
    return {
      pendingCode: j.pending,
      demo: [
        { code: grouped(cycle(BASE, n)), what: T('joins', 'شامل ہو جاتا ہے') },
        { code: grouped(same('0', n)), what: T('expired', 'میعاد ختم') },
        { code: grouped(same('1', n)), what: T('already used', 'پہلے استعمال ہو چکا') },
        { code: grouped(same('2', n)), what: T('replaced by a new code', 'نئے کوڈ سے بدل گیا') },
        { code: grouped(same('3', n)), what: T('locked', 'بند') },
        { code: grouped(same('5', n)), what: T('no network once', 'ایک بار نیٹ ورک نہیں') },
        { code: T('any other', 'کوئی اور'), what: T('wrong, ' + TRIES + ' tries', 'غلط، ' + TRIES + ' کوششیں') }
      ]
    };
  };
  VIEWS.profile = function (W) {
    var j = J(W);
    return { tiles: JSON.parse(JSON.stringify(j.tiles)), fields: JSON.parse(JSON.stringify(j.fields)), declined: j.declined };
  };
  VIEWS.status = function (W) {
    var j = J(W);
    if (j.status.state === 'waiting') {
      j.status.polls++;
      if (j.status.polls >= ACCEPT_AFTER_POLLS) j.status.state = 'accepted';
    }
    return { state: j.status.state, queued: !!(W && W.offline && j.sent), owner: 'Imran', demo: true };
  };
  VIEWS.consent = function (W) {
    var j = J(W);
    return {
      purposes: ['location', 'photos', 'pay'].map(function (id) { return { id: id, on: !!j.purposes[id] }; }),
      contractSigned: j.contractSigned,
      needFace: j.needFace,
      contract: {
        version: 'sample-1',
        clauses: [
          T('Your position is recorded only while you are on duty. Nothing is recorded when you are off duty.', 'آپ کی جگہ صرف ڈیوٹی کے دوران ریکارڈ ہوتی ہے۔ ڈیوٹی ختم ہونے پر کچھ ریکارڈ نہیں ہوتا۔'),
          T('Photos you take for fuel and expenses are kept as evidence for you and your owner.', 'ایندھن اور اخراجات کی تصاویر آپ اور آپ کے مالک کے لیے ثبوت کے طور پر رکھی جاتی ہیں۔'),
          T('Your owner decides about your pay. You see the evidence and a plain explanation for every deduction.', 'تنخواہ کا فیصلہ آپ کا مالک کرتا ہے۔ ہر کٹوتی کا ثبوت اور سادہ وضاحت آپ کو ملتی ہے۔'),
          T('The app does not listen, read messages or record your voice.', 'ایپ سنتی نہیں، پیغامات نہیں پڑھتی اور آپ کی آواز ریکارڈ نہیں کرتی۔'),
          T('You can withdraw a consent. It stops at the end of your next duty.', 'آپ کوئی رضامندی واپس لے سکتے ہیں۔ یہ آپ کی اگلی ڈیوٹی ختم ہونے پر بند ہو جاتی ہے۔')
        ]
      },
      demo: true
    };
  };

  /* ---------------------------------------------------------------- commands */
  CMDS.join = function (c, W) {
    var j = J(W), n = codeLen();
    var code = String((c && c.code) || '').replace(/[^0-9]/g, '');
    if (code.length !== n) return env(W, false, { error: 'wrong_code', triesLeft: j.triesLeft });
    if (j.locked) return env(W, false, { error: 'code_dead', reason: 'locked' });
    if (code === same('0', n)) return env(W, false, { error: 'code_dead', reason: 'expired' });
    if (code === same('1', n)) return env(W, false, { error: 'code_dead', reason: 'used' });
    if (code === same('2', n)) return env(W, false, { error: 'code_dead', reason: 'replaced' });
    if (code === same('3', n)) { j.locked = true; return env(W, false, { error: 'code_dead', reason: 'locked' }); }
    if (code === same('5', n) && !j.netBack) { j.netBack = true; j.pending = code; return env(W, false, { error: 'offline' }); }
    if (code === cycle(BASE, n) || code === same('5', n)) {
      j.joined = true; j.pending = null; j.triesLeft = TRIES; j.status = { state: 'waiting', polls: 0 };
      return env(W, true, { effects: ['join', 'profile'], household: 'Home', owner: 'Imran' });
    }
    j.triesLeft--;
    if (j.triesLeft <= 0) { j.locked = true; return env(W, false, { error: 'code_dead', reason: 'locked' }); }
    return env(W, false, { error: 'wrong_code', triesLeft: j.triesLeft });
  };
  CMDS.send_profile = function (c, W) {
    var j = J(W), photos = (c && c.photos) || {};
    var kinds = ['nicFront', 'nicBack', 'licence', 'selfie', 'photo'];
    var missing = kinds.filter(function (k) { return !photos[k]; });
    if (missing.length) return env(W, false, { error: 'missing', missing: missing });
    kinds.forEach(function (k) { j.tiles[k] = 'taken'; });
    var f = (c && c.fields) || {};
    j.fields = { nic: f.nic || '', licence: f.licence || '', expiry: f.expiry || '' };
    j.sent = true; j.declined = false; j.status = { state: 'waiting', polls: 0 };
    return env(W, true, { effects: ['status', 'profile'] });
  };
  CMDS.permission_answer = function (c, W) {
    var j = J(W);
    j.permissions[String(c && c.which)] = !!(c && c.allowed);
    return env(W, true, { effects: ['duty'] });
  };
  CMDS.consent_decide = function (c, W) {
    var j = J(W), list = (c && c.purposes) || [];
    Object.keys(j.purposes).forEach(function (id) { j.purposes[id] = list.indexOf(id) >= 0; });
    return env(W, true, { effects: ['consent', 'duty'] });
  };
  CMDS.contract_sign = function (c, W) {
    J(W).contractSigned = true;
    return env(W, true, { effects: ['consent'] });
  };
  CMDS.face_enrol = function (c, W) {
    var j = J(W), code = String((c && c.code) || '');
    if (code === '0000') return env(W, false, { error: 'bad_code' });
    if (code === '9999') return env(W, false, { error: 'bad_capture' });
    j.faceEnrolled = true;
    return env(W, true, { effects: ['duty'] });
  };
  CMDS.demo_owner_decision = function (c, W) {
    var j = J(W), to = c && c.to;
    if (to === 'accepted' || to === 'declined' || to === 'new_phone') j.status.state = to;
    if (to === 'declined') { j.declined = true; }
    return env(W, true, { effects: ['status'] });
  };
  CMDS.demo_face_checks = function (c, W) {
    J(W).needFace = !!(c && c.on);
    return env(W, true, { effects: ['consent'] });
  };

  /* ---------------------------------------------------------------- sample answers for device acts (K-D3) */
  window.MD_STANDIN_JOIN = {
    actSample: function (act) {
      var j = J(null), a = act && act.act;
      if (a === 'scan_qr') return { ok: true, code: 'mdinv1.a1b2c3d4.' + cycle(BASE, codeLen()) };
      if (a === 'photo') {
        var r = { ok: true, id: 'ph-' + act.kind };
        if (act.kind === 'nicFront') r.read = { nic: '35202-1234567-1' };
        if (act.kind === 'licence') {
          r.read = { licence: 'LHR-0425-8891', expiry: '14 Mar 2029' };
          if (!j.licenceTaken) { j.licenceTaken = true; r.advice = 'retake'; }
        }
        return r;
      }
      if (a === 'ask_permission') return { ok: true, granted: true };
      if (a === 'face_frames') return { ok: true, frames: ['f1', 'f2', 'f3'] };
      if (a === 'call_owner') return { ok: true };
      return { ok: false, error: 'unknown_act' };
    }
  };
})();

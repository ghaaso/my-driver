/* =====================================================================
   My Driver driver-UI prototype: stand-in data for the pairing pages (md-x-dui-join).
   PROTOTYPE ONLY. Urdu text is a DRAFT. Classic script. Loaded after data/stand-in.js and data/ffi-stub.js.
   Registers its views and commands in the shell's registries (DRIVER-UI sections 5 and 8, K-D1/K-D2):
     MD_STUB_VIEWS[id] = function (W, params)    -> view object, or null = not known yet
     MD_STUB_CMDS[name] = function (command, W)  -> [effect view ids] | {effects, id?, ok?:false, error?}
   The stub turns the return into the K2 envelope {ok, error?, effects, queued?}: ONLY those fields travel, so a
   command can say why it failed (error) but not how many tries are left; the page asks the `join` view for that.
   While W.offline every command except permission_answer is saved first (queued:true by the stub) and `join`
   is refused with error 'offline' (the Offline button of the switcher shows both).
   The pairing facts live where the shell's world keeps them: W.stage ('join'|'profile'|'status'|'live'),
   W.setup {joined, profile:'none'|'sent'|'accepted', permissions:{notifications,location,battery}, consent,
   contract, faceNeeded} and W.invite {code, state:'live'|'expired'|'used'|'replaced'|'locked', triesLeft};
   the rest is this piece's own W.join (created when absent, dropped with the world).
   The code length is MD_STANDIN.CODE_LEN (stand-in.js); nothing here types 4 or 8.

   VIEWS (query ids)
   join     {triesLeft: n|null, pendingCode: string|null,    pendingCode = digits kept while the join waits for
             demo: [{code, what:{en,ur}}]}                      the network (a live app fills it); demo = sample codes
   profile  {tiles:{nic_front|nic_back|licence|selfie|photo: 'empty'|'taken'|'retake'},
             fields:{nic, licence, expiry, dob}, declined: bool}     tiles and fields are kept after a decline
   status   {state:'waiting'|'new_phone'|'accepted'|'declined', queued: bool, owner: string, demo: true}
            null while no profile was sent (not known yet)
   consent  {purposes:[{id:'location'|'photos'|'pay', on: bool}], contractSigned: bool, needFace: bool,
             contract:{version, clauses:[{en,ur}]}, demo: true}
   Any field may be null = not known yet: the page renders neutral, never a guess.

   COMMANDS (K2 envelope, key `cmd`)
   join {code, invite?}              ok, effects ['shell','join'] | error 'wrong_code' | error 'code_dead' (expired, used,
                                     replaced and locked are ONE value) | error 'offline' (from the stub)
   send_profile {photos, fields}     ok | error 'missing' | error 'under_age' (fields.dob, "14 Mar 1990", under 18: PRV-025, md-x-int-dui-dob)
   permission_answer {which, allowed}   which = notifications | location | battery; sets W.setup.permissions[which]
   consent_decide {purposes:[id...]}    only the switched-on purposes; sets W.setup.consent
   contract_sign {}                     sets W.setup.contract
   face_enrol {code, frames}         ok | error 'bad_code' (code 0000) | error 'bad_capture' (code 9999)
   stand-in only: demo_owner_decision {to:'accepted'|'declined'|'new_phone'}, demo_face_checks {on}

   SAMPLE CODES (CODE_LEN digits; the join page lists them under the boxes in the stand-in)
   the live code (W.invite.code, 4719 2058) joins; MD_STANDIN.sample.expiredCode = expired; sample.usedCode = used;
   all twos = replaced; all threes = locked; any other code is wrong: 5 tries, then the invite is locked.
   For "no network" press Offline in the switcher: the code is kept and joins by itself when Online is back.
   The owner accepts the profile by itself on the 3rd check (about 9 s) or at once with the demo buttons.
   Photo acts (K-D3) are answered by the shell's stub; this file adds one thing, guarded and only if nothing else
   has set it: MD_FFI.proto.actAnswers.photo gives the very first licence photo a "retake advised" so the state can
   be seen (same answer as the shell's sample otherwise).
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};
  var BASE = '47192058';          /* the video's code, "4719 2058", cut or repeated to CODE_LEN when stand-in.js has no sample */
  var TRIES = 5;                  /* PROF-009 / D-48: refused after 5 wrong tries */
  var ACCEPT_AFTER_POLLS = 3;
  var GROUP = 4;
  var KINDS = ['nic_front', 'nic_back', 'licence', 'selfie', 'photo'];
  var MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

  function T(en, ur) { return { en: en, ur: ur }; }
  function codeLen() {
    var n = window.MD_STANDIN && window.MD_STANDIN.CODE_LEN;
    if (typeof n !== 'number' || !isFinite(n) || n < 1 || Math.floor(n) !== n) throw new Error('stand-in-join.js: MD_STANDIN.CODE_LEN is missing (stand-in.js)');
    return n;
  }
  function sample() { return (window.MD_STANDIN && window.MD_STANDIN.sample) || {}; }
  function cycle(pattern, n) { var s = ''; for (var i = 0; i < n; i++) s += pattern.charAt(i % pattern.length); return s; }
  function same(d, n) { var s = ''; for (var i = 0; i < n; i++) s += d; return s; }
  function grouped(code) { var out = [], i; for (i = 0; i < code.length; i += GROUP) out.push(code.slice(i, i + GROUP)); return out.join(' '); }
  function digits(s) { return String(s == null ? '' : s).replace(/[^0-9]/g, ''); }
  function isoToText(iso) {
    var m = /^(\d{4})-(\d{2})-(\d{2})/.exec(String(iso || ''));
    return m ? (+m[3]) + ' ' + MON[+m[2] - 1] + ' ' + m[1] : '';
  }

  /* the codes of this world */
  function liveCode(W) { return (W && W.invite && W.invite.code) || sample().code || cycle(BASE, codeLen()); }
  function expiredCode() { return sample().expiredCode || same('0', codeLen()); }
  function usedCode() { return sample().usedCode || same('1', codeLen()); }

  function J(W) {
    if (!W.join) {
      var done = W.setup && (W.setup.profile === 'sent' || W.setup.profile === 'accepted');
      var f = { nic: '', licence: '', expiry: '' };
      if (done && W.driver) f = { nic: W.driver.nic || '', licence: W.driver.licence || '', expiry: isoToText(W.driver.licenceExpiry) };
      var tiles = {};
      KINDS.forEach(function (k) { tiles[k] = done ? 'taken' : 'empty'; });
      W.join = { tiles: tiles, fields: f, declined: false, phone: false, polls: 0, purposes: { location: false, photos: false, pay: false }, licenceTaken: false, faceEnrolled: false };
    }
    return W.join;
  }
  function setup(W) { if (!W.setup) W.setup = { joined: false, profile: 'none', permissions: {}, consent: false, contract: false, faceNeeded: false }; if (!W.setup.permissions) W.setup.permissions = {}; return W.setup; }
  function invite(W) { if (!W.invite) W.invite = { code: liveCode(W), state: 'live', triesLeft: TRIES }; return W.invite; }

  /* ---------------------------------------------------------------- views */
  VIEWS.join = function (W) {
    var n = codeLen(), inv = invite(W);
    return {
      triesLeft: inv.triesLeft,
      pendingCode: null,
      demo: [
        { code: grouped(liveCode(W)), what: T('joins', 'شامل ہو جاتا ہے') },
        { code: grouped(expiredCode()), what: T('expired', 'میعاد ختم') },
        { code: grouped(usedCode()), what: T('already used', 'پہلے استعمال ہو چکا') },
        { code: grouped(same('2', n)), what: T('replaced by a new code', 'نئے کوڈ سے بدل گیا') },
        { code: grouped(same('3', n)), what: T('locked', 'بند') },
        { code: T('any other', 'کوئی اور'), what: T('wrong, ' + TRIES + ' tries', 'غلط، ' + TRIES + ' کوششیں') },
        { code: T('Offline button', 'آف لائن بٹن'), what: T('no network: digits kept, joins when online', 'نیٹ ورک نہیں: ہندسے محفوظ، آن لائن ہوتے ہی شامل') }
      ]
    };
  };
  VIEWS.profile = function (W) {
    var j = J(W);
    return { tiles: JSON.parse(JSON.stringify(j.tiles)), fields: JSON.parse(JSON.stringify(j.fields)), declined: j.declined };
  };
  VIEWS.status = function (W) {
    var j = J(W), s = setup(W);
    var state = null;
    if (j.phone) state = 'new_phone';
    else if (j.declined) state = 'declined';
    else if (s.profile === 'accepted') state = 'accepted';
    else if (s.profile === 'sent') {
      j.polls++;
      if (j.polls >= ACCEPT_AFTER_POLLS) { s.profile = 'accepted'; state = 'accepted'; } else state = 'waiting';
    }
    if (state == null) return null;
    return { state: state, queued: !!(W.offline && s.profile === 'sent'), owner: 'Imran', demo: true };
  };
  VIEWS.consent = function (W) {
    var j = J(W), s = setup(W);
    return {
      purposes: ['location', 'photos', 'pay'].map(function (id) { return { id: id, on: !!j.purposes[id] }; }),
      contractSigned: !!s.contract,
      needFace: !!s.faceNeeded && !j.faceEnrolled,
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
  function dead() { return { ok: false, error: 'code_dead', effects: [] }; }
  CMDS.join = function (c, W) {
    var n = codeLen(), inv = invite(W), s = setup(W), j = J(W);
    var code = digits(c && c.code);
    if (code.length !== n) return { ok: false, error: 'wrong_code', effects: [] };
    if (inv.state === 'locked' || inv.triesLeft <= 0) return dead();
    if (code === expiredCode() || code === usedCode() || code === same('2', n)) return dead();
    if (code === same('3', n)) { inv.state = 'locked'; return dead(); }
    if (code === liveCode(W)) {
      if (inv.state !== 'live') return dead();
      inv.state = 'used'; inv.triesLeft = TRIES;
      s.joined = true; if (W.driver) W.driver.joined = true;
      if (W.stage === 'join') W.stage = 'profile';
      j.declined = false;
      return ['shell', 'join', 'profile'];
    }
    inv.triesLeft--;
    if (inv.triesLeft <= 0) { inv.state = 'locked'; return dead(); }
    return { ok: false, error: 'wrong_code', effects: [] };
  };
  CMDS.send_profile = function (c, W) {
    var j = J(W), s = setup(W), photos = (c && c.photos) || {};
    var missing = KINDS.filter(function (k) { return !photos[k]; });
    if (missing.length) return { ok: false, error: 'missing', effects: [] };
    var f = (c && c.fields) || {};
    /* md-x-int-dui-dob (PRV-025): a birth date under 18 is refused, nothing is kept */
    var born = /^(\d{1,2}) ([A-Za-z]{3}) (\d{4})$/.exec(String(f.dob || '')), now = new Date();
    if (born && MON.indexOf(born[2]) >= 0) {
      var age = now.getUTCFullYear() - (+born[3]);
      if (now.getUTCMonth() < MON.indexOf(born[2]) || (now.getUTCMonth() === MON.indexOf(born[2]) && now.getUTCDate() < +born[1])) age--;
      if (age < 18) return { ok: false, error: 'under_age', effects: [] };
    }
    KINDS.forEach(function (k) { j.tiles[k] = 'taken'; });
    j.fields = { nic: f.nic || '', licence: f.licence || '', expiry: f.expiry || '', dob: f.dob || '' };
    j.declined = false; j.phone = false; j.polls = 0;
    s.profile = 'sent';
    W.stage = 'status';
    return ['shell', 'status', 'profile'];
  };
  CMDS.permission_answer = function (c, W) {
    var which = String(c && c.which);
    if (which === 'notifications' || which === 'location' || which === 'battery') setup(W).permissions[which] = !!(c && c.allowed);
    return ['shell'];
  };
  CMDS.consent_decide = function (c, W) {
    var j = J(W), s = setup(W), list = (c && c.purposes) || [];
    Object.keys(j.purposes).forEach(function (id) { j.purposes[id] = list.indexOf(id) >= 0; });
    s.consent = true;
    if (!s.faceNeeded) W.stage = 'live';
    return ['shell', 'consent'];
  };
  CMDS.contract_sign = function (c, W) {
    setup(W).contract = true;
    return ['shell', 'consent'];
  };
  CMDS.face_enrol = function (c, W) {
    var j = J(W), code = String((c && c.code) || '');
    if (code === '0000') return { ok: false, error: 'bad_code', effects: [] };
    if (code === '9999') return { ok: false, error: 'bad_capture', effects: [] };
    j.faceEnrolled = true;
    W.stage = 'live';
    return ['shell', 'consent'];
  };
  CMDS.demo_owner_decision = function (c, W) {
    var j = J(W), s = setup(W), to = c && c.to;
    if (to === 'accepted') { s.profile = 'accepted'; j.declined = false; j.phone = false; }
    else if (to === 'declined') { j.declined = true; j.phone = false; }
    else if (to === 'new_phone') { j.phone = true; }
    return ['status'];
  };
  CMDS.demo_face_checks = function (c, W) {
    setup(W).faceNeeded = !!(c && c.on);
    return ['consent'];
  };

  /* the first licence photo of a world advises a retake (DR-18); every other answer is the shell's sample */
  (function () {
    var ffi = window.MD_FFI;
    if (!ffi || !ffi.proto || !ffi.proto.actAnswers || ffi.proto.actAnswers.photo) return;
    ffi.proto.actAnswers.photo = function (a) {
      var kind = a.kind || 'photo', reads = sample().photoReads || {};
      var r = { ok: true, kind: kind, uri: 'sample://photo/' + kind, hash: 'sha256:' + kind + '5a3c', read: reads[kind] != null ? reads[kind] : null };
      if (kind === 'licence') {
        try {
          var j = J(ffi.world());
          if (!j.licenceTaken) { j.licenceTaken = true; r.advice = 'retake'; }
        } catch (e) { /* no world yet: plain sample */ }
      }
      return r;
    };
  })();
})();

/* =====================================================================
   My Driver driver-UI prototype: stand-in data, the world W and its five
   snapshots. PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.
   Classic script, global MD_STANDIN. Loaded after data/ffi-stub.js and BEFORE
   the page pieces (data/stand-in-join.js, -duty.js, -pay.js, -me.js), which
   register their views and commands into the two registries below.
   Pages never read this file; they call MD_FFI.query(viewId, params) and
   MD_FFI.handle(command) (DRIVER-UI sections 5 and 8).

   THE ONE NAMED VALUE
     MD_STANDIN.CODE_LEN = 8   the invite code the driver types: 8 digits, shown and
     typed as two groups of four ("4719 2058"). The user's answer to Q1 (DRIVER-UI
     section 7). Pages read MD_STANDIN.CODE_LEN and never hard-code 4 or 8.

   REGISTRIES (filled by the stand-in pieces; K-D1 views, K-D2 commands)
     window.MD_STUB_VIEWS[id]    = function (W, params) -> view object | null
     window.MD_STUB_CMDS[name]   = function (command, W) -> [effect view ids]
                                   | {effects:[..], id?, queued?:false, ok?:false, error?}
                                   (throw an Error with .variant to refuse: {ok:false, error:variant})
     The stub (data/ffi-stub.js) turns the return into the K2 envelope
     {ok, error?, effects, queued?}. While W.offline is true every command except
     the local ones (permission_answer, export) answers queued:true and counts into
     W.queued; the command join needs the network and answers error "offline".
     An unknown view answers null; an unknown command {ok:false, error:"unknown_command:<name>"}.

   THE WORLD W (a plain object, one per snapshot, rebuilt by MD_FFI.setState).
     Pieces may add their own keys, namespaced by their page id (W.duty, W.pay, ...),
     created lazily when absent; they are dropped with the world at the next setState.
     Or push a seed function into MD_STANDIN.seeds: it runs as seed(W, name) after the
     base world is built.
       name         'fresh'|'joining'|'waiting'|'ordinaryDay'|'payday'
       stage        'join'|'profile'|'status'|'live'   where the driver is in the pairing
       start        {id, params}   the page the app opens on
       date, now    '2026-12-08', '2026-12-08T08:00:00+05:00' (+05:00); payday 2026-12-31 18:00
       offline      bool           queued: n commands saved for later    lastSyncMin: n|null
       badges       {duty?,pay?,me?}   tab count badges (a piece may set W.badges.pay = n)
       owner        {name:t, phone, whatsapp}
       driver       {id, name:'Imran', fullName:'Imran Khan', nic, licence, licenceExpiry, joined}
       household    {name:t, places:[{id,name:t,lat,lng,kind}]}   home, school, pharmacy, bank
       shift        {start:'08:00', end:'17:30', graceMin:15, days:[7 x 'work'|'rest' Mon..Sun]}
       vehicle      {name, plate, odometer}
       pay          {base:55000, period:{from,to,label:t}}
       setup        {joined, profile:'none'|'sent'|'accepted',
                     permissions:{notifications,location,battery} each null|true|false,
                     consent:bool, contract:bool, faceNeeded:bool}
       invite       {code:'47192058', state:'live', triesLeft:5}   the code the owner shows
       onDuty       bool (false in every snapshot; the duty piece moves it)
     Snapshots (the video's names: driver Imran, Rs 55,000 base):
       fresh        install, nothing joined, opens join; lastSyncMin null (neutral)
       joining      just joined, profile empty, opens profile
       waiting      profile sent, waiting for the owner, opens status
       ordinaryDay  set up, Tue 8 Dec 08:00, off duty, opens duty
       payday       set up, Thu 31 Dec 18:00, opens pay

   VIEWS OWNED HERE (K-D1 addition, read by the shell)
     shell   {stage, start:{id,params}, offline, queued, lastSyncMin|null, badges:{}}
             the shell reads it for the first page, the neutral "Saved · sends when online"
             line and the tab badges; the live bridge may answer null (no line, no badges,
             the app opens join).
   COMMANDS OWNED HERE (prototype only)
     set_offline {offline:bool}   what the switcher's Offline button calls

   CONVENTIONS (as the owner UI): t = {en, ur}; money = integer PKR; null = "not known
   yet": render neutral, never 0; links go = [pageId, params].
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};

  /* ---- the one named value (DRIVER-UI section 7, Q1 answered by the user) ---- */
  var CODE_LEN = 8;
  var CODE_GROUP = 4;

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function clone(o) { return JSON.parse(JSON.stringify(o)); }

  /* digits only, at most CODE_LEN of them */
  function cleanCode(s) { return String(s == null ? '' : s).replace(/[^0-9]/g, '').slice(0, CODE_LEN); }
  /* "47192058" -> "4719 2058" (groups of four); a partial code groups as far as it goes */
  function fmtCode(s) {
    var d = cleanCode(s), out = [], i;
    for (i = 0; i < d.length; i += CODE_GROUP) out.push(d.slice(i, i + CODE_GROUP));
    return out.join(' ');
  }
  function isCode(s) { return /^[0-9]+$/.test(String(s)) && String(s).length === CODE_LEN; }
  /* a code of exactly CODE_LEN digits built from a digit pattern */
  function codeOf(pattern) {
    var s = '';
    while (s.length < CODE_LEN) s += pattern;
    return s.slice(0, CODE_LEN);
  }

  var SAMPLE = {
    code: codeOf('47192058'),        // the live code the owner shows ("4719 2058")
    expiredCode: codeOf('00000001'), // a code that no longer works
    usedCode: codeOf('00000002'),    // already used by another phone
    household: '5f3a9c21',
    photoReads: {                    // what the in-app reader finds on the sample photos (video values)
      nic_front: { nic: '35202-1234567-1' },
      nic_back: {},
      licence: { licence: 'LHR-0425-8891', expiry: '2029-03-14' },
      selfie: {},
      photo: {},
      pump: { litres: 28.4, price: 290 },
      odometer: { odometer: 48617 },
      receipt: { amount: 8236 }
    }
  };
  SAMPLE.qr = 'mdinv1.' + SAMPLE.household + '.' + SAMPLE.code;

  var NAMES = ['fresh', 'joining', 'waiting', 'ordinaryDay', 'payday'];

  var PLACES = [
    { id: 'p-home', name: T('Home', 'گھر'), kind: 'home', lat: 31.4795, lng: 74.3968 },
    { id: 'p-school', name: T('School', 'سکول'), kind: 'school', lat: 31.5102, lng: 74.3441 },
    { id: 'p-pharmacy', name: T('Pharmacy, Gulberg', 'میڈیکل اسٹور، گلبرگ'), kind: 'frequent', lat: 31.5204, lng: 74.3587 },
    { id: 'p-bank', name: T('Bank', 'بینک'), kind: 'frequent', lat: 31.5497, lng: 74.3436 }
  ];

  /* per snapshot: what differs; everything else is common */
  var SNAP = {
    fresh:       { stage: 'join',    start: 'join',    date: '2026-12-08', now: '2026-12-08T07:50:00+05:00', joined: false, profile: 'none',     perms: null,  done: false, sync: null },
    joining:     { stage: 'profile', start: 'profile', date: '2026-12-08', now: '2026-12-08T08:05:00+05:00', joined: true,  profile: 'none',     perms: null,  done: false, sync: 0 },
    waiting:     { stage: 'status',  start: 'status',  date: '2026-12-08', now: '2026-12-08T08:15:00+05:00', joined: true,  profile: 'sent',     perms: null,  done: false, sync: 0 },
    ordinaryDay: { stage: 'live',    start: 'duty',    date: '2026-12-08', now: '2026-12-08T08:00:00+05:00', joined: true,  profile: 'accepted', perms: true,  done: true,  sync: 1 },
    payday:      { stage: 'live',    start: 'pay',     date: '2026-12-31', now: '2026-12-31T18:00:00+05:00', joined: true,  profile: 'accepted', perms: true,  done: true,  sync: 0 }
  };

  var MAKING = [];            // seeds pieces may push: function (W, name)

  function make(name) {
    var s = SNAP[name];
    if (!s) throw new Error('MD_STANDIN.make: unknown state "' + name + '"');
    var allowed = s.perms === true ? true : null;
    var W = {
      name: name,
      stage: s.stage,
      start: { id: s.start, params: {} },
      date: s.date,
      now: s.now,
      offline: false,
      queued: 0,
      lastSyncMin: s.sync,
      badges: {},
      owner: { name: T('Your owner', 'آپ کے مالک'), phone: '0300 1234567', whatsapp: '923001234567' },
      driver: {
        id: 'drv-1', name: 'Imran', fullName: 'Imran Khan',
        nic: '35202-1234567-1', licence: 'LHR-0425-8891', licenceExpiry: '2029-03-14', joined: s.joined
      },
      household: { name: T('Home', 'گھر'), places: clone(PLACES) },
      shift: { start: '08:00', end: '17:30', graceMin: 15, days: ['work', 'work', 'work', 'work', 'work', 'work', 'rest'] },
      vehicle: { name: 'Honda City', plate: 'LEA-1234', odometer: 48617 },
      pay: { base: 55000, period: { from: '2026-12-01', to: '2026-12-30', label: T('1–30 Dec', '1–30 دسمبر') } },
      setup: {
        joined: s.joined,
        profile: s.profile,
        permissions: { notifications: allowed, location: allowed, battery: allowed },
        consent: s.done,
        contract: s.done,
        faceNeeded: false
      },
      invite: { code: SAMPLE.code, state: 'live', triesLeft: 5 },
      onDuty: false
    };
    for (var i = 0; i < MAKING.length; i++) MAKING[i](W, name);
    return W;
  }

  /* ---------------------------------------------------------------- views owned here */
  VIEWS.shell = function (W) {
    return {
      stage: W.stage,
      start: clone(W.start),
      offline: !!W.offline,
      queued: W.queued || 0,
      lastSyncMin: W.lastSyncMin == null ? null : W.lastSyncMin,
      badges: clone(W.badges || {})
    };
  };

  /* ---------------------------------------------------------------- commands owned here */
  CMDS.set_offline = function (c, W) {
    W.offline = !!c.offline;
    if (!W.offline) { W.queued = 0; W.lastSyncMin = 0; }
    return { effects: ['shell'], queued: false };
  };

  window.MD_STANDIN = {
    CODE_LEN: CODE_LEN,
    CODE_GROUP: CODE_GROUP,
    names: NAMES,
    make: make,
    seeds: MAKING,
    sample: SAMPLE,
    cleanCode: cleanCode,
    fmtCode: fmtCode,
    isCode: isCode,
    T: T,
    clone: clone
  };
})();

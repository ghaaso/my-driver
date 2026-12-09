/* =====================================================================
   My Driver driver-UI prototype: stand-in data for the Duty tab pieces
   (duty, trip, errand, fuel, checklist, face-check, emergency).

   PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.
   Classic script. Loaded after the shell's data/ffi-stub.js and data/stand-in.js.
   Pages never call this file; they call MD_FFI.query(viewId, params) and
   MD_FFI.handle(command).

   REGISTRATION (K-D1 / K-D2, DRIVER-UI section 5 and 8)
     window.MD_STUB_VIEWS[id] = function (W, params) -> view object
     window.MD_STUB_CMDS[name] = function (command, W) -> array of effect view ids
   W is the stub's world. This file keeps its own state in W.dd (made on first use)
   and reads only W.offline (true = the phone has no network) and W.now (ISO string,
   optional). On a command done while W.offline the returned array has the property
   queued = true; the shell's handle() is expected to copy it to the envelope as
   {ok:true, effects, queued:true}. A refused command throws an Error whose
   .variant is the refusal code; handle() turns it into {ok:false, error}.
   Any field may be null = "not known yet": render neutral, never 0.
   t = {en, ur}. Times are ISO strings (+05:00) or "HH:MM". Distances in km.

   VIEW SHAPES
   duty        {neutral:bool, driver:{name}, shift:{start,end}|null, dayKind:'work'|'rest'|'leave',
                date, status:null|'off'|'offRest'|'on'|'onLocationOff'|'onPastCap'|'consentNeeded',
                since:ISO|null, hoursOpen:number|null, today:{min,km}|null,
                tasks:[{id,kind:'errand'|'checklist'|'capture'|'face'|'trip', title:t, sub:t, urgency:n, go:[page,params]}],
                notices:[{kind:'alert'|'finding', at:n, title:t?, body:t?, until:'HH:MM'?, minutes:n?}],
                phone:null|{stoppedAt:ISO|'HH:MM'}, queued:bool, offline:bool}
                status is null while unknown (render neutral). tasks are unsorted: the page
                shows the one with the lowest urgency and "+N more" for the rest.
   trip        {state:null|'prompt'|'running'|'arrived', id, from:{name:t}, to:{name:t}|null,
                fix:{lat,lng,label}, km:n|null, min:n|null, parked:null|{photo:true},
                arrivedPlace:{name:t, known:bool}|null, far:bool, placeSaved:'none'|'pending', queued:bool}
   errand      {id, state:null|'requested'|'accepted'|'en_route'|'at_place'|'waiting'|'done'|'abandoned'|'cancelled',
                place:{name:t, address, lat, lng}, at:'HH:MM', steps:[{state,at}], reason:null|id, queued:bool}
   fuel        {mode:'fuel'|'odometer', when:'start'|'end'|null, vehicle:{name}, lastOdometerKm:n|null,
                shots:['pump','odometer','receipt'] (odometer mode: ['odometer']), duplicate:bool, queued:bool}
   checklist   {id, title:t, state:null|'in_progress'|'done'|'done_with_gaps',
                steps:[{id, label:t, type:'check'|'choice'|'number'|'photo', options?:[{id,label:t}], unit?, answer:any|null, photoId?}],
                queued:bool}
   face-check  {state:null|'due'|'passed'|'tryAgain'|'locked', moves:['left'|'right'|'up'|'blink'], attemptsLeft:n, queued:bool}
   emergency   {onDuty:bool, last:null|{kind:'accident'|'breakdown'|'other', at:'HH:MM', queued:bool}}

   COMMANDS (K-D2) {cmd, ...}
   duty_start {} / duty_end {}
   trip_answer {id, answer:'start'|'not_trip'}
   place_add {tripId, name, lat, lng}            parking_photo {tripId, photoId}
   errand_step {id, to, reason?}                 reason: 'car'|'time'|'closed'|'other' (abandoned only)
   fuel_record {shots:{pump,odometer,receipt}, figures:{litres,price,amount,odometerKm} (null = left empty),
                full:bool, confirmDuplicate?:true}
   odometer_record {when:'start'|'end', km:n|null, photoId}
   checklist_answer {id, stepId, answer, photoId?}   checklist_finish {id}
   face_check {moves, frames, ref?}              emergency {kind:'accident'|'breakdown'|'other'}
   refusals (error): consent_needed, not_paired, photo_missing, duplicate, bad_transition, bad_reason,
                not_on_duty, bad_kind, locked, not_found
   Prototype-only: dd_event {kind} makes any state appear (see EVENTS below); window.MD_DUTY_PROTO
   exposes event(kind) and kinds for the duty page's "Prototype only" strip.

   DEVICE ACTS (K-D3): when the shell offers no act channel, pages use
   window.MD_DUTY_ACTS.answer(spec) (below) after 300 ms.
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};
  var PRE = { fresh: 1, joining: 1, waiting: 1 };      // before the owner accepted the profile: duty unknown
  var MOVES = ['left', 'right', 'blink', 'up'];
  var REASONS = { car: 1, time: 1, closed: 1, other: 1 };
  var NEXT = {
    requested: ['accepted', 'abandoned'], accepted: ['en_route'], en_route: ['at_place'],
    at_place: ['done', 'waiting'], waiting: ['done']
  };

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function fail(code) { var e = new Error(code); e.variant = code; throw e; }
  function nowIso(W) {
    if (W && typeof W.now === 'string') return W.now;
    var d = new Date();
    return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + 'T' + pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':00+05:00';
  }
  function hhmm(iso) { var m = /(\d\d:\d\d)/.exec(String(iso || '')); return m ? m[1] : null; }
  function dateOf(iso) { var m = /^(\d{4}-\d{2}-\d{2})/.exec(String(iso || '')); return m ? m[1] : null; }

  /* ---------------------------------------------------------------- state */
  function freshState(W) {
    var name = (W && (W.snapshot || W.stateName || W.name)) || 'ordinaryDay';
    return {
      neutral: !!PRE[name], on: false, startedAt: null, dayKind: 'work', consent: true, locationOn: true, pastCap: false,
      today: null, odoPending: null, odoLast: 48617, trip: null, errand: null, checklist: null, face: null,
      notices: [], phone: null, fuelLast: null, emergency: null, queuedN: 0, seq: 0
    };
  }
  function dd(W) { if (!W.dd) W.dd = freshState(W); return W.dd; }
  function nextSeq(d) { d.seq += 1; return d.seq; }

  function newChecklist(d) {
    return {
      id: 'cl-d' + nextSeq(d), title: T('Before trip', 'سفر سے پہلے'), state: 'in_progress',
      steps: [
        { id: 's1', label: T('Tyres look fine', 'ٹائر ٹھیک ہیں'), type: 'check', answer: null },
        { id: 's2', label: T('Fuel is enough', 'فیول کافی ہے'), type: 'choice', answer: null,
          options: [{ id: 'enough', label: T('Enough', 'کافی') }, { id: 'low', label: T('Low', 'کم') }, { id: 'empty', label: T('Nearly empty', 'تقریباً خالی') }] },
        { id: 's3', label: T('Odometer', 'اوڈومیٹر'), type: 'number', unit: 'km', answer: null },
        { id: 's4', label: T('Dashboard photo', 'ڈیش بورڈ کی تصویر'), type: 'photo', answer: null }
      ]
    };
  }
  function newErrand(d, W) {
    return {
      id: 'er-d' + nextSeq(d), state: 'requested', place: { name: T('Pharmacy, Gulberg', 'فارمیسی، گلبرگ'), address: 'Gulberg III, Lahore', lat: 31.5167, lng: 74.3436 },
      at: '11:30', steps: [{ state: 'requested', at: hhmm(nowIso(W)) }], reason: null
    };
  }
  function newTrip(d) {
    return {
      id: 'tr-d' + nextSeq(d), state: 'prompt', from: { name: T('Home', 'گھر') }, to: { name: T('School', 'سکول') },
      fix: { lat: 31.5204, lng: 74.3587, label: 'School' }, km: null, min: null, parked: null, arrivedPlace: null, far: false, placeSaved: 'none'
    };
  }
  function newFace(d) {
    var n = nextSeq(d), moves = [MOVES[n % 4], MOVES[(n + 1) % 4]];
    return { state: 'due', moves: moves, attemptsLeft: 3, forceFail: false };
  }
  function tripTitleOpen(t) { return t && (t.state === 'prompt' || t.state === 'running'); }

  function tasksOf(d) {
    var out = [];
    if (d.face && (d.face.state === 'due' || d.face.state === 'tryAgain')) {
      out.push({ id: 'face', kind: 'face', title: T('Face check', 'چہرے کی جانچ'), sub: T('Do it now. It takes a few seconds.', 'ابھی کریں۔ چند سیکنڈ لگتے ہیں۔'), urgency: 1, go: ['face-check', {}] });
    }
    if (tripTitleOpen(d.trip)) {
      out.push({
        id: d.trip.id, kind: 'trip', urgency: 2, go: ['trip', {}],
        title: d.trip.state === 'prompt' ? T('Leaving Home', 'گھر سے روانگی') : T('Trip running', 'سفر جاری ہے'),
        sub: d.trip.state === 'prompt' ? T('Start a trip?', 'سفر شروع کریں؟') : T('Home → School', 'گھر ← سکول')
      });
    }
    if (d.errand && NEXT[d.errand.state]) {
      out.push({
        id: d.errand.id, kind: 'errand', urgency: 3, go: ['errand', { id: d.errand.id }],
        title: T('New errand', 'نیا کام'), sub: { en: d.errand.place.name.en + ' · ' + d.errand.at, ur: d.errand.place.name.ur + ' · ' + d.errand.at }
      });
    }
    if (d.checklist && d.checklist.state === 'in_progress') {
      out.push({
        id: d.checklist.id, kind: 'checklist', urgency: 4, go: ['checklist', { id: d.checklist.id }],
        title: d.checklist.title, sub: T('Checklist · ' + d.checklist.steps.length + ' steps', 'چیک لسٹ · ' + d.checklist.steps.length + ' مرحلے')
      });
    }
    if (d.odoPending) {
      out.push({
        id: 'odo-' + d.odoPending, kind: 'capture', urgency: 5, go: ['fuel', { mode: 'odometer', when: d.odoPending }],
        title: T('Take the odometer reading', 'اوڈومیٹر کی ریڈنگ لیں'),
        sub: d.odoPending === 'start' ? T('Start of duty', 'ڈیوٹی کا آغاز') : T('End of duty', 'ڈیوٹی کا اختتام')
      });
    }
    return out;
  }

  function statusOf(d) {
    if (d.neutral) return null;
    if (d.on) { return d.pastCap ? 'onPastCap' : (d.locationOn ? 'on' : 'onLocationOff'); }
    if (!d.consent) return 'consentNeeded';
    return d.dayKind === 'work' ? 'off' : 'offRest';
  }

  function fx(W, list) {
    var d = dd(W), out = list.slice();
    if (W.offline) { d.queuedN += 1; out.queued = true; }
    return out;
  }

  /* permission_answer is the join row's command; its effect on this piece (location off -> on) is
     hooked here whichever file registered it, at the first view or command of this file. */
  var hooked = null;
  function applyPerm(c, W) { if (c && c.which === 'location') dd(W).locationOn = !!c.allowed; }
  function ensureHook() {
    if (CMDS.permission_answer === hooked) return;
    if (CMDS.permission_answer) {
      var orig = CMDS.permission_answer;
      hooked = function (c, W) { var r = orig(c, W); applyPerm(c, W); return r; };
    } else {
      hooked = function (c, W) { applyPerm(c, W); return ['duty']; };
    }
    CMDS.permission_answer = hooked;
  }

  /* ---------------------------------------------------------------- views */
  VIEWS.duty = function (W) {
    ensureHook();
    var d = dd(W), iso = nowIso(W);
    if (d.neutral) {
      return { neutral: true, driver: { name: 'Imran' }, shift: null, dayKind: null, date: dateOf(iso), status: null, since: null, hoursOpen: null, today: null, tasks: [], notices: [], phone: null, queued: false, offline: !!W.offline };
    }
    return {
      neutral: false, driver: { name: (W.driver && W.driver.name) || 'Imran' }, shift: { start: '08:00', end: '17:00' },
      dayKind: d.dayKind, date: dateOf(iso), status: statusOf(d), since: d.on ? d.startedAt : null,
      hoursOpen: d.on ? (d.pastCap ? 14 : 3.5) : null, today: d.on ? null : d.today,
      tasks: tasksOf(d), notices: d.notices.slice(), phone: d.phone,
      queued: !!W.offline && d.queuedN > 0, offline: !!W.offline
    };
  };
  VIEWS.trip = function (W) {
    var d = dd(W), t = d.trip;
    if (!t) return { state: null, queued: false };
    return JSON.parse(JSON.stringify(Object.assign({}, t, { queued: !!W.offline && d.queuedN > 0 })));
  };
  VIEWS.errand = function (W, p) {
    var d = dd(W), e = d.errand;
    if (!e || (p && p.id && p.id !== e.id)) return { id: null, state: null, queued: false };
    return JSON.parse(JSON.stringify(Object.assign({}, e, { queued: !!W.offline && d.queuedN > 0 })));
  };
  VIEWS.fuel = function (W, p) {
    var d = dd(W), odo = p && p.mode === 'odometer';
    return {
      mode: odo ? 'odometer' : 'fuel', when: odo ? ((p && p.when) || d.odoPending || 'start') : null, vehicle: { name: 'Toyota Corolla · LEB-1234' },
      lastOdometerKm: d.odoLast, shots: odo ? ['odometer'] : ['pump', 'odometer', 'receipt'], duplicate: false, queued: !!W.offline && d.queuedN > 0
    };
  };
  VIEWS.checklist = function (W, p) {
    var d = dd(W), c = d.checklist;
    if (!c || (p && p.id && p.id !== c.id)) return { id: null, title: null, state: null, steps: [], queued: false };
    return JSON.parse(JSON.stringify(Object.assign({}, c, { queued: !!W.offline && d.queuedN > 0 })));
  };
  VIEWS['face-check'] = function (W) {
    var d = dd(W), f = d.face;
    if (!f) return { state: null, moves: [], attemptsLeft: null, queued: false };
    return { state: f.state, moves: f.moves.slice(), attemptsLeft: f.attemptsLeft, queued: !!W.offline && d.queuedN > 0 };
  };
  VIEWS.emergency = function (W) {
    var d = dd(W);
    return { onDuty: !!d.on, last: d.emergency ? JSON.parse(JSON.stringify(d.emergency)) : null };
  };

  /* ---------------------------------------------------------------- commands */
  CMDS.duty_start = function (c, W) {
    var d = dd(W);
    if (d.neutral) fail('not_paired');
    if (!d.consent) fail('consent_needed');
    if (!d.on) {
      d.on = true; d.startedAt = nowIso(W); d.today = null; d.pastCap = false;
      d.odoPending = 'start';
      if (!d.checklist || d.checklist.state !== 'in_progress') d.checklist = newChecklist(d);
    }
    return fx(W, ['duty', 'checklist', 'emergency']);
  };
  CMDS.duty_end = function (c, W) {
    var d = dd(W);
    if (!d.on) return fx(W, ['duty']);
    d.on = false; d.pastCap = false; d.today = { min: 460, km: 62 }; d.odoPending = 'end';
    d.trip = null; d.face = null; d.notices = d.notices.filter(function (n) { return n.kind === 'alert'; });
    return fx(W, ['duty', 'emergency', 'trip', 'face-check']);
  };
  CMDS.trip_answer = function (c, W) {
    var d = dd(W), t = d.trip;
    if (!t || (c.id && c.id !== t.id)) fail('not_found');
    if (c.answer === 'start') {
      t.state = 'running';
      if (!W.noAutoTrip && typeof setTimeout === 'function' && !W.tripTimer) {
        W.tripTimer = setTimeout(function () {         // the stand-in "drives" for a few seconds, then arrives
          W.tripTimer = null;
          if (dd(W).trip && dd(W).trip.state === 'running') { CMDS.dd_event({ kind: 'arrive' }, W); if (window.MD && window.MD.rerender) window.MD.rerender(); }
        }, 6000);
      }
    } else if (c.answer === 'not_trip') {
      d.trip = null;
    } else { fail('bad_transition'); }
    return fx(W, ['trip', 'duty']);
  };
  CMDS.place_add = function (c, W) {
    var d = dd(W), t = d.trip;
    if (!t || t.state !== 'arrived') fail('not_found');
    t.placeSaved = 'pending';
    return fx(W, ['trip']);
  };
  CMDS.parking_photo = function (c, W) {
    var d = dd(W), t = d.trip;
    if (!t || t.state !== 'arrived') fail('not_found');
    if (!c.photoId) fail('photo_missing');
    t.parked = { photo: true };
    return fx(W, ['trip']);
  };
  CMDS.errand_step = function (c, W) {
    var d = dd(W), e = d.errand;
    if (!e || (c.id && c.id !== e.id)) fail('not_found');
    var allowed = NEXT[e.state] || [];
    if (allowed.indexOf(c.to) < 0) fail('bad_transition');
    if (c.to === 'abandoned') { if (!REASONS[c.reason]) fail('bad_reason'); e.reason = c.reason; }
    e.state = c.to; e.steps.push({ state: c.to, at: hhmm(nowIso(W)) });
    return fx(W, ['errand', 'duty']);
  };
  CMDS.fuel_record = function (c, W) {
    var d = dd(W), s = c.shots || {};
    if (!s.pump || !s.odometer || !s.receipt) fail('photo_missing');
    var f = c.figures || {};
    var any = ['litres', 'price', 'amount', 'odometerKm'].some(function (k) { return f[k] != null; });
    var key = JSON.stringify([f.litres, f.price, f.amount, f.odometerKm]);
    if (any && d.fuelLast === key && !c.confirmDuplicate) fail('duplicate');
    d.fuelLast = any ? key : null;
    if (f.odometerKm != null) d.odoLast = f.odometerKm;
    return fx(W, ['fuel', 'duty']);
  };
  CMDS.odometer_record = function (c, W) {
    var d = dd(W);
    if (!c.photoId) fail('photo_missing');
    if (c.km != null) d.odoLast = c.km;
    d.odoPending = null;
    return fx(W, ['fuel', 'duty']);
  };
  CMDS.checklist_answer = function (c, W) {
    var d = dd(W), cl = d.checklist;
    if (!cl || (c.id && c.id !== cl.id) || cl.state !== 'in_progress') fail('not_found');
    var st = cl.steps.filter(function (s) { return s.id === c.stepId; })[0];
    if (!st) fail('not_found');
    st.answer = c.answer; if (c.photoId) st.photoId = c.photoId;
    return fx(W, ['checklist', 'duty']);
  };
  CMDS.checklist_finish = function (c, W) {
    var d = dd(W), cl = d.checklist;
    if (!cl || (c.id && c.id !== cl.id)) fail('not_found');
    if (cl.state === 'in_progress') {
      var gaps = cl.steps.some(function (s) { return s.answer == null; });
      cl.state = gaps ? 'done_with_gaps' : 'done';
    }
    return fx(W, ['checklist', 'duty']);
  };
  CMDS.face_check = function (c, W) {
    var d = dd(W), f = d.face;
    if (!f) fail('not_found');
    if (f.state === 'locked') fail('locked');
    if (f.state === 'passed') return fx(W, ['face-check']);
    if (f.forceFail) {
      f.forceFail = false; f.attemptsLeft -= 1;
      f.state = f.attemptsLeft <= 0 ? 'locked' : 'tryAgain';
      f.moves = [MOVES[nextSeq(d) % 4], MOVES[(d.seq + 1) % 4]];
    } else { f.state = 'passed'; }
    return fx(W, ['face-check', 'duty']);
  };
  CMDS.emergency = function (c, W) {
    var d = dd(W);
    if (['accident', 'breakdown', 'other'].indexOf(c.kind) < 0) fail('bad_kind');
    if (!d.on) fail('not_on_duty');
    d.emergency = { kind: c.kind, at: hhmm(nowIso(W)), queued: !!W.offline };
    return fx(W, ['emergency']);
  };

  /* prototype-only: make any state appear so the whole piece can be walked through */
  function banner(en, ur, page) {       // the phone's banner for the event (shell MD.push), where the shell has one
    try { if (window.MD && typeof window.MD.push === 'function') window.MD.push({ tier: 'record', text: T(en, ur), go: [page, {}] }); } catch (e) { /* prototype only */ }
  }
  var EVENTS = {
    errand: function (d, W) { d.errand = newErrand(d, W); banner('New errand · Pharmacy, Gulberg · 11:30', 'نیا کام · فارمیسی، گلبرگ · 11:30', 'errand'); },
    checklist: function (d) { d.checklist = newChecklist(d); },
    face: function (d) { d.face = newFace(d); },
    faceFail: function (d) { if (!d.face) d.face = newFace(d); d.face.forceFail = true; },
    trip: function (d) { d.trip = newTrip(d); banner('Leaving Home · Start a trip?', 'گھر سے روانگی · سفر شروع کریں؟', 'trip'); },
    arrive: function (d) {
      if (!d.trip) d.trip = newTrip(d);
      d.trip.state = 'arrived'; d.trip.km = 6.4; d.trip.min = 22; d.trip.arrivedPlace = { name: T('School', 'سکول'), known: false };
    },
    arriveFar: function (d) { EVENTS.arrive(d); d.trip.far = true; },
    alert: function (d) { banner('Closure near School · Your 17:00 pickup may be late', 'سکول کے قریب راستہ بند · آپ کا 17:00 کا پک اپ لیٹ ہو سکتا ہے', 'duty'); d.notices = d.notices.filter(function (n) { return n.kind !== 'alert'; }); d.notices.push({ kind: 'alert', at: nextSeq(d), title: T('Closure near School', 'سکول کے قریب راستہ بند'), body: T('Your 17:00 pickup may be late', 'آپ کا 17:00 کا پک اپ لیٹ ہو سکتا ہے'), until: '19:30' }); },
    finding: function (d) { d.notices = d.notices.filter(function (n) { return n.kind !== 'finding'; }); d.notices.push({ kind: 'finding', at: nextSeq(d), minutes: 15 }); },
    findingEnd: function (d) { d.notices = d.notices.filter(function (n) { return n.kind !== 'finding'; }); },
    noticesClear: function (d) { d.notices = []; },
    locationOff: function (d) { d.locationOn = false; },
    locationOn: function (d) { d.locationOn = true; },
    pastCap: function (d) { d.pastCap = true; },
    consentOff: function (d) { d.consent = false; },
    consentOn: function (d) { d.consent = true; },
    restDay: function (d) { d.dayKind = 'rest'; },
    leaveDay: function (d) { d.dayKind = 'leave'; },
    workDay: function (d) { d.dayKind = 'work'; },
    vendor: function (d) { d.phone = { stoppedAt: '11:20' }; },
    vendorClear: function (d) { d.phone = null; },
    offline: function (d, W) { W.offline = true; },
    online: function (d, W) { W.offline = false; d.queuedN = 0; },
    neutral: function (d) { d.neutral = true; },
    paired: function (d) { d.neutral = false; },
    reset: function (d, W) { W.dd = freshState(W); }
  };
  CMDS.dd_event = function (c, W) {
    var f = EVENTS[c.kind];
    if (!f) fail('bad_kind');
    f(dd(W), W);
    return ['duty', 'trip', 'errand', 'checklist', 'face-check', 'emergency', 'fuel'];
  };

  window.MD_DUTY_PROTO = {
    kinds: Object.keys(EVENTS),
    event: function (kind) {
      var ffi = window.MD_FFI;
      return ffi && ffi.handle ? ffi.handle({ cmd: 'dd_event', kind: kind }) : { ok: false, error: 'no_bridge' };
    }
  };

  /* ---------------------------------------------------------------- device acts (K-D3), sample answers */
  var photoN = 1000;
  window.MD_DUTY_ACTS = {
    answer: function (spec) {
      var a = spec && spec.act;
      if (a === 'photo') {
        photoN += 1;
        var read = {};
        if (spec.kind === 'pump') read = { litres: 28.4 };
        else if (spec.kind === 'odometer') read = { odometerKm: 48617 };
        else if (spec.kind === 'receipt') read = { price: 290, amount: 8236, litres: 28.4 };
        return { ok: true, photoId: 'ph-' + photoN, read: read, simulated: true };
      }
      if (a === 'face_frames') { photoN += 1; return { ok: true, frames: 12, ref: 'ff-' + photoN, simulated: true }; }
      if (a === 'ask_permission') return { ok: true, allowed: true, simulated: true };
      if (a === 'open_maps' || a === 'call_owner' || a === 'whatsapp_owner' || a === 'open_vendor_battery' || a === 'share_file' || a === 'scan_qr') return { ok: true, simulated: true };
      return { ok: false, error: 'unknown_act' };
    }
  };
})();

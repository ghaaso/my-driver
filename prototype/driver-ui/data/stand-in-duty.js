/* =====================================================================
   My Driver driver-UI prototype: stand-in data for the Duty tab pieces
   (duty, trip, errand, fuel, checklist, face-check, emergency).

   PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.
   Classic script. Loaded after data/ffi-stub.js, data/stand-in.js and data/stand-in-join.js
   (index.html order) and before the shell and the pages: at load it only fills the two
   registries; everything else is looked up when a view or command is called.
   Pages never call this file; they call MD_FFI.query(viewId, params) and MD_FFI.handle(command).

   REGISTRATION (K-D1 / K-D2, DRIVER-UI sections 5 and 8; the registries are described in
   data/stand-in.js)
     window.MD_STUB_VIEWS[id] = function (W, params) -> view object
     window.MD_STUB_CMDS[name] = function (command, W) -> [effect view ids]; a refused command
        throws an Error whose .variant is the refusal code (the stub turns it into {ok:false, error}).
        While W.offline the stub answers every command with queued:true and counts it in W.queued.
   This piece keeps its own state in W.duty (made on first use) and reads from the world:
     W.stage ('live' once the pairing is done), W.name, W.date, W.now, W.offline, W.queued,
     W.driver.name, W.shift {start,end,days}, W.household.places, W.vehicle, W.setup.consent,
     W.setup.permissions.location. It writes W.onDuty and W.badges.duty (open tasks).
   Any field may be null = "not known yet": render neutral, never 0.
   t = {en, ur}. Times are ISO strings (+05:00) or "HH:MM". Distances in km.

   VIEW SHAPES
   duty        {neutral:bool, driver:{name}, shift:{start,end}|null, dayKind:'work'|'rest'|'leave'|null,
                date, status:null|'off'|'offRest'|'on'|'onLocationOff'|'onPastCap'|'consentNeeded',
                since:ISO|null, hoursOpen:number|null, today:{min,km}|null,
                tasks:[{id, kind:'errand'|'checklist'|'capture'|'face'|'trip', title:t, sub:t, urgency:n, go:[page,params]}],
                notices:[{kind:'alert'|'finding', at:n, title:t?, body:t?, until:'HH:MM'?, minutes:n?}],
                phone:null|{stoppedAt:ISO|'HH:MM'}, queued:bool, offline:bool}
                status is null while unknown (render neutral). tasks are unsorted: the page shows the
                one with the lowest urgency and "+N more" for the rest. A later notice has a larger at.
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
   face-check  {state:null|'due'|'passed'|'tryAgain'|'locked', moves:['left'|'right'|'up'|'blink'], attemptsLeft:n|null, queued:bool}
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
   permission_answer {which, allowed} belongs to the join piece; a fallback is registered here only
   when that piece did not register it (location on/off is then kept in W.setup.permissions).
   Prototype-only: dd_event {kind} makes any state appear (EVENTS below); window.MD_DUTY_PROTO
   exposes kinds and event(kind) for the Duty page's "Prototype only" strip.
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};
  var MOVES = ['left', 'right', 'blink', 'up'];
  var REASONS = { car: 1, time: 1, closed: 1, other: 1 };
  var NEXT = {
    requested: ['accepted', 'abandoned'], accepted: ['en_route'], en_route: ['at_place'],
    at_place: ['done', 'waiting'], waiting: ['done']
  };

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function fail(code) { var e = new Error(code); e.variant = code; throw e; }
  function clone(o) { return JSON.parse(JSON.stringify(o)); }
  function nowIso(W) {
    if (W && typeof W.now === 'string') return W.now;
    var d = new Date();
    return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + 'T' + pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':00+05:00';
  }
  function hhmm(iso) { var m = /(\d\d:\d\d)/.exec(String(iso || '')); return m ? m[1] : null; }
  function dateOf(W) { var m = /^(\d{4}-\d{2}-\d{2})/.exec(String((W && W.date) || nowIso(W))); return m ? m[1] : null; }

  /* ---------------------------------------------------------------- the world */
  function perms(W) { if (!W.setup) W.setup = {}; if (!W.setup.permissions) W.setup.permissions = {}; return W.setup.permissions; }
  function paired(W) { return !W.stage || W.stage === 'live'; }
  function consentOn(W) { return !W.setup || W.setup.consent !== false; }
  function locationOn(W) { return perms(W).location !== false; }

  function freshState() {
    return {
      on: false, startedAt: null, dayOverride: null, pastCap: false, today: null, odoPending: null, odoLast: null,
      trip: null, errand: null, checklist: null, face: null, notices: [], phone: null, fuelLast: null, emergency: null, seq: 0
    };
  }
  function dd(W) { if (!W.duty) W.duty = freshState(); return W.duty; }
  function nextSeq(d) { d.seq += 1; return d.seq; }

  function dayKindOf(W, d) {
    if (d.dayOverride) return d.dayOverride;
    var m = /^(\d{4})-(\d{2})-(\d{2})/.exec(dateOf(W) || '');
    var days = W.shift && W.shift.days;
    if (!m || !days) return 'work';
    var g = new Date(Date.UTC(+m[1], +m[2] - 1, +m[3])).getUTCDay();
    return days[(g + 6) % 7] === 'rest' ? 'rest' : 'work';
  }

  function place(W, id, fallback) {
    var ps = (W.household && W.household.places) || [], i;
    for (i = 0; i < ps.length; i++) if (ps[i].id === id) return ps[i];
    return fallback;
  }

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
    var p = place(W, 'p-pharmacy', { name: T('Pharmacy, Gulberg', 'میڈیکل اسٹور، گلبرگ'), lat: 31.5204, lng: 74.3587 });
    return {
      id: 'er-d' + nextSeq(d), state: 'requested', place: { name: p.name, address: 'Gulberg III, Lahore', lat: p.lat, lng: p.lng },
      at: '11:30', steps: [{ state: 'requested', at: hhmm(nowIso(W)) }], reason: null
    };
  }
  function newTrip(d, W) {
    var from = place(W, 'p-home', { name: T('Home', 'گھر') }), to = place(W, 'p-school', { name: T('School', 'سکول'), lat: 31.5102, lng: 74.3441 });
    return {
      id: 'tr-d' + nextSeq(d), state: 'prompt', from: { name: from.name }, to: { name: to.name },
      fix: { lat: to.lat, lng: to.lng, label: to.name.en }, km: null, min: null, parked: null, arrivedPlace: null, far: false, placeSaved: 'none'
    };
  }
  function newFace(d) {
    var n = nextSeq(d);
    return { state: 'due', moves: [MOVES[n % 4], MOVES[(n + 1) % 4]], attemptsLeft: 3, forceFail: false };
  }
  function tripOpen(t) { return !!t && (t.state === 'prompt' || t.state === 'running'); }
  function errandName(e) { return { en: e.place.name.en + ' · ' + e.at, ur: e.place.name.ur + ' · ' + e.at }; }

  function tasksOf(d) {
    var out = [];
    if (d.face && (d.face.state === 'due' || d.face.state === 'tryAgain')) {
      out.push({ id: 'face', kind: 'face', title: T('Face check', 'چہرے کی جانچ'), sub: T('Do it now. It takes a few seconds.', 'ابھی کریں۔ چند سیکنڈ لگتے ہیں۔'), urgency: 1, go: ['face-check', {}] });
    }
    if (tripOpen(d.trip)) {
      out.push({
        id: d.trip.id, kind: 'trip', urgency: 2, go: ['trip', {}],
        title: d.trip.state === 'prompt' ? T('Leaving Home', 'گھر سے روانگی') : T('Trip running', 'سفر جاری ہے'),
        sub: d.trip.state === 'prompt' ? T('Start a trip?', 'سفر شروع کریں؟') : T('Home → School', 'گھر ← سکول')
      });
    }
    if (d.errand && NEXT[d.errand.state]) {
      out.push({ id: d.errand.id, kind: 'errand', urgency: 3, go: ['errand', { id: d.errand.id }], title: T('New errand', 'نیا کام'), sub: errandName(d.errand) });
    }
    if (d.checklist && d.checklist.state === 'in_progress') {
      var n = d.checklist.steps.length;
      out.push({ id: d.checklist.id, kind: 'checklist', urgency: 5, go: ['checklist', { id: d.checklist.id }], title: d.checklist.title, sub: T('Checklist · ' + n + ' steps', 'چیک لسٹ · ' + n + ' مرحلے') });
    }
    if (d.odoPending) {
      out.push({
        id: 'odo-' + d.odoPending, kind: 'capture', urgency: 4, go: ['fuel', { mode: 'odometer', when: d.odoPending }],
        title: T('Take the odometer reading', 'اوڈومیٹر کی ریڈنگ لیں'),
        sub: d.odoPending === 'start' ? T('Start of duty', 'ڈیوٹی کا آغاز') : T('End of duty', 'ڈیوٹی کا اختتام')
      });
    }
    return out;
  }

  function statusOf(W, d) {
    if (!paired(W)) return null;
    if (d.on) return d.pastCap ? 'onPastCap' : (locationOn(W) ? 'on' : 'onLocationOff');
    if (!consentOn(W)) return 'consentNeeded';
    return dayKindOf(W, d) === 'work' ? 'off' : 'offRest';
  }

  /* the Duty tab's badge counts what is open; the world's onDuty follows the duty state */
  function sync(W) {
    var d = dd(W), n = paired(W) ? tasksOf(d).length : 0;
    if (!W.badges) W.badges = {};
    if (n > 0) W.badges.duty = n; else delete W.badges.duty;
    W.onDuty = !!d.on;
  }
  function out(W, list) { sync(W); return list; }
  function queuedNow(W) { return !!W.offline && (W.queued || 0) > 0; }

  /* ---------------------------------------------------------------- views */
  VIEWS.duty = function (W) {
    var d = dd(W), st = statusOf(W, d);
    if (st == null) {
      return { neutral: true, driver: { name: (W.driver && W.driver.name) || null }, shift: null, dayKind: null, date: dateOf(W), status: null, since: null, hoursOpen: null, today: null, tasks: [], notices: [], phone: null, queued: false, offline: !!W.offline };
    }
    return {
      neutral: false, driver: { name: (W.driver && W.driver.name) || null },
      shift: W.shift ? { start: W.shift.start, end: W.shift.end } : null,
      dayKind: dayKindOf(W, d), date: dateOf(W), status: st, since: d.on ? d.startedAt : null,
      hoursOpen: d.on ? (d.pastCap ? 14 : 3.5) : null, today: d.on ? null : d.today,
      tasks: tasksOf(d), notices: clone(d.notices), phone: d.phone ? clone(d.phone) : null, queued: queuedNow(W), offline: !!W.offline
    };
  };
  VIEWS.trip = function (W) {
    var t = dd(W).trip;
    if (!t) return { state: null, queued: false };
    return Object.assign(clone(t), { queued: queuedNow(W) });
  };
  VIEWS.errand = function (W, p) {
    var e = dd(W).errand;
    if (!e || (p && p.id && p.id !== e.id)) return { id: null, state: null, queued: false };
    return Object.assign(clone(e), { queued: queuedNow(W) });
  };
  VIEWS.fuel = function (W, p) {
    var d = dd(W), odo = !!p && p.mode === 'odometer', v = W.vehicle || {};
    return {
      mode: odo ? 'odometer' : 'fuel', when: odo ? ((p && p.when) || d.odoPending || 'start') : null,
      vehicle: { name: [v.name, v.plate].filter(Boolean).join(' · ') || null },
      lastOdometerKm: d.odoLast != null ? d.odoLast : (v.odometer != null ? v.odometer : null),
      shots: odo ? ['odometer'] : ['pump', 'odometer', 'receipt'], duplicate: false, queued: queuedNow(W)
    };
  };
  VIEWS.checklist = function (W, p) {
    var c = dd(W).checklist;
    if (!c || (p && p.id && p.id !== c.id)) return { id: null, title: null, state: null, steps: [], queued: false };
    return Object.assign(clone(c), { queued: queuedNow(W) });
  };
  VIEWS['face-check'] = function (W) {
    var f = dd(W).face;
    if (!f) return { state: null, moves: [], attemptsLeft: null, queued: false };
    return { state: f.state, moves: f.moves.slice(), attemptsLeft: f.attemptsLeft, queued: queuedNow(W) };
  };
  VIEWS.emergency = function (W) {
    var d = dd(W);
    return { onDuty: !!d.on, last: d.emergency ? clone(d.emergency) : null };
  };

  /* ---------------------------------------------------------------- commands */
  CMDS.duty_start = function (c, W) {
    var d = dd(W);
    if (!paired(W)) fail('not_paired');
    if (!consentOn(W)) fail('consent_needed');
    if (!d.on) {
      d.on = true; d.startedAt = nowIso(W); d.today = null; d.pastCap = false; d.odoPending = 'start';
      if (!d.checklist || d.checklist.state !== 'in_progress') d.checklist = newChecklist(d);
    }
    return out(W, ['duty', 'checklist', 'emergency']);
  };
  CMDS.duty_end = function (c, W) {
    var d = dd(W);
    if (d.on) {
      d.on = false; d.pastCap = false; d.today = { min: 460, km: 62 }; d.odoPending = 'end';
      d.trip = null; d.face = null; d.notices = d.notices.filter(function (n) { return n.kind === 'alert'; });
    }
    return out(W, ['duty', 'emergency', 'trip', 'face-check']);
  };
  CMDS.trip_answer = function (c, W) {
    var d = dd(W), t = d.trip;
    if (!t || (c.id && c.id !== t.id) || t.state !== 'prompt') fail('not_found');
    if (c.answer === 'start') {
      t.state = 'running';
      if (!W.noAutoTrip && !W.tripTimer && typeof setTimeout === 'function') {
        W.tripTimer = setTimeout(function () {         // the stand-in "drives" for a few seconds, then arrives
          W.tripTimer = null;
          var cur = dd(W).trip;
          if (cur && cur.state === 'running') {
            EVENTS.arrive(dd(W), W); sync(W);
            try { if (window.MD && window.MD.rerender) window.MD.rerender(); } catch (e) { /* prototype only */ }
          }
        }, 6000);
      }
    } else if (c.answer === 'not_trip') { d.trip = null; } else { fail('bad_transition'); }
    return out(W, ['trip', 'duty']);
  };
  CMDS.place_add = function (c, W) {
    var t = dd(W).trip;
    if (!t || t.state !== 'arrived') fail('not_found');
    t.placeSaved = 'pending';
    return out(W, ['trip']);
  };
  CMDS.parking_photo = function (c, W) {
    var t = dd(W).trip;
    if (!t || t.state !== 'arrived') fail('not_found');
    if (!c.photoId) fail('photo_missing');
    t.parked = { photo: true };
    return out(W, ['trip']);
  };
  CMDS.errand_step = function (c, W) {
    var e = dd(W).errand;
    if (!e || (c.id && c.id !== e.id)) fail('not_found');
    if ((NEXT[e.state] || []).indexOf(c.to) < 0) fail('bad_transition');
    if (c.to === 'abandoned') { if (!REASONS[c.reason]) fail('bad_reason'); e.reason = c.reason; }
    e.state = c.to; e.steps.push({ state: c.to, at: hhmm(nowIso(W)) });
    return out(W, ['errand', 'duty']);
  };
  CMDS.fuel_record = function (c, W) {
    var d = dd(W), s = c.shots || {}, f = c.figures || {};
    if (!s.pump || !s.odometer || !s.receipt) fail('photo_missing');
    var any = ['litres', 'price', 'amount', 'odometerKm'].some(function (k) { return f[k] != null; });
    var key = JSON.stringify([f.litres, f.price, f.amount, f.odometerKm]);
    if (any && d.fuelLast === key && !c.confirmDuplicate) fail('duplicate');
    d.fuelLast = any ? key : null;
    if (f.odometerKm != null) d.odoLast = f.odometerKm;
    return out(W, ['fuel', 'duty']);
  };
  CMDS.odometer_record = function (c, W) {
    var d = dd(W);
    if (!c.photoId) fail('photo_missing');
    if (c.km != null) d.odoLast = c.km;
    d.odoPending = null;
    return out(W, ['fuel', 'duty']);
  };
  CMDS.checklist_answer = function (c, W) {
    var cl = dd(W).checklist;
    if (!cl || (c.id && c.id !== cl.id) || cl.state !== 'in_progress') fail('not_found');
    var st = cl.steps.filter(function (s) { return s.id === c.stepId; })[0];
    if (!st) fail('not_found');
    st.answer = c.answer; if (c.photoId) st.photoId = c.photoId;
    return out(W, ['checklist', 'duty']);
  };
  CMDS.checklist_finish = function (c, W) {
    var cl = dd(W).checklist;
    if (!cl || (c.id && c.id !== cl.id)) fail('not_found');
    if (cl.state === 'in_progress') cl.state = cl.steps.some(function (s) { return s.answer == null; }) ? 'done_with_gaps' : 'done';
    return out(W, ['checklist', 'duty']);
  };
  CMDS.face_check = function (c, W) {
    var d = dd(W), f = d.face;
    if (!f) fail('not_found');
    if (f.state === 'locked') fail('locked');
    if (f.state !== 'passed') {
      if (f.forceFail) {
        f.forceFail = false; f.attemptsLeft -= 1;
        f.state = f.attemptsLeft <= 0 ? 'locked' : 'tryAgain';
        var n = nextSeq(d); f.moves = [MOVES[n % 4], MOVES[(n + 1) % 4]];
      } else { f.state = 'passed'; }
    }
    return out(W, ['face-check', 'duty']);
  };
  CMDS.emergency = function (c, W) {
    var d = dd(W);
    if (['accident', 'breakdown', 'other'].indexOf(c.kind) < 0) fail('bad_kind');
    if (!d.on) fail('not_on_duty');
    d.emergency = { kind: c.kind, at: hhmm(nowIso(W)), queued: !!W.offline };
    return out(W, ['emergency']);
  };
  /* permission_answer is the join piece's; this fallback only exists when that piece is not loaded */
  if (typeof CMDS.permission_answer !== 'function') {
    CMDS.permission_answer = function (c, W) {
      if (c.which) perms(W)[c.which] = !!c.allowed;
      return out(W, ['duty']);
    };
  }

  /* ---------------------------------------------------------------- prototype-only events */
  function banner(en, ur, page) {       // the phone's banner for the event (shell MD.push), where the shell has one
    try { if (window.MD && typeof window.MD.push === 'function') window.MD.push({ tier: 'record', text: T(en, ur), go: [page, {}] }); } catch (e) { /* prototype only */ }
  }
  function notice(d, n) { d.notices = d.notices.filter(function (x) { return x.kind !== n.kind; }); n.at = nextSeq(d); d.notices.push(n); }
  var EVENTS = {
    errand: function (d, W) { d.errand = newErrand(d, W); banner('New errand · Pharmacy, Gulberg · 11:30', 'نیا کام · میڈیکل اسٹور، گلبرگ · 11:30', 'errand'); },
    checklist: function (d) { d.checklist = newChecklist(d); },
    face: function (d) { d.face = newFace(d); },
    faceFail: function (d) { if (!d.face) d.face = newFace(d); d.face.forceFail = true; },
    trip: function (d, W) { d.trip = newTrip(d, W); banner('Leaving Home · Start a trip?', 'گھر سے روانگی · سفر شروع کریں؟', 'trip'); },
    arrive: function (d, W) {
      if (!d.trip) d.trip = newTrip(d, W);
      d.trip.state = 'arrived'; d.trip.km = 6.4; d.trip.min = 22; d.trip.arrivedPlace = { name: d.trip.to ? d.trip.to.name : T('School', 'سکول'), known: false };
    },
    arriveFar: function (d, W) { EVENTS.arrive(d, W); d.trip.far = true; },
    alert: function (d) {
      banner('Closure near School · Your 17:00 pickup may be late', 'سکول کے قریب راستہ بند · آپ کا 17:00 کا پک اپ لیٹ ہو سکتا ہے', 'duty');
      notice(d, { kind: 'alert', title: T('Closure near School', 'سکول کے قریب راستہ بند'), body: T('Your 17:00 pickup may be late', 'آپ کا 17:00 کا پک اپ لیٹ ہو سکتا ہے'), until: '19:30' });
    },
    finding: function (d) { notice(d, { kind: 'finding', minutes: 15 }); },
    findingEnd: function (d) { d.notices = d.notices.filter(function (n) { return n.kind !== 'finding'; }); },
    noticesClear: function (d) { d.notices = []; },
    locationOff: function (d, W) { perms(W).location = false; },
    locationOn: function (d, W) { perms(W).location = true; },
    pastCap: function (d) { d.pastCap = true; },
    consentOff: function (d, W) { if (!W.setup) W.setup = {}; W.setup.consent = false; },
    consentOn: function (d, W) { if (!W.setup) W.setup = {}; W.setup.consent = true; },
    restDay: function (d) { d.dayOverride = 'rest'; },
    leaveDay: function (d) { d.dayOverride = 'leave'; },
    workDay: function (d) { d.dayOverride = 'work'; },
    vendor: function (d) { d.phone = { stoppedAt: '11:20' }; },
    vendorClear: function (d) { d.phone = null; },
    reset: function (d, W) { W.duty = freshState(); }
  };
  CMDS.dd_event = function (c, W) {
    var f = EVENTS[c.kind];
    if (!f) fail('bad_kind');
    f(dd(W), W);
    sync(W);
    return { effects: ['duty', 'trip', 'errand', 'checklist', 'face-check', 'emergency', 'fuel'], queued: false };   // a prototype aid: never queued
  };
  window.MD_DUTY_PROTO = {
    kinds: Object.keys(EVENTS),
    event: function (kind) {
      var ffi = window.MD_FFI;
      return ffi && ffi.handle ? ffi.handle({ cmd: 'dd_event', kind: kind }) : { ok: false, error: 'no_bridge' };
    }
  };
})();

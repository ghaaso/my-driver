/* =====================================================================
   My Driver driver-UI prototype: stand-in data for the Me tab
   (pages me, goal, progress, rewards, leave, driving, records, details).
   Piece md-x-dui-me. Classic script. Loaded after the shell's data/ffi-stub.js
   and data/stand-in.js (they define MD_STUB_VIEWS and MD_STUB_CMDS; this file
   creates them if it runs first). Pages never read this file: they call
   MD_FFI.query(viewId, params) and MD_FFI.handle(command).

   PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.

   CONVENTIONS (DRIVER-UI sections 2 and 5; owner UI B4.3)
   - t = {en, ur}. Money = integer PKR. Dates = 'YYYY-MM-DD', times = 'YYYY-MM-DDTHH:MM:00+05:00'.
   - Any field may be null = "not known yet": the pages render it neutral (a dash), never 0.
   - Registration: MD_STUB_VIEWS[id] = function (W, params) -> view | null
                   MD_STUB_CMDS[name] = function (command, W) -> [effect view ids]  (K-D2).
     A command that fails throws an Error whose .variant names the cause. It may set
     command._id (the id of what it made; for export it is the file path) and, when it
     only saved the act on the phone because there is no network (W.offline), it sets
     command._queued = true; the shell's handle() turns these into {ok, effects, id, queued}.
   - W is the shell's world. This file keeps its own state in W.me (made on first use, so a
     new snapshot starts fresh) and reads W.stateName (or W.snapshot / W.state / W.name, a
     string) and W.date only when they exist. Snapshots it tells apart:
       fresh, joining, waiting  the driver is still setting up: nothing known yet (neutral)
       ordinaryDay              a goal is offered, no rewards yet
       payday                   goal accepted and running, rewards in every state
   - Nothing here is a score for the driver: the driving view has no score field.

   VIEW SHAPES (K-D1)
   me        {goal:{state:'none'|'offered'|'snoozed'|'accepted', id, title:t, daysTarget, daysScheduled, reward}|null,
              progress:{score, baseline:{value,state:'provisional'|'set'}|null, delta,
                        goalDone, goalTarget, goalState:'running'|'reached'|null}|null,
              rewards:{count, payableSum, payableN, pendingN}|null,
              leave:{open:{days:[date],kind,status,queued}|null, last:{days,kind,status}|null},
              driving:{offCount}|null, records:{todayN}|null,
              details:{licenceState:'valid'|'expiring'|'expired'|null, daysLeft, expiry}|null}
   goal      {goal:<as in me>|null, rules:[t]}
   progress  {score, baseline:{value,state}|null, delta, goal:{title:t, daysDone, daysTarget, daysScheduled, reward,
              state:'running'|'reached'}|null, offered:bool, streak:{days, freezeLeft}|null}
   rewards   {rules:[t], items:[{id, title:t, amount, state:'pending'|'payable'|'paid'|'cancelled', kind:'goal'|'thanks',
              reason?:t, note?:t}]}
   leave     {days:[{date, rest}], kinds:['casual','sick'],
              requests:[{id, days:[date], kind, status:'waiting'|'approved'|'notApproved', queued}]}  newest first
   driving   {week:{from,to}, neutral:bool, metrics:[{key, label:t, value, avg4w, valueText?, avgText?, unit, higherIsWorse,
              off:'within'|'above'|'below'|null}] (9; valueText/avgText are shown instead of value/avg4w when present)}
   records   {date, prev:date|null, next:date|null, range:{from,to},
              events:[{time, kind, title:t, sub, mark:'ok'|'warn'|'urgent'|'info'|'neutral', go?:[pageId, params]}]}
              params {date}
   details   {profile:{state:'notSent'|'waiting'|'accepted'|'declined', licence:{expiry, state, daysLeft}|null},
              payout:{method:'bank'|'raast'|'wallet'|'cash', masked}|null,
              consents:[{id:'location'|'photos'|'payRecords', purpose:t, state:'notGiven'|'on'|'withdrawing'|'off'}],
              phone:{name, since}|null, owner:{hasPhone, hasWhatsapp}}

   COMMANDS (K-D2)
   goal_answer       {id, answer:'accept'|'not_now'}
   leave_request     {days:[date], kind:'casual'|'sick'}
   payout_set        {method:'bank'|'raast'|'wallet'|'cash', account}   (the page asks for the phone PIN first)
   consent_withdraw  {purpose:'location'|'photos'|'payRecords'}         (takes effect at the next duty end)
   export            {format:'json'|'csv'|'summary', from, to}           (command._id = the file path; the page then
                                                                          asks the shell for the act share_file)
   me_simulate       prototype-only {what:'leave', outcome:'approved'|'notApproved'}
                     | {what:'goal', to:'offered'|'accepted'|'reached'|'none'} | {what:'baseline', to:'provisional'|'set'}
                     | {what:'reward', id, to:state} | {what:'dutyEnd'} | {what:'licence', state:'valid'|'expiring'|'expired'}
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function addDays(d, n) {
    var x = new Date(d + 'T00:00:00Z'); x.setUTCDate(x.getUTCDate() + n);
    return x.getUTCFullYear() + '-' + pad(x.getUTCMonth() + 1) + '-' + pad(x.getUTCDate());
  }
  function diffDays(a, b) { return Math.round((new Date(a + 'T00:00:00Z') - new Date(b + 'T00:00:00Z')) / 86400000); }
  function weekday(d) { return new Date(d + 'T00:00:00Z').getUTCDay(); }   // 0 = Sunday
  function at(date, hm) { return date + 'T' + hm + ':00+05:00'; }
  function clone(o) { return JSON.parse(JSON.stringify(o)); }
  function fail(variant, msg) { var e = new Error(msg || variant); e.name = 'FfiError'; e.variant = variant; return e; }
  function find(arr, id) { for (var i = 0; i < arr.length; i++) if (arr[i].id === id) return arr[i]; return null; }

  var FALLBACK_WORLD = {};
  var counter = 4000;
  function nid(p) { counter += 1; return p + '-' + counter; }

  function worldName(W) {
    var cands = [W && W.stateName, W && W.snapshot, W && W.state, W && W.name], i;
    for (i = 0; i < cands.length; i++) if (typeof cands[i] === 'string' && cands[i]) return cands[i];
    return 'ordinaryDay';
  }
  function today(W) {
    var d = W && (W.date || W.today);
    return typeof d === 'string' && /^\d{4}-\d{2}-\d{2}/.test(d) ? d.slice(0, 10) : '2026-12-09';
  }
  function settingUp(name) { return name === 'fresh' || name === 'joining' || name === 'waiting'; }

  /* ---------------------------------------------------------------- the driver's own figures */
  function metrics(neutral) {
    var m = [
      { key: 'distance', label: T('Distance', 'فاصلہ'), value: 312, avg4w: 298, unit: 'km', higherIsWorse: false },
      { key: 'moving', label: T('Moving time', 'چلنے کا وقت'), value: 860, avg4w: 830, valueText: '14 h 20', avgText: '13 h 50', unit: '', higherIsWorse: false },
      { key: 'top', label: T('Top speed', 'زیادہ سے زیادہ رفتار'), value: 84, avg4w: 86, unit: 'km/h', higherIsWorse: true },
      { key: 'over', label: T('Over the limit', 'حد سے اوپر'), value: 3, avg4w: 3, unit: '%', higherIsWorse: true },
      { key: 'episodes', label: T('Speeding episodes', 'تیز رفتاری کے واقعات'), value: 2, avg4w: 3, unit: '', higherIsWorse: true },
      { key: 'braking', label: T('Harsh braking per 100 km', 'سخت بریک فی 100 کلومیٹر'), value: 4.1, avg4w: 2.3, unit: '', higherIsWorse: true },
      { key: 'accel', label: T('Harsh acceleration per 100 km', 'تیز رفتار آغاز فی 100 کلومیٹر'), value: 1.2, avg4w: 1.4, unit: '', higherIsWorse: true },
      { key: 'cornering', label: T('Harsh cornering per 100 km', 'تیز موڑ فی 100 کلومیٹر'), value: 0.8, avg4w: 0.9, unit: '', higherIsWorse: true },
      { key: 'variation', label: T('Speed variation', 'رفتار میں اتار چڑھاؤ'), value: T('Low', 'کم'), avg4w: T('Low', 'کم'), unit: '', higherIsWorse: true }
    ];
    return m.map(function (x) {
      var o = clone(x);
      if (neutral) { o.value = null; o.avg4w = null; delete o.valueText; delete o.avgText; o.off = null; return o; }
      o.off = offOf(x.value, x.avg4w);
      return o;
    });
  }
  /* within 15 % of the driver's own 4-week average counts as within it; words compare by equality */
  function offOf(v, avg) {
    if (v == null || avg == null) return null;
    if (typeof v === 'object' || typeof v === 'string') {
      var a = typeof v === 'object' ? v.en : v, b = typeof avg === 'object' ? avg.en : avg;
      return a === b ? 'within' : 'above';
    }
    if (avg === 0) return v === 0 ? 'within' : 'above';
    var r = (v - avg) / avg;
    return Math.abs(r) <= 0.15 ? 'within' : (r > 0 ? 'above' : 'below');
  }

  /* ---------------------------------------------------------------- the day's records (same as the owner sees) */
  function dayEvents(date, todayDate) {
    var wd = weekday(date);
    if (wd === 0 || date > todayDate) return [];           // rest day or future: nothing recorded
    var ev = [
      { time: at(date, '08:00'), kind: 'duty', title: T('Duty on', 'ڈیوٹی شروع'), sub: 'Home', mark: 'ok' },
      { time: at(date, '08:41'), kind: 'trip', title: T('Home → School', 'گھر → سکول'), sub: '22 min · 6.4 km', mark: 'ok' }
    ];
    if (wd !== 6) {
      ev.push({ time: at(date, '11:30'), kind: 'errand', title: T('Errand: Pharmacy, Gulberg', 'کام: فارمیسی، گلبرگ'), sub: 'Done', mark: 'ok' });
      ev.push({ time: at(date, '13:15'), kind: 'fuel', title: T('Fuel · 28.4 L', 'ایندھن · 28.4 لیٹر'), sub: 'Rs 8,236 · odometer 48,617', mark: 'info' });
      ev.push({ time: at(date, '13:46'), kind: 'checklist', title: T('Checklist: Before trip', 'چیک لسٹ: سفر سے پہلے'), sub: '4 of 4 · photos attached', mark: 'ok' });
    }
    if (date === addDays(todayDate, -7) || date === '2026-12-02') {
      ev.push({ time: at(date, '08:42'), kind: 'late', title: T('Duty on, 27 min after shift', 'ڈیوٹی شفٹ کے 27 منٹ بعد'), sub: 'Signed on the phone', mark: 'warn' });
      ev.push({ time: at(date, '17:00'), kind: 'deduction', title: T('Pay notice: late start − Rs 800', 'تنخواہ کا نوٹس: دیر سے آغاز − Rs 800'), sub: 'Open the notice', mark: 'warn', go: ['pay-notice', { id: 'pn-1' }] });
    }
    if (date === addDays(todayDate, -1)) {
      ev.push({ time: at(date, '16:34'), kind: 'emergency', title: T('Emergency: Breakdown', 'ہنگامی: خرابی'), sub: 'Your owner was told', mark: 'urgent' });
    }
    ev.push({ time: at(date, '17:30'), kind: 'duty', title: T('Duty off · 7 h 40 · 62 km', 'ڈیوٹی ختم · 7 گھنٹے 40 منٹ · 62 کلومیٹر'), sub: '', mark: 'ok' });
    return ev;
  }

  /* ---------------------------------------------------------------- the world of this tab */
  function rewardRules() {
    return [
      T('The rules were fixed before the period began. You can read them any time.', 'اصول مدت شروع ہونے سے پہلے طے ہو گئے تھے۔ آپ کسی وقت بھی پڑھ سکتے ہیں۔'),
      T('A reward is paid in the pay run, after the review window closes.', 'انعام ریویو مدت ختم ہونے کے بعد تنخواہ کی ادائیگی میں ملتا ہے۔'),
      T('If a flag is found in the review window, the reward is cancelled and you see why.', 'ریویو مدت میں نشان ملے تو انعام منسوخ ہوتا ہے اور وجہ آپ کو نظر آتی ہے۔')
    ];
  }
  function make(name, date) {
    var me = {
      name: name, date: date, setup: settingUp(name),
      goal: { id: 'goal-1', state: 'none', title: T('Clean on-time days', 'صاف وقت پر دن'), daysTarget: 24, daysScheduled: 26, reward: 3000 },
      progress: { score: null, baseline: null, delta: null, goalDone: null, goalState: null, streak: null },
      rewards: [],
      leave: [],
      neutralDriving: true,
      profile: { state: 'notSent', licence: null },
      payout: null,
      consents: [
        { id: 'location', purpose: T('Location during duty', 'ڈیوٹی کے دوران لوکیشن'), state: 'notGiven' },
        { id: 'photos', purpose: T('Photos for fuel and expenses', 'ایندھن اور اخراجات کی تصاویر'), state: 'notGiven' },
        { id: 'payRecords', purpose: T('Pay records', 'تنخواہ کے ریکارڈ'), state: 'notGiven' }
      ],
      phone: null,
      owner: { hasPhone: true, hasWhatsapp: true }
    };
    if (me.setup) {
      if (name !== 'fresh') me.profile = { state: name === 'waiting' ? 'waiting' : 'notSent', licence: null };
      return me;
    }
    me.neutralDriving = false;
    me.profile = { state: 'accepted', licence: { expiry: '2029-03-14', state: 'valid' } };
    me.payout = { method: 'bank', masked: '••• 4821' };
    me.phone = { name: 'Samsung Galaxy A14', since: '2026-12-01' };
    me.consents.forEach(function (c) { c.state = 'on'; });
    me.progress = { score: 78, baseline: { value: 74, state: 'provisional' }, delta: 4, goalDone: null, goalState: null, streak: { days: 12, freezeLeft: 1 } };
    if (name === 'payday') {
      me.goal.state = 'accepted';
      me.progress.baseline.state = 'set';
      me.progress.goalDone = 18; me.progress.goalState = 'running'; me.progress.streak.days = 13;
      me.rewards = [
        { id: 'rw-1', title: T('Clean on-time days', 'صاف وقت پر دن'), amount: 3000, state: 'payable', kind: 'goal' },
        { id: 'rw-2', title: T('On-time week', 'وقت پر ہفتہ'), amount: 1000, state: 'pending', kind: 'goal' },
        { id: 'rw-3', title: T('Thank-you · Careful in the rain', 'شکریہ · بارش میں احتیاط'), amount: 1000, state: 'paid', kind: 'thanks' },
        { id: 'rw-5', title: T('Early pickups', 'جلدی پک اپ'), amount: 1500, state: 'paid', kind: 'goal' },
        { id: 'rw-4', title: T('Clean on-time days, last period', 'صاف وقت پر دن، پچھلی مدت'), amount: 2000, state: 'cancelled', kind: 'goal',
          reason: T('A flag was found in the review window.', 'ریویو مدت میں ایک نشان ملا۔') }
      ];
      me.leave = [{ id: 'lv-1', days: [addDays(date, -12), addDays(date, -11)], kind: 'casual', status: 'approved', queued: false }];
    } else {
      me.goal.state = 'offered';
    }
    return me;
  }
  function me(W) {
    W = W || FALLBACK_WORLD;
    if (!W.me) W.me = make(worldName(W), today(W));
    return W.me;
  }

  /* ---------------------------------------------------------------- views */
  function goalView(m) {
    if (m.goal.state === 'none') return null;
    var g = m.goal;
    return { state: g.state, id: g.id, title: g.title, daysTarget: g.daysTarget, daysScheduled: g.daysScheduled, reward: g.reward };
  }
  function progressGoal(m) {
    if (m.goal.state !== 'accepted') return null;
    var p = m.progress;
    return { title: m.goal.title, daysDone: p.goalDone == null ? 0 : p.goalDone, daysTarget: m.goal.daysTarget, daysScheduled: m.goal.daysScheduled, reward: m.goal.reward, state: p.goalState || 'running' };
  }
  function openLeave(m) { for (var i = 0; i < m.leave.length; i++) if (m.leave[i].status === 'waiting') return m.leave[i]; return null; }
  function lastLeave(m) { for (var i = 0; i < m.leave.length; i++) if (m.leave[i].status !== 'waiting') return m.leave[i]; return null; }
  function leaveLite(r) { return r ? { days: r.days.slice(), kind: r.kind, status: r.status, queued: !!r.queued } : null; }
  function licenceInfo(m) {
    var l = m.profile.licence;
    if (!l) return null;
    var left = diffDays(l.expiry, m.date);
    var state = left < 0 ? 'expired' : (left <= 30 ? 'expiring' : 'valid');
    return { expiry: l.expiry, state: state, daysLeft: left };
  }

  VIEWS.me = function (W) {
    var m = me(W);
    var p = m.progress;
    var pay = 0, payN = 0, pendN = 0;
    m.rewards.forEach(function (r) {
      if (r.state === 'payable') { pay += r.amount; payN += 1; }
      if (r.state === 'pending') pendN += 1;
    });
    var off = null;
    if (!m.neutralDriving) off = metrics(false).filter(function (x) { return x.off && x.off !== 'within'; }).length;
    var lic = licenceInfo(m);
    return {
      goal: goalView(m),
      progress: p.score == null && !p.baseline ? null : { score: p.score, baseline: p.baseline ? { value: p.baseline.value, state: p.baseline.state } : null, delta: p.delta, goalDone: p.goalDone, goalTarget: m.goal.state === 'accepted' ? m.goal.daysTarget : null, goalState: p.goalState },
      rewards: { count: m.rewards.length, payableSum: pay, payableN: payN, pendingN: pendN },
      leave: { open: leaveLite(openLeave(m)), last: leaveLite(lastLeave(m)) },
      driving: m.neutralDriving ? null : { offCount: off },
      records: m.setup ? null : { todayN: dayEvents(m.date, m.date).length },
      details: lic ? { licenceState: lic.state, daysLeft: lic.daysLeft, expiry: lic.expiry } : { licenceState: null, daysLeft: null, expiry: null }
    };
  };

  VIEWS.goal = function (W) {
    var m = me(W);
    return { goal: goalView(m), rules: rewardRules() };
  };

  VIEWS.progress = function (W) {
    var m = me(W), p = m.progress;
    return {
      score: p.score, baseline: p.baseline ? { value: p.baseline.value, state: p.baseline.state } : null, delta: p.delta,
      goal: progressGoal(m), offered: m.goal.state === 'offered' || m.goal.state === 'snoozed',
      streak: p.streak ? { days: p.streak.days, freezeLeft: p.streak.freezeLeft } : null
    };
  };

  VIEWS.rewards = function (W) {
    var m = me(W);
    return { rules: rewardRules(), items: clone(m.rewards) };
  };

  VIEWS.leave = function (W) {
    var m = me(W), out = [], i, d;
    for (i = 1; i <= 7; i++) { d = addDays(m.date, i); out.push({ date: d, rest: weekday(d) === 0 }); }
    return { days: out, kinds: ['casual', 'sick'], requests: m.leave.map(function (r) { return { id: r.id, days: r.days.slice(), kind: r.kind, status: r.status, queued: !!r.queued }; }) };
  };

  VIEWS.driving = function (W) {
    var m = me(W);
    return { week: { from: addDays(m.date, -6), to: m.date }, neutral: m.neutralDriving, metrics: metrics(m.neutralDriving) };
  };

  VIEWS.records = function (W, params) {
    var m = me(W), t = m.date;
    var first = addDays(t, -13);
    var d = params && typeof params.date === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(params.date) ? params.date : t;
    if (d > t) d = t;
    if (d < first) d = first;
    return {
      date: d, prev: d > first ? addDays(d, -1) : null, next: d < t ? addDays(d, 1) : null, range: { from: first, to: t },
      events: m.setup ? [] : dayEvents(d, t)
    };
  };

  VIEWS.details = function (W) {
    var m = me(W);
    return {
      profile: { state: m.profile.state, licence: licenceInfo(m) },
      payout: m.payout ? { method: m.payout.method, masked: m.payout.masked } : null,
      consents: m.consents.map(function (c) { return { id: c.id, purpose: c.purpose, state: c.state }; }),
      phone: m.phone ? { name: m.phone.name, since: m.phone.since } : null,
      owner: { hasPhone: m.owner.hasPhone, hasWhatsapp: m.owner.hasWhatsapp }
    };
  };

  /* ---------------------------------------------------------------- commands */
  function ui(fn) { try { if (window.MD && typeof window.MD[fn] === 'function') return window.MD[fn].apply(window.MD, Array.prototype.slice.call(arguments, 1)); } catch (e) { /* prototype only */ } return null; }
  function schedule(fn, ms) { try { if (typeof window.setTimeout === 'function') window.setTimeout(fn, ms); } catch (e) { /* ignore */ } }

  CMDS.goal_answer = function (c, W) {
    var m = me(W), g = m.goal;
    if (g.state === 'none' || c.id !== g.id) throw fail('NotFound', 'goal');
    if (g.state === 'accepted') throw fail('AlreadyAnswered', 'goal');
    if (c.answer === 'accept') {
      g.state = 'accepted'; m.progress.goalDone = 0; m.progress.goalState = 'running';
    } else if (c.answer === 'not_now') {
      g.state = 'snoozed';
    } else throw fail('BadAnswer', 'answer must be accept or not_now');
    if (W && W.offline) c._queued = true;
    return ['me', 'goal', 'progress'];
  };

  CMDS.leave_request = function (c, W) {
    var m = me(W);
    if (!Array.isArray(c.days) || !c.days.length) throw fail('NoDays', 'pick at least one day');
    if (c.kind !== 'casual' && c.kind !== 'sick') throw fail('BadKind', 'kind must be casual or sick');
    if (openLeave(m)) throw fail('AlreadyOpen', 'one leave request at a time');
    var offered = VIEWS.leave(W).days;
    c.days.forEach(function (d) {
      var o = find(offered.map(function (x) { return { id: x.date, rest: x.rest }; }), d);
      if (!o || o.rest) throw fail('BadDay', d);
    });
    var req = { id: nid('lv'), days: c.days.slice().sort(), kind: c.kind, status: 'waiting', queued: !!(W && W.offline) };
    m.leave.unshift(req);
    c._id = req.id;
    if (W && W.offline) c._queued = true;
    else schedule(function () {              // prototype: the owner answers a few seconds later
      if (req.status !== 'waiting') return;
      req.status = 'approved';
      ui('toast', T('Leave approved', 'چھٹی منظور ہو گئی'));
      ui('rerender');
    }, 6000);
    return ['leave', 'me'];
  };

  CMDS.payout_set = function (c, W) {
    var m = me(W);
    if (['bank', 'raast', 'wallet', 'cash'].indexOf(c.method) < 0) throw fail('BadMethod', String(c.method));
    var account = c.account == null ? '' : String(c.account).replace(/\s+/g, '');
    if (c.method === 'cash') { m.payout = { method: 'cash', masked: null }; }
    else {
      if (account.length < 6) throw fail('BadAccount', 'account too short');
      m.payout = { method: c.method, masked: '••• ' + account.slice(-4) };
    }
    if (W && W.offline) c._queued = true;
    return ['details'];
  };

  CMDS.consent_withdraw = function (c, W) {
    var m = me(W), k = find(m.consents, c.purpose);
    if (!k) throw fail('NotFound', 'consent');
    if (k.state === 'on') k.state = 'withdrawing';        // takes effect at the next duty end
    else if (k.state !== 'withdrawing') throw fail('NotGiven', 'consent is not on');
    if (W && W.offline) c._queued = true;
    return ['details', 'me'];
  };

  CMDS.export = function (c, W) {
    var m = me(W), ext = { json: 'json', csv: 'csv', summary: 'txt' }[c.format];
    if (!ext) throw fail('BadFormat', String(c.format));
    var from = c.from || addDays(m.date, -13), to = c.to || m.date;
    c._id = 'exports/my-records-' + from + '-' + to + '.' + ext;
    return ['records'];
  };

  CMDS.me_simulate = function (c, W) {       // prototype-only: moves what the owner or the clock would move
    var m = me(W), eff = ['me', 'goal', 'progress', 'rewards', 'leave', 'details'], r;
    if (c.what === 'leave') {
      r = openLeave(m);
      if (r) { r.status = c.outcome === 'notApproved' ? 'notApproved' : 'approved'; r.queued = false; }
    } else if (c.what === 'goal') {
      var to = c.to;
      m.goal.state = to === 'reached' ? 'accepted' : to;
      if (to === 'accepted' || to === 'reached') { m.progress.goalDone = to === 'reached' ? m.goal.daysTarget : (m.progress.goalDone || 0); m.progress.goalState = to === 'reached' ? 'reached' : 'running'; }
      else { m.progress.goalDone = null; m.progress.goalState = null; }
    } else if (c.what === 'baseline') {
      if (m.progress.baseline) m.progress.baseline.state = c.to === 'set' ? 'set' : 'provisional';
    } else if (c.what === 'reward') {
      r = find(m.rewards, c.id); if (r) r.state = c.to;
    } else if (c.what === 'dutyEnd') {
      m.consents.forEach(function (k) { if (k.state === 'withdrawing') k.state = 'off'; });
    } else if (c.what === 'licence') {
      if (m.profile.licence) {
        if (c.state === 'expiring') m.profile.licence.expiry = addDays(m.date, 20);
        else if (c.state === 'expired') m.profile.licence.expiry = addDays(m.date, -3);
        else m.profile.licence.expiry = '2029-03-14';
        m.profile.licence.state = 'valid';
      }
    } else throw fail('UnknownSimulation', String(c.what));
    return eff;
  };
})();

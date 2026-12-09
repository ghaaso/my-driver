/* =====================================================================
   My Driver driver-UI prototype: window.MD_FFI, the stand-in for the core.
   PROTOTYPE ONLY. Classic script. Loaded BEFORE data/stand-in.js, so everything
   that needs MD_STANDIN is resolved at call time.

   Same shape the owner pages already call, SYNCHRONOUS:
     MD_FFI.query(viewId, params)   -> the view object, or null (unknown view = null, as live)
     MD_FFI.handle(command, args?)  -> the K2 envelope {ok, error?, effects, queued?, id?}
   Views and commands are NOT in this file: the stand-in pieces register them
     MD_STUB_VIEWS[id]  = fn(W, params)       MD_STUB_CMDS[name] = fn(command, W)
   (see the header of data/stand-in.js for the return forms and the world W).

   Contract K-D3 (device acts, new; DRIVER-UI section 5):
     MDNative.act(actJson) -> id; 300 ms later window.MD_actDone(id, resultJson) is called.
     actJson is {act:'photo', kind:'nic_front', guide:'...'} (a string or an object); the
     key naming the act may be act, type, name, cmd, command or action.
     Samples (resultJson, each {ok:true, ...}):
       scan_qr            {ok, text:'mdinv1.<household>.<code>', code}
       photo {kind,guide} {ok, kind, uri:'sample://photo/<kind>', hash, read:{...}|null}
                          read = what the in-app reader finds (video values: nic, licence,
                          expiry, litres, price, amount, odometer) per kind
       face_frames {moves}{ok, moves:[..], frames:n, passed:true}
       ask_permission {which}  {ok, which, granted:true}
       open_maps {lat,lng,label} {ok, opened:true, label}
       call_owner | whatsapp_owner {ok, number}     share_file {path} {ok, shared:path}
       open_vendor_battery {ok, opened:true}        any other act {ok:false, error:'unknown_act'}
     MDNative.act is defined here only when the page has no MDNative.act already.
     MD_FFI.proto.actAnswers[act] = result object | function (actObject) overrides a sample
     (for example {ok:true, which:'location', granted:false} to show a refusal).

   prototype-only: setState(name), stateNames, getState(), world(), log, proto.setOffline(bool).
   ===================================================================== */
(function () {
  'use strict';

  var VIEWS = window.MD_STUB_VIEWS = window.MD_STUB_VIEWS || {};
  var CMDS = window.MD_STUB_CMDS = window.MD_STUB_CMDS || {};

  var W = null;                 // the current world
  var stateName = null;
  var ACT_DELAY_MS = 300;
  var ONLINE_ONLY = { join: true };                       // needs the server: refused while offline
  var LOCAL_ONLY = { permission_answer: true, export: true };   // never queued: nothing to send

  function S() { return window.MD_STANDIN || null; }
  function FfiError(variant, msg) { var e = new Error(msg || variant); e.name = 'FfiError'; e.variant = variant; return e; }
  function need() { if (!W) throw new Error('MD_FFI: call setState(name) first'); return W; }

  /* ----------------------------------------------------------------- query */
  function query(viewId, params) {
    need();
    var fn = VIEWS[viewId];
    if (typeof fn !== 'function') return null;                // unknown view: null, as the live bridge
    try {
      var out = fn(W, params || {});
      return out === undefined ? null : out;
    } catch (e) {
      if (window.console) console.error('MD_FFI.query "' + viewId + '" failed:', e);
      return null;
    }
  }

  /* ----------------------------------------------------------------- handle */
  function handle(command, args) {
    need();
    var c = typeof command === 'string' ? Object.assign({ cmd: command }, args || {}) : command || {};
    var name = c.cmd || c.type || c.name || c.command;
    var fn = CMDS[name];
    if (typeof fn !== 'function') return { ok: false, error: 'unknown_command:' + name, effects: [] };
    if (W.offline && ONLINE_ONLY[name]) return { ok: false, error: 'offline', effects: [] };
    var r;
    try {
      r = fn(c, W);
    } catch (e) {
      return { ok: false, error: (e && (e.variant || e.message)) || 'error', effects: [] };
    }
    var list = Array.isArray(r) ? r : (r && Array.isArray(r.effects) ? r.effects : []);
    var seen = {}, effects = [];
    list.forEach(function (e) { if (!seen[e]) { seen[e] = 1; effects.push(e); } });
    var obj = r && !Array.isArray(r) ? r : null;
    var env = { ok: !(obj && obj.ok === false) };
    if (obj && obj.error != null) env.error = obj.error;
    env.effects = effects;
    if (obj && obj.id != null) env.id = obj.id;
    var optOut = obj && obj.queued === false;
    if (env.ok && W.offline && !LOCAL_ONLY[name] && !optOut) { env.queued = true; W.queued = (W.queued || 0) + 1; }
    api.log.push({ cmd: name, ok: env.ok, queued: !!env.queued });
    return env;
  }

  function ingest() { return { ok: true, ingested: 0 }; }

  /* ----------------------------------------------------------------- prototype-only */
  function setState(name) {
    var st = S();
    if (!st) throw new Error('MD_FFI.setState: data/stand-in.js is not loaded');
    if (st.names.indexOf(name) < 0) throw new Error('MD_FFI.setState: unknown state "' + name + '"');
    W = st.make(name); stateName = name;
    return { ok: true, state: name };
  }

  function setOffline(on) {
    need();
    var r = handle({ cmd: 'set_offline', offline: !!on });
    try { if (window.MD && typeof window.MD.rerender === 'function') window.MD.rerender(); } catch (e) { /* ignore */ }
    return r;
  }

  /* ----------------------------------------------------------------- K-D3: device acts */
  var actCount = 0;
  var actAnswers = {};

  function sampleFor(a) {
    var st = S() || {}, sm = st.sample || {};
    var name = a.act || a.type || a.name || a.cmd || a.command || a.action;
    var o = actAnswers[name];
    if (o) return typeof o === 'function' ? o(a) : o;
    switch (name) {
      case 'scan_qr':
        return { ok: true, text: sm.qr || 'mdinv1.5f3a9c21.47192058', code: sm.code || '47192058' };
      case 'photo': {
        var kind = a.kind || 'photo';
        var reads = sm.photoReads || {};
        return { ok: true, kind: kind, uri: 'sample://photo/' + kind, hash: 'sha256:' + kind + '5a3c', read: reads[kind] != null ? reads[kind] : null };
      }
      case 'face_frames': {
        var moves = Array.isArray(a.moves) ? a.moves : [];
        return { ok: true, moves: moves, frames: Math.max(3, moves.length), passed: true };
      }
      case 'ask_permission':
        return { ok: true, which: a.which || null, granted: true };
      case 'open_maps':
        return { ok: true, opened: true, label: a.label || null };
      case 'call_owner':
      case 'whatsapp_owner': {
        var w = W && W.owner ? W.owner : {};
        var number = name === 'call_owner' ? (w.phone || null) : (w.whatsapp || null);
        api.calls.push({ act: name, number: number });
        return { ok: true, number: number };
      }
      case 'share_file':
        return { ok: true, shared: a.path || null };
      case 'open_vendor_battery':
        return { ok: true, opened: true };
      default:
        return { ok: false, error: 'unknown_act' };
    }
  }

  function act(actJson) {
    var a = null;
    try { a = typeof actJson === 'string' ? JSON.parse(actJson) : actJson; } catch (e) { a = null; }
    if (!a || typeof a !== 'object') a = {};
    actCount += 1;
    var id = 'act-' + actCount;
    var result = sampleFor(a);
    setTimeout(function () {
      if (typeof window.MD_actDone === 'function') window.MD_actDone(id, JSON.stringify(result));
      else if (window.console) console.warn('MD_actDone is not defined; act ' + id + ' dropped');
    }, ACT_DELAY_MS);
    return id;
  }

  if (typeof window.MDNative === 'undefined') window.MDNative = {};
  if (typeof window.MDNative.act !== 'function') window.MDNative.act = act;

  var api = window.MD_FFI = {
    FfiError: FfiError,
    query: query, handle: handle, ingest: ingest,
    setState: setState, stateNames: ['fresh', 'joining', 'waiting', 'ordinaryDay', 'payday'],
    getState: function () { return stateName; },
    world: function () { return need(); },
    now: function () { return need().now; },
    calls: [],
    log: [],
    proto: { setOffline: setOffline, actAnswers: actAnswers, act: act }
  };
})();

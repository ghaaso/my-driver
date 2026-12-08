/* =====================================================================
   My Driver owner-UI: window.MD_FFI, the LIVE bridge (replaces data/ffi-stub.js).
   Classic script. Same shape the pages already call, SYNCHRONOUS like the stub:
     MD_FFI.query(viewId, params)  -> the view object, or null
     MD_FFI.handle(command)        -> {ok, error?, effects, id?}
     MD_FFI.live === true          (the shell hides the state switcher on this)

   Two transports, chosen at call time (contract K9, then K1/K2):
     1. the phone app: window.MDNative (the Android shell's JavaScript interface)
        MDNative.query(viewId, paramsJson) -> string, MDNative.handle(commandJson) -> string,
        each string being the K1 or K2 answer as JSON text;
     2. the test vehicle: synchronous same-origin XHR,
        POST /api/query  {"view":"<id>","params":{...}}   (K1)
        POST /api/handle <the command object, unchanged>  (K2)

   K1: a view object in the shape of MD_STANDIN.views[<id>], or {"notBuilt":true}
       (the page sees null and shows its empty state); 404 unknown_view is null too.
   K2: {ok, error?, effects, id?}; the command goes out exactly as the page built it.
   ===================================================================== */
(function () {
  'use strict';

  function native() {
    var n = window.MDNative;
    return n && typeof n.query === 'function' && typeof n.handle === 'function' ? n : null;
  }

  /* One synchronous XHR POST. Returns {status, text}; throws on a network failure. */
  function post(path, bodyText) {
    var x = new window.XMLHttpRequest();
    x.open('POST', path, false);
    x.setRequestHeader('Content-Type', 'application/json');
    x.send(bodyText);
    return { status: x.status, text: x.responseText };
  }

  function parse(text) {
    if (typeof text !== 'string' || text === '') return null;
    try { return JSON.parse(text); } catch (e) { return null; }
  }

  function isObject(v) { return !!v && typeof v === 'object' && !Array.isArray(v); }

  function failure(why) { return { ok: false, error: why, effects: [] }; }

  function query(viewId, params) {
    try {
      var p = params || {};
      var answer;
      var n = native();
      if (n) {
        answer = parse(n.query(String(viewId), JSON.stringify(p)));
      } else {
        var r = post('/api/query', JSON.stringify({ view: String(viewId), params: p }));
        if (r.status < 200 || r.status >= 300) return null;      // 404 unknown_view and any error: empty state
        answer = parse(r.text);
      }
      if (!isObject(answer) || answer.notBuilt === true || answer.error === 'unknown_view') return null;
      return answer;
    } catch (e) { return null; }
  }

  function handle(command, args) {
    var c = typeof command === 'string' ? Object.assign({ cmd: command }, args || {}) : command || {};
    try {
      var answer;
      var n = native();
      if (n) {
        answer = parse(n.handle(JSON.stringify(c)));
      } else {
        var r = post('/api/handle', JSON.stringify(c));
        answer = parse(r.text);
        if (!isObject(answer) || typeof answer.ok !== 'boolean') return failure('http_' + r.status);
      }
      if (!isObject(answer) || typeof answer.ok !== 'boolean') return failure('bad_answer');
      if (!Array.isArray(answer.effects)) answer.effects = [];
      return answer;
    } catch (e) { return failure('bridge_error'); }
  }

  window.MD_FFI = {
    live: true,
    query: query,
    handle: handle,
    ingest: function () { return { ok: true, ingested: 0 }; },
    calls: []
  };
})();

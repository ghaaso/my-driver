/* Player: runs the scene list in js/scenes.js on a fixed clock. No audio, no network.
   Everything that moves is driven by one time value (t, in scene-list seconds), so pause, speed, jump and the
   recording are exact. To change the film edit scenes.js, not this file.

   Cue verbs (all optional in one cue object, applied in this order):
     clock:[day,time]            centre clock and both status bars
     cap:'text'                  caption under the stage ('' hides it)
     beam:'d>o'|'o>d'            a dot travels between the phones (kind:'person' = by hand; label:'in person')
     p:'d'|'o'  plus:
       show:'screen', props:{}, fx:'fwd'|'back'|'fade'   draw a screen (same screen again = fade, new screen = slide in)
       tap:'key'                 ripple + press on [data-k=key]
       add:{key:'class'} remove:{key:'class'} set:{key:'html'} style:{key:'css text'}
       push:{tone,title,text}    banner on that phone (tone: info | ok | warn | urgent)
       count:{key,from,to,dur,fmt:'mmss'}   number that counts over time
       path:{from,dur}           moves the map dot along the route (from = scene second it started)   */
(function () {
  'use strict';
  var SC = window.SC;
  var $ = function (s, r) { return (r || document).querySelector(s); };
  var stage = $('#stage');
  var scenes = SC.scenes;
  var TAIL = 3;                       // seconds held after the last scene
  var starts = [], total = 0;
  scenes.forEach(function (s) {
    starts.push(total); total += s.dur;
    /* optional s.pace (<1 = faster): the cues were written for a longer scene; their times are squeezed by this factor */
    var pc = s.pace || 1;
    if (pc !== 1) {
      s.cues.forEach(function (c) {
        c.at *= pc;
        if (c.count) c.count = { key: c.count.key, from: c.count.from, to: c.count.to, fmt: c.count.fmt, dur: c.count.dur * pc };
        if (c.path) c.path = { from: c.path.from * pc, dur: c.path.dur * pc };
      });
      if (s.quiet) s.quiet = [s.quiet[0] * pc, s.quiet[1] * pc];
      if (s.captionAt) s.captionAt *= pc;
    }
    s.cues = s.cues.map(function (c, i) { c._i = i; return c; });
    s.cues.sort(function (a, b) { return a.at - b.at || a._i - b._i; });
    s.cues.unshift({ at: 0, cap: '' });
    if (s.caption) s.cues.push({ at: s.captionAt || 0.5, cap: s.caption });
    s.cues.sort(function (a, b) { return a.at - b.at; });
  });
  total += TAIL;

  var phones = {
    d: { el: $('#phone-d'), name: null, sig: null },
    o: { el: $('#phone-o'), name: null, sig: null }
  };
  var t = 0, playing = true, speed = 1, si = 0, ci = 0, tweens = [], beams = [], instant = false, scale = 1, last = 0;

  /* ------------------------------------------------------------ helpers */
  function abs(si_, at) { return starts[si_] + at; }
  function tween(t0, dur, fn, end) { tweens.push({ t0: t0, dur: dur, fn: fn, end: end }); }
  function later(at, fn) { tween(at, 0, null, fn); }
  function cur(ph) {
    var l = ph.el.querySelectorAll('.sc-screen:not(.out)');
    return l.length ? l[l.length - 1] : null;
  }
  function q(ph, key) { var sel = '[data-k="' + key + '"]', s = cur(ph); return (s && s.querySelector(sel)) || ph.el.querySelector(sel); }
  function warn(m) { if (window.console) console.warn('[showcase] ' + m); }
  function fmt(kind, v) {
    if (kind === 'mmss') { v = Math.max(0, Math.round(v)); return Math.floor(v / 60) + ':' + ('0' + (v % 60)).slice(-2); }
    return String(Math.round(v));
  }

  /* ------------------------------------------------------------ verbs */
  function setClock(c) {
    SC.clock.day = c[0]; SC.clock.time = c[1];
    $('#clk-day').textContent = c[0]; $('#clk-time').textContent = c[1];
    Array.prototype.forEach.call(document.querySelectorAll('.sc-clk'), function (e) { e.textContent = c[1]; });
  }
  function show(ph, name, props, fx) {
    var fn = SC.screens[name];
    if (!fn) { warn('unknown screen ' + name); return; }
    var sig = name + JSON.stringify(props || {});
    if (sig === ph.sig) return;
    var same = ph.name === name;
    fx = fx || (same ? 'fade' : 'fwd');
    if (instant || !ph.name) fx = 'cut';
    var old = ph.el.querySelectorAll('.sc-screen');
    var n = document.createElement('div');
    n.className = 'sc-screen' + (fx === 'cut' ? '' : ' in-' + fx);
    n.innerHTML = fn(props || {});
    ph.el.insertBefore(n, ph.el.querySelector('.sc-push, .sc-ripple, .sc-toast'));
    Array.prototype.forEach.call(old, function (o) {
      if (fx === 'cut') { o.remove(); return; }
      o.classList.remove('in-fwd', 'in-back', 'in-fade'); o.classList.add('out');
      later(t + 0.4 * speed, function () { o.remove(); });
    });
    ph.name = name; ph.sig = sig;
  }
  function tap(ph, key, at) {
    if (instant) return;
    var el = q(ph, key);
    if (!el) { warn('tap: no [data-k=' + key + '] on ' + ph.name); return; }
    var pr = ph.el.getBoundingClientRect(), er = el.getBoundingClientRect(), k = pr.width / 360;
    var r = document.createElement('div');
    r.className = 'sc-ripple';
    r.style.left = ((er.left + er.width / 2 - pr.left) / k) + 'px';
    r.style.top = ((er.top + er.height / 2 - pr.top) / k) + 'px';
    ph.el.appendChild(r);
    el.classList.add('is-pressed');
    later(at + 0.28 * speed, function () { el.classList.remove('is-pressed'); });
    later(at + 0.7 * speed, function () { r.remove(); });
  }
  function ops(ph, map, fn) {
    Object.keys(map).forEach(function (key) {
      var el = q(ph, key);
      if (!el) { warn('no [data-k=' + key + '] on ' + ph.name); return; }
      fn(el, map[key]);
    });
  }
  function push(ph, o, at) {
    var life = 3.6;
    if (instant && at + life < t) return;
    var el = document.createElement('div');
    el.className = 'sc-push ' + (o.tone || 'info');
    el.setAttribute('data-k', 'push');
    el.innerHTML = SC.ic('bell', 22) + '<div><b>' + o.title + '</b><small>' + o.text + '</small></div>';
    ph.el.appendChild(el);
    later(at + life, function () { el.classList.add('out'); });
    later(at + life + 0.4, function () { el.remove(); });
  }
  function beam(dir, kind, label, at) {
    if (instant) return;
    var mid = $('#mid'), w = mid.clientWidth - 24;
    var b = document.createElement('div');
    b.className = 'sc-beam' + (kind === 'person' ? ' sc-beam--person' : '');
    mid.appendChild(b); beams.push(b);
    var lab = $('#beamlabel');
    if (label) { lab.textContent = label; }
    var from = dir === 'd>o' ? 12 : 12 + w, to = dir === 'd>o' ? 12 + w : 12, dur = kind === 'person' ? 1.6 : 0.95;
    var target = phones[dir === 'd>o' ? 'o' : 'd'];
    tween(at, dur, function (p) {
      var e = p < .5 ? 2 * p * p : 1 - Math.pow(-2 * p + 2, 2) / 2;
      b.style.left = (from + (to - from) * e) + 'px';
      b.style.opacity = p < .1 ? p * 10 : p > .85 ? (1 - p) / .15 : 1;
      if (label) lab.style.opacity = p < .1 ? p * 10 : p > .85 ? (1 - p) / .15 : 1;
    }, function () {
      b.remove(); if (label) lab.style.opacity = 0;
      var cls = kind === 'person' ? 'ping-warn' : 'ping';
      target.el.classList.add(cls);
      later(t + 0.7 * speed, function () { target.el.classList.remove(cls); });
    });
  }
  function counter(ph, o, at) {
    tween(at, o.dur, function (p) {
      var el = q(ph, o.key); if (el) el.textContent = fmt(o.fmt, o.from + (o.to - o.from) * p);
    });
  }
  function pathMove(ph, o, at0) {
    var t0 = o.from !== undefined ? abs(si, o.from) : at0;
    tween(t0, o.dur, function (p) {
      var s = cur(ph); if (!s) return;
      var route = s.querySelector('[data-route]'), done = s.querySelector('[data-routedone]'), dot = s.querySelector('[data-dot]');
      if (!route || !dot) return;
      var L = route.getTotalLength(), pt = route.getPointAtLength(L * p);
      dot.setAttribute('transform', 'translate(' + pt.x + ' ' + pt.y + ')');
      if (done) { done.setAttribute('stroke-dasharray', L); done.setAttribute('stroke-dashoffset', L * (1 - p)); }
    });
  }

  function fire(c) {
    var at = abs(si, c.at);
    if (c.clock) setClock(c.clock);
    if (c.cap !== undefined) {
      var cap = $('#caption');
      if (c.cap === '') cap.classList.remove('on'); else { cap.textContent = c.cap; cap.classList.add('on'); }
    }
    if (c.beam) beam(c.beam, c.kind, c.label, at);
    if (!c.p) return;
    var ph = phones[c.p];
    if (c.show) show(ph, c.show, c.props, c.fx);
    if (c.tap) tap(ph, c.tap, at);
    if (c.add) ops(ph, c.add, function (el, v) { el.classList.add.apply(el.classList, v.split(' ')); });
    if (c.remove) ops(ph, c.remove, function (el, v) { el.classList.remove.apply(el.classList, v.split(' ')); });
    if (c.set) ops(ph, c.set, function (el, v) { el.innerHTML = v; });
    if (c.style) ops(ph, c.style, function (el, v) { el.style.cssText = v; });
    if (c.push) push(ph, c.push, at);
    if (c.count) counter(ph, c.count, at);
    if (c.path) pathMove(ph, c.path, at);
  }

  /* ------------------------------------------------------------ clock loop */
  function enterScene() {
    var s = scenes[si];
    $('#chip-n').textContent = (si + 1 < 10 ? '0' : '') + (si + 1) + ' / ' + (scenes.length < 10 ? '0' : '') + scenes.length;
    $('#chip-t').textContent = s.title;
    $('#sel-scene').value = si;
  }
  function advance() {
    for (;;) {
      var cues = scenes[si].cues, rel = t - starts[si];
      while (ci < cues.length && cues[ci].at <= rel) fire(cues[ci++]);
      if (si < scenes.length - 1 && t >= starts[si + 1]) { si++; ci = 0; enterScene(); continue; }
      break;
    }
  }
  function runTweens() {
    for (var i = 0; i < tweens.length; i++) {
      var w = tweens[i];
      if (t < w.t0) continue;
      var p = w.dur > 0 ? Math.min(1, (t - w.t0) / w.dur) : 1;
      if (w.fn) w.fn(p);
      if (p >= 1) { tweens.splice(i, 1); i--; if (w.end) w.end(); }
    }
  }
  function clearAll() {
    ['d', 'o'].forEach(function (k) {
      var ph = phones[k]; ph.el.innerHTML = ''; ph.name = null; ph.sig = null; ph.el.classList.remove('ping', 'ping-warn');
    });
    beams.forEach(function (b) { b.remove(); }); beams = [];
    Array.prototype.forEach.call(document.querySelectorAll('.sc-beam'), function (b) { b.remove(); });
    tweens = [];
    $('#caption').classList.remove('on');
    $('#beamlabel').style.opacity = 0;
  }
  function seek(target) {
    target = Math.max(0, Math.min(total, target));
    clearAll();
    si = 0; for (var i = 0; i < scenes.length; i++) if (target >= starts[i]) si = i;
    ci = 0; t = target; enterScene();
    instant = true; advance(); runTweens(); instant = false;
  }
  function jump(i) { i = Math.max(0, Math.min(scenes.length - 1, i)); seek(starts[i]); }
  function restart() { seek(0); setPlaying(true); }
  function setPlaying(v) { playing = v; stage.classList.toggle('is-paused', !v); ui(); }
  function setSpeed(v) { speed = v; stage.style.setProperty('--k', String(1 / v)); $('#sel-speed').value = String(v); }

  function frame(now) {
    var dt = Math.min(0.1, (now - last) / 1000); last = now;
    if (playing) {
      t = Math.min(total, t + dt * speed);
      if (t >= total) setPlaying(false);
    }
    advance(); runTweens(); ui();
    requestAnimationFrame(frame);
  }

  /* ------------------------------------------------------------ controls */
  function mmss(v) { v = Math.floor(v); return Math.floor(v / 60) + ':' + ('0' + (v % 60)).slice(-2); }
  function ui() {
    $('#btn-play').textContent = playing ? 'Pause' : (t >= total ? 'Replay' : 'Play');
    $('#fill').style.width = (t / total * 100) + '%';
    $('#time').textContent = mmss(t) + ' / ' + mmss(total - TAIL);
  }
  function fit() {
    scale = Math.min(window.innerWidth / 1920, window.innerHeight / 1080);
    stage.style.transform = 'translate(-50%,-50%) scale(' + scale + ')';
  }
  function hideControls(v) { document.body.classList.toggle('nocontrols', v === undefined ? !document.body.classList.contains('nocontrols') : v); }

  function buildUi() {
    var sel = $('#sel-scene'), bar = $('#bar');
    scenes.forEach(function (s, i) {
      var o = document.createElement('option'); o.value = i; o.textContent = (i + 1) + '. ' + s.title; sel.appendChild(o);
      var tk = document.createElement('div'); tk.className = 'tick'; tk.style.left = (starts[i] / total * 100) + '%'; tk.title = s.title; bar.appendChild(tk);
    });
    sel.addEventListener('change', function () { jump(+sel.value); });
    $('#sel-speed').addEventListener('change', function (e) { setSpeed(+e.target.value); });
    $('#btn-play').addEventListener('click', function () { if (t >= total) restart(); else setPlaying(!playing); });
    $('#btn-restart').addEventListener('click', restart);
    $('#btn-prev').addEventListener('click', function () { jump(t - starts[si] > 2 ? si : si - 1); });
    $('#btn-next').addEventListener('click', function () { jump(si + 1); });
    $('#btn-hide').addEventListener('click', function () { hideControls(true); });
    $('#btn-fs').addEventListener('click', function () { if (document.fullscreenElement) document.exitFullscreen(); else document.documentElement.requestFullscreen(); });
    bar.addEventListener('click', function (e) { var r = bar.getBoundingClientRect(); seek((e.clientX - r.left) / r.width * total); });
    document.addEventListener('keydown', function (e) {
      if (e.target && /select|input/i.test(e.target.tagName) && e.key.length > 1) return;
      var k = e.key;
      if (k === ' ' || k === 'k') { e.preventDefault(); if (t >= total) restart(); else setPlaying(!playing); }
      else if (k === 'r' || k === 'R') restart();
      else if (k === 'ArrowRight') jump(si + 1);
      else if (k === 'ArrowLeft') jump(t - starts[si] > 2 ? si : si - 1);
      else if (k === 'h' || k === 'H') hideControls();
      else if (k === 'f' || k === 'F') $('#btn-fs').click();
      else if (k === 'ArrowUp' || k === 'ArrowDown') {
        var o = Array.prototype.map.call($('#sel-speed').options, function (x) { return +x.value; }), i = o.indexOf(speed);
        i = Math.max(0, Math.min(o.length - 1, i + (k === 'ArrowUp' ? 1 : -1))); setSpeed(o[i]);
      }
    });
    window.addEventListener('resize', fit);
  }

  buildUi(); fit(); setSpeed(1);
  var h = (location.hash || '').replace(/^#/, '').split('&'), opt = {};
  h.forEach(function (x) { var p = x.split('='); opt[p[0]] = p[1] === undefined ? true : p[1]; });
  if (opt.clean) hideControls(true);
  if (opt.static) stage.classList.add('static');
  if (opt.speed) setSpeed(+opt.speed);
  if (opt.scene) jump(+opt.scene - 1); else seek(opt.t ? +opt.t : 0);
  if (opt.t) seek(+opt.t);
  setPlaying(!opt.paused);
  last = performance.now(); requestAnimationFrame(frame);

  /* dev aid: #selftest steps through the whole film without waiting and reports missing screens or tap targets in the page title */
  function selftest() {
    var bad = []; var w = console.warn; console.warn = function (m) { bad.push(m); };
    clearAll(); si = 0; ci = 0; t = 0; enterScene();
    for (t = 0; t <= total; t += 0.1) { advance(); runTweens(); }
    console.warn = w; document.title = 'SELFTEST ' + (bad.length ? 'WARN ' + bad.length + ': ' + bad.slice(0, 6).join(' | ') : 'OK') + ' scenes=' + scenes.length + ' total=' + total;
  }
  if (opt.selftest) { setPlaying(false); selftest(); }
  SC.player = { seek: seek, jump: jump, restart: restart, pause: function () { setPlaying(false); }, play: function () { setPlaying(true); }, total: total, starts: starts, now: function () { return t; } };
})();

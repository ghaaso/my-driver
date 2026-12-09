/* My Driver owner UI prototype: Household piece (P45-household).
 * Registers: household, hh-driver, hh-places, hh-car, hh-rules, edit-place, edit-shift,
 * edit-checklist, edit-vehicle, edit-rule, delegates, export, recovery, end-employment,
 * spot-check, vehicle.
 * Classic script, globals only. Reads MD (shell) and MD_FFI (data). Urdu text is a draft.
 * Commands go through MD_FFI.handle({type, cmd, command, ...fields}); commands the contract
 * does not list (save_checklist, set_delegate_access, ...) are "soft": a refusal is ignored
 * and the change is kept in this file's local store, so the prototype stays clickable.
 */
(function () {
  'use strict';

  /* ---------- small helpers ---------- */
  var MONTHS = {
    en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    ur: ['جنوری', 'فروری', 'مارچ', 'اپریل', 'مئی', 'جون', 'جولائی', 'اگست', 'ستمبر', 'اکتوبر', 'نومبر', 'دسمبر']
  };
  var DAYS = [
    { en: 'Mon', ur: 'پیر' }, { en: 'Tue', ur: 'منگل' }, { en: 'Wed', ur: 'بدھ' },
    { en: 'Thu', ur: 'جمعرات' }, { en: 'Fri', ur: 'جمعہ' }, { en: 'Sat', ur: 'ہفتہ' }, { en: 'Sun', ur: 'اتوار' }
  ];

  function lang() { return (window.MD && window.MD.lang) || 'en'; }
  function t(d) {
    if (d == null) { return ''; }
    if (typeof d === 'string' || typeof d === 'number') { return String(d); }
    if (window.MD && typeof window.MD.t === 'function') { return window.MD.t(d) || ''; }
    return d[lang()] || d.en || '';
  }
  function x(en, ur) { return t({ en: en, ur: ur || en }); }

  function add(el, c) {
    if (c == null || c === false) { return; }
    if (Array.isArray(c)) { c.forEach(function (y) { add(el, y); }); }
    else if (c.nodeType) { el.appendChild(c); }
    else { el.appendChild(document.createTextNode(String(c))); }
  }
  function h(tag, props) {
    var el = document.createElement(tag);
    props = props || {};
    Object.keys(props).forEach(function (k) {
      var v = props[k];
      if (v == null || v === false) { return; }
      if (k === 'class') { el.className = v; }
      else if (k === 'text') { el.textContent = v; }
      else if (k.slice(0, 2) === 'on' && typeof v === 'function') { el.addEventListener(k.slice(2), v); }
      else if (k === 'value') { el.value = v; }
      else if (k === 'checked') { el.checked = !!v; }
      else { el.setAttribute(k, v === true ? '' : v); }
    });
    for (var i = 2; i < arguments.length; i++) { add(el, arguments[i]); }
    return el;
  }

  function live(build) {
    var box = h('div', { class: 'household-live' });
    function draw() { box.textContent = ''; box.appendChild(build(draw)); }
    draw();
    return box;
  }

  function FFI() { return window.MD_FFI || null; }
  function Q(id, params) {
    try { var f = FFI(); if (f && f.query) { return f.query(id, params || {}) || null; } } catch (e) { /* neutral */ }
    return null;
  }
  function cmd(name, args, soft) {
    var c = { type: name, cmd: name, command: name };
    Object.keys(args || {}).forEach(function (k) { c[k] = args[k]; });
    var out;
    try {
      var f = FFI();
      out = f && f.handle ? f.handle(c) : { ok: true };
    } catch (e) { out = { ok: !!soft, error: String(e && e.message || e) }; }
    return Promise.resolve(out).then(function (r) {
      if (soft) { return { ok: true }; }
      return r || { ok: true };
    }, function (e) { return soft ? { ok: true } : { ok: false, error: String(e) }; });
  }
  function toast(s) { if (window.MD && MD.toast) { MD.toast(s); } }
  function go(id, p) { if (window.MD && MD.go) { MD.go(id, p || {}); } }
  function back() { if (window.MD && MD.back) { MD.back(); } }
  function finish(params) {
    if (params && params.setup && window.MD && MD.tab) { MD.tab('home'); } else { back(); }
  }
  function confirmSheet(o) {
    if (window.MD && MD.confirm) { return MD.confirm(o); }
    return Promise.resolve(true);
  }
  function arr(a) { return Array.isArray(a) ? a : []; }
  function clone(o) { return JSON.parse(JSON.stringify(o == null ? null : o)); }
  function money(n) {
    if (n == null || isNaN(n)) { return '—'; }
    return 'Rs ' + String(Math.round(n)).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }
  function fmtDate(iso) {
    if (!iso) { return '—'; }
    var d = new Date(iso);
    if (isNaN(d.getTime())) { return String(iso); }
    return d.getDate() + ' ' + MONTHS[lang() === 'ur' ? 'ur' : 'en'][d.getMonth()];
  }
  function fmtDateTime(iso) {
    if (!iso) { return '—'; }
    var d = new Date(iso);
    if (isNaN(d.getTime())) { return String(iso); }
    var m = d.getMinutes();
    return fmtDate(iso) + ', ' + d.getHours() + ':' + (m < 10 ? '0' : '') + m;
  }
  function dateInputValue(v) {
    if (!v) { return ''; }
    var s = String(v);
    return /^\d{4}-\d{2}-\d{2}/.test(s) ? s.slice(0, 10) : '';
  }
  function timeValue(v, dflt) { return /^\d{1,2}:\d{2}/.test(String(v || '')) ? String(v).slice(0, 5).replace(/^(\d):/, '0$1:') : dflt; }
  function today() { var d = new Date(); return d.getFullYear() + '-' + ('0' + (d.getMonth() + 1)).slice(-2) + '-' + ('0' + d.getDate()).slice(-2); }
  function pretty(key) { return String(key == null ? '' : key).replace(/[_-]+/g, ' ').replace(/([a-z])([A-Z])/g, '$1 $2').replace(/^./, function (c) { return c.toUpperCase(); }); }
  function newId(p) { return p + '-' + Math.random().toString(36).slice(2, 7); }

  /* local store: things the contract has no command for yet */
  var local = { delegates: null, checklists: {}, service: {}, decisions: [] };

  /* ---------- styles ---------- */
  var CSS = [
    '.household-page{display:flex;flex-direction:column;gap:var(--sp-4);padding:var(--sp-4);padding-bottom:var(--sp-6);color:var(--c-text);font-family:var(--font-ui);font-size:var(--fs-m);line-height:var(--lh-body)}',
    '.household-live{display:contents}',
    '.household-thing{background:var(--c-surface);border:1px solid var(--c-border);border-radius:var(--radius-l);box-shadow:var(--shadow-1);padding:var(--sp-4);display:flex;flex-direction:column;gap:var(--sp-3);animation:household-in var(--dur-base) var(--ease-out) both}',
    '.household-thing.household-flat{background:transparent;border-style:dashed;box-shadow:none}',
    '.household-h{display:flex;align-items:center;justify-content:space-between;gap:var(--sp-2)}',
    '.household-h h2{margin:0;font-size:var(--fs-l);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.household-h .household-aside{font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.household-lead{margin:0;font-size:var(--fs-m);color:var(--c-text-muted)}',
    '.household-small{font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.household-row{display:flex;align-items:center;gap:var(--sp-3);min-height:var(--tap-min);padding:var(--sp-2) var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-m);background:var(--c-surface);color:var(--c-text);font:inherit;text-align:start;width:100%;cursor:default;box-sizing:border-box}',
    'button.household-row{cursor:pointer;transition:background var(--dur-fast) var(--ease-out),transform var(--dur-fast) var(--ease-out)}',
    'button.household-row:hover{background:var(--c-surface-2)}',
    'button.household-row:active{transform:scale(.985)}',
    '.household-row:focus-visible,.household-btn:focus-visible,.household-chip:focus-visible,.household-seg button:focus-visible,.household-day:focus-visible,.household-sw:focus-visible,.household-step button:focus-visible,.household-in:focus-visible{outline:2px solid var(--c-focus);outline-offset:2px}',
    '.household-ico{flex:none;width:var(--sp-6);height:var(--sp-6);display:flex;align-items:center;justify-content:center;font-size:var(--fs-l);border-radius:var(--radius-m);background:var(--c-surface-2)}',
    '.household-grow{flex:1;min-width:0;display:flex;flex-direction:column}',
    '.household-title{font-weight:var(--fw-strong);overflow-wrap:anywhere}',
    '.household-sub{font-size:var(--fs-s);color:var(--c-text-muted);overflow-wrap:anywhere}',
    '.household-go{flex:none;color:var(--c-text-muted);font-size:var(--fs-l)}',
    '[dir=rtl] .household-go{transform:scaleX(-1)}',
    '.household-mark{flex:none;display:inline-flex;align-items:center;gap:var(--sp-1);padding:0 var(--sp-2);min-height:var(--sp-5);border-radius:var(--radius-s);font-size:var(--fs-xs);font-weight:var(--fw-strong);border:1px solid var(--c-border);background:var(--c-surface-2);color:var(--c-text)}',
    '.household-mark::before{content:"";width:var(--sp-2);height:var(--sp-2);border-radius:var(--radius-l);background:var(--c-neutral)}',
    '.household-mark.household-ok::before{background:var(--c-ok)}',
    '.household-mark.household-warn::before{background:var(--c-warn)}',
    '.household-mark.household-urgent::before{background:var(--c-urgent)}',
    '.household-mark.household-info::before{background:var(--c-info)}',
    '.household-btn{display:inline-flex;align-items:center;justify-content:center;gap:var(--sp-2);min-height:var(--tap-min);padding:0 var(--sp-4);border-radius:var(--radius-m);border:1px solid var(--c-primary);background:var(--c-primary);color:var(--c-on-primary);font:inherit;font-weight:var(--fw-strong);cursor:pointer;transition:transform var(--dur-fast) var(--ease-out),opacity var(--dur-fast)}',
    '.household-btn:active{transform:scale(.97)}',
    '.household-btn.household-2{background:var(--c-surface);color:var(--c-text);border-color:var(--c-border)}',
    '.household-btn.household-danger{background:var(--c-surface);color:var(--c-urgent);border-color:var(--c-urgent)}',
    '.household-btn.household-wide{width:100%}',
    '.household-btn[disabled]{opacity:.5;cursor:default}',
    '.household-btns{display:flex;gap:var(--sp-2);flex-wrap:wrap}',
    '.household-btns .household-btn{flex:1}',
    '.household-field{display:flex;flex-direction:column;gap:var(--sp-1)}',
    '.household-field>label,.household-lbl{font-size:var(--fs-s);font-weight:var(--fw-strong);color:var(--c-text-muted)}',
    '.household-in{box-sizing:border-box;width:100%;min-height:var(--tap-min);padding:0 var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-m);background:var(--c-bg);color:var(--c-text);font:inherit}',
    '.household-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.household-chip{min-height:var(--tap-min);padding:0 var(--sp-3);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font:inherit;cursor:pointer;transition:background var(--dur-fast),transform var(--dur-fast) var(--ease-out)}',
    '.household-chip:active{transform:scale(.96)}',
    '.household-chip[aria-pressed=true]{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary)}',
    '.household-seg{display:flex;border:1px solid var(--c-border);border-radius:var(--radius-m);overflow:hidden}',
    '.household-seg button{flex:1;min-height:var(--tap-min);border:0;background:var(--c-surface);color:var(--c-text);font:inherit;font-size:var(--fs-s);cursor:pointer;padding:0 var(--sp-1);transition:background var(--dur-fast)}',
    '.household-seg button+button{border-inline-start:1px solid var(--c-border)}',
    '.household-seg button[aria-pressed=true]{background:var(--c-primary);color:var(--c-on-primary);font-weight:var(--fw-strong)}',
    '.household-sw{display:flex;align-items:center;gap:var(--sp-3);min-height:var(--tap-min);width:100%;background:none;border:0;padding:0;font:inherit;color:var(--c-text);text-align:start;cursor:pointer}',
    '.household-sw .household-grow{flex:1}',
    '.household-knob{flex:none;position:relative;width:calc(var(--sp-6) + var(--sp-2));height:var(--sp-5);border-radius:var(--radius-l);background:var(--c-border);transition:background var(--dur-base) var(--ease-out)}',
    '.household-knob::after{content:"";position:absolute;top:2px;inset-inline-start:2px;width:calc(var(--sp-5) - 4px);height:calc(var(--sp-5) - 4px);border-radius:var(--radius-l);background:var(--c-surface);box-shadow:var(--shadow-1);transition:inset-inline-start var(--dur-base) var(--ease-out)}',
    '.household-sw[aria-checked=true] .household-knob{background:var(--c-ok)}',
    '.household-sw[aria-checked=true] .household-knob::after{inset-inline-start:calc(100% - var(--sp-5) + 2px)}',
    '.household-step{display:flex;align-items:center;gap:var(--sp-2)}',
    '.household-step button{flex:none;width:var(--tap-min);height:var(--tap-min);border-radius:var(--radius-m);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font:inherit;font-size:var(--fs-l);cursor:pointer}',
    '.household-step button:active{background:var(--c-surface-2)}',
    '.household-step output{flex:1;text-align:center;font-size:var(--fs-num);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.household-step small{font-size:var(--fs-s);color:var(--c-text-muted);font-weight:var(--fw-regular)}',
    '.household-week{display:grid;grid-template-columns:repeat(7,1fr);gap:var(--sp-1)}',
    '.household-day{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--sp-1);min-height:var(--tap-min);padding:var(--sp-2) 0;border-radius:var(--radius-m);border:1px solid var(--c-border);background:var(--c-primary);color:var(--c-on-primary);font:inherit;font-size:var(--fs-xs);font-weight:var(--fw-strong);cursor:default}',
    'button.household-day{cursor:pointer;transition:transform var(--dur-fast) var(--ease-out)}',
    'button.household-day:active{transform:scale(.92)}',
    '.household-day.household-rest{background:var(--c-surface-2);color:var(--c-text-muted);font-weight:var(--fw-regular)}',
    '.household-day span{font-size:var(--fs-s)}',
    '.household-map{position:relative;border-radius:var(--radius-m);overflow:hidden;border:1px solid var(--c-border);background:var(--c-surface-2);cursor:crosshair}',
    '.household-map svg{display:block;width:100%;height:auto}',
    '.household-cam{position:relative;border-radius:var(--radius-l);overflow:hidden;background:var(--c-text);color:var(--c-bg);min-height:calc(var(--sp-6) * 6);display:flex;align-items:center;justify-content:center;flex-direction:column;gap:var(--sp-3);text-align:center;padding:var(--sp-4)}',
    '.household-dial{font-size:var(--fs-xl);font-weight:var(--fw-strong);letter-spacing:.12em;border:2px solid var(--c-bg);border-radius:var(--radius-m);padding:var(--sp-2) var(--sp-4);font-variant-numeric:tabular-nums}',
    '.household-flash{position:absolute;inset:0;background:var(--c-bg);opacity:0;pointer-events:none}',
    '.household-flash.household-on{animation:household-flash var(--dur-slow) var(--ease-out)}',
    '.household-bar{position:sticky;bottom:0;padding:var(--sp-3) var(--sp-4);background:var(--c-bg);border-top:1px solid var(--c-border);display:flex;gap:var(--sp-2)}',
    '.household-bar .household-btn{flex:1}',
    '.household-note{display:flex;gap:var(--sp-2);padding:var(--sp-3);border-radius:var(--radius-m);background:var(--c-surface-2);border-inline-start:4px solid var(--c-info);font-size:var(--fs-s)}',
    '.household-note.household-warn{border-inline-start-color:var(--c-warn)}',
    '.household-note.household-urgent{border-inline-start-color:var(--c-urgent)}',
    '.household-note.household-ok{border-inline-start-color:var(--c-ok)}',
    '.household-hero{display:flex;align-items:center;gap:var(--sp-3)}',
    '.household-avatar{flex:none;width:calc(var(--sp-6) + var(--sp-3));height:calc(var(--sp-6) + var(--sp-3));border-radius:var(--radius-l);background:var(--c-primary);color:var(--c-on-primary);display:flex;align-items:center;justify-content:center;font-size:var(--fs-xl);font-weight:var(--fw-strong)}',
    '.household-tiers{display:flex;flex-direction:column;gap:var(--sp-2)}',
    '.household-kv{display:flex;justify-content:space-between;gap:var(--sp-3);font-size:var(--fs-s)}',
    '.household-kv b{font-weight:var(--fw-strong);font-size:var(--fs-m)}',
    '.household-bars{display:flex;align-items:flex-end;gap:var(--sp-1);height:calc(var(--sp-6) * 2)}',
    '.household-bars i{flex:1;background:var(--c-info);border-radius:var(--radius-s) var(--radius-s) 0 0;min-height:var(--sp-1);transition:height var(--dur-slow) var(--ease-out)}',
    '.household-pop{animation:household-pop var(--dur-slow) var(--ease-out) both}',
    '.household-spin{width:var(--sp-5);height:var(--sp-5);border-radius:var(--radius-l);border:3px solid var(--c-border);border-top-color:var(--c-primary);animation:household-rot 900ms linear infinite}',
    '@keyframes household-in{from{opacity:0;transform:translateY(var(--sp-2))}to{opacity:1;transform:none}}',
    '@keyframes household-pop{0%{transform:scale(.8);opacity:0}60%{transform:scale(1.08);opacity:1}100%{transform:scale(1)}}',
    '@keyframes household-flash{0%{opacity:.9}100%{opacity:0}}',
    '@keyframes household-rot{to{transform:rotate(360deg)}}',
    '@media (prefers-reduced-motion:reduce){.household-thing,.household-pop,.household-flash.household-on,.household-spin{animation:none}.household-knob,.household-knob::after,.household-bars i,button.household-row,.household-btn{transition:none}}'
  ].join('\n');

  function injectStyle() {
    if (document.querySelector('style[data-piece="household"]')) { return; }
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'household');
    s.textContent = CSS;
    (document.head || document.documentElement).appendChild(s);
  }

  /* ---------- building blocks ---------- */
  function page(kids) { injectStyle(); return h('div', { class: 'household-page' }, kids); }
  function thing(title, aside, kids, flat) {
    var head = title ? h('div', { class: 'household-h' }, h('h2', { text: title }), aside ? h('span', { class: 'household-aside' }, aside) : null) : null;
    return h('section', { class: 'household-thing' + (flat ? ' household-flat' : '') }, head, kids);
  }
  function mark(tone, label) { return h('span', { class: 'household-mark household-' + (tone || 'neutral') }, label); }
  function row(o) {
    var inner = [
      o.icon ? h('span', { class: 'household-ico', 'aria-hidden': 'true' }, o.icon) : null,
      h('span', { class: 'household-grow' },
        h('span', { class: 'household-title' }, o.title),
        o.sub ? h('span', { class: 'household-sub' }, o.sub) : null),
      o.mark || null,
      o.onTap ? h('span', { class: 'household-go', 'aria-hidden': 'true' }, '›') : null
    ];
    if (o.onTap) { return h('button', { class: 'household-row', type: 'button', onclick: o.onTap }, inner); }
    return h('div', { class: 'household-row' }, inner);
  }
  function btn(label, onTap, kind, extra) {
    return h('button', { class: 'household-btn' + (kind ? ' household-' + kind : '') + (extra ? ' ' + extra : ''), type: 'button', onclick: onTap }, label);
  }
  function note(tone, kids) { return h('div', { class: 'household-note household-' + (tone || 'info'), role: 'note' }, kids); }
  function field(label, input) { return h('div', { class: 'household-field' }, label ? h('label', { text: label }) : null, input); }
  function textIn(value, onChange, ph, type) {
    return h('input', { class: 'household-in', type: type || 'text', value: value == null ? '' : value, placeholder: ph || '', oninput: function (e) { onChange(e.target.value); } });
  }
  function chips(opts, value, onChange, multi) {
    return h('div', { class: 'household-chips', role: multi ? 'group' : 'radiogroup' }, opts.map(function (o) {
      var on = multi ? arr(value).indexOf(o.v) >= 0 : value === o.v;
      return h('button', { class: 'household-chip', type: 'button', 'aria-pressed': on ? 'true' : 'false', onclick: function () { onChange(o.v); } }, o.label);
    }));
  }
  function seg(opts, value, onChange) {
    return h('div', { class: 'household-seg', role: 'radiogroup' }, opts.map(function (o) {
      return h('button', { type: 'button', role: 'radio', 'aria-pressed': value === o.v ? 'true' : 'false', onclick: function () { onChange(o.v); } }, o.label);
    }));
  }
  function sw(label, sub, value, onChange) {
    return h('button', { class: 'household-sw', type: 'button', role: 'switch', 'aria-checked': value ? 'true' : 'false', onclick: function () { onChange(!value); } },
      h('span', { class: 'household-grow' }, h('span', { class: 'household-title' }, label), sub ? h('span', { class: 'household-sub' }, sub) : null),
      h('span', { class: 'household-knob', 'aria-hidden': 'true' }));
  }
  function stepper(value, min, max, step, unit, onChange, fmt) {
    var v = value == null ? min : value;
    var out = h('output', null, fmt ? fmt(v) : String(v), unit ? h('small', null, ' ' + unit) : null);
    function set(n) {
      n = Math.max(min, Math.min(max, n));
      v = n;
      out.textContent = '';
      out.appendChild(document.createTextNode(fmt ? fmt(v) : String(v)));
      if (unit) { out.appendChild(h('small', null, ' ' + unit)); }
      onChange(v);
    }
    return h('div', { class: 'household-step' },
      h('button', { type: 'button', 'aria-label': x('Less', 'کم'), onclick: function () { set(v - step); } }, '−'),
      out,
      h('button', { type: 'button', 'aria-label': x('More', 'زیادہ'), onclick: function () { set(v + step); } }, '+'));
  }
  function saveBar(label, onTap, secondary) {
    return h('div', { class: 'household-bar' }, secondary || null, btn(label, onTap));
  }
  function withBar(content, bar) {
    var wrap = h('div', null, content, bar);
    return wrap;
  }
  function loadingNeutral() {
    return page(thing(x('Loading…', 'لوڈ ہو رہا ہے…'), null, h('p', { class: 'household-lead', text: x('Nothing is shown as a guess while this loads.', 'لوڈ ہونے تک کوئی اندازہ نہیں دکھایا جاتا۔') })));
  }
  function guard(fn) {
    return function (params, ctx) {
      try { injectStyle(); return fn(params || {}, ctx || {}); }
      catch (e) {
        if (window.console) { console.error('[household]', e); }
        return page(thing(x('This page could not open', 'یہ صفحہ نہیں کھل سکا'), null, h('p', { class: 'household-lead', text: x('Go back and try again.', 'واپس جا کر دوبارہ کوشش کریں۔') })));
      }
    };
  }
  function reg(id, title, render) {
    if (window.MD && MD.registerPage) { MD.registerPage(id, { tab: 'household', title: title, render: guard(render) }); }
  }

  /* shared domain labels */
  var KINDS = [
    { v: 'home', icon: '🏠', en: 'Home', ur: 'گھر' },
    { v: 'parking', icon: '🅿️', en: 'Parking', ur: 'پارکنگ' },
    { v: 'office', icon: '🏢', en: 'Office', ur: 'دفتر' },
    { v: 'school', icon: '🎓', en: 'School', ur: 'سکول' },
    { v: 'frequent', icon: '⭐', en: 'Often visited', ur: 'اکثر جانا' }
  ];
  function kindOf(v) { return KINDS.filter(function (k) { return k.v === v; })[0] || { v: v, icon: '📍', en: pretty(v), ur: pretty(v) }; }
  function licenceMark(s) {
    if (s === 'valid') { return mark('ok', x('Valid', 'درست')); }
    if (s === 'expiring') { return mark('warn', x('Expiring soon', 'جلد ختم')); }
    if (s === 'expired') { return mark('urgent', x('Expired', 'ختم')); }
    return mark('neutral', x('Not known yet', 'ابھی معلوم نہیں'));
  }
  var PAUSE = [
    { v: 'shiftStart', en: 'Start of shift', ur: 'شفٹ کا آغاز' },
    { v: 'beforeTrip', en: 'Before a trip', ur: 'سفر سے پہلے' },
    { v: 'atFuel', en: 'At the fuel station', ur: 'پیٹرول پمپ پر' },
    { v: 'afterTrip', en: 'Parked and locked', ur: 'گاڑی کھڑی اور بند' },
    { v: 'shiftEnd', en: 'End of shift', ur: 'شفٹ کا اختتام' }
  ];
  function pauseOf(v) { return PAUSE.filter(function (p) { return p.v === v; })[0] || { v: v, en: pretty(v), ur: pretty(v) }; }
  var SCHEDULES = [
    { v: 'everyShift', en: 'Every shift', ur: 'ہر شفٹ' },
    { v: 'weekdays', en: 'Weekdays', ur: 'ہفتے کے دن' },
    { v: 'weekly', en: 'Once a week', ur: 'ہفتے میں ایک بار' }
  ];
  var STEP_TYPES = [
    { v: 'yesno', en: 'Yes / no', ur: 'ہاں / نہیں' },
    { v: 'photo', en: 'Photo', ur: 'تصویر' },
    { v: 'number', en: 'Number', ur: 'عدد' },
    { v: 'note', en: 'Note', ur: 'نوٹ' }
  ];
  var STARTERS = [
    {
      id: 'condition', en: 'Vehicle condition', ur: 'گاڑی کی حالت', pause: 'shiftStart',
      steps: [
        { label: { en: 'Photo of the vehicle: all four sides (condition)', ur: 'گاڑی کی تصویر: چاروں اطراف (حالت)' }, type: 'photo', required: true },
        { label: { en: 'Any new dent or scratch?', ur: 'کوئی نیا نشان یا خراش؟' }, type: 'yesno', required: true },
        { label: { en: 'Odometer reading', ur: 'اوڈو میٹر ریڈنگ' }, type: 'number', required: true },
        { label: { en: 'Tyres and lights fine?', ur: 'ٹائر اور لائٹس ٹھیک ہیں؟' }, type: 'yesno', required: false }
      ]
    },
    {
      id: 'parked', en: 'Parked and locked', ur: 'گاڑی کھڑی اور بند', pause: 'afterTrip',
      steps: [
        { label: { en: 'Doors locked and windows up?', ur: 'دروازے بند اور شیشے اوپر؟' }, type: 'yesno', required: true },
        { label: { en: 'Photo of the parked vehicle', ur: 'کھڑی گاڑی کی تصویر' }, type: 'photo', required: false }
      ]
    },
    {
      id: 'fuel', en: 'Fuel stop', ur: 'پیٹرول پمپ', pause: 'atFuel',
      steps: [
        { label: { en: 'Photo of the pump display', ur: 'پمپ ڈسپلے کی تصویر' }, type: 'photo', required: true },
        { label: { en: 'Odometer reading', ur: 'اوڈو میٹر ریڈنگ' }, type: 'number', required: true },
        { label: { en: 'Tank filled to full?', ur: 'ٹینک فل بھرا؟' }, type: 'yesno', required: true }
      ]
    }
  ];

  /* =====================================================================
   * household (the tab root): Driver · Places and hours · Car and fuel · Rules and account
   * ===================================================================== */
  reg('household', { en: 'Household', ur: 'گھرانہ' }, function () {
    var v = Q('household') || {};
    var d = v.driver || {};
    var hasDriver = d && d.name;
    var vehicles = v.vehicles, places = v.places, shifts = v.shifts;
    var el = page([
      thing(null, null, row({
        icon: '🧑‍✈️',
        title: hasDriver ? d.name : x('No driver yet', 'ابھی ڈرائیور نہیں'),
        sub: hasDriver ? x('Profile, phones, face check', 'پروفائل، فون، چہرے کی جانچ') : x('Invite one from Home', 'ہوم سے دعوت دیں'),
        mark: hasDriver ? licenceMark(d.licence) : null,
        onTap: hasDriver ? function () { go('hh-driver'); } : function () { if (window.MD && MD.tab) { MD.tab('home'); } }
      })),
      thing(null, null, row({
        icon: '📍', title: x('Places and hours', 'مقامات اور اوقات'),
        sub: places == null ? x('Not known yet', 'ابھی معلوم نہیں') : (places + ' ' + x('places', 'مقامات') + (shifts != null ? ' · ' + shifts + ' ' + x('shift', 'شفٹ') : '')),
        onTap: function () { go('hh-places'); }
      })),
      thing(null, null, row({
        icon: '🚗', title: x('Car and fuel', 'گاڑی اور ایندھن'),
        sub: vehicles == null ? x('Not known yet', 'ابھی معلوم نہیں') : (vehicles + ' ' + x(vehicles === 1 ? 'car' : 'cars', 'گاڑیاں')),
        onTap: function () { go('hh-car'); }
      })),
      thing(null, null, row({
        icon: '⚙️', title: x('Rules and account', 'اصول اور اکاؤنٹ'),
        sub: x('Pay, alerts, delegates, export, recovery', 'تنخواہ، الرٹس، نمائندے، برآمد، بحالی'),
        onTap: function () { go('hh-rules'); }
      })),
      h('div', { class: 'household-btns' }, btn(x('All setup steps', 'سیٹ اپ کے تمام مراحل'), function () { go('setup-all'); }, '2'))
    ]);
    return el;
  });

  /* =====================================================================
   * hh-driver: Profile and licence mark · Phones and consent · Face settings · End employment
   * ===================================================================== */
  reg('hh-driver', { en: 'Driver', ur: 'ڈرائیور' }, function () {
    var v = Q('hh-driver');
    if (!v) { return loadingNeutral(); }
    var lic = v.licence || {};
    var name = v.name || '—';
    var faceModes = { off: x('Off', 'بند'), selfie: x('Selfie', 'سیلفی'), match: x('Selfie matched', 'سیلفی ملان') };
    var face = v.face || {};
    return page([
      thing(x('Profile', 'پروفائل'), null, [
        h('div', { class: 'household-hero' },
          h('div', { class: 'household-avatar', 'aria-hidden': 'true' }, name.charAt(0)),
          h('div', { class: 'household-grow' },
            h('span', { class: 'household-title', text: name }),
            h('span', { class: 'household-sub' }, x('Licence', 'لائسنس') + ' ' + (lic.number || '—') + ' · ' + x('expires', 'ختم') + ' ' + fmtDate(lic.expiry)))),
        h('div', null, licenceMark(lic.state)),
        h('div', { class: 'household-btns' },
          btn(x('Call', 'کال'), function () { toast(x('Calling ', 'کال ہو رہی ہے ') + name + '…'); }, '2'),
          v.whatsapp ? btn('WhatsApp', function () { toast('WhatsApp → ' + name); }, '2') : null)
      ]),
      thing(x('Phones and consent', 'فون اور رضامندی'), null, [
        h('div', { class: 'household-tiers' }, arr(v.phones).map(function (p, i) {
          return row({
            icon: '📱', title: x('Phone', 'فون') + ' ' + (i + 1),
            sub: p.lastSyncMin == null ? x('Last sync not known', 'آخری سنک معلوم نہیں') : x('Last sync ', 'آخری سنک ') + p.lastSyncMin + ' ' + x('min ago', 'منٹ پہلے'),
            mark: p.approved ? mark('ok', x('Approved', 'منظور')) : mark('warn', x('Waiting', 'انتظار'))
          });
        })),
        arr(v.phones).length ? null : h('p', { class: 'household-lead', text: x('No phone has joined yet.', 'ابھی کوئی فون شامل نہیں ہوا۔') }),
        h('div', { class: 'household-tiers' }, arr(v.consent).map(function (c) {
          return row({ title: t(c.purpose), mark: c.given ? mark('ok', x('Given', 'دی گئی')) : mark('neutral', x('Withdrawn', 'واپس')) });
        }))
      ]),
      thing(x('Face check', 'چہرے کی جانچ'), null, row({
        icon: '🙂', title: faceModes[face.mode] || x('Not set', 'مقرر نہیں'),
        sub: face.perShift != null ? (face.perShift + ' ' + x('per shift', 'فی شفٹ')) : null,
        onTap: function () { go('edit-rule', { group: 'face' }); }
      })),
      thing(null, null, btn(x('End employment…', 'ملازمت ختم کریں…'), function () { go('end-employment'); }, 'danger', 'household-wide'), true)
    ]);
  });

  /* =====================================================================
   * hh-places: Places by kind · Shifts week strip · Checklists
   * ===================================================================== */
  reg('hh-places', { en: 'Places and hours', ur: 'مقامات اور اوقات' }, function () {
    var v = Q('hh-places');
    if (!v) { return loadingNeutral(); }
    var shift = v.shift || {};
    var days = arr(shift.days);
    var checks = arr(v.checklists).concat(arr(local.checklists._added));
    var places = arr(v.places);
    var groups = KINDS.map(function (k) {
      var items = places.filter(function (p) { return p.kind === k.v; });
      if (!items.length) { return null; }
      return h('div', { class: 'household-tiers' },
        h('span', { class: 'household-lbl', text: k.icon + ' ' + t(k) }),
        items.map(function (p) {
          return row({
            title: p.name, sub: (p.radiusM != null ? p.radiusM + ' m' : x('radius not set', 'رداس مقرر نہیں')),
            mark: p.fuelStation ? mark('info', '⛽ ' + x('Fuel', 'ایندھن')) : null,
            onTap: function () { go('edit-place', { id: p.id }); }
          });
        }));
    });
    return page([
      thing(x('Places', 'مقامات'), null, [
        places.length ? groups : h('p', { class: 'household-lead', text: x('No places yet. Add home first.', 'ابھی کوئی مقام نہیں۔ پہلے گھر شامل کریں۔') }),
        btn('+ ' + x('Add a place', 'مقام شامل کریں'), function () { go('edit-place', {}); }, '2', 'household-wide')
      ]),
      thing(x('Shifts', 'شفٹیں'), shift.start && shift.end ? (timeValue(shift.start, '') + '–' + timeValue(shift.end, '')) : null, [
        weekStrip(days, null),
        h('p', { class: 'household-small' }, [
          shift.graceMin != null ? (x('Grace ', 'رعایت ') + shift.graceMin + ' ' + x('min', 'منٹ')) : x('Grace not set', 'رعایت مقرر نہیں'),
          shift.capH != null ? ' · ' + x('cap ', 'حد ') + shift.capH + ' ' + x('h', 'گھنٹے') : '',
          shift.overnight ? ' · ' + x('overnight', 'رات بھر') : '',
          shift.split ? ' · ' + x('split', 'تقسیم') : ''
        ].join('')),
        btn(x('Edit shift', 'شفٹ بدلیں'), function () { go('edit-shift', { id: 'shift' }); }, '2', 'household-wide')
      ]),
      thing(x('Checklists', 'چیک لسٹیں'), null, [
        arr(checks).length ? h('div', { class: 'household-tiers' }, checks.map(function (c) {
          return row({
            icon: '✅', title: t(c.title), sub: t(pauseOf(c.pausePoint)) + (c.steps != null ? ' · ' + (Array.isArray(c.steps) ? c.steps.length : c.steps) + ' ' + x('steps', 'مراحل') : ''),
            onTap: function () { go('edit-checklist', { id: c.id }); }
          });
        })) : h('p', { class: 'household-lead', text: x('No checklist yet.', 'ابھی کوئی چیک لسٹ نہیں۔') }),
        btn('+ ' + x('New checklist', 'نئی چیک لسٹ'), function () { go('edit-checklist', {}); }, '2', 'household-wide')
      ])
    ]);
  });

  function weekStrip(days, onToggle) {
    var d7 = [];
    for (var i = 0; i < 7; i++) { d7.push(days[i] === 'work' ? 'work' : (days[i] === 'rest' ? 'rest' : (i < 6 ? 'work' : 'rest'))); }
    return h('div', { class: 'household-week', role: onToggle ? 'group' : 'img', 'aria-label': x('Week', 'ہفتہ') }, d7.map(function (s, i) {
      var cls = 'household-day' + (s === 'rest' ? ' household-rest' : '');
      var inner = [h('span', null, t(DAYS[i])), h('span', { 'aria-hidden': 'true' }, s === 'rest' ? '☾' : '●')];
      if (onToggle) {
        return h('button', { class: cls, type: 'button', 'aria-pressed': s === 'work' ? 'true' : 'false', 'aria-label': t(DAYS[i]) + ': ' + (s === 'work' ? x('work', 'کام') : x('rest', 'آرام')), onclick: function () { onToggle(i); } }, inner);
      }
      return h('div', { class: cls }, inner);
    }));
  }

  /* =====================================================================
   * hh-car: Vehicles · Fuel price · Driving settings · Spot check
   * ===================================================================== */
  reg('hh-car', { en: 'Car and fuel', ur: 'گاڑی اور ایندھن' }, function () {
    var v = Q('hh-car');
    if (!v) { return loadingNeutral(); }
    var vs = arr(v.vehicles), prices = arr(v.fuelPrices), dr = v.driving || {};
    return page([
      thing(x('Vehicles', 'گاڑیاں'), null, [
        vs.length ? h('div', { class: 'household-tiers' }, vs.map(function (c) {
          return h('div', { class: 'household-tiers' },
            row({
              icon: '🚗', title: c.name || '—',
              sub: [c.plate, c.fuelType ? pretty(c.fuelType) : null, c.kmPerL != null ? c.kmPerL + ' km/L' : null].filter(Boolean).join(' · '),
              mark: c.driver ? mark('ok', x('Assigned', 'مقرر')) : mark('neutral', x('Not assigned', 'مقرر نہیں')),
              onTap: function () { go('vehicle', { id: c.id }); }
            }),
            h('div', { class: 'household-btns' }, btn(x('Edit profile', 'پروفائل بدلیں'), function () { go('edit-vehicle', { id: c.id }); }, '2')));
        })) : h('p', { class: 'household-lead', text: x('No car yet.', 'ابھی کوئی گاڑی نہیں۔') }),
        btn('+ ' + x('Add a car', 'گاڑی شامل کریں'), function () { go('edit-vehicle', {}); }, '2', 'household-wide')
      ]),
      thing(x('Fuel price', 'ایندھن کی قیمت'), null,
        prices.length ? h('div', { class: 'household-tiers' }, prices.map(function (p) {
          return row({ icon: '⛽', title: pretty(p.type), sub: x('from ', 'از ') + fmtDate(p.from), mark: mark('info', money(p.rs) + '/L'), onTap: function () { go('edit-rule', { group: 'fuel' }); } });
        })) : row({ icon: '⛽', title: x('Set the fuel price', 'ایندھن کی قیمت مقرر کریں'), onTap: function () { go('edit-rule', { group: 'fuel' }); } })),
      thing(x('Driving settings', 'ڈرائیونگ کی ترتیب'), null, row({
        icon: '🚦', title: x('Speed limits', 'رفتار کی حدیں'),
        sub: dr.maxKmh != null ? (x('max ', 'زیادہ سے زیادہ ') + dr.maxKmh + ' km/h · ' + x('tolerance ', 'رعایت ') + (dr.toleranceKmh != null ? dr.toleranceKmh : '—')) : x('Not set', 'مقرر نہیں'),
        onTap: function () { go('edit-rule', { group: 'driving' }); }
      })),
      thing(x('Odometer spot check', 'اوڈو میٹر کی جانچ'), null, btn('📷 ' + x('Check the odometer now', 'ابھی اوڈو میٹر دیکھیں'), function () { go('spot-check'); }, null, 'household-wide'))
    ]);
  });

  /* =====================================================================
   * vehicle (B5.1): Profile · Fuel log with odometer · Baseline · Service history
   * ===================================================================== */
  reg('vehicle', { en: 'Vehicle', ur: 'گاڑی' }, function (params) {
    var id = params.id;
    var v = Q('vehicle', { id: id });
    var car = arr((Q('hh-car') || {}).vehicles).filter(function (c) { return c.id === id; })[0] || {};
    if (!v) { v = { id: id, name: car.name, plate: car.plate, baselineKmPerL: car.kmPerL, baseline: 'provisional', fills: [], odometer: [], service: [] }; }
    var fills = arr(v.fills).slice().sort(function (a, b) { return String(a.date) < String(b.date) ? -1 : 1; });
    var perFill = fills.map(function (f, i) {
      var prev = fills[i - 1];
      return f.full && prev && f.odoKm != null && prev.odoKm != null && f.litres ? Math.round(((f.odoKm - prev.odoKm) / f.litres) * 10) / 10 : null;
    });
    var maxKpl = Math.max.apply(null, perFill.filter(function (n) { return n != null; }).concat([1]));
    var svc = arr(v.service).concat(arr(local.service[id]));
    var odoLabels = { shiftStart: x('Shift start', 'شفٹ آغاز'), shiftEnd: x('Shift end', 'شفٹ اختتام'), fuel: x('At fuel stop', 'پمپ پر'), spotCheck: x('Spot check', 'جانچ') };
    var prov = v.baseline !== 'established';

    return page(live(function (redraw) {
      var open = redraw.open;
      return h('div', { class: 'household-live' },
        thing(x('Profile', 'پروفائل'), null, [
          h('div', { class: 'household-hero' },
            h('div', { class: 'household-ico', 'aria-hidden': 'true' }, '🚗'),
            h('div', { class: 'household-grow' },
              h('span', { class: 'household-title', text: v.name || car.name || '—' }),
              h('span', { class: 'household-sub', text: [v.plate || car.plate, car.fuelType ? pretty(car.fuelType) : null, car.tankL ? car.tankL + ' L' : null].filter(Boolean).join(' · ') }))),
          btn(x('Edit profile', 'پروفائل بدلیں'), function () { go('edit-vehicle', { id: id }); }, '2', 'household-wide')
        ]),
        thing(x('Fuel log', 'ایندھن کا لاگ'), null, [
          fills.length ? h('div', { class: 'household-bars', role: 'img', 'aria-label': x('km per litre by fill', 'ہر بھرائی پر کلومیٹر فی لیٹر') },
            perFill.map(function (n) { return h('i', { style: 'height:' + (n == null ? 4 : Math.max(8, Math.round(n / maxKpl * 100))) + '%;' + (n == null ? 'background:var(--c-border)' : ''), title: n == null ? '' : n + ' km/L' }); })) : null,
          fills.length ? h('div', { class: 'household-tiers' }, fills.slice().reverse().map(function (f, i) {
            var kpl = perFill[fills.length - 1 - i];
            return row({
              icon: '⛽', title: fmtDate(f.date) + ' · ' + (f.litres != null ? f.litres + ' L' : '—') + (f.rs != null ? ' · ' + money(f.rs) : ''),
              sub: (f.odoKm != null ? f.odoKm + ' km' : x('odometer not read', 'اوڈو میٹر نہیں پڑھا')) + (f.full ? ' · ' + x('full tank', 'ٹینک فل') : '') + (kpl != null ? ' · ' + kpl + ' km/L' : ''),
              mark: f.flag ? mark('warn', pretty(f.flag)) : null
            });
          })) : h('p', { class: 'household-lead', text: x('No fills recorded yet.', 'ابھی کوئی بھرائی درج نہیں۔') }),
          arr(v.odometer).length ? h('div', { class: 'household-tiers' },
            h('span', { class: 'household-lbl', text: x('Odometer readings', 'اوڈو میٹر ریڈنگز') }),
            arr(v.odometer).slice().reverse().slice(0, 6).map(function (o) {
              return h('div', { class: 'household-kv' }, h('span', null, fmtDate(o.date) + ' · ' + (odoLabels[o.kind] || pretty(o.kind))), h('b', null, o.km != null ? o.km + ' km' : '—'));
            })) : null
        ]),
        thing(x('Fuel baseline', 'ایندھن کی بنیاد'), prov ? mark('info', x('Provisional', 'عارضی')) : mark('ok', x('Established', 'مستحکم')), [
          h('div', { class: 'household-kv' }, h('span', null, x('km per litre', 'کلومیٹر فی لیٹر')), h('b', null, v.baselineKmPerL != null ? v.baselineKmPerL + ' km/L' : '—')),
          note(prov ? 'info' : 'ok', prov
            ? x('Still learning from full-tank fills. Until it settles, fuel gaps are shown as information only and never as a deduction.', 'ابھی فل ٹینک بھرائیوں سے سیکھ رہا ہے۔ تب تک ایندھن کا فرق صرف معلومات ہے، کٹوتی نہیں۔')
            : x('Settled from enough full-tank fills.', 'کافی فل ٹینک بھرائیوں سے طے ہو چکا ہے۔'))
        ]),
        thing(x('Service history', 'سروس کی تاریخ'), null, [
          svc.length ? h('div', { class: 'household-tiers' }, svc.map(function (s) {
            return row({ icon: '🔧', title: t(s.label), sub: fmtDate(s.date) + (s.km != null ? ' · ' + s.km + ' km' : '') });
          })) : h('p', { class: 'household-lead', text: x('No service recorded yet.', 'ابھی کوئی سروس درج نہیں۔') }),
          redraw.adding ? serviceForm(id, function () { redraw.adding = false; redraw(); }) : btn('+ ' + x('Add a service', 'سروس شامل کریں'), function () { redraw.adding = true; redraw(); }, '2', 'household-wide')
        ]));
    }));
  });

  function serviceForm(id, done) {
    var s = { label: '', km: '', date: today() };
    return h('div', { class: 'household-tiers' },
      field(x('What was done', 'کیا کام ہوا'), textIn('', function (v) { s.label = v; }, x('Oil change', 'آئل تبدیلی'))),
      field(x('Odometer (km)', 'اوڈو میٹر (کلومیٹر)'), textIn('', function (v) { s.km = v; }, '', 'number')),
      field(x('Date', 'تاریخ'), textIn(s.date, function (v) { s.date = v; }, '', 'date')),
      h('div', { class: 'household-btns' },
        btn(x('Cancel', 'منسوخ'), done, '2'),
        btn(x('Save', 'محفوظ'), function () {
          if (!s.label.trim()) { toast(x('Say what was done', 'بتائیں کیا کام ہوا')); return; }
          var rec = { date: s.date, label: { en: s.label.trim(), ur: s.label.trim() }, km: s.km === '' ? null : Number(s.km) };
          (local.service[id] = local.service[id] || []).push(rec);
          cmd('add_service', { vehicleId: id, entry: rec }, true);
          toast(x('Service saved', 'سروس محفوظ'));
          done();
        })));
  }

  /* =====================================================================
   * hh-rules: Pay and rewards · Alerts · Account and data
   * ===================================================================== */
  reg('hh-rules', { en: 'Rules and account', ur: 'اصول اور اکاؤنٹ' }, function () {
    var v = Q('hh-rules');
    if (!v) { return loadingNeutral(); }
    var pay = v.pay || {}, tiers = v.tiers || {};
    var floorUnset = pay.floor == null;
    var periods = { weekly: x('Weekly', 'ہفتہ وار'), fortnightly: x('Every 2 weeks', 'ہر دو ہفتے'), monthly: x('Monthly', 'ماہانہ') };
    var delegates = local.delegates ? local.delegates.length : v.delegates;
    return page([
      thing(x('Pay and rewards', 'تنخواہ اور انعامات'), null, [
        row({
          icon: '💰', title: periods[pay.period] || x('Pay not set up', 'تنخواہ مقرر نہیں'),
          sub: floorUnset ? x('No pay floor yet', 'ابھی کم از کم تنخواہ نہیں') : (x('Floor ', 'کم از کم ') + money(pay.floor)),
          mark: floorUnset ? mark('warn', x('Set floor', 'حد مقرر کریں')) : mark('ok', x('Set', 'مقرر')),
          onTap: function () { go('edit-rule', { group: 'pay' }); }
        }),
        row({ icon: '🎁', title: x('Rewards and goals', 'انعامات اور اہداف'), onTap: function () { go('rewards'); } })
      ]),
      thing(x('Alerts', 'الرٹس'), null, row({
        icon: '🔔', title: x('Which alerts are urgent', 'کون سے الرٹ فوری ہیں'),
        sub: arr(tiers.urgent).length + ' ' + x('urgent', 'فوری') + ' · ' + arr(tiers.daily).length + ' ' + x('daily', 'روزانہ') + ' · ' + arr(tiers.record).length + ' ' + x('record', 'ریکارڈ'),
        onTap: function () { go('edit-rule', { group: 'alerts' }); }
      })),
      thing(x('Account and data', 'اکاؤنٹ اور ڈیٹا'), null, h('div', { class: 'household-tiers' },
        row({ icon: '👥', title: x('Delegates', 'نمائندے'), sub: delegates != null ? String(delegates) : null, onTap: function () { go('delegates'); } }),
        row({ icon: '📤', title: x('Export records', 'ریکارڈ برآمد کریں'), onTap: function () { go('export'); } }),
        row({ icon: '🔑', title: x('Recover my account', 'اکاؤنٹ بحال کریں'), onTap: function () { go('recovery'); } }),
        row({ icon: '🛡️', title: x('Breach notices', 'ڈیٹا کی خلاف ورزی کے نوٹس'), sub: arr(v.breaches).length ? String(arr(v.breaches).length) : null, onTap: function () { go('breach'); } }),
        row({ icon: '🗺️', title: x('Map storage', 'نقشے کا ذخیرہ'), sub: v.mapStorageMb != null ? v.mapStorageMb + ' MB' : x('Not known yet', 'ابھی معلوم نہیں') })))
    ]);
  });

  /* =====================================================================
   * edit-place: Map · Name and kind · Radius
   * ===================================================================== */
  reg('edit-place', { en: 'Place', ur: 'مقام' }, function (params) {
    var cur = arr((Q('hh-places') || {}).places).filter(function (p) { return p.id === params.id; })[0];
    /* MOV-024, MOV-047, D-18: a new place is 150 m wide and no place is under 100 m. */
    var MIN_R = 100, DEFAULT_R = 150;
    var s = cur ? clone(cur) : { id: null, name: '', kind: 'home', radiusM: DEFAULT_R, fuelStation: false };
    s.radiusM = Math.max(MIN_R, Number(s.radiusM) || DEFAULT_R);
    /* The map is a sketch: its middle is the place's saved position (or the default), one unit is about 22 m. */
    var centre = { lat: cur && cur.lat != null ? cur.lat : 31.4697, lng: cur && cur.lng != null ? cur.lng : 74.4078 }, STEP = 0.0002;
    function toGeo(p) { return { lat: Math.round((centre.lat + (50 - p.y) * STEP) * 1e7) / 1e7, lng: Math.round((centre.lng + (p.x - 50) * STEP) * 1e7) / 1e7 }; }
    function fromGeo(g) { return { x: 50 + (g.lng - centre.lng) / STEP, y: 50 - (g.lat - centre.lat) / STEP }; }
    var pin = { x: 50, y: 50 };
    /* MOV-018: a place may be an area (a polygon, with cut-outs) instead of a circle. `ring` is the one being drawn: -1 the outside, else a cut-out. */
    var poly = cur && cur.polygon ? { outer: arr(cur.polygon.outer).map(fromGeo), holes: arr(cur.polygon.holes).map(function (r) { return arr(r).map(fromGeo); }) } : { outer: [], holes: [] };
    var shape = cur && cur.polygon ? 'area' : 'circle', ring = -1;
    function drawn() { return ring < 0 ? poly.outer : poly.holes[ring]; }
    var wrap;
    var content = live(function (redraw) {
      var r = 12 + (s.radiusM - MIN_R) / 400 * 32;
      function path(pts) { return pts.map(function (p, i) { return (i ? 'L' : 'M') + p.x.toFixed(1) + ' ' + (p.y * 0.7).toFixed(1); }).join(' ') + (pts.length > 2 ? ' Z' : ''); }
      var area = shape === 'area' ? '<path fill-rule="evenodd" d="' + [poly.outer].concat(poly.holes).filter(function (q) { return q.length; }).map(path).join(' ') + '" style="fill:var(--c-info);fill-opacity:.2;stroke:var(--c-info);stroke-width:1"/>' : '';
      /* md-x-int-maps-pack: tile layer (MOV-038): the roads round the place's middle from the phone's own disk, at the same scale as the pin
         (100 units = 100 * STEP degrees); without them the sketch roads below stay. */
      var roads = window.MDTiles ? MDTiles.layerMarkup({ lat: centre.lat, lng: centre.lng, spanLat: 100 * STEP, spanLng: 100 * STEP, width: 100, height: 70 }) : '';
      var svg = '<svg viewBox="0 0 100 70" aria-hidden="true">' +
        (roads || '<path d="M0 20 H100 M0 48 H100 M25 0 V70 M70 0 V70" stroke="var(--c-border)" stroke-width="3" fill="none"/>' +
        '<path d="M0 62 L100 8" stroke="var(--c-border)" stroke-width="2" fill="none"/>') +
        (shape === 'area' ? area : '<circle cx="' + pin.x + '" cy="' + (pin.y * 0.7) + '" r="' + r.toFixed(1) + '" style="fill:var(--c-info);fill-opacity:.2;stroke:var(--c-info);stroke-width:1"/>' +
          '<circle cx="' + pin.x + '" cy="' + (pin.y * 0.7) + '" r="2.4" style="fill:var(--c-primary)"/>') + '</svg>';
      var map = h('div', { class: 'household-map', role: 'img', 'aria-label': x('Map with the place fence', 'نقشہ اور مقام کی حد'), onclick: function (e) {
        var b = map.getBoundingClientRect();
        var at = { x: Math.max(8, Math.min(92, ((e.clientX - b.left) / b.width) * 100)), y: Math.max(8, Math.min(92, ((e.clientY - b.top) / b.height) * 100)) };
        if (shape === 'area') { drawn().push(at); } else { pin = at; }
        redraw();
      } });
      map.innerHTML = svg;
      return h('div', { class: 'household-live' },
        thing(x('Where', 'کہاں'), null, [
          seg([{ v: 'circle', label: x('Circle', 'دائرہ') }, { v: 'area', label: x('Area', 'علاقہ') }], shape, function (v) { shape = v; ring = -1; redraw(); }),
          /* md-x-int-maps-pack: place search from the phone's own index (MOV-048); picking a match moves the map's middle and the pin there. */
          window.MDTiles ? MDTiles.searchBox({ onPick: function (p) { centre = { lat: p.lat, lng: p.lng }; pin = { x: 50, y: 50 }; if (shape === 'area') { poly = { outer: [], holes: [] }; ring = -1; } redraw(); } }) : null,
          map,
          window.MDTiles && MDTiles.describe(toGeo(pin).lat, toGeo(pin).lng) ? h('p', { class: 'household-small', text: MDTiles.describe(toGeo(pin).lat, toGeo(pin).lng) }) : null,
          h('p', { class: 'household-small', text: shape === 'area'
            ? (ring < 0 ? x('Tap the map to draw the edge, one corner at a time.', 'کنارے بنانے کے لیے نقشے کو ایک ایک کونے پر چھوئیں۔') : x('Tap the map to draw the cut-out, one corner at a time.', 'کٹ آؤٹ بنانے کے لیے نقشے کو چھوئیں۔'))
            : x('Tap the map to move the pin.', 'پن ہلانے کے لیے نقشے کو چھوئیں۔') }),
          shape === 'area' ? h('div', { class: 'household-btns' },
            btn(x('Undo corner', 'کونا واپس'), function () { if (drawn().length) { drawn().pop(); } redraw(); }, '2'),
            btn(ring < 0 ? x('Add a cut-out', 'کٹ آؤٹ شامل کریں') : x('Back to the edge', 'کنارے پر واپس'), function () {
              if (ring < 0) { poly.holes.push([]); ring = poly.holes.length - 1; } else { if (!poly.holes[ring].length) { poly.holes.pop(); } ring = -1; }
              redraw();
            }, '2'),
            btn(x('Clear', 'صاف'), function () { poly = { outer: [], holes: [] }; ring = -1; redraw(); }, '2')) : null
        ]),
        thing(x('Name and kind', 'نام اور قسم'), null, [
          field(x('Name', 'نام'), textIn(s.name, function (v) { s.name = v; }, x('For example, Home', 'مثلاً گھر'))),
          chips(KINDS.map(function (k) { return { v: k.v, label: k.icon + ' ' + t(k) }; }), s.kind, function (v) { s.kind = v; redraw(); }),
          sw('⛽ ' + x('Fuel station', 'پیٹرول پمپ'), x('Fills here are expected', 'یہاں بھرائی متوقع ہے'), s.fuelStation, function (v) { s.fuelStation = v; redraw(); })
        ]),
        thing(x('Radius', 'رداس'), null, [
          stepper(s.radiusM, MIN_R, 500, 10, 'm', function (v) { s.radiusM = Math.max(MIN_R, v); redraw(); }),
          h('p', { class: 'household-small', text: x('The driver counts as present inside this circle. At least 100 m, so a weak GPS signal does not mark him absent.', 'اس دائرے کے اندر ڈرائیور حاضر شمار ہوتا ہے۔ کم از کم 100 میٹر۔') })
        ]));
    });
    return withBar(page(content), saveBar(x('Save place', 'مقام محفوظ کریں'), function () {
      if (!s.name.trim()) { toast(x('Give the place a name', 'مقام کا نام لکھیں')); return; }
      var at = toGeo(pin), body = { id: s.id, name: s.name.trim(), kind: s.kind, radiusM: s.radiusM, fuelStation: !!s.fuelStation, lat: at.lat, lng: at.lng, pin: { x: Math.round(pin.x), y: Math.round(pin.y) } };
      if (shape === 'area') {
        poly.holes = poly.holes.filter(function (h2) { return h2.length; });
        var rings = [poly.outer].concat(poly.holes);
        if (rings.some(function (q) { return q.length < 3; })) { toast(x('Each shape needs at least 3 corners', 'ہر شکل کے کم از کم 3 کونے ہوں')); return; }
        body.polygon = { outer: poly.outer.map(toGeo), holes: poly.holes.map(function (q) { return q.map(toGeo); }) };
        if (!cur) { body.lat = body.polygon.outer[0].lat; body.lng = body.polygon.outer[0].lng; }
      }
      cmd('save_place', body).then(function (r) {
        if (r && r.ok === false) { toast(r.error || x('Could not save', 'محفوظ نہیں ہو سکا')); return; }
        toast(x('Place saved ✓', 'مقام محفوظ ✓'));
        finish(params);
      });
    }));
  });

  /* =====================================================================
   * edit-shift: Week strip · Times and grace · Cap and preset (+ valid from, earlier versions)
   * ===================================================================== */
  reg('edit-shift', { en: 'Shift', ur: 'شفٹ' }, function (params) {
    var cur = (Q('hh-places') || {}).shift || {};
    var s = {
      days: [], start: timeValue(cur.start, '08:00'), end: timeValue(cur.end, '18:00'),
      graceMin: cur.graceMin != null ? cur.graceMin : 15, capH: cur.capH != null ? cur.capH : 10,
      overnight: !!cur.overnight, split: !!cur.split, validFrom: dateInputValue(cur.validFrom) || today()
    };
    for (var i = 0; i < 7; i++) { s.days.push(cur.days && cur.days[i] ? cur.days[i] : (i < 6 ? 'work' : 'rest')); }
    var hist = arr(cur.history);
    function preset(n) { s.days = s.days.map(function (_, i) { return i < n ? 'work' : 'rest'; }); }
    var content = live(function (redraw) {
      var worked = s.days.filter(function (d) { return d === 'work'; }).length;
      return h('div', { class: 'household-live' },
        thing(x('Week', 'ہفتہ'), worked + ' ' + x('work days', 'کام کے دن'), [
          weekStrip(s.days, function (i) { s.days[i] = s.days[i] === 'work' ? 'rest' : 'work'; redraw(); }),
          h('div', { class: 'household-chips' },
            btn(x('Mon–Fri', 'پیر–جمعہ'), function () { preset(5); redraw(); }, '2'),
            btn(x('Mon–Sat', 'پیر–ہفتہ'), function () { preset(6); redraw(); }, '2'),
            btn(x('Every day', 'ہر دن'), function () { preset(7); redraw(); }, '2'))
        ]),
        thing(x('Times and grace', 'اوقات اور رعایت'), null, [
          h('div', { class: 'household-btns' },
            field(x('Starts', 'آغاز'), textIn(s.start, function (v) { s.start = v; }, '', 'time')),
            field(x('Ends', 'اختتام'), textIn(s.end, function (v) { s.end = v; }, '', 'time'))),
          field(x('Grace before late', 'دیر سے پہلے رعایت'), stepper(s.graceMin, 0, 60, 5, x('min', 'منٹ'), function (v) { s.graceMin = v; }))
        ]),
        thing(x('Cap and options', 'حد اور اختیارات'), null, [
          field(x('Longest duty', 'زیادہ سے زیادہ ڈیوٹی'), stepper(s.capH, 1, 24, 1, x('h', 'گھنٹے'), function (v) { s.capH = v; })),
          sw(x('Overnight shift', 'رات بھر کی شفٹ'), null, s.overnight, function (v) { s.overnight = v; redraw(); }),
          sw(x('Split shift', 'تقسیم شدہ شفٹ'), null, s.split, function (v) { s.split = v; redraw(); })
        ]),
        thing(x('Valid from', 'کب سے نافذ'), null, [
          field(null, textIn(s.validFrom, function (v) { s.validFrom = v; }, '', 'date')),
          h('p', { class: 'household-small', text: x('Earlier days keep the old shift. Past days are never changed.', 'پچھلے دن پرانی شفٹ پر رہتے ہیں۔ گزرے دن نہیں بدلتے۔') }),
          hist.length ? h('div', { class: 'household-tiers' },
            h('span', { class: 'household-lbl', text: x('Earlier versions', 'پچھلے ورژن') }),
            hist.map(function (e) { return row({ icon: '🕘', title: x('From ', 'از ') + fmtDate(e.validFrom), sub: t(e.summary) }); })) : null
        ]));
    });
    return withBar(page(content), saveBar(x('Save shift', 'شفٹ محفوظ کریں'), function () {
      cmd('save_shift', { days: s.days, start: s.start, end: s.end, graceMin: s.graceMin, capH: s.capH, overnight: s.overnight, split: s.split, validFrom: s.validFrom }).then(function (r) {
        if (r && r.ok === false) { toast(r.error || x('Could not save', 'محفوظ نہیں ہو سکا')); return; }
        toast(x('Shift saved ✓', 'شفٹ محفوظ ✓'));
        finish(params);
      });
    }));
  });

  /* =====================================================================
   * edit-checklist: Pause point / schedule · Steps in order · Publish
   * ===================================================================== */
  reg('edit-checklist', { en: 'Checklist', ur: 'چیک لسٹ' }, function (params) {
    var list = arr((Q('hh-places') || {}).checklists).concat(arr(local.checklists._added));
    var cur = list.filter(function (c) { return c.id === params.id; })[0];
    var saved = params.id && local.checklists[params.id];
    var s;
    if (saved) { s = clone(saved); }
    else if (cur) {
      var tpl = STARTERS.filter(function (st) { return st.pause === cur.pausePoint; })[0] || STARTERS[0];
      s = { id: cur.id, title: t(cur.title), pause: cur.pausePoint || 'shiftStart', schedule: 'everyShift', steps: clone(tpl.steps).slice(0, Array.isArray(cur.steps) ? cur.steps.length : (cur.steps || tpl.steps.length)) };
    } else { s = { id: null, title: '', pause: 'shiftStart', schedule: 'everyShift', steps: [] }; }
    s.steps = s.steps.map(function (st) { return { label: typeof st.label === 'string' ? st.label : t(st.label), type: st.type || 'yesno', required: !!st.required }; });

    var content = live(function (redraw) {
      return h('div', { class: 'household-live' },
        thing(x('When', 'کب'), null, [
          field(x('Name', 'نام'), textIn(s.title, function (v) { s.title = v; }, x('Morning check', 'صبح کی جانچ'))),
          h('span', { class: 'household-lbl', text: x('Pause point', 'کس موقع پر') }),
          chips(PAUSE.map(function (p) { return { v: p.v, label: t(p) }; }), s.pause, function (v) { s.pause = v; redraw(); }),
          h('span', { class: 'household-lbl', text: x('How often', 'کتنی بار') }),
          seg(SCHEDULES.map(function (p) { return { v: p.v, label: t(p) }; }), s.schedule, function (v) { s.schedule = v; redraw(); })
        ]),
        thing(x('Steps, in order', 'مراحل، ترتیب سے'), s.steps.length ? String(s.steps.length) : null, [
          !s.steps.length ? h('div', { class: 'household-tiers' },
            h('p', { class: 'household-lead', text: x('Start from a ready-made list:', 'تیار فہرست سے شروع کریں:') }),
            STARTERS.map(function (st) {
              return row({ icon: '✨', title: t(st), sub: st.steps.length + ' ' + x('steps', 'مراحل') + (st.id === 'condition' ? ' · ' + x('includes a vehicle-condition photo', 'گاڑی کی حالت کی تصویر شامل') : ''), onTap: function () {
                s.pause = st.pause; if (!s.title) { s.title = t(st); }
                s.steps = clone(st.steps).map(function (z) { return { label: t(z.label), type: z.type, required: z.required }; });
                redraw();
              } });
            })) : null,
          h('div', { class: 'household-tiers' }, s.steps.map(function (st, i) {
            return h('div', { class: 'household-thing', style: 'box-shadow:none;animation:none' },
              h('div', { class: 'household-h' }, h('span', { class: 'household-lbl', text: (i + 1) + '.' }),
                h('div', { class: 'household-btns', style: 'flex:none' },
                  i > 0 ? btn('↑', function () { var a = s.steps; var tmp = a[i - 1]; a[i - 1] = a[i]; a[i] = tmp; redraw(); }, '2') : null,
                  i < s.steps.length - 1 ? btn('↓', function () { var a = s.steps; var tmp = a[i + 1]; a[i + 1] = a[i]; a[i] = tmp; redraw(); }, '2') : null,
                  btn('✕', function () { s.steps.splice(i, 1); redraw(); }, 'danger'))),
              textIn(st.label, function (v) { st.label = v; }, x('What should the driver check?', 'ڈرائیور کیا جانچے؟')),
              chips(STEP_TYPES.map(function (p) { return { v: p.v, label: (p.v === 'photo' ? '📷 ' : '') + t(p) }; }), st.type, function (v) { st.type = v; redraw(); }),
              sw(x('Required', 'لازمی'), null, st.required, function (v) { st.required = v; redraw(); }));
          })),
          btn('+ ' + x('Add a step', 'مرحلہ شامل کریں'), function () { s.steps.push({ label: '', type: 'yesno', required: false }); redraw(); }, '2', 'household-wide'),
          s.steps.some(function (z) { return z.type === 'photo'; }) ? null : btn('📷 ' + x('Add a vehicle-condition photo step', 'گاڑی کی حالت کی تصویر کا مرحلہ'), function () {
            s.steps.unshift({ label: t(STARTERS[0].steps[0].label), type: 'photo', required: true }); redraw();
          }, '2', 'household-wide')
        ]));
    });
    return withBar(page(content), saveBar(x('Publish', 'شائع کریں'), function () {
      if (!s.title.trim()) { toast(x('Give the checklist a name', 'چیک لسٹ کا نام لکھیں')); return; }
      var steps = s.steps.filter(function (z) { return z.label.trim(); });
      if (!steps.length) { toast(x('Add at least one step', 'کم از کم ایک مرحلہ شامل کریں')); return; }
      var id = s.id || newId('chk');
      var rec = { id: id, title: { en: s.title.trim(), ur: s.title.trim() }, pausePoint: s.pause, steps: steps.length };
      local.checklists[id] = { id: id, title: s.title.trim(), pause: s.pause, schedule: s.schedule, steps: steps.map(function (z) { return { label: z.label, type: z.type, required: z.required }; }) };
      if (!s.id) { (local.checklists._added = local.checklists._added || []).push(rec); }
      cmd('save_checklist', { id: id, title: s.title.trim(), pausePoint: s.pause, schedule: s.schedule, steps: steps }, true);
      toast(x('Published ✓ The driver gets it at the next sync.', 'شائع ✓ ڈرائیور کو اگلے سنک پر ملے گی۔'));
      finish(params);
    }));
  });

  /* =====================================================================
   * edit-vehicle: Profile · Assignment · Parking fence
   * ===================================================================== */
  reg('edit-vehicle', { en: 'Car profile', ur: 'گاڑی کا پروفائل' }, function (params) {
    var hc = Q('hh-car') || {};
    var cur = arr(hc.vehicles).filter(function (c) { return c.id === params.id; })[0];
    var s = cur ? clone(cur) : { id: null, name: '', plate: '', fuelType: 'petrol', tankL: 40, driver: null, fence: null };
    var driverName = (Q('hh-driver') || {}).name || (Q('household') || {}).driver && (Q('household') || {}).driver.name || null;
    var places = arr((Q('hh-places') || {}).places).filter(function (p) { return p.kind === 'home' || p.kind === 'parking'; });
    var content = live(function (redraw) {
      return h('div', { class: 'household-live' },
        thing(x('Profile', 'پروفائل'), null, [
          field(x('Car name', 'گاڑی کا نام'), textIn(s.name, function (v) { s.name = v; }, 'Honda City')),
          field(x('Plate', 'نمبر پلیٹ'), textIn(s.plate, function (v) { s.plate = v; }, 'LEA-1234')),
          h('span', { class: 'household-lbl', text: x('Fuel', 'ایندھن') }),
          seg([{ v: 'petrol', label: x('Petrol', 'پیٹرول') }, { v: 'diesel', label: x('Diesel', 'ڈیزل') }, { v: 'cng', label: 'CNG' }, { v: 'hybrid', label: x('Hybrid', 'ہائبرڈ') }], s.fuelType, function (v) { s.fuelType = v; redraw(); }),
          field(x('Tank size', 'ٹینک کا سائز'), stepper(s.tankL, 10, 120, 1, 'L', function (v) { s.tankL = v; }))
        ]),
        thing(x('Assigned driver', 'مقرر ڈرائیور'), null, driverName
          ? sw(driverName, x('Fuel rules follow the assigned car', 'ایندھن کے اصول مقرر گاڑی پر چلتے ہیں'), !!s.driver, function (v) { s.driver = v ? driverName : null; redraw(); })
          : h('p', { class: 'household-lead', text: x('No driver has joined yet.', 'ابھی کوئی ڈرائیور شامل نہیں ہوا۔') })),
        thing(x('Parking fence', 'پارکنگ کی حد'), null, [
          h('p', { class: 'household-lead', text: x('Where does this car sleep?', 'یہ گاڑی رات کہاں کھڑی ہوتی ہے؟') }),
          places.length ? chips(places.map(function (p) { return { v: p.id, label: kindOf(p.kind).icon + ' ' + p.name }; }), s.fence, function (v) { s.fence = v; redraw(); }) : null,
          places.length ? null : btn('+ ' + x('Add a home or parking place', 'گھر یا پارکنگ شامل کریں'), function () { go('edit-place', {}); }, '2', 'household-wide')
        ]));
    });
    return withBar(page(content), saveBar(x('Save car', 'گاڑی محفوظ کریں'), function () {
      if (!s.name.trim()) { toast(x('Give the car a name', 'گاڑی کا نام لکھیں')); return; }
      cmd('save_vehicle', { id: s.id, name: s.name.trim(), plate: s.plate.trim(), fuelType: s.fuelType, tankL: s.tankL, driver: s.driver, fence: s.fence }).then(function (r) {
        if (r && r.ok === false) { toast(r.error || x('Could not save', 'محفوظ نہیں ہو سکا')); return; }
        toast(x('Car saved ✓', 'گاڑی محفوظ ✓'));
        finish(params);
      });
    }));
  });

  /* =====================================================================
   * edit-rule: one rule group (pay, face, driving, fuel, alerts)
   * ===================================================================== */
  var RULE_TITLE = {
    pay: { en: 'Pay settings', ur: 'تنخواہ کی ترتیب' },
    face: { en: 'Face check', ur: 'چہرے کی جانچ' },
    driving: { en: 'Driving settings', ur: 'ڈرائیونگ کی ترتیب' },
    fuel: { en: 'Fuel price', ur: 'ایندھن کی قیمت' },
    alerts: { en: 'Alert tiers', ur: 'الرٹ کی سطحیں' }
  };
  var ALERT_KIND = {
    emergency: { en: 'Driver emergency', ur: 'ڈرائیور کی ایمرجنسی' },
    flag: { en: 'Deduction flag', ur: 'کٹوتی کا فلیگ' },
    deductionFlag: { en: 'Deduction flag', ur: 'کٹوتی کا فلیگ' },
    licenceExpiry: { en: 'Licence expiry', ur: 'لائسنس کی میعاد' },
    traffic: { en: 'Traffic', ur: 'ٹریفک' },
    sync: { en: 'No sync on a duty day', ur: 'ڈیوٹی کے دن سنک نہیں' },
    payment: { en: 'Payment follow-up', ur: 'ادائیگی کی پیروی' },
    errand: { en: 'Errand update', ur: 'کام کی اپ ڈیٹ' }
  };
  var RULE_VALUES = { pay: 'pay', alerts: 'tiers' };

  reg('edit-rule', { en: 'Rule', ur: 'اصول' }, function (params) {
    var g = params.group || 'pay';
    var title = RULE_TITLE[g] || { en: pretty(g), ur: pretty(g) };
    var body;
    var s;
    var rules = Q('hh-rules') || {};
    if (g === 'pay') {
      var p = rules.pay || {};
      s = { period: p.period || 'monthly', cut: timeValue(p.cut, '18:00'), floorOn: p.floor != null, floor: p.floor != null ? p.floor : 20000, ackHours: p.ackHours != null ? p.ackHours : 48, advances: !!p.advances, validFrom: dateInputValue(p.validFrom) || today() };
      var hist = arr(p.history);
      body = live(function (redraw) {
        return h('div', { class: 'household-live' },
          thing(x('Period and cut time', 'مدت اور کٹ آف وقت'), null, [
            seg([{ v: 'weekly', label: x('Weekly', 'ہفتہ وار') }, { v: 'fortnightly', label: x('2 weeks', '2 ہفتے') }, { v: 'monthly', label: x('Monthly', 'ماہانہ') }], s.period, function (v) { s.period = v; redraw(); }),
            field(x('Pay is cut off at', 'تنخواہ کا کٹ آف'), textIn(s.cut, function (v) { s.cut = v; }, '', 'time'))
          ]),
          thing(x('Pay floor', 'کم از کم تنخواہ'), s.floorOn ? mark('ok', x('Set', 'مقرر')) : mark('warn', x('Not set', 'مقرر نہیں')), [
            sw(x('Keep a floor', 'کم از کم حد رکھیں'), x('Deductions never take pay below this', 'کٹوتی تنخواہ کو اس سے نیچے نہیں لاتی'), s.floorOn, function (v) { s.floorOn = v; redraw(); }),
            s.floorOn ? stepper(s.floor, 0, 500000, 1000, null, function (v) { s.floor = v; }, money) : note('warn', x('No floor yet: a deduction cannot be proposed until you set one.', 'ابھی حد نہیں: جب تک حد مقرر نہ ہو کٹوتی تجویز نہیں ہو سکتی۔'))
          ]),
          thing(x('Acknowledgement and advances', 'اقرار اور ایڈوانس'), null, [
            field(x('Driver has to answer within', 'ڈرائیور کا جواب'), stepper(s.ackHours, 6, 168, 6, x('h', 'گھنٹے'), function (v) { s.ackHours = v; })),
            sw(x('Allow advances', 'ایڈوانس کی اجازت'), null, s.advances, function (v) { s.advances = v; redraw(); })
          ]),
          thing(x('Valid from', 'کب سے نافذ'), null, [
            field(null, textIn(s.validFrom, function (v) { s.validFrom = v; }, '', 'date')),
            hist.length ? h('div', { class: 'household-tiers' },
              h('span', { class: 'household-lbl', text: x('Earlier versions', 'پچھلے ورژن') }),
              hist.map(function (e) { return row({ icon: '🕘', title: x('From ', 'از ') + fmtDate(e.validFrom), sub: t(e.summary) }); })) : null
          ]));
      });
    } else if (g === 'face') {
      var f = (Q('hh-driver') || {}).face || {};
      s = { mode: f.mode || 'off', perShift: f.perShift != null ? f.perShift : 1, randomRechecks: f.randomRechecks, keepPhotos: !!f.keepPhotos };
      body = live(function (redraw) {
        return h('div', { class: 'household-live' },
          thing(x('How strict', 'کتنی سختی'), null, [
            seg([{ v: 'off', label: x('Off', 'بند') }, { v: 'selfie', label: x('Selfie', 'سیلفی') }, { v: 'match', label: x('Matched', 'ملان') }], s.mode, function (v) { s.mode = v; redraw(); }),
            h('p', { class: 'household-lead', text: s.mode === 'off' ? x('No face check.', 'چہرے کی جانچ نہیں۔') : s.mode === 'selfie' ? x('The driver takes a selfie. You see it later.', 'ڈرائیور سیلفی لیتا ہے۔ آپ بعد میں دیکھتے ہیں۔') : x('The selfie is matched to the enrolled face.', 'سیلفی کو درج چہرے سے ملایا جاتا ہے۔') })
          ]),
          s.mode === 'off' ? null : thing(x('When', 'کب'), null, [
            field(x('Checks per shift', 'فی شفٹ جانچ'), stepper(s.perShift, 1, 6, 1, null, function (v) { s.perShift = v; })),
            sw(x('Random extra checks', 'بے ترتیب اضافی جانچ'), null, !!s.randomRechecks, function (v) { s.randomRechecks = v; redraw(); }),
            sw(x('Keep the photos', 'تصاویر محفوظ رکھیں'), null, s.keepPhotos, function (v) { s.keepPhotos = v; redraw(); })
          ]));
      });
    } else if (g === 'driving') {
      var d = (Q('hh-car') || {}).driving || {};
      s = { toleranceKmh: d.toleranceKmh != null ? d.toleranceKmh : 5, maxKmh: d.maxKmh != null ? d.maxKmh : 100, marginKmh: d.marginKmh != null ? d.marginKmh : 10 };
      body = page_group(thing(x('Speed', 'رفتار'), null, [
        field(x('Highest speed', 'زیادہ سے زیادہ رفتار'), stepper(s.maxKmh, 40, 160, 5, 'km/h', function (v) { s.maxKmh = v; })),
        field(x('Tolerance', 'رعایت'), stepper(s.toleranceKmh, 0, 30, 1, 'km/h', function (v) { s.toleranceKmh = v; })),
        field(x('Margin before it counts', 'شمار سے پہلے مارجن'), stepper(s.marginKmh, 0, 30, 1, 'km/h', function (v) { s.marginKmh = v; }))
      ]));
    } else if (g === 'fuel') {
      var pr = arr((Q('hh-car') || {}).fuelPrices);
      if (!pr.length) { pr = [{ type: 'petrol', rs: 270, from: today() }]; }
      s = { prices: clone(pr) };
      body = live(function (redraw) {
        return h('div', { class: 'household-live' }, s.prices.map(function (z) {
          return thing(pretty(z.type), mark('info', money(z.rs) + '/L'), [
            field(x('Price per litre', 'فی لیٹر قیمت'), stepper(z.rs, 50, 1000, 1, 'Rs', function (v) { z.rs = v; redraw.skip = true; })),
            field(x('Valid from', 'کب سے'), textIn(dateInputValue(z.from) || today(), function (v) { z.from = v; }, '', 'date'))
          ]);
        }));
      });
    } else if (g === 'alerts') {
      var tiers = rules.tiers || {};
      var kinds = [];
      ['urgent', 'daily', 'record'].forEach(function (k) { arr(tiers[k]).forEach(function (kind) { kinds.push({ kind: kind, tier: k }); }); });
      s = { kinds: kinds };
      body = live(function (redraw) {
        return h('div', { class: 'household-live' }, thing(x('Which alerts, how loud', 'کون سا الرٹ، کتنی آواز'), null, [
          h('p', { class: 'household-lead', text: x('Urgent rings now. Daily comes in the morning list. Record is kept quietly.', 'فوری ابھی بجتا ہے۔ روزانہ صبح کی فہرست میں آتا ہے۔ ریکارڈ خاموشی سے رکھا جاتا ہے۔') }),
          s.kinds.length ? h('div', { class: 'household-tiers' }, s.kinds.map(function (k) {
            return h('div', { class: 'household-tiers' },
              h('span', { class: 'household-title', text: t(ALERT_KIND[k.kind] || { en: pretty(k.kind), ur: pretty(k.kind) }) }),
              seg([{ v: 'urgent', label: x('Urgent', 'فوری') }, { v: 'daily', label: x('Daily', 'روزانہ') }, { v: 'record', label: x('Record', 'ریکارڈ') }], k.tier, function (v) { k.tier = v; redraw(); }));
          })) : h('p', { class: 'household-lead', text: x('No alert kinds yet.', 'ابھی کوئی الرٹ نہیں۔') })
        ]));
      });
    } else {
      s = {};
      body = page_group(thing(title.en, null, h('p', { class: 'household-lead', text: x('Nothing to set here.', 'یہاں کچھ مقرر کرنے کو نہیں۔') })));
    }
    return withBar(page(body), saveBar(x('Save', 'محفوظ کریں'), function () {
      var values;
      if (g === 'alerts') {
        values = { urgent: [], daily: [], record: [] };
        s.kinds.forEach(function (k) { values[k.tier].push(k.kind); });
      } else if (g === 'pay') {
        values = { period: s.period, cut: s.cut, floor: s.floorOn ? s.floor : null, ackHours: s.ackHours, advances: s.advances, validFrom: s.validFrom };
      } else { values = clone(s); }
      cmd('save_rule', { group: g, values: values, validFrom: values.validFrom || null }).then(function (r) {
        if (r && r.ok === false) { toast(r.error || x('Could not save', 'محفوظ نہیں ہو سکا')); return; }
        toast(x('Saved ✓', 'محفوظ ✓'));
        finish(params);
      });
    }));
  });
  function page_group(kids) { return h('div', { class: 'household-live' }, kids); }

  /* =====================================================================
   * delegates: People · Record types · Invite · Decisions taken
   * ===================================================================== */
  var RECORD_TYPES = [
    { v: 'attendance', en: 'Attendance', ur: 'حاضری' },
    { v: 'trips', en: 'Trips', ur: 'سفر' },
    { v: 'fuel', en: 'Fuel', ur: 'ایندھن' },
    { v: 'money', en: 'Money', ur: 'رقم' },
    { v: 'documents', en: 'Documents', ur: 'دستاویزات' }
  ];
  reg('delegates', { en: 'Delegates', ur: 'نمائندے' }, function () {
    var v = Q('delegates') || { people: [], decisions: [] };
    if (!local.delegates) { local.delegates = clone(arr(v.people)); }
    var people = local.delegates;
    var decisions = arr(v.decisions).concat(local.decisions).sort(function (a, b) { return String(b.time) < String(a.time) ? -1 : 1; });
    var invName = '';
    return page(live(function (redraw) {
      return h('div', { class: 'household-live' },
        thing(x('People', 'افراد'), null, people.length ? h('div', { class: 'household-tiers' }, people.map(function (p, i) {
          var types = arr(p.types);
          return h('div', { class: 'household-thing', style: 'box-shadow:none;animation:none' },
            h('div', { class: 'household-h' }, h('span', { class: 'household-title', text: '👤 ' + p.name }),
              mark(types.length ? 'ok' : 'neutral', types.length ? types.length + ' ' + x('allowed', 'اجازت') : x('No access', 'رسائی نہیں'))),
            h('span', { class: 'household-lbl', text: x('Can see and decide on', 'دیکھ اور فیصلہ کر سکتا ہے') }),
            RECORD_TYPES.map(function (rt) {
              var on = types.indexOf(rt.v) >= 0;
              return sw(t(rt), null, on, function (val) {
                p.types = val ? types.concat([rt.v]) : types.filter(function (z) { return z !== rt.v; });
                cmd('set_delegate_access', { id: p.id, type: rt.v, granted: val }, true);
                redraw();
              });
            }),
            btn(x('Remove ', 'ہٹائیں ') + p.name, function () {
              confirmSheet({ title: x('Remove this delegate?', 'اس نمائندے کو ہٹائیں؟'), body: p.name + ' ' + x('will lose all access.', 'کی ہر رسائی ختم ہو جائے گی۔'), confirmLabel: x('Remove', 'ہٹائیں'), money: false }).then(function (ok) {
                if (!ok) { return; }
                people.splice(i, 1);
                cmd('revoke_delegate', { id: p.id }, true);
                toast(x('Removed', 'ہٹا دیا'));
                redraw();
              });
            }, 'danger'));
        })) : h('p', { class: 'household-lead', text: x('Nobody else has access. Only you decide.', 'کسی اور کو رسائی نہیں۔ صرف آپ فیصلہ کرتے ہیں۔') })),
        thing(x('Invite someone', 'کسی کو دعوت دیں'), null, [
          field(x('Name', 'نام'), textIn('', function (val) { invName = val; }, x('For example, my brother', 'مثلاً میرا بھائی'))),
          btn(x('Send invite', 'دعوت بھیجیں'), function () {
            if (!invName.trim()) { toast(x('Write a name first', 'پہلے نام لکھیں')); return; }
            var np = { id: newId('dg'), name: invName.trim(), types: [] };
            people.push(np);
            cmd('invite_delegate', { id: np.id, name: np.name }, true);
            toast(x('Invite sent. Choose what they may see.', 'دعوت بھیج دی۔ طے کریں وہ کیا دیکھ سکتے ہیں۔'));
            redraw();
          }, null, 'household-wide')
        ]),
        thing(x('Decisions taken', 'کیے گئے فیصلے'), null, decisions.length ? h('div', { class: 'household-tiers' }, decisions.map(function (d) {
          return row({ icon: '✔️', title: t(d.what), sub: (d.who || '—') + ' · ' + fmtDateTime(d.time) });
        })) : h('p', { class: 'household-lead', text: x('No delegate has decided anything yet.', 'ابھی کسی نمائندے نے کوئی فیصلہ نہیں کیا۔') })));
    }));
  });

  /* =====================================================================
   * export: What is exported · Filters · Export
   * ===================================================================== */
  reg('export', { en: 'Export', ur: 'برآمد' }, function (params) {
    var v = Q('export') || {};
    var vehicles = arr((Q('hh-car') || {}).vehicles);
    var drv = (Q('hh-driver') || {}).name || ((Q('household') || {}).driver || {}).name || null;
    var s = {
      what: ['attendance', 'money'], range: 'month', format: 'csv',
      vehicle: params.vehicle || null, driver: params.driver || null
    };
    var WHAT = arr(v.what).length ? v.what.map(function (w) { return { v: w.id || w.v, en: t(w.label) || w.en, ur: t(w.label) || w.ur }; }) : RECORD_TYPES.concat([{ v: 'ledger', en: 'Ledger', ur: 'کھاتہ' }]);
    var busy = false;
    return page(live(function (redraw) {
      return h('div', { class: 'household-live' },
        thing(x('What is exported', 'کیا برآمد ہوگا'), s.what.length + '', [
          chips(WHAT.map(function (w) { return { v: w.v, label: t(w) }; }), s.what, function (val) {
            var i = s.what.indexOf(val); if (i >= 0) { s.what.splice(i, 1); } else { s.what.push(val); } redraw();
          }, true),
          seg([{ v: 'month', label: x('This month', 'یہ مہینہ') }, { v: 'quarter', label: x('3 months', '3 مہینے') }, { v: 'all', label: x('Everything', 'سب کچھ') }], s.range, function (val) { s.range = val; redraw(); })
        ]),
        thing(x('Only for', 'صرف'), null, [
          vehicles.length ? h('div', { class: 'household-tiers' }, h('span', { class: 'household-lbl', text: x('Car', 'گاڑی') }),
            chips([{ v: null, label: x('All cars', 'تمام گاڑیاں') }].concat(vehicles.map(function (c) { return { v: c.id, label: c.name }; })), s.vehicle, function (val) { s.vehicle = val; redraw(); })) : null,
          drv ? h('div', { class: 'household-tiers' }, h('span', { class: 'household-lbl', text: x('Driver', 'ڈرائیور') }),
            chips([{ v: null, label: x('All drivers', 'تمام ڈرائیور') }, { v: drv, label: drv }], s.driver, function (val) { s.driver = val; redraw(); })) : null,
          seg([{ v: 'csv', label: 'CSV' }, { v: 'pdf', label: 'PDF' }], s.format, function (val) { s.format = val; redraw(); })
        ]),
        thing(null, null, [
          btn(busy ? x('Preparing…', 'تیار ہو رہا ہے…') : '📤 ' + x('Export', 'برآمد کریں'), function () {
            if (busy) { return; }
            if (!s.what.length) { toast(x('Choose what to export', 'چنیں کیا برآمد کرنا ہے')); return; }
            busy = true; redraw();
            cmd('export_records', { what: s.what, range: s.range, vehicle: s.vehicle, driver: s.driver, format: s.format }, true).then(function () {
              setTimeout(function () {
                busy = false;
                var name = 'my-driver-' + today() + (s.vehicle ? '-' + s.vehicle : '') + '.' + s.format;
                downloadFile(name, s);
                toast(x('Exported ', 'برآمد ہو گیا ') + name + ' ✓');
                redraw();
              }, 700);
            });
          }, null, 'household-wide')
        ], true));
    }));
  });
  function downloadFile(name, s) {
    try {
      var rows = [['record', 'range', 'vehicle', 'driver']].concat(s.what.map(function (w) { return [w, s.range, s.vehicle || 'all', s.driver || 'all']; }));
      var text = s.format === 'csv' ? rows.map(function (r) { return r.join(','); }).join('\n') : 'My Driver export (sample)\n' + rows.map(function (r) { return r.join(' | '); }).join('\n');
      var blob = new Blob([text], { type: s.format === 'csv' ? 'text/csv' : 'text/plain' });
      var a = document.createElement('a');
      a.href = URL.createObjectURL(blob);
      a.download = name;
      document.body.appendChild(a);
      a.click();
      setTimeout(function () { URL.revokeObjectURL(a.href); a.remove(); }, 500);
    } catch (e) { /* the toast still tells the story */ }
  }

  /* =====================================================================
   * breach: Breach notices (PRV-019). What happens if the household's data leaks, and the breach records the app holds.
   * ===================================================================== */
  reg('breach', { en: 'Breach notices', ur: 'خلاف ورزی کے نوٹس' }, function () {
    var v = Q('hh-rules');
    if (!v) { return loadingNeutral(); }
    var list = arr(v.breaches);
    var STATE = {
      open: { tone: 'warn', en: 'Notices due', ur: 'نوٹس باقی' },
      overdue: { tone: 'urgent', en: 'Overdue', ur: 'مقررہ وقت گزر گیا' },
      notified: { tone: 'ok', en: 'Everyone told', ur: 'سب کو بتا دیا گیا' }
    };
    return page([
      thing(x('If your data is ever exposed', 'اگر آپ کا ڈیٹا کبھی لیک ہو'), null, [
        h('p', { class: 'household-lead', text: x('You and your driver are told within 72 hours of the day it is found, and the app keeps a record of it here.', 'پتا چلنے کے 72 گھنٹوں کے اندر آپ اور ڈرائیور کو بتایا جاتا ہے، اور ایپ یہاں اس کا ریکارڈ رکھتی ہے۔') })
      ]),
      thing(x('Breach records', 'خلاف ورزی کے ریکارڈ'), null, list.length ? h('div', { class: 'household-tiers' }, list.map(function (b) {
        var st = STATE[b.state] || STATE.open;
        return row({ icon: '🛡️', title: x('Found ', 'پتا چلا ') + fmtDateTime(b.detectedAt), sub: x('Tell everyone by ', 'سب کو بتانے کی حد ') + fmtDateTime(b.notifyBy) + (b.notifiedAt ? ' · ' + x('told ', 'بتایا ') + fmtDateTime(b.notifiedAt) : ''), mark: mark(st.tone, t(st)) });
      })) : h('p', { class: 'household-lead', text: x('No breach has been found.', 'کوئی خلاف ورزی نہیں ملی۔') }))
    ]);
  });

  /* =====================================================================
   * recovery: 3 paths
   * ===================================================================== */
  reg('recovery', { en: 'Recover my account', ur: 'اکاؤنٹ کی بحالی' }, function () {
    var open = null, status = {};
    return page(live(function (redraw) {
      function path(id, icon, title, sub, body) {
        var isOpen = open === id;
        return h('div', { class: 'household-thing' },
          row({ icon: icon, title: title, sub: sub, mark: status[id] === 'ok' ? mark('ok', x('Done', 'مکمل')) : null, onTap: function () { open = isOpen ? null : id; redraw(); } }),
          isOpen ? body : null);
      }
      var code = '';
      return h('div', { class: 'household-live' },
        h('p', { class: 'household-lead', text: x('Lost your phone? Pick the way that fits. Your records stay safe.', 'فون کھو گیا؟ جو طریقہ مناسب ہو چنیں۔ آپ کے ریکارڈ محفوظ رہتے ہیں۔') }),
        path('passkey', '🔐', x('Synced passkey', 'سنک شدہ پاس کی'), x('Your new phone already has it', 'نئے فون میں پہلے سے ہے'), h('div', { class: 'household-tiers' },
          h('p', { class: 'household-lead', text: x('Open My Driver on the new phone and sign in with your fingerprint or screen lock.', 'نئے فون پر مائی ڈرائیور کھولیں اور فنگر پرنٹ یا سکرین لاک سے سائن اِن کریں۔') }),
          btn(x('I have signed in', 'میں سائن اِن ہو گیا'), function () { status.passkey = 'ok'; toast(x('Welcome back ✓', 'خوش آمدید ✓')); redraw(); }))),
        path('device', '📱', x('Second device', 'دوسرا آلہ'), x('Approve from another signed-in phone', 'سائن اِن دوسرے فون سے منظور کریں'), h('div', { class: 'household-tiers' },
          status.device === 'wait' ? h('div', { class: 'household-hero' }, h('div', { class: 'household-spin', 'aria-hidden': 'true' }), h('span', { class: 'household-lead', text: x('Waiting for approval on your other phone…', 'دوسرے فون پر منظوری کا انتظار…') })) : h('p', { class: 'household-lead', text: x('We send a request to your other phone. Tap approve there.', 'ہم آپ کے دوسرے فون کو درخواست بھیجتے ہیں۔ وہاں منظور کریں۔') }),
          status.device === 'wait' ? null : btn(x('Send request', 'درخواست بھیجیں'), function () {
            status.device = 'wait'; redraw();
            setTimeout(function () { status.device = 'ok'; toast(x('Approved on the other phone ✓', 'دوسرے فون پر منظور ✓')); redraw(); }, 2200);
          }))),
        path('code', '🧾', x('Recovery code', 'بحالی کوڈ'), x('The code you saved at sign-up', 'سائن اپ پر محفوظ کیا گیا کوڈ'), h('div', { class: 'household-tiers' },
          field(x('Recovery code', 'بحالی کوڈ'), textIn('', function (v) { code = v; }, 'XXXX-XXXX-XXXX')),
          btn(x('Check code', 'کوڈ جانچیں'), function () {
            if (code.replace(/[^a-z0-9]/gi, '').length < 8) { toast(x('The code is too short', 'کوڈ بہت چھوٹا ہے')); return; }
            status.code = 'ok'; toast(x('Code accepted ✓', 'کوڈ قبول ✓')); redraw();
          }))));
    }));
  });

  /* =====================================================================
   * end-employment: Settlement lines · Loan remainder choice · Confirm
   * ===================================================================== */
  reg('end-employment', { en: 'End employment', ur: 'ملازمت کا خاتمہ' }, function (params) {
    var v = Q('end-employment') || {};
    var lines = arr(v.lines);
    var loan = v.loan || (arr((Q('balances') || {}).loans)[0]) || null;
    var out = loan ? (loan.outstanding != null ? loan.outstanding : v.loanRemainder) : v.loanRemainder;
    if (!lines.length) {
      lines = [{ label: { en: 'Pay up to the last day', ur: 'آخری دن تک تنخواہ' }, amount: null }, { label: { en: 'Unpaid leave and deductions', ur: 'بلا تنخواہ چھٹی اور کٹوتیاں' }, amount: null }];
    }
    var s = { choice: 'whole', lastDay: today() };
    return withBar(page(live(function (redraw) {
      var total = lines.reduce(function (a, l) { return a + (l.amount || 0); }, 0);
      var anyNull = lines.some(function (l) { return l.amount == null; });
      return h('div', { class: 'household-live' },
        thing(x('Final settlement', 'حتمی حساب'), null, [
          field(x('Last working day', 'آخری کام کا دن'), textIn(s.lastDay, function (val) { s.lastDay = val; }, '', 'date')),
          h('div', { class: 'household-tiers' }, lines.map(function (l, i) {
            return h('div', { class: 'household-kv' }, h('span', null, (i + 1) + '. ' + t(l.label)), h('b', null, money(l.amount)));
          })),
          anyNull ? h('p', { class: 'household-small', text: x('Some amounts are not known yet.', 'کچھ رقوم ابھی معلوم نہیں۔') }) : h('div', { class: 'household-kv' }, h('span', null, x('Total', 'کل')), h('b', null, money(total)))
        ]),
        thing(x('Loan that is left', 'باقی قرض'), out != null ? money(out) : null, out ? [
          h('p', { class: 'household-lead', text: x('How should the rest be settled?', 'باقی رقم کیسے طے ہو؟') }),
          seg([{ v: 'whole', label: x('Take it all now', 'ابھی سب لیں') }, { v: 'instalments', label: x('Keep instalments', 'قسطیں جاری رکھیں') }], s.choice, function (val) { s.choice = val; redraw(); }),
          note('info', s.choice === 'whole' ? x('The rest is taken from the final pay, within your pay floor.', 'باقی رقم حتمی تنخواہ سے لی جاتی ہے، کم از کم حد کے اندر۔') : x('The plan continues as agreed. The driver keeps paying after leaving.', 'منصوبہ طے شدہ طریقے سے جاری رہتا ہے۔'))
        ] : h('p', { class: 'household-lead', text: loan ? x('No loan is left.', 'کوئی قرض باقی نہیں۔') : x('No loan on record.', 'کوئی قرض ریکارڈ میں نہیں۔') })),
        thing(x('Confirm', 'تصدیق'), null, h('p', { class: 'household-lead', text: x('The driver loses access to your records after the last day. Their history stays with you.', 'آخری دن کے بعد ڈرائیور آپ کے ریکارڈ نہیں دیکھ سکے گا۔ تاریخ آپ کے پاس رہتی ہے۔') })));
    })), saveBar(x('End employment', 'ملازمت ختم کریں'), function () {
      confirmSheet({ title: x('End employment?', 'ملازمت ختم کریں؟'), body: x('This settles the final pay and closes the contract. It cannot be undone.', 'اس سے حتمی تنخواہ طے ہو کر معاہدہ بند ہو جاتا ہے۔ واپس نہیں ہو سکتا۔'), confirmLabel: x('End employment', 'ملازمت ختم کریں'), money: true }).then(function (ok) {
        if (!ok) { return; }
        cmd('end_employment', { lastDay: s.lastDay, loanChoice: s.choice, loanRemainder: s.choice }).then(function (r) {
          if (r && r.ok === false) { toast(r.error || x('Could not finish', 'مکمل نہیں ہو سکا')); return; }
          toast(x('Employment ended', 'ملازمت ختم ہو گئی'));
          if (window.MD && MD.tab) { MD.tab('household'); } else { back(); }
        });
      });
    }));
  });

  /* =====================================================================
   * spot-check: Camera · Reading
   * ===================================================================== */
  reg('spot-check', { en: 'Odometer check', ur: 'اوڈو میٹر کی جانچ' }, function () {
    var v = Q('spot-check') || {};
    var cars = arr((Q('hh-car') || {}).vehicles);
    var car = cars[0] || {};
    var last = v.lastKm != null ? v.lastKm : (v.km != null ? v.km : 48210);
    var s = { step: 'intro', read: v.read != null ? v.read : last + 37, typed: '' };
    s.typed = String(s.read);
    return page(live(function (redraw) {
      var flash = h('div', { class: 'household-flash', 'aria-hidden': 'true' });
      var cam;
      if (s.step === 'intro') {
        cam = h('div', { class: 'household-cam' },
          h('div', { style: 'font-size:var(--fs-xl)', 'aria-hidden': 'true' }, '📷'),
          h('p', { class: 'household-lead', style: 'color:var(--c-bg)', text: x('Photograph the odometer on the dashboard. The number is read for you.', 'ڈیش بورڈ پر اوڈو میٹر کی تصویر لیں۔ نمبر آپ کے لیے پڑھا جاتا ہے۔') }),
          btn(x('Open camera', 'کیمرہ کھولیں'), function () {
            var go2 = function () { s.step = 'camera'; redraw(); };
            if (window.MD && MD.notice) { MD.notice({ title: x('Camera', 'کیمرہ'), body: x('We use the camera only for this one photo of the odometer.', 'کیمرہ صرف اوڈو میٹر کی اس ایک تصویر کے لیے استعمال ہوتا ہے۔') }).then(go2, go2); } else { go2(); }
          }));
      } else if (s.step === 'camera') {
        cam = h('div', { class: 'household-cam' }, flash,
          h('span', { class: 'household-small', style: 'color:var(--c-bg)', text: x('Line the dial up in the frame', 'ڈائل کو فریم میں رکھیں') }),
          h('div', { class: 'household-dial', 'aria-hidden': 'true' }, '— — — — — —'),
          btn('◉ ' + x('Take photo', 'تصویر لیں'), function () {
            flash.classList.add('household-on');
            setTimeout(function () { s.step = 'reading'; redraw(); }, 380);
          }, '2'));
      } else {
        cam = h('div', { class: 'household-cam household-pop' },
          h('span', { class: 'household-small', style: 'color:var(--c-bg)', text: x('Read from the photo', 'تصویر سے پڑھا گیا') }),
          h('div', { class: 'household-dial' }, String(s.read)),
          h('span', { class: 'household-small', style: 'color:var(--c-bg)', text: '✓ ' + x('Photo kept as proof', 'تصویر ثبوت کے طور پر محفوظ') }));
      }
      var diff = s.typed !== '' && Number(s.typed) !== Number(s.read);
      return h('div', { class: 'household-live' },
        thing(x('Camera', 'کیمرہ'), car.name || null, cam),
        thing(x('Reading', 'ریڈنگ'), null, s.step === 'reading' ? [
          field(x('Kilometres on the dial', 'ڈائل پر کلومیٹر'), textIn(s.typed, function (val) { s.typed = val; }, '', 'number')),
          h('div', { class: 'household-kv' }, h('span', null, x('Last known', 'آخری معلوم')), h('b', null, last + ' km')),
          note(diff ? 'warn' : 'ok', diff ? x('What you typed differs from what was read. Both are kept.', 'آپ کا لکھا اور پڑھا گیا مختلف ہیں۔ دونوں محفوظ ہوتے ہیں۔') : x('Typed and read match.', 'لکھا اور پڑھا گیا ایک ہیں۔')),
          btn(x('Save reading', 'ریڈنگ محفوظ کریں'), function () {
            if (s.typed === '' || isNaN(Number(s.typed))) { toast(x('Type the number on the dial', 'ڈائل کا نمبر لکھیں')); return; }
            cmd('save_spot_check', { vehicleId: car.id || null, typed: Number(s.typed), read: s.read }, true);
            toast(x('Reading saved ✓', 'ریڈنگ محفوظ ✓'));
            back();
          }, null, 'household-wide')
        ] : h('p', { class: 'household-lead', text: x('Take the photo first.', 'پہلے تصویر لیں۔') })));
    }));
  });
})();

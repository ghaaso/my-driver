/* My Driver owner-UI prototype: shared builders (MD.ui) and formatters (MD.fmt).
   Loaded after shell.js. Every builder returns an element. Text arguments may be a string,
   a {en, ur} pair, a number, an element, or an array of those. */
(function () {
  'use strict';

  var MD = window.MD;
  var h = MD.h;
  var SVGNS = 'http://www.w3.org/2000/svg';

  /* ---------------------------------------------------------------- strings (Urdu is a draft) */
  var S = {
    markNone: { en: 'Nothing to check', ur: 'دیکھنے کو کچھ نہیں' },
    markUrgent: { en: 'Needs you now', ur: 'ابھی آپ کی ضرورت ہے' },
    markDaily: { en: 'In today’s digest', ur: 'آج کے خلاصے میں' },
    markRecord: { en: 'Recorded', ur: 'ریکارڈ ہو گیا' },
    markOk: { en: 'Done', ur: 'مکمل' },
    markNeutral: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    start: { en: 'Start', ur: 'شروع کریں' },
    waiting: { en: 'Waiting', ur: 'انتظار میں' },
    done: { en: 'Done', ur: 'مکمل' },
    stepOf: { en: 'Step', ur: 'مرحلہ' },
    of: { en: 'of', ur: 'از' },
    saving: { en: 'Saving…', ur: 'محفوظ ہو رہا ہے…' },
    waitSync: { en: 'Waiting to sync', ur: 'بھیجنے کا انتظار' },
    offline: { en: 'You’re offline. Your records are safe on this phone.', ur: 'آپ آف لائن ہیں۔ آپ کا ریکارڈ اس فون پر محفوظ ہے۔' },
    lastUpdated: { en: 'Last updated', ur: 'آخری اپ ڈیٹ' },
    notKnown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    justNow: { en: 'just now', ur: 'ابھی' },
    minAgo: { en: 'min ago', ur: 'منٹ پہلے' },
    hAgo: { en: 'h ago', ur: 'گھنٹے پہلے' },
    daysAgo: { en: 'days ago', ur: 'دن پہلے' },
    am: { en: 'am', ur: 'صبح' },
    pm: { en: 'pm', ur: 'شام' },
    min: { en: 'min', ur: 'منٹ' },
    hr: { en: 'h', ur: 'گھنٹہ' }
  };
  var MONTHS = {
    en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    ur: ['جنوری', 'فروری', 'مارچ', 'اپریل', 'مئی', 'جون', 'جولائی', 'اگست', 'ستمبر', 'اکتوبر', 'نومبر', 'دسمبر']
  };
  var WEEKDAYS = {
    en: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
    ur: ['اتوار', 'پیر', 'منگل', 'بدھ', 'جمعرات', 'جمعہ', 'ہفتہ']
  };

  /* ---------------------------------------------------------------- formatters */
  function parseIso(s) {
    var m = /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2}))?/.exec(String(s || ''));
    if (!m) return null;
    return { y: +m[1], mo: +m[2], d: +m[3], hh: m[4] == null ? null : +m[4], mm: m[5] == null ? null : +m[5] };
  }
  function group3(n) { return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ','); }

  MD.fmt = {
    /* "Rs 25,000"; null is "-" (unknown is never zero); negative is "-Rs 1,500" */
    money: function (n) {
      if (n == null || isNaN(n)) return '–';
      var neg = n < 0;
      var v = Math.abs(Math.round(n));
      return (neg ? '−' : '') + 'Rs ' + group3(v);
    },
    number: function (n) { return n == null || isNaN(n) ? '–' : group3(n); },
    time: function (iso) {
      var p = parseIso(iso);
      if (!p || p.hh == null) return '–';
      var ap = p.hh >= 12 ? MD.t(S.pm) : MD.t(S.am);
      var h12 = p.hh % 12; if (h12 === 0) h12 = 12;
      return h12 + ':' + (p.mm < 10 ? '0' : '') + p.mm + ' ' + ap;
    },
    date: function (iso) {
      var p = parseIso(iso);
      if (!p) return '–';
      return p.d + ' ' + MONTHS[MD.lang === 'ur' ? 'ur' : 'en'][p.mo - 1] + ' ' + p.y;
    },
    dateShort: function (iso) {
      var p = parseIso(iso);
      if (!p) return '–';
      var wd = new Date(Date.UTC(p.y, p.mo - 1, p.d)).getUTCDay();
      var L = MD.lang === 'ur' ? 'ur' : 'en';
      return WEEKDAYS[L][wd] + ' ' + p.d + ' ' + MONTHS[L][p.mo - 1];
    },
    dateTime: function (iso) { return MD.fmt.date(iso) + ', ' + MD.fmt.time(iso); },
    duration: function (min) {
      if (min == null || isNaN(min)) return '–';
      var hh = Math.floor(min / 60), mm = Math.round(min % 60);
      if (hh === 0) return mm + ' ' + MD.t(S.min);
      return hh + ' ' + MD.t(S.hr) + (mm ? ' ' + mm + ' ' + MD.t(S.min) : '');
    },
    ago: function (min) {
      if (min == null) return MD.t(S.notKnown);
      if (min < 1) return MD.t(S.justNow);
      if (min < 60) return Math.round(min) + ' ' + MD.t(S.minAgo);
      if (min < 1440) return Math.round(min / 60) + ' ' + MD.t(S.hAgo);
      return Math.round(min / 1440) + ' ' + MD.t(S.daysAgo);
    }
  };

  /* ---------------------------------------------------------------- icons used by marks */
  function svg(inner, cls) {
    var s = document.createElementNS(SVGNS, 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('aria-hidden', 'true');
    s.setAttribute('focusable', 'false');
    s.setAttribute('class', 'md-ico' + (cls ? ' ' + cls : ''));
    s.innerHTML = inner;
    return s;
  }
  var MARKS = {
    none: '<circle cx="12" cy="12" r="9"/><path d="M8 12.5l3 3 5-6"/>',
    ok: '<circle cx="12" cy="12" r="9"/><path d="M8 12.5l3 3 5-6"/>',
    urgent: '<circle class="md-fill" cx="12" cy="12" r="10"/><path class="md-fg" d="M12 7v6.5M12 17v.1" stroke-width="2.6"/>',
    daily: '<circle cx="12" cy="12" r="9"/><path class="md-fill" d="M12 3a9 9 0 0 0 0 18z"/>',
    record: '<rect x="4" y="4" width="16" height="16" rx="3"/><path d="M8 12h8"/>',
    neutral: '<circle cx="12" cy="12" r="9" stroke-dasharray="3.2 3"/><path d="M8.5 12h7"/>'
  };
  var MARK_WORD = { none: S.markNone, urgent: S.markUrgent, daily: S.markDaily, record: S.markRecord, ok: S.markOk, neutral: S.markNeutral };
  function toneOf(t) { return MARKS[t] ? t : 'none'; }

  function txt(x) { return MD.isDict(x) ? MD.t(x) : x; }
  function isSimple(x) { return typeof x === 'string' || typeof x === 'number'; }

  var ui = MD.ui = {};

  /* statusMark(tone, label): icon + word. label '' means icon only (with an accessible name).
     label omitted means the default word of the tone. */
  ui.statusMark = function (tone, label) {
    tone = toneOf(tone);
    var word = label === undefined || label === null ? MD.t(MARK_WORD[tone]) : (label === '' ? '' : MD.t(label));
    var el = h('span', { class: 'md-mark md-mark--' + tone + ' md-tone-' + tone });
    var ico = svg(MARKS[tone]);
    if (word === '') { el.setAttribute('role', 'img'); el.setAttribute('aria-label', MD.t(MARK_WORD[tone])); }
    el.appendChild(ico);
    if (word !== '') el.appendChild(h('span', { class: 'md-mark__word' }, word));
    return el;
  };

  /* countBadge(n, tone): hidden at 0, "-" when unknown, "99+" above 99 */
  ui.countBadge = function (n, tone) {
    var cls = 'md-badge' + (tone && tone !== 'none' && tone !== 'neutral' ? ' md-badge--' + tone : '');
    var b = h('span', { class: cls });
    if (n == null) { b.textContent = '–'; b.setAttribute('aria-label', MD.t(S.notKnown)); return b; }
    if (n <= 0) { b.hidden = true; return b; }
    b.textContent = n > 99 ? '99+' : String(n);
    return b;
  };

  function pressable(el, onTap) {
    if (!onTap) return el;
    el.classList.add('md-pressable');
    el.setAttribute('role', 'button');
    el.setAttribute('tabindex', '0');
    el.addEventListener('click', function (ev) { onTap(ev); });
    el.addEventListener('keydown', function (ev) {
      if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); onTap(ev); }
    });
    return el;
  }

  /* card({title, body, tone, onTap}) */
  ui.card = function (o) {
    o = o || {};
    var tone = o.tone && o.tone !== 'none' ? toneOf(o.tone) : null;
    var el = h('div', { class: 'md-card' + (o.onTap ? ' md-card--tap' : '') + (tone ? ' md-card--tone md-tone-' + tone : '') });
    if (o.title != null || tone) {
      var head = h('div', { class: 'md-card__head' });
      if (tone) head.appendChild(ui.statusMark(tone, ''));
      if (o.title != null) head.appendChild(h('div', { class: 'md-card__title md-card__titletext' }, o.title));
      el.appendChild(head);
    }
    if (o.body != null) el.appendChild(h('div', { class: 'md-card__body' }, o.body));
    if (o.onTap) el.appendChild(h('span', { class: 'md-card__chev' }, [MD.icon('chevron')]));
    return pressable(el, o.onTap);
  };

  /* button({label, kind: 'primary'|'secondary', onTap}); extras: tertiary, destructive, full, disabled, reason */
  ui.button = function (o) {
    o = o || {};
    var kind = o.destructive ? 'destructive' : (o.kind || 'primary');
    var b = h('button', { type: 'button', class: 'md-btn md-btn--' + kind + (o.full ? ' md-btn--full' : '') });
    var labelNode = h('span', null, o.label);
    b.appendChild(labelNode);
    var original = o.label;
    if (o.disabled) { b.disabled = true; b.setAttribute('aria-disabled', 'true'); }
    b.addEventListener('click', function (ev) {
      if (b.disabled || !o.onTap) return;
      var r;
      try { r = o.onTap(ev); } catch (e) { if (window.console) console.error(e); return; }
      if (r && typeof r.then === 'function') {
        b.disabled = true;
        labelNode.textContent = MD.t(S.saving);
        var restore = function () { b.disabled = !!o.disabled; labelNode.textContent = ''; MD.append(labelNode, original); };
        r.then(restore, restore);
      }
    });
    if (o.disabled && o.reason) {
      var wrap = h('div', null, [b, h('span', { class: 'md-btn__reason' }, o.reason)]);
      if (o.full) wrap.style.width = '100%';
      return wrap;
    }
    return b;
  };

  /* chainStep({title, sub, state, onTap}); extras: n, cta */
  ui.chainStep = function (o) {
    o = o || {};
    var state = o.state === 'waiting' || o.state === 'done' ? o.state : 'available';
    var el = h('div', { class: 'md-card md-chain md-chain--' + state });
    var disc = h('span', { class: 'md-chain__disc' });
    if (state === 'done') disc.appendChild(MD.icon('tick')); else disc.textContent = o.n != null ? String(o.n) : '•';
    var txtBox = h('div', { class: 'md-chain__txt' }, [h('div', { class: 'md-chain__title' }, o.title)]);
    if (o.sub != null) txtBox.appendChild(h('div', { class: 'md-chain__sub' }, o.sub));
    el.appendChild(h('div', { class: 'md-chain__top' }, [disc, txtBox]));
    if (state === 'available') {
      el.appendChild(ui.button({ label: o.cta || S.start, kind: 'primary', full: true, onTap: o.onTap }));
    } else if (state === 'waiting') {
      el.appendChild(ui.statusMark('neutral', S.waiting));
    } else {
      el.appendChild(ui.statusMark('ok', S.done));
    }
    if (o.onTap && state !== 'available') pressable(el, o.onTap);
    return el;
  };

  function markEl(m) {
    if (m == null || m === false) return null;
    if (MD.isNode(m)) return m;
    if (typeof m === 'string') return ui.statusMark(m, '');
    if (m && m.tone) return ui.statusMark(m.tone, m.label === undefined ? '' : m.label);
    return null;
  }

  /* listRow({title, sub, mark, onTap}); extras: value, pending */
  ui.listRow = function (o) {
    o = o || {};
    var row = h('div', { class: 'md-row' });
    var mk = markEl(o.mark);
    if (mk) row.appendChild(mk);
    var main = h('div', { class: 'md-row__main' }, [h('div', { class: 'md-row__title' }, o.title)]);
    var subBits = [];
    if (o.sub != null) subBits.push(o.sub);
    if (o.pending) subBits.push(MD.t(S.waitSync));
    if (subBits.length) {
      var sub = h('div', { class: 'md-row__sub' });
      subBits.forEach(function (b, i) { if (i) sub.appendChild(document.createTextNode(' · ')); MD.append(sub, b); });
      main.appendChild(sub);
    }
    row.appendChild(main);
    if (o.value != null) row.appendChild(h('span', { class: 'md-row__val' }, [h('bdi', null, o.value)]));
    if (o.onTap) row.appendChild(h('span', { class: 'md-row__chev' }, [MD.icon('chevron')]));
    return pressable(row, o.onTap);
  };

  /* timelineRow({time, title, sub, mark}); extras: state 'past'|'now'|'pending', onTap */
  ui.timelineRow = function (o) {
    o = o || {};
    var tone = 'neutral';
    if (typeof o.mark === 'string') tone = toneOf(o.mark);
    else if (o.mark && o.mark.tone) tone = toneOf(o.mark.tone);
    var el = h('div', { class: 'md-tl md-tl--' + (o.state || 'past') + ' md-tone-' + tone + (o.onTap ? ' md-tl--tap' : '') });
    el.appendChild(h('div', { class: 'md-tl__rail' }, [h('span', { class: 'md-tl__node' })]));
    var main = h('div', { class: 'md-tl__main' });
    if (o.time != null) main.appendChild(h('div', { class: 'md-tl__time' }, o.time));
    var titleRow = h('div', { class: 'md-tl__title' });
    var mk = (o.mark && typeof o.mark === 'object' && !MD.isNode(o.mark) && o.mark.label) ? ui.statusMark(o.mark.tone, o.mark.label) : null;
    MD.append(titleRow, o.title);
    main.appendChild(titleRow);
    if (o.sub != null) main.appendChild(h('div', { class: 'md-tl__sub' }, o.sub));
    if (mk) main.appendChild(mk);
    el.appendChild(main);
    return pressable(el, o.onTap);
  };

  /* stepper(steps, current): steps are strings or {en, ur}; current is 0-based (>= length means all done) */
  ui.stepper = function (steps, current) {
    steps = steps || [];
    current = current == null ? 0 : current;
    var list = h('ol', { class: 'md-stepper__list' });
    steps.forEach(function (st, i) {
      var cls = 'md-stepper__item' + (i < current ? ' is-done' : (i === current ? ' is-current' : ''));
      var node = h('span', { class: 'md-stepper__node' });
      if (i < current) node.appendChild(MD.icon('tick')); else node.textContent = String(i + 1);
      var li = h('li', { class: cls, 'aria-current': i === current ? 'step' : null }, [node, h('span', { class: 'md-stepper__lbl' }, st)]);
      list.appendChild(li);
    });
    var el = h('div', { class: 'md-stepper' }, [list]);
    if (current < steps.length) {
      var cap = h('div', { class: 'md-stepper__cap' });
      cap.appendChild(document.createTextNode(MD.t(S.stepOf) + ' '));
      cap.appendChild(h('bdi', null, (current + 1) + ' ' + MD.t(S.of) + ' ' + steps.length));
      cap.appendChild(document.createTextNode(': '));
      MD.append(cap, steps[current]);
      el.appendChild(cap);
    }
    return el;
  };

  /* emptyState({title, body}); extras: tone 'ok'|'neutral', action {label, onTap} */
  ui.emptyState = function (o) {
    o = o || {};
    var tone = o.tone === 'ok' ? 'ok' : 'neutral';
    var el = h('div', { class: 'md-empty' });
    el.appendChild(svg(MARKS[tone === 'ok' ? 'ok' : 'neutral'], 'md-empty__glyph md-tone-' + tone));
    if (o.title != null) el.appendChild(h('div', { class: 'md-empty__title' }, o.title));
    if (o.body != null) el.appendChild(h('div', { class: 'md-empty__body' }, o.body));
    if (o.action && o.action.label) el.appendChild(ui.button({ label: o.action.label, kind: 'primary', onTap: o.action.onTap }));
    return el;
  };

  /* offlineBanner(lastSync): lastSync is minutes since the last sync, a string, or null */
  ui.offlineBanner = function (lastSync) {
    var when = typeof lastSync === 'number' ? MD.fmt.ago(lastSync) : (lastSync == null ? MD.t(S.notKnown) : txt(lastSync));
    var el = h('div', { class: 'md-offline', 'aria-live': 'polite' });
    el.appendChild(ui.statusMark('neutral', ''));
    el.appendChild(h('div', null, [
      h('div', null, S.offline),
      h('div', { class: 'md-offline__sub' }, MD.t(S.lastUpdated) + ' ' + when)
    ]));
    return el;
  };

  /* section(title, children) */
  ui.section = function (title, children) {
    var el = h('section', { class: 'md-section' });
    if (title != null && title !== '') el.appendChild(h('h2', { class: 'md-section__title' }, title));
    el.appendChild(h('div', { class: 'md-section__body' }, children));
    return el;
  };

  /* rows(children): groups list rows in one rounded block (extra helper) */
  ui.rows = function (children) { return h('div', { class: 'md-rows' }, children); };
})();

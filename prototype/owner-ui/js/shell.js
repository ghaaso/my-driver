/* My Driver owner-UI prototype: shell (frame, router, overlays, switcher).
   Defines window.MD. Pages register with MD.registerPage and call MD.go, MD.back, MD.tab, etc.
   Classic script, no modules, so it opens from file://. */
(function () {
  'use strict';

  var MD = window.MD = window.MD || {};
  MD.lang = 'en';
  MD.stateName = 'ordinaryDay';
  MD.pages = {};

  /* ---------------------------------------------------------------- helpers */
  function isNode(x) { return !!x && typeof x === 'object' && typeof x.nodeType === 'number'; }
  function isDict(x) { return !!x && typeof x === 'object' && !isNode(x) && !Array.isArray(x) && ('en' in x || 'ur' in x); }
  MD.isNode = isNode;
  MD.isDict = isDict;

  MD.t = function (d) {
    if (d == null) return '';
    if (typeof d !== 'object') return String(d);
    return d[MD.lang] || d.en || '';
  };

  MD.append = function (parent, c) {
    if (c == null || c === false) return parent;
    if (Array.isArray(c)) { for (var i = 0; i < c.length; i++) MD.append(parent, c[i]); return parent; }
    if (isNode(c)) { parent.appendChild(c); return parent; }
    if (isDict(c)) { parent.appendChild(document.createTextNode(MD.t(c))); return parent; }
    parent.appendChild(document.createTextNode(String(c)));
    return parent;
  };

  MD.h = function (tag, attrs, kids) {
    var e = document.createElement(tag);
    if (attrs) {
      for (var k in attrs) {
        if (!Object.prototype.hasOwnProperty.call(attrs, k)) continue;
        var v = attrs[k];
        if (v == null || v === false) continue;
        if (k === 'class') e.className = v;
        else if (k === 'text') e.textContent = v;
        else if (k.slice(0, 2) === 'on' && typeof v === 'function') e.addEventListener(k.slice(2), v);
        else if (v === true) e.setAttribute(k, '');
        else e.setAttribute(k, v);
      }
    }
    if (kids != null) MD.append(e, kids);
    return e;
  };
  var h = MD.h;

  var SVGNS = 'http://www.w3.org/2000/svg';
  var ICONS = {
    home: '<path d="M4 11l8-7 8 7v9a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z"/>',
    day: '<rect x="4" y="5" width="16" height="15" rx="2"/><path d="M4 10h16M9 3v4M15 3v4"/>',
    money: '<rect x="3" y="6" width="18" height="12" rx="2"/><circle cx="12" cy="12" r="2.5"/>',
    household: '<circle cx="9" cy="8" r="3"/><path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6"/><path d="M16 5a3 3 0 0 1 0 6M18 14c2 .8 3 2.6 3 6"/>',
    back: '<path d="M15 5l-7 7 7 7"/>',
    chevron: '<path d="M9 5l7 7-7 7"/>',
    close: '<path d="M6 6l12 12M18 6L6 18"/>',
    tick: '<path d="M5 12.5l4.5 4.5L19 7"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    backspace: '<path d="M21 5H9l-6 7 6 7h12z"/><path d="M13 9l4 6M17 9l-4 6"/>',
    inbox: '<path d="M4 13l2-8h12l2 8v6H4z"/><path d="M4 13h5l1 2h4l1-2h5"/>'
  };
  MD.icon = function (name, cls) {
    var s = document.createElementNS(SVGNS, 'svg');
    s.setAttribute('viewBox', '0 0 24 24');
    s.setAttribute('aria-hidden', 'true');
    s.setAttribute('focusable', 'false');
    s.setAttribute('class', 'md-ico' + (name === 'back' || name === 'chevron' ? ' md-ico--dir' : '') + (cls ? ' ' + cls : ''));
    s.innerHTML = ICONS[name] || '';
    return s;
  };
  MD.iconMarkup = ICONS;

  /* ---------------------------------------------------------------- shell strings ({en, ur}; Urdu is a draft) */
  var S = {
    tabs: {
      home: { en: 'Home', ur: 'ہوم' },
      day: { en: 'Day', ur: 'دن' },
      money: { en: 'Money', ur: 'پیسے' },
      household: { en: 'Household', ur: 'گھر' }
    },
    back: { en: 'Back', ur: 'پیچھے' },
    leave: { en: 'This is the first screen. Back would close the app.', ur: 'یہ پہلی سکرین ہے۔ پیچھے جانے سے ایپ بند ہو جائے گی۔' },
    draft: { en: 'Urdu text is a draft', ur: 'اردو متن مسودہ ہے' },
    notBuilt: { en: 'This page is not built yet', ur: 'یہ صفحہ ابھی نہیں بنا' },
    notBuiltBody: { en: 'Nothing is wrong. This part of the prototype has not loaded.', ur: 'کوئی خرابی نہیں۔ پروٹوٹائپ کا یہ حصہ ابھی لوڈ نہیں ہوا۔' },
    failed: { en: 'Couldn’t open this page', ur: 'یہ صفحہ نہیں کھل سکا' },
    failedBody: { en: 'Your records are safe. Try again, or go back.', ur: 'آپ کا ریکارڈ محفوظ ہے۔ دوبارہ کوشش کریں یا پیچھے جائیں۔' },
    tryAgain: { en: 'Try again', ur: 'دوبارہ کوشش کریں' },
    goBack: { en: 'Go back', ur: 'پیچھے جائیں' },
    cont: { en: 'Continue', ur: 'جاری رکھیں' },
    savedPhone: { en: 'Saved on this phone.', ur: 'اس فون پر محفوظ ہے۔' },
    lastUpdated: { en: 'Last updated', ur: 'آخری اپ ڈیٹ' },
    notKnown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    justNow: { en: 'just now', ur: 'ابھی' },
    minAgo: { en: 'min ago', ur: 'منٹ پہلے' },
    hAgo: { en: 'h ago', ur: 'گھنٹے پہلے' },
    daysAgo: { en: 'days ago', ur: 'دن پہلے' },
    authTitle: { en: 'Confirm it’s you', ur: 'تصدیق کریں کہ یہ آپ ہیں' },
    authBody: { en: 'Enter your phone PIN to approve this. Prototype: any 4 digits work.', ur: 'منظوری کے لیے فون کا پن درج کریں۔ پروٹوٹائپ: کوئی بھی 4 ہندسے چلیں گے۔' },
    saving: { en: 'Saving…', ur: 'محفوظ ہو رہا ہے…' },
    decision: { en: 'This is your decision. The app has not decided anything.', ur: 'یہ آپ کا فیصلہ ہے۔ ایپ نے کچھ طے نہیں کیا۔' },
    state: { en: 'State', ur: 'حالت' },
    language: { en: 'Language', ur: 'زبان' },
    prototype: { en: 'My Driver · owner prototype', ur: 'My Driver · مالک پروٹوٹائپ' },
    testPush: { en: 'Test push', ur: 'ٹیسٹ پش' },
    pushApp: { en: 'My Driver · now', ur: 'My Driver · ابھی' },
    pushSample: { en: 'Trip started outside the usual hours. Open to review.', ur: 'سفر معمول کے اوقات سے باہر شروع ہوا۔ دیکھنے کے لیے کھولیں۔' },
    dismiss: { en: 'Dismiss', ur: 'بند کریں' },
    states: {
      fresh: { en: 'Fresh install', ur: 'نئی انسٹال' },
      midSetup: { en: 'Mid-setup', ur: 'سیٹ اپ جاری' },
      ordinaryDay: { en: 'Ordinary day', ur: 'عام دن' },
      urgentFlag: { en: 'Urgent flag', ur: 'فوری فلیگ' },
      payday: { en: 'Payday', ur: 'تنخواہ کا دن' }
    }
  };
  MD.shellStrings = S;
  var STATE_ORDER = ['fresh', 'midSetup', 'ordinaryDay', 'urgentFlag', 'payday'];
  var TABS = ['home', 'day', 'money', 'household'];
  var ROOTS = { home: 1, day: 1, money: 1, household: 1 };

  /* ---------------------------------------------------------------- state */
  var els = {};
  var cur = null;          // {id, params}
  var prevPage = null;
  var curTab = 'home';
  var tabPlace = {};
  var scrollMem = {};
  var sheetCur = null;
  var started = false;

  function ctx() { return { data: window.MD_FFI, lang: MD.lang, state: MD.stateName }; }

  function durMs(name) {
    try {
      var v = getComputedStyle(document.documentElement).getPropertyValue(name || '--dur-base');
      var n = parseFloat(v);
      return isNaN(n) ? 200 : n;
    } catch (e) { return 200; }
  }

  /* ---------------------------------------------------------------- registry */
  MD.registerPage = function (id, def) {
    if (!id || !def || typeof def.render !== 'function') { console.warn('MD.registerPage: bad page', id); return; }
    MD.pages[id] = def;
  };

  /* ---------------------------------------------------------------- back-path (tree parents, B2) */
  var PAR = {
    inbox: ['home'], flag: ['inbox'], evidence: ['flag', 'day'], decision: ['inbox'], find: ['home'], errand: ['home'],
    'setup-invite': ['home'], 'setup-face': ['home'], 'setup-all': ['home'],
    month: ['day'], trip: ['day'], live: ['day'], driving: ['day'], 'face-checks': ['day'], 'checklist-run': ['day'],
    payrun: ['money'], payments: ['money'], payment: ['payments'], 'record-payment': ['payments', 'money'],
    balances: ['money'], loan: ['balances'], rewards: ['money'], ledger: ['money'],
    'hh-driver': ['household'], 'hh-places': ['household'], 'hh-car': ['household'], 'hh-rules': ['household'],
    'edit-place': ['hh-places'], 'edit-shift': ['hh-places'], 'edit-checklist': ['hh-places'], 'edit-vehicle': ['hh-car'],
    vehicle: ['hh-car', 'day'],
    delegates: ['hh-rules'], export: ['hh-rules'], recovery: ['hh-rules'], 'end-employment': ['hh-driver'], 'spot-check': ['hh-car']
  };
  var OVERRIDE = { evidence: 1, 'record-payment': 1, vehicle: 1 };
  var RULE_PARENT = { pay: 'hh-rules', alerts: 'hh-rules', face: 'hh-driver', driving: 'hh-car', fuel: 'hh-car' };

  function parentOf(c) {
    var id = c.id, params = c.params || {};
    if (params.setup) return { id: 'home', params: {} };
    if (id === 'edit-rule') return { id: RULE_PARENT[params.group] || 'hh-rules', params: {} };
    var list = PAR[id];
    if (!list) {
      var reg = MD.pages[id];
      var t = reg && reg.tab;
      return { id: t && ROOTS[t] ? t : 'home', params: {} };
    }
    if (OVERRIDE[id] && prevPage && list.indexOf(prevPage.id) >= 0) return prevPage;
    if (id === 'evidence') return { id: 'flag', params: { id: params.id } };
    return { id: list[0], params: {} };
  }

  /* ---------------------------------------------------------------- rendering a page */
  function pageKey(p) { return p.id + '|' + JSON.stringify(p.params || {}); }

  function placeholder(title, body, withRetry) {
    var ui = MD.ui;
    if (ui && ui.emptyState) {
      var box = ui.emptyState({ title: title, body: body });
      if (withRetry) box.appendChild(ui.button({ label: S.tryAgain, kind: 'primary', onTap: function () { MD.rerender(); } }));
      return box;
    }
    return h('div', { class: 'md-empty' }, [h('p', null, title), h('p', null, body)]);
  }

  function show(id, params, o) {
    o = o || {};
    params = params || {};
    if (cur) scrollMem[pageKey(cur)] = els.main.scrollTop;
    var next = { id: id, params: params };
    if (!o.rerender) prevPage = cur;
    cur = next;
    var reg = MD.pages[id];
    if (reg && reg.tab) { curTab = reg.tab; tabPlace[reg.tab] = next; }
    MD._titleOverride = null;

    var root;
    try {
      if (!reg) {
        root = placeholder(S.notBuilt, S.notBuiltBody, false);
      } else {
        root = reg.render(params, ctx());
        if (!isNode(root)) root = h('div', null, root == null ? null : [root]);
      }
    } catch (err) {
      if (window.console) console.error('Page "' + id + '" failed to render:', err);
      root = placeholder(S.failed, S.failedBody, true);
    }
    root.classList.add('md-page');
    if (o.anim) root.classList.add('md-enter-' + o.anim);
    els.main.textContent = '';
    els.main.appendChild(root);
    els.main.scrollTop = (o.rerender || o.back) ? (scrollMem[pageKey(next)] || 0) : 0;
    updateChrome();
    if (!o.rerender && started) { try { els.main.focus({ preventScroll: true }); } catch (e) { /* ignore */ } }
  }

  MD.go = function (id, params) { show(id, params, { anim: 'fwd' }); };

  MD.back = function () {
    if (!cur) return;
    if (ROOTS[cur.id]) {
      if (cur.id === 'home') { MD.toast(S.leave); return; }
      MD.tab('home');
      return;
    }
    if (cur.id === 'setup-signup') return;
    var p = parentOf(cur);
    show(p.id, p.params, { anim: 'back', back: true });
  };

  MD.tab = function (tab) {
    if (!ROOTS[tab]) return;
    if (tab === curTab && cur && cur.id !== tab) { show(tab, {}, { anim: 'back' }); return; }
    if (tab === curTab && cur) { els.main.scrollTop = 0; return; }
    var place = tabPlace[tab] || { id: tab, params: {} };
    if (!MD.pages[place.id]) place = { id: tab, params: {} };
    show(place.id, place.params, { anim: 'tab', back: true });
  };

  MD.rerender = function () { if (cur) show(cur.id, cur.params, { rerender: true }); };

  MD.setTitle = function (t) {
    MD._titleOverride = t;
    if (els.title) els.title.textContent = MD.t(t);
  };

  /* ---------------------------------------------------------------- chrome (top bar, tab bar, status line) */
  function lastSyncText(min) {
    if (min == null) return MD.t(S.notKnown);
    if (min < 1) return MD.t(S.justNow);
    if (min < 60) return Math.round(min) + ' ' + MD.t(S.minAgo);
    if (min < 1440) return Math.round(min / 60) + ' ' + MD.t(S.hAgo);
    return Math.round(min / 1440) + ' ' + MD.t(S.daysAgo);
  }

  function safeQuery(view, params) {
    try { return window.MD_FFI && window.MD_FFI.query ? window.MD_FFI.query(view, params) : null; } catch (e) { return null; }
  }

  function buildTabs() {
    els.tabbar.textContent = '';
    els.tabBtns = {};
    TABS.forEach(function (tab) {
      var ico = h('span', { class: 'md-tab__ico' }, [MD.icon(tab)]);
      var btn = h('button', { type: 'button', class: 'md-tab', onclick: function () { MD.tab(tab); } }, [ico, h('span', { text: MD.t(S.tabs[tab]) })]);
      els.tabbar.appendChild(btn);
      els.tabBtns[tab] = { btn: btn, ico: ico };
    });
  }

  function updateChrome() {
    if (!cur) return;
    var reg = MD.pages[cur.id];
    var hasTab = reg ? reg.tab != null : true;
    els.frame.classList.toggle('md-notabs', !hasTab);
    els.tabbar.hidden = !hasTab;

    var showBack = !ROOTS[cur.id] && cur.id !== 'setup-signup';
    els.backBtn.hidden = !showBack;
    var title = MD._titleOverride;
    if (title == null && reg) {
      title = typeof reg.title === 'function' ? reg.title(cur.params || {}, ctx()) : reg.title;
    }
    els.title.textContent = MD.t(title != null ? title : cur.id);

    TABS.forEach(function (tab) {
      var b = els.tabBtns[tab];
      if (!b) return;
      if (tab === curTab && hasTab) b.btn.setAttribute('aria-current', 'page'); else b.btn.removeAttribute('aria-current');
    });
    updateBadge();

    var home = (MD.stateName !== 'fresh' && hasTab) ? safeQuery('home') : null;
    var line = '';
    if (home && home.today && home.today.neutral) {
      line = MD.t(S.savedPhone) + ' ' + MD.t(S.lastUpdated) + ' ' + lastSyncText(home.today.lastSyncMin) + '.';
    }
    els.status.textContent = line;
    els.status.hidden = !line;

    els.draft.hidden = MD.lang !== 'ur';
    els.draft.textContent = MD.lang === 'ur' ? S.draft.ur + ' · ' + S.draft.en : '';

    try { history.replaceState(null, '', '#/' + cur.id); } catch (e) { /* file:// may refuse */ }
  }

  function updateBadge() {
    var b = els.tabBtns && els.tabBtns.home;
    if (!b) return;
    var old = b.ico.querySelector('.md-badge');
    if (old) old.remove();
    if (MD.stateName === 'fresh') return;
    var home = safeQuery('home');
    var n = home && home.needs ? home.needs.urgent : null;
    if (n && n > 0 && MD.ui && MD.ui.countBadge) {
      b.ico.appendChild(MD.ui.countBadge(n, 'urgent'));
    }
  }

  /* ---------------------------------------------------------------- sheets (confirm, notice) */
  function setInert(on) {
    [els.topbar, els.status, els.main, els.tabbar].forEach(function (e) {
      if (!e) return;
      if (on) e.setAttribute('inert', ''); else e.removeAttribute('inert');
    });
  }

  function mountSheet() {
    var scrim = h('div', { class: 'md-scrim' });
    var panel = h('div', { class: 'md-sheet', role: 'dialog', 'aria-modal': 'true' });
    var wrap = h('div', { class: 'md-sheetwrap' }, [scrim, panel]);
    els.overlay.appendChild(wrap);
    setInert(true);
    requestAnimationFrame(function () { wrap.classList.add('is-open'); });
    return { wrap: wrap, scrim: scrim, panel: panel, prevFocus: document.activeElement };
  }

  function unmountSheet(s) {
    s.wrap.classList.remove('is-open');
    setInert(false);
    setTimeout(function () {
      if (s.wrap.parentNode) s.wrap.parentNode.removeChild(s.wrap);
      try { if (s.prevFocus && s.prevFocus.focus) s.prevFocus.focus({ preventScroll: true }); } catch (e) { /* ignore */ }
    }, durMs('--dur-base') + 20);
  }

  function focusIn(panel) {
    requestAnimationFrame(function () {
      var f = panel.querySelector('.md-btn--primary, .md-btn--destructive, .md-btn');
      if (f) try { f.focus({ preventScroll: true }); } catch (e) { /* ignore */ }
    });
  }

  function plainBtn(label, kind, onTap, extra) {
    if (MD.ui && MD.ui.button) return MD.ui.button({ label: label, kind: kind, onTap: onTap, full: true, destructive: extra && extra.destructive });
    return h('button', { type: 'button', onclick: onTap }, MD.t(label));
  }

  MD.confirm = function (o) {
    o = o || {};
    return new Promise(function (resolve) {
      if (sheetCur) sheetCur.force(false);
      var s = mountSheet();
      var panel = s.panel;
      var locked = false, done = false;

      function finish(v) {
        if (done) return;
        done = true;
        sheetCur = null;
        document.removeEventListener('keydown', onKey, true);
        unmountSheet(s);
        if (v && o.successText) MD.toast({ text: o.successText, sticky: !!o.money });
        resolve(v);
      }
      function cancel() { if (!locked) finish(false); }
      sheetCur = { cancel: cancel, force: function (v) { locked = false; finish(v); } };
      s.scrim.addEventListener('click', cancel);

      var pin = '';
      function onKey(ev) {
        if (ev.key === 'Escape') { ev.preventDefault(); cancel(); return; }
        if (panel.getAttribute('data-step') === 'auth' && !locked) {
          if (/^[0-9]$/.test(ev.key)) { ev.preventDefault(); addDigit(ev.key); }
          else if (ev.key === 'Backspace') { ev.preventDefault(); pin = pin.slice(0, -1); paintPin(); }
        }
      }
      document.addEventListener('keydown', onKey, true);

      var dots = [];
      function paintPin() { dots.forEach(function (d, i) { d.classList.toggle('is-on', i < pin.length); }); }
      var keyBtns = [];
      function addDigit(d) {
        if (pin.length >= 4 || panel.getAttribute('data-saving')) return;
        pin += d; paintPin();
        if (pin.length === 4) {
          panel.setAttribute('data-saving', '1');
          keyBtns.forEach(function (b) { b.disabled = true; });
          panel.appendChild(h('p', { class: 'md-saving', role: 'status' }, S.saving));
          setTimeout(function () { finish(true); }, 700);
        }
      }

      function renderAuth() {
        locked = true;
        panel.setAttribute('data-step', 'auth');
        panel.textContent = '';
        dots = []; keyBtns = []; pin = '';
        var dotRow = h('div', { class: 'md-pin', role: 'img', 'aria-label': '4-digit PIN' });
        for (var i = 0; i < 4; i++) { var d = h('span', { class: 'md-pin__dot' }); dots.push(d); dotRow.appendChild(d); }
        var keys = h('div', { class: 'md-keys' });
        ['1', '2', '3', '4', '5', '6', '7', '8', '9', '', '0', 'x'].forEach(function (k) {
          if (k === '') { keys.appendChild(h('span')); return; }
          var b;
          if (k === 'x') {
            b = h('button', { type: 'button', class: 'md-key', 'aria-label': 'Delete', onclick: function () { if (!panel.getAttribute('data-saving')) { pin = pin.slice(0, -1); paintPin(); } } }, [MD.icon('backspace')]);
          } else {
            b = h('button', { type: 'button', class: 'md-key', onclick: function () { addDigit(k); } }, k);
          }
          keyBtns.push(b); keys.appendChild(b);
        });
        panel.appendChild(h('h2', { class: 'md-sheet__title' }, S.authTitle));
        panel.appendChild(h('p', { class: 'md-sheet__body' }, S.authBody));
        panel.appendChild(dotRow);
        panel.appendChild(keys);
        panel.appendChild(h('div', { class: 'md-sheet__actions' }, [
          plainBtn(o.cancelLabel || S.goBack, 'tertiary', function () { if (!panel.getAttribute('data-saving')) { locked = false; finish(false); } })
        ]));
      }

      function renderReview() {
        panel.setAttribute('data-step', 'review');
        panel.textContent = '';
        panel.appendChild(h('h2', { class: 'md-sheet__title' }, o.title));
        if (o.amount != null) panel.appendChild(h('div', { class: 'md-sheet__amount' }, [h('bdi', null, typeof o.amount === 'number' ? MD.fmt.money(o.amount) : o.amount)]));
        if (o.body) panel.appendChild(h('div', { class: 'md-sheet__body' }, o.body));
        if (o.lines && o.lines.length) {
          var ls = h('div', { class: 'md-sheet__lines' });
          o.lines.forEach(function (l) { ls.appendChild(h('div', { class: 'md-sheet__line' }, [h('span', null, l.label), h('span', null, [h('bdi', null, l.value)])])); });
          panel.appendChild(ls);
        }
        if (o.decision) panel.appendChild(h('p', { class: 'md-sheet__note' }, S.decision));
        panel.appendChild(h('div', { class: 'md-sheet__actions' }, [
          plainBtn(o.confirmLabel || S.cont, 'primary', function () { if (o.money) renderAuth(); else finish(true); }, { destructive: o.destructive }),
          plainBtn(o.cancelLabel || S.goBack, 'secondary', cancel)
        ]));
        focusIn(panel);
      }
      renderReview();
    });
  };

  MD.notice = function (o) {
    o = o || {};
    return new Promise(function (resolve) {
      if (sheetCur) sheetCur.force(false);
      var s = mountSheet();
      var done = false;
      function finish() {
        if (done) return;
        done = true; sheetCur = null;
        document.removeEventListener('keydown', onKey, true);
        unmountSheet(s); resolve();
      }
      function onKey(ev) { if (ev.key === 'Escape') { ev.preventDefault(); finish(); } }
      document.addEventListener('keydown', onKey, true);
      sheetCur = { cancel: finish, force: finish };
      s.scrim.addEventListener('click', finish);
      s.panel.appendChild(h('h2', { class: 'md-sheet__title' }, o.title));
      if (o.body) s.panel.appendChild(h('div', { class: 'md-sheet__body' }, o.body));
      s.panel.appendChild(h('div', { class: 'md-sheet__actions' }, [plainBtn(o.confirmLabel || S.cont, 'primary', finish)]));
      focusIn(s.panel);
    });
  };

  /* ---------------------------------------------------------------- toast and push */
  function fadeRemove(node) {
    if (!node || !node.parentNode) return;
    node.classList.add('is-out');
    setTimeout(function () { if (node.parentNode) node.parentNode.removeChild(node); }, durMs('--dur-fast') + 20);
  }

  MD.toast = function (x) {
    var o = (x && typeof x === 'object' && !isDict(x) && !isNode(x)) ? x : { text: x };
    var box = els.toasts;
    while (box.children.length >= 3) box.removeChild(box.firstChild);
    var node = h('div', { class: 'md-toast', role: 'status' });
    node.appendChild(h('span', { class: 'md-toast__txt' }, o.text));
    if (o.action && o.action.label) {
      node.appendChild(h('button', { type: 'button', class: 'md-toast__act', onclick: function () { fadeRemove(node); if (o.action.onTap) o.action.onTap(); } }, o.action.label));
    }
    if (o.sticky) {
      node.appendChild(h('button', { type: 'button', class: 'md-toast__act', 'aria-label': MD.t(S.dismiss), onclick: function () { fadeRemove(node); } }, [MD.icon('close')]));
    } else {
      setTimeout(function () { fadeRemove(node); }, o.action ? 8000 : 4000);
    }
    box.appendChild(node);
    return node;
  };

  MD.push = function (o) {
    o = o || {};
    var tone = o.tier || 'record';
    var layer = els.pushLayer;
    while (layer.children.length >= 2) layer.removeChild(layer.firstChild);
    var wrap = h('div', { class: 'md-push md-tone-' + tone, role: 'alert' });
    var main = h('button', {
      type: 'button', class: 'md-push__main',
      onclick: function () { fadeRemove(wrap); if (o.go && o.go[0]) MD.go(o.go[0], o.go[1] || {}); }
    });
    main.appendChild(MD.ui && MD.ui.statusMark ? MD.ui.statusMark(tone, '') : h('span'));
    main.appendChild(h('span', { class: 'md-push__txt' }, [h('span', { class: 'md-push__app', text: MD.t(S.pushApp) }), h('br'), o.text]));
    wrap.appendChild(main);
    wrap.appendChild(h('button', { type: 'button', class: 'md-push__x', 'aria-label': MD.t(S.dismiss), onclick: function () { fadeRemove(wrap); } }, [MD.icon('close')]));
    layer.appendChild(wrap);
    if (tone !== 'urgent') setTimeout(function () { fadeRemove(wrap); }, 7000);
    return wrap;
  };

  /* ---------------------------------------------------------------- language and state */
  MD.setLang = function (lang) {
    MD.lang = lang === 'ur' ? 'ur' : 'en';
    document.documentElement.lang = MD.lang;
    els.frame.setAttribute('lang', MD.lang);
    els.frame.setAttribute('dir', MD.lang === 'ur' ? 'rtl' : 'ltr');
    buildTabs();
    buildSwitcher();
    if (cur) MD.rerender();
  };

  MD.setState = function (name) {
    if (STATE_ORDER.indexOf(name) < 0) return;
    if (window.MD_FFI && window.MD_FFI.setState) window.MD_FFI.setState(name);
    MD.stateName = name;
    tabPlace = {}; scrollMem = {}; prevPage = null; cur = null; curTab = 'home';
    buildSwitcher();
    show(name === 'fresh' ? 'setup-signup' : 'home', {}, { anim: 'tab' });
  };

  function buildSwitcher() {
    var sw = els.switcher;
    sw.textContent = '';
    sw.appendChild(h('span', { class: 'md-switcher__brand' }, S.prototype));
    var g1 = h('div', { class: 'md-switcher__group', role: 'group', 'aria-label': MD.t(S.state) }, [h('span', { class: 'md-switcher__label' }, S.state)]);
    STATE_ORDER.forEach(function (name) {
      g1.appendChild(h('button', {
        type: 'button', class: 'md-sw-btn', 'aria-pressed': MD.stateName === name ? 'true' : 'false',
        onclick: function () { MD.setState(name); }
      }, S.states[name]));
    });
    if (!(window.MD_FFI && window.MD_FFI.live)) sw.appendChild(g1);   // live bridge: the stand-in states do not exist
    var g2 = h('div', { class: 'md-switcher__group', role: 'group', 'aria-label': MD.t(S.language) }, [h('span', { class: 'md-switcher__label' }, S.language)]);
    [['en', 'English'], ['ur', 'اردو']].forEach(function (l) {
      g2.appendChild(h('button', {
        type: 'button', class: 'md-sw-btn', lang: l[0], 'aria-pressed': MD.lang === l[0] ? 'true' : 'false',
        onclick: function () { if (MD.lang !== l[0]) MD.setLang(l[0]); }
      }, l[1]));
    });
    sw.appendChild(g2);
    sw.appendChild(h('button', {
      type: 'button', class: 'md-sw-btn',
      onclick: function () { MD.push({ tier: 'urgent', text: S.pushSample, go: ['inbox', {}] }); }
    }, S.testPush));
  }

  /* ---------------------------------------------------------------- start */
  function init() {
    els.frame = document.getElementById('md-frame');
    els.switcher = document.getElementById('md-switcher');
    els.topbar = document.getElementById('md-topbar');
    els.status = document.getElementById('md-status');
    els.draft = document.getElementById('md-draft');
    els.main = document.getElementById('md-main');
    els.tabbar = document.getElementById('md-tabbar');
    els.overlay = document.getElementById('md-overlay');
    els.pushLayer = document.getElementById('md-push');
    els.toasts = h('div', { class: 'md-toasts', 'aria-live': 'polite' });
    els.overlay.appendChild(els.toasts);

    els.backBtn = h('button', { type: 'button', class: 'md-topbar__back', 'aria-label': MD.t(S.back), onclick: function () { MD.back(); } }, [MD.icon('back')]);
    els.title = h('h1', { class: 'md-topbar__title' });
    els.topbar.appendChild(els.backBtn);
    els.topbar.appendChild(els.title);
    els.topbar.appendChild(h('div', { class: 'md-topbar__act', id: 'md-topbar-act' }));

    els.frame.setAttribute('lang', MD.lang);
    els.frame.setAttribute('dir', 'ltr');
    document.documentElement.lang = MD.lang;
    buildTabs();
    buildSwitcher();
  }

  MD.start = function () {
    init();
    if (!window.MD_FFI) { if (window.console) console.warn('MD_FFI is not loaded: pages will show errors.'); }
    else if (window.MD_FFI.setState) window.MD_FFI.setState('ordinaryDay');
    MD.stateName = 'ordinaryDay';
    buildSwitcher();
    started = true;
    show('home', {}, { anim: 'tab' });
    els.backBtn.setAttribute('aria-label', MD.t(S.back));
  };

  /* Update the translated aria-label of the back button on language change */
  var origSetLang = MD.setLang;
  MD.setLang = function (l) { origSetLang(l); if (els.backBtn) els.backBtn.setAttribute('aria-label', MD.t(S.back)); };
})();

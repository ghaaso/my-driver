/* My Driver driver-UI prototype: shell (frame, router, overlays, switcher).
   Defines window.MD with the same API as the owner shell (registerPage, go, back, tab, t, h, icon,
   confirm, notice, toast, push, setLang, start), tabs Duty / Pay / Me, and the back tree of
   DRIVER-UI section 3. Setup pages (tab null) hide the tab bar. Classic script, no modules,
   so it opens from file://.

   Additions to the owner API (all optional for pages):
     MD.act(actObject) -> Promise of the parsed result   a device act (K-D3): wraps MDNative.act and
                         window.MD_actDone; resolves {ok:false, error:'no_native'} where the phone
                         shell (or the stub) has no MDNative.act
     MD.setTopAction(node)  puts a node in the top bar's action slot (#md-topbar-act); a page def may
                         give action(params, ctx) -> node instead (the red Emergency button of Duty)
     MD.rerender(), MD.setTitle(t), MD.setState(name), MD.pages, MD.fmt and MD.ui (components.js)
   Language: follows the phone first (navigator.languages), ?lang=en|ur overrides; Urdu is right to left.
   Start: ?state=<snapshot> picks the stub snapshot (default fresh); ?code=<digits> opens join with the
   code filled (the invite link of DRIVER-UI section 3 step 0). */
(function () {
  'use strict';

  var MD = window.MD = window.MD || {};
  MD.pages = {};

  function search() { try { return (window.location && window.location.search) || ''; } catch (e) { return ''; } }
  function param(name) {
    var m = new RegExp('(?:^|[?&])' + name + '=([^&#]*)').exec(search());
    return m ? decodeURIComponent(m[1].replace(/\+/g, ' ')) : null;
  }
  function detectLang() {
    var forced = param('lang');
    if (forced === 'en' || forced === 'ur') return forced;
    try {
      var n = window.navigator;
      var first = n && ((n.languages && n.languages.length) ? n.languages[0] : n.language);
      if (first && /^ur/i.test(String(first))) return 'ur';
    } catch (e) { /* ignore */ }
    return 'en';
  }
  MD.lang = detectLang();
  MD.stateName = null;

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
    duty: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5"/><path d="M8.5 7.6a6 6 0 1 0 7 0"/>',
    pay: '<rect x="3" y="6" width="18" height="12" rx="2"/><circle cx="12" cy="12" r="2.5"/>',
    me: '<circle cx="12" cy="8" r="4"/><path d="M4 20c0-3.9 3.6-6 8-6s8 2.1 8 6"/>',
    back: '<path d="M15 5l-7 7 7 7"/>',
    chevron: '<path d="M9 5l7 7-7 7"/>',
    close: '<path d="M6 6l12 12M18 6L6 18"/>',
    tick: '<path d="M5 12.5l4.5 4.5L19 7"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    backspace: '<path d="M21 5H9l-6 7 6 7h12z"/><path d="M13 9l4 6M17 9l-4 6"/>',
    inbox: '<path d="M4 13l2-8h12l2 8v6H4z"/><path d="M4 13h5l1 2h4l1-2h5"/>',
    camera: '<path d="M4 8h3l2-3h6l2 3h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z"/><circle cx="12" cy="13" r="3.5"/>',
    pin: '<path d="M12 21s7-6.2 7-11a7 7 0 0 0-14 0c0 4.8 7 11 7 11z"/><circle cx="12" cy="10" r="2.5"/>',
    bell: '<path d="M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15z"/><path d="M10 21h4"/>',
    battery: '<rect x="3" y="8" width="16" height="9" rx="2"/><path d="M21 11v3M7 12.5h6"/>',
    phone: '<path d="M6 3h3l2 5-2.5 1.5a11 11 0 0 0 6 6L16 13l5 2v3a2 2 0 0 1-2 2A16 16 0 0 1 4 5a2 2 0 0 1 2-2z"/>',
    chat: '<path d="M4 5h16v11H9l-5 4z"/>',
    hourglass: '<path d="M7 3h10M7 21h10M8 3c0 5 8 5 8 9s-8 4-8 9M16 3c0 5-8 5-8 9s8 4 8 9"/>',
    alert: '<path d="M12 3l10 18H2z"/><path d="M12 10v5M12 18v.1"/>',
    map: '<path d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z"/><path d="M9 4v14M15 6v14"/>',
    scan: '<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M4 12h16"/>'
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
      duty: { en: 'Duty', ur: 'ڈیوٹی' },
      pay: { en: 'Pay', ur: 'تنخواہ' },
      me: { en: 'Me', ur: 'میں' }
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
    savedOffline: { en: 'Saved · sends when online', ur: 'محفوظ · انٹرنیٹ آنے پر بھیجا جائے گا' },
    waitingN: { en: 'waiting', ur: 'انتظار میں' },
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
    prototype: { en: 'My Driver · driver prototype', ur: 'My Driver · ڈرائیور پروٹوٹائپ' },
    testPush: { en: 'Test push', ur: 'ٹیسٹ پش' },
    offlineBtn: { en: 'Offline', ur: 'آف لائن' },
    pushApp: { en: 'My Driver · now', ur: 'My Driver · ابھی' },
    pushSample: { en: 'Leaving Home. Start a trip?', ur: 'گھر سے روانگی۔ سفر شروع کریں؟' },
    dismiss: { en: 'Dismiss', ur: 'بند کریں' },
    states: {
      fresh: { en: 'Fresh install', ur: 'نئی انسٹال' },
      joining: { en: 'Just joined', ur: 'ابھی شامل ہوا' },
      waiting: { en: 'Waiting for owner', ur: 'مالک کا انتظار' },
      ordinaryDay: { en: 'Ordinary day', ur: 'عام دن' },
      payday: { en: 'Payday', ur: 'تنخواہ کا دن' }
    }
  };
  MD.shellStrings = S;
  var STATE_ORDER = ['fresh', 'joining', 'waiting', 'ordinaryDay', 'payday'];
  var TABS = ['duty', 'pay', 'me'];
  var ROOTS = { duty: 1, pay: 1, me: 1 };
  /* setup pages: they move forward by themselves; no tab bar, no back button */
  var SETUP = { join: 1, profile: 1, status: 1, allow: 1, consent: 1, 'face-enrol': 1 };

  /* ---------------------------------------------------------------- state */
  var els = {};
  var cur = null;          // {id, params}
  var prevPage = null;
  var curTab = 'duty';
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
    if (!id || !def || typeof def.render !== 'function') { if (window.console) console.warn('MD.registerPage: bad page', id); return; }
    MD.pages[id] = def;
  };

  /* ---------------------------------------------------------------- back-path (the tree of DRIVER-UI section 3) */
  var PAR = {
    trip: ['duty'], errand: ['duty'], fuel: ['duty'], checklist: ['duty'], 'face-check': ['duty'], emergency: ['duty'],
    'pay-notice': ['pay', 'records'], payment: ['pay'], statement: ['pay'], advance: ['pay'], expense: ['pay'], 'pay-book': ['pay', 'records'],
    goal: ['me'], progress: ['me'], rewards: ['me', 'pay'], leave: ['me'], driving: ['me'], records: ['me', 'duty'], details: ['me'],
    contract: ['consent']
  };
  var OVERRIDE = { 'pay-notice': 1, 'pay-book': 1, rewards: 1, records: 1 };   // a cross-link goes back to where it came from

  function parentOf(c) {
    var id = c.id;
    var list = PAR[id];
    if (!list) {
      var reg = MD.pages[id];
      var t = reg && reg.tab;
      return { id: t && ROOTS[t] ? t : 'duty', params: {} };
    }
    if (OVERRIDE[id] && prevPage && list.indexOf(prevPage.id) >= 0) return prevPage;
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
    MD.setTopAction(null);

    var root;
    try {
      if (!reg) {
        root = placeholder(S.notBuilt, S.notBuiltBody, false);
      } else {
        root = reg.render(params, ctx());
        if (!isNode(root)) root = h('div', null, root == null ? null : [root]);
        if (typeof reg.action === 'function') MD.setTopAction(reg.action(params, ctx()));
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
      if (cur.id === 'duty') { MD.toast(S.leave); return; }
      MD.tab('duty');
      return;
    }
    if (SETUP[cur.id]) return;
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

  MD.setTopAction = function (node) {
    var box = els.topAct;
    if (!box) return;
    box.textContent = '';
    if (node != null) MD.append(box, node);
  };

  /* ---------------------------------------------------------------- device acts (K-D3) */
  var actWait = {};
  var actEarly = {};
  MD.act = function (a) {
    return new Promise(function (resolve) {
      var n = window.MDNative;
      if (!n || typeof n.act !== 'function') { resolve({ ok: false, error: 'no_native' }); return; }
      var id;
      try { id = String(n.act(typeof a === 'string' ? a : JSON.stringify(a || {}))); } catch (e) { resolve({ ok: false, error: 'act_failed' }); return; }
      if (Object.prototype.hasOwnProperty.call(actEarly, id)) { var r = actEarly[id]; delete actEarly[id]; resolve(r); return; }
      actWait[id] = resolve;
    });
  };
  window.MD_actDone = function (id, resultJson) {
    var r = null;
    try { r = typeof resultJson === 'string' ? JSON.parse(resultJson) : resultJson; } catch (e) { r = null; }
    if (!r || typeof r !== 'object') r = { ok: false, error: 'bad_result' };
    id = String(id);
    var f = actWait[id];
    if (f) { delete actWait[id]; f(r); } else actEarly[id] = r;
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
    var hasTab = reg ? reg.tab != null : !SETUP[cur.id];
    els.frame.classList.toggle('md-notabs', !hasTab);
    els.tabbar.hidden = !hasTab;

    var showBack = !ROOTS[cur.id] && !SETUP[cur.id];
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

    var sh = safeQuery('shell');
    updateBadges(hasTab ? sh : null);

    /* the neutral line: saved on the phone, sends when online */
    var line = '';
    if (sh && (sh.offline || (sh.queued && sh.queued > 0))) {
      line = MD.t(S.savedOffline);
      if (sh.queued > 0) line += ' · ' + sh.queued + ' ' + MD.t(S.waitingN);
      line += ' · ' + MD.t(S.lastUpdated) + ' ' + lastSyncText(sh.lastSyncMin);
    }
    els.status.textContent = line;
    els.status.hidden = !line;

    els.draft.hidden = MD.lang !== 'ur';
    els.draft.textContent = MD.lang === 'ur' ? S.draft.ur + ' · ' + S.draft.en : '';

    try { history.replaceState(null, '', '#/' + cur.id); } catch (e) { /* file:// may refuse */ }
  }

  function updateBadges(sh) {
    TABS.forEach(function (tab) {
      var b = els.tabBtns && els.tabBtns[tab];
      if (!b) return;
      var old = b.ico.querySelector('.md-badge');
      if (old) old.remove();
      var n = sh && sh.badges ? sh.badges[tab] : null;
      if (n && n > 0 && MD.ui && MD.ui.countBadge) b.ico.appendChild(MD.ui.countBadge(n, 'urgent'));
    });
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
  function applyLang() {
    document.documentElement.lang = MD.lang;
    els.frame.setAttribute('lang', MD.lang);
    els.frame.setAttribute('dir', MD.lang === 'ur' ? 'rtl' : 'ltr');
    if (els.backBtn) els.backBtn.setAttribute('aria-label', MD.t(S.back));
  }

  MD.setLang = function (lang) {
    MD.lang = lang === 'ur' ? 'ur' : 'en';
    applyLang();
    buildTabs();
    buildSwitcher();
    if (cur) MD.rerender();
  };

  /* the first page: an invite link's code, then what the app says (view shell), else join */
  function launchPage() {
    var sh = safeQuery('shell');
    var code = param('code');
    var digits = code ? String(code).replace(/[^0-9]/g, '') : '';
    if (digits && !(sh && sh.stage === 'live')) return { id: 'join', params: { code: digits } };
    if (sh && sh.start && sh.start.id) return { id: sh.start.id, params: sh.start.params || {} };
    return { id: 'join', params: {} };
  }

  MD.setState = function (name) {
    if (STATE_ORDER.indexOf(name) < 0) return;
    if (window.MD_FFI && window.MD_FFI.setState) window.MD_FFI.setState(name);
    MD.stateName = name;
    tabPlace = {}; scrollMem = {}; prevPage = null; cur = null; curTab = 'duty';
    buildSwitcher();
    var l = launchPage();
    show(l.id, l.params, { anim: 'tab' });
  };

  function worldOffline() {
    try { return !!(window.MD_FFI && window.MD_FFI.world && window.MD_FFI.world().offline); } catch (e) { return false; }
  }

  function buildSwitcher() {
    var sw = els.switcher;
    sw.textContent = '';
    sw.appendChild(h('span', { class: 'md-switcher__brand' }, S.prototype));
    var stub = !!(window.MD_FFI && window.MD_FFI.setState);
    if (stub) {
      var g1 = h('div', { class: 'md-switcher__group', role: 'group', 'aria-label': MD.t(S.state) }, [h('span', { class: 'md-switcher__label' }, S.state)]);
      STATE_ORDER.forEach(function (name) {
        g1.appendChild(h('button', {
          type: 'button', class: 'md-sw-btn', 'aria-pressed': MD.stateName === name ? 'true' : 'false',
          onclick: function () { MD.setState(name); }
        }, S.states[name]));
      });
      sw.appendChild(g1);
    }
    var g2 = h('div', { class: 'md-switcher__group', role: 'group', 'aria-label': MD.t(S.language) }, [h('span', { class: 'md-switcher__label' }, S.language)]);
    [['en', 'English'], ['ur', 'اردو']].forEach(function (l) {
      g2.appendChild(h('button', {
        type: 'button', class: 'md-sw-btn', lang: l[0], 'aria-pressed': MD.lang === l[0] ? 'true' : 'false',
        onclick: function () { if (MD.lang !== l[0]) MD.setLang(l[0]); }
      }, l[1]));
    });
    sw.appendChild(g2);
    if (stub && window.MD_FFI.proto && window.MD_FFI.proto.setOffline) {
      sw.appendChild(h('button', {
        type: 'button', class: 'md-sw-btn', 'aria-pressed': worldOffline() ? 'true' : 'false',
        onclick: function () { window.MD_FFI.proto.setOffline(!worldOffline()); buildSwitcher(); }
      }, S.offlineBtn));
    }
    sw.appendChild(h('button', {
      type: 'button', class: 'md-sw-btn',
      onclick: function () { MD.push({ tier: 'daily', text: S.pushSample, go: ['trip', {}] }); }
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
    els.topAct = h('div', { class: 'md-topbar__act', id: 'md-topbar-act' });
    els.topbar.appendChild(els.backBtn);
    els.topbar.appendChild(els.title);
    els.topbar.appendChild(els.topAct);

    applyLang();
    buildTabs();
    buildSwitcher();
  }

  MD.start = function () {
    init();
    var ffi = window.MD_FFI;
    if (!ffi) {
      if (window.console) console.warn('MD_FFI is not loaded: pages will show errors.');
    } else if (ffi.setState) {
      var want = param('state');
      MD.stateName = STATE_ORDER.indexOf(want) >= 0 ? want : 'fresh';
      ffi.setState(MD.stateName);
    } else {
      MD.stateName = 'live';
    }
    buildSwitcher();
    started = true;
    var l = launchPage();
    show(l.id, l.params, { anim: 'tab' });
  };
})();

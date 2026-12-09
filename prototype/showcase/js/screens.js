/* Screen library: every screen is a function (props) -> HTML for one phone.
   Owner screens follow docs\design\UI-PLAN.md (B2 pages and the home states). Driver screens are ILLUSTRATIVE:
   the driver side is not designed yet; they are drawn from docs\learning\P42-ui-learning-record.md §2 in the same look.
   All names, places and amounts are stand-ins (Lahore household), not real data. */
(function () {
  'use strict';
  var SC = window.SC = window.SC || {};
  SC.clock = { day: '', time: '08:00' };

  /* ---------------------------------------------------------------- helpers */
  var ICONS = {
    home: 'M3 11l9-8 9 8v9a1 1 0 01-1 1h-5v-6H9v6H4a1 1 0 01-1-1z',
    cal: 'M5 4h14a1 1 0 011 1v14a1 1 0 01-1 1H5a1 1 0 01-1-1V5a1 1 0 011-1zM4 9h16M8 2v4M16 2v4',
    wallet: 'M3 7h16a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2zM3 7l2-3h12M16 14h2',
    people: 'M12 8a3 3 0 100-6 3 3 0 000 6zM5 21v-2a5 5 0 015-5h4a5 5 0 015 5v2',
    phone: 'M7 2h10a1 1 0 011 1v18a1 1 0 01-1 1H7a1 1 0 01-1-1V3a1 1 0 011-1zM11 18h2',
    pin: 'M12 22s7-6.5 7-12a7 7 0 10-14 0c0 5.5 7 12 7 12zM12 12a2.5 2.5 0 100-5 2.5 2.5 0 000 5z',
    check: 'M5 12.5l4.5 4.5L19 7.5',
    cam: 'M3 8h4l2-3h6l2 3h4v11H3zM12 17a4 4 0 100-8 4 4 0 000 8z',
    car: 'M4 15l1.5-5a2 2 0 011.9-1.4h9.2A2 2 0 0118.5 10L20 15v4h-3v-2H7v2H4zM7 13h.01M17 13h.01',
    fuel: 'M5 21V5a1 1 0 011-1h8a1 1 0 011 1v16M5 21h10M15 9h2a2 2 0 012 2v6a1.5 1.5 0 003 0V8l-3-3M7 8h6',
    bell: 'M6 16V11a6 6 0 1112 0v5l2 2H4zM10 21h4',
    up: 'M12 20V5M5 12l7-7 7 7',
    call: 'M5 4h4l2 5-2.5 1.5a11 11 0 005 5L15 13l5 2v4a1 1 0 01-1 1A16 16 0 014 5a1 1 0 011-1z',
    chat: 'M4 5h16v11H9l-5 4z',
    send: 'M3 11l18-8-8 18-2-8z',
    finger: 'M12 11a3 3 0 013 3v3M8.5 14a3.5 3.5 0 017 0v2M5 14a7 7 0 0114 0v1M12 14v6M8 18v2',
    back: 'M15 5l-7 7 7 7',
    flag: 'M5 21V4M5 4h11l-2 4 2 4H5',
    clock: 'M12 21a9 9 0 100-18 9 9 0 000 18zM12 7v5l3 2',
    bank: 'M3 10l9-6 9 6M5 10v8M9 10v8M15 10v8M19 10v8M3 20h18',
    lock: 'M6 11h12v9H6zM8 11V8a4 4 0 118 0v3',
    id: 'M3 5h18v14H3zM7 10h5M7 14h3M15 11a2 2 0 100-4 2 2 0 000 4zM13 16a3 3 0 016 0',
    face: 'M12 21a9 9 0 100-18 9 9 0 000 18zM9 10v1M15 10v1M8.5 15c2 2 5 2 7 0',
    errand: 'M5 7h14l-1 13H6zM9 7a3 3 0 016 0',
    hourglass: 'M6 3h12M6 21h12M7 3c0 5 5 6 5 9s-5 4-5 9M17 3c0 5-5 6-5 9s5 4 5 9',
    battery: 'M3 8h16v8H3zM21 11v2M6 11v2M9 11v2',
    doc: 'M7 3h8l4 4v14H7zM15 3v4h4M10 12h6M10 16h6',
    alert: 'M12 3l10 18H2zM12 10v5M12 18h.01',
    star: 'M12 3l2.7 5.8 6.3.7-4.7 4.3 1.3 6.2L12 17l-5.6 3 1.3-6.2L3 9.5l6.3-.7z',
    flame: 'M12 22c4 0 7-3 7-7 0-3-2-5-3-7-1 2-2 3-3 3 0-3-1-6-4-8 0 4-4 6-4 12 0 4 3 7 7 7z',
    trophy: 'M8 4h8v6a4 4 0 01-8 0zM8 6H4v1a4 4 0 004 4M16 6h4v1a4 4 0 01-4 4M12 14v4M8 21h8',
    gauge: 'M4 17a8 8 0 1116 0M12 17l4-5',
    gift: 'M4 10h16v10H4zM3 7h18v3H3zM12 7v13M12 7c-2-4-6-3-5 0M12 7c2-4 6-3 5 0',
    list: 'M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01'
  };
  function ic(n, size, cls) {
    var s = size ? ' style="width:' + size + 'px;height:' + size + 'px"' : '';
    return '<svg class="ico' + (cls ? ' ' + cls : '') + '" viewBox="0 0 24 24"' + s + '><path d="' + (ICONS[n] || ICONS.check) + '"/></svg>';
  }
  function mark(tone, label) { return '<span class="sc-mark sc-mark--' + tone + '"><i></i>' + label + '</span>'; }
  function k(name) { return name ? ' data-k="' + name + '"' : ''; }
  function btn(label, o) {
    o = o || {};
    return '<button class="sc-btn sc-btn--' + (o.kind || 'primary') + (o.sm ? ' sc-btn--sm' : '') + (o.cls ? ' ' + o.cls : '') + '"' + k(o.k) + '>' + (o.icon ? ic(o.icon, 20) : '') + label + '</button>';
  }
  function card(inner, o) {
    o = o || {};
    return '<section class="sc-card' + (o.tone ? ' sc-card--' + o.tone : '') + (o.cls ? ' ' + o.cls : '') + '"' + k(o.k) + '>' + inner + '</section>';
  }
  function status() {
    return '<div class="sc-status"><span class="sc-clk">' + SC.clock.time + '</span><span class="r"><span>4G</span><span class="bat"></span></span></div>';
  }
  var OWNER_TABS = [['home', 'Home', 'home'], ['day', 'Day', 'cal'], ['money', 'Money', 'wallet'], ['household', 'Household', 'people']];
  var DRIVER_TABS = [['duty', 'Duty', 'car'], ['pay', 'Pay', 'wallet'], ['me', 'Me', 'people']];
  function tabbar(tabs, on) {
    return '<nav class="sc-tabbar">' + tabs.map(function (t) {
      return '<div class="sc-tab' + (t[0] === on ? ' on' : '') + '" data-k="tab-' + t[0] + '">' + ic(t[2], 24) + '<span>' + t[1] + '</span></div>';
    }).join('') + '</nav>';
  }
  /* page: status bar, top bar, main, optional tab bar */
  function page(o) {
    var tabs = o.tabs === 'o' ? tabbar(OWNER_TABS, o.tab) : o.tabs === 'd' ? tabbar(DRIVER_TABS, o.tab) : '';
    return status() +
      '<header class="sc-top">' + (o.back ? '<span class="back" data-k="back">' + ic('back', 24) + '</span>' : '') +
      '<h1>' + o.title + '</h1>' + (o.act ? '<span class="act">' + o.act + '</span>' : '') + '</header>' +
      '<main class="sc-main' + (o.mainCls ? ' ' + o.mainCls : '') + '"' + k('main') + '>' + o.body + '</main>' + tabs + (o.over || '');
  }
  function tl(items) {
    return '<div class="sc-tl">' + items.map(function (i) {
      return '<div class="it' + (i.isNew ? ' new' : '') + (i.todo ? ' todo' : '') + '"' + k(i.k) + '><span class="tm">' + (i.t || '') + '</span><span class="dot ' + (i.tone || '') + '"></span><span class="tx"><b>' + i.title + '</b>' + (i.sub ? '<small>' + i.sub + '</small>' : '') + '</span></div>';
    }).join('') + '</div>';
  }
  function steps(n, cur) {
    var s = '';
    for (var i = 0; i < n; i++) s += '<i class="' + (i < cur ? 'done' : i === cur ? 'cur' : '') + '"></i>';
    return '<div class="sc-steps">' + s + '</div>';
  }

  /* shared map (320 x 300 viewBox); the same route is used on both phones so the dots can move together */
  var ROUTE = 'M50 250 L50 180 Q50 160 70 160 L180 160 Q200 160 200 140 L200 80 Q200 66 216 66 L262 66';
  function mapSvg(o) {
    o = o || {};
    return '<svg viewBox="0 -75 320 450" preserveAspectRatio="xMidYMid slice">' +
      '<rect y="-75" width="320" height="450" fill="#EFEBE2"/>' +
      '<rect x="222" y="190" width="80" height="90" rx="8" fill="#DCE8D6"/>' +
      '<g stroke="#fff" stroke-width="12" fill="none" stroke-linecap="round"><path d="M0 160H320M0 66H320M50 -80V380M200 -80V380M130 -80V380M280 -80V380M0 250H320M0 -10H320M0 330H320"/></g>' +
      '<g stroke="#D9D3C6" stroke-width="1.5" fill="none"><path d="M0 110H320M0 205H320M0 290H320M90 -80V380M240 -80V380"/></g>' +
      '<path data-route d="' + ROUTE + '" fill="none" stroke="#B9C9C8" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="1 0"/>' +
      '<path data-routedone d="' + ROUTE + '" fill="none" stroke="#0F5C5A" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="600" stroke-dashoffset="600"/>' +
      '<g transform="translate(50 250)"><circle r="15" fill="#0F5C5A"/><path d="M-7 1l7-6 7 6v6h-14z" fill="#fff"/></g>' +
      '<g transform="translate(262 66)"><circle r="15" fill="#8A5A00"/><path d="M-4 -8v16M-4 -8h9l-2 3.5 2 3.5h-9" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></g>' +
      '<g data-dot transform="translate(50 250)"><circle class="sc-dotring" r="' + (o.ring || 24) + '"/><circle class="sc-dotcore" r="9"/></g>' +
      '</svg>';
  }

  /* chain of the owner's setup (UI-PLAN B2 and A3.5) */
  var CHAIN = [
    ['invite', 'Show the invite code', 'Driver joins in person'],
    ['profile', "Driver's profile", 'Waiting for the driver'],
    ['accept', 'Accept the profile', 'Photos and licence to decide'],
    ['contract', 'Contract accepted', 'Waiting for the driver'],
    ['places', 'Named places', 'Home, school, parking'],
    ['shifts', 'Shifts', 'Work and rest days'],
    ['vehicle', 'Vehicle', 'Car and fuel'],
    ['pay', 'Pay settings', 'Period, floor, deductions'],
    ['face', 'Face enrolment code', 'Only if face checks are on']
  ];

  var S = SC.screens = {};

  /* ================================================================ shared: sign up (both phones) */
  S.signup = function (p) {
    return page({
      title: 'My Driver',
      body: '<p class="sc-lead">I am the…</p>' +
        '<div class="sc-tiles"><div class="sc-tile" data-k="owner">' + ic('people', 38) + '<b>Owner</b></div><div class="sc-tile" data-k="driver">' + ic('car', 38) + '<b>Driver</b></div></div>' +
        card('<div class="sc-row">' + ic('lock', 28) + '<div class="grow"><b>Passkey</b><small>Your phone unlocks it</small></div></div>') +
        btn('Create passkey', { k: 'pk' })
    });
  };

  /* ================================================================ OWNER */
  S['o-home'] = function (p) {
    var mode = p.mode || 'day', body = '', cards = {};
    if (mode === 'setup') {
      var done = p.done || [], waiting = p.waiting || [];
      var open = CHAIN.filter(function (c) { return done.indexOf(c[0]) < 0; }).slice(0, 3);
      open.forEach(function (c, i) {
        var w = waiting.indexOf(c[0]) >= 0;
        body += card('<div class="sc-chain"><span class="sc-disc' + (w ? ' waiting' : '') + '">' + (w ? ic('hourglass', 18) : (done.length + i + 1)) + '</span><div><b>' + c[1] + '</b><small>' + (w ? 'Waiting for the driver' : c[2]) + '</small></div></div>', { k: 'step-' + c[0], cls: i === 0 && !w ? 'hl' : '' });
      });
      if (!open.length) body += card('<div class="sc-chain"><span class="sc-disc done">' + ic('check', 18) + '</span><div><b>Setup complete</b><small>The driver can start duty</small></div></div>', { tone: 'ok' });
      body += card('<div class="sc-row"><div class="grow"><b>' + done.length + ' of ' + CHAIN.length + ' done</b><small>All steps</small></div>' + ic('back', 20).replace('<svg', '<svg style="transform:scaleX(-1)"') + '</div><div class="sc-prog"><i style="width:' + Math.round(done.length / CHAIN.length * 100) + '%"></i></div>', { cls: 'sc-card--flat', k: 'prog' });
      if (p.joined) body += card('<div class="sc-row"><span class="sc-disc" style="background:var(--c-info)">I</span><div class="grow"><b>Imran</b><small>Joined</small></div>' + mark('neutral', 'Not on duty') + '</div>');
      return page({ title: 'Home', tab: 'home', tabs: 'o', body: body });
    }
    var t = p.today || { tone: 'neutral', text: 'Not started', marks: [['neutral', 'Shift 08:00']] };
    cards.today = card('<div class="sc-label">Today</div><div class="sc-big">' + t.text + '</div><div class="sc-marks">' + (t.marks || []).map(function (m) { return mark(m[0], m[1]); }).join('') + '</div>', { k: 'today', tone: t.tone === 'ok' ? 'ok' : t.tone === 'neutral' ? '' : t.tone, cls: p.hlToday ? 'hl' : '' });
    var n = p.needs || { urgent: 0, daily: 0, record: 0 };
    var cnt = function (tone, v) { return '<span class="sc-count sc-count--' + (v ? tone : 'zero') + '"><b>' + v + '</b>' + tone[0].toUpperCase() + tone.slice(1) + '</span>'; };
    cards.needs = card('<div class="sc-label">Needs you</div>' +
      (n.top ? '<div class="sc-big" style="color:var(--c-' + (n.top.tone || 'urgent') + ')">' + n.top.title + '</div><div class="sc-sub">' + n.top.sub + '</div><div style="margin-top:12px">' + btn('Open', { k: 'open-flag', kind: n.top.tone === 'warn' ? 'secondary' : 'urgent', sm: true }) + '</div>' :
        '<div class="sc-sub" style="margin-top:4px">Nothing waiting</div>') +
      '<div class="sc-marks" style="margin-top:12px">' + cnt('urgent', n.urgent) + cnt('daily', n.daily) + cnt('record', n.record) + '</div>',
      { k: 'needs', tone: n.top ? (n.top.tone || 'urgent') : '', cls: p.hlNeeds ? 'hl' : '' });
    cards.driver = card('<div class="sc-row"><span class="sc-disc" style="background:var(--c-info)">I</span><div class="grow"><b>Imran</b><small>' + (p.driverLine || 'Driver') + '</small></div></div>' +
      '<div class="sc-btns" style="margin-top:12px"><button class="sc-btn sc-btn--secondary sc-btn--sm" data-k="call">' + ic('call', 18) + '</button><button class="sc-btn sc-btn--secondary sc-btn--sm" data-k="wa">' + ic('chat', 18) + '</button><button class="sc-btn sc-btn--secondary sc-btn--sm" data-k="find">' + ic('pin', 18) + '</button><button class="sc-btn sc-btn--secondary sc-btn--sm" data-k="errand">' + ic('errand', 18) + '</button></div>', { k: 'driver' });
    var m = p.money || {};
    if (mode === 'payday') {
      var st = m.step || 0, labels = ['Approve hours', 'Run pay', 'Release', 'Record payment', 'Driver answers', 'Send statement', 'Statement sent'], lines = ['Hours to approve', 'Ready to run', 'Ready to release', 'Record the payment', 'Waiting for the driver', 'Payment received', 'Statement sent'];
      cards.money = card('<div class="sc-label">Money · payday</div>' + steps(6, st) + '<div class="sc-big">' + (m.line || lines[st]) + '</div>' +
        (m.btn === false ? '' : '<div style="margin-top:10px">' + btn(m.btn || labels[st], { k: 'money-next', sm: true }) + '</div>'), { k: 'money', tone: m.tone || 'info', cls: p.hlMoney ? 'hl' : '' });
    } else {
      cards.money = card('<div class="sc-label">Money</div><div class="sc-big">' + (m.line || 'Nothing waiting') + '</div><div class="sc-sub">' + (m.sub || 'Next payday 30 Dec') + '</div>', { k: 'money', tone: m.tone || '' });
    }
    var order = mode === 'urgent' ? ['needs', 'today', 'driver', 'money'] : mode === 'payday' ? ['today', 'money', 'needs', 'driver'] : ['today', 'needs', 'driver', 'money'];
    order.forEach(function (c) { body += cards[c]; });
    return page({ title: 'Home', tab: 'home', tabs: 'o', body: body });
  };

  S['o-invite'] = function (p) {
    var qr = '', i, j, r = 0x9E3779B1;
    for (i = 0; i < 11; i++) for (j = 0; j < 11; j++) { r = (r * 1103515245 + 12345) & 0x7fffffff; if ((i < 3 && j < 3) || (i < 3 && j > 7) || (i > 7 && j < 3) || (r >> 7) % 2) qr += '<rect x="' + (j * 10) + '" y="' + (i * 10) + '" width="10" height="10"/>'; }
    var code = p.code || '4719';
    return page({
      title: 'Invite your driver', back: true, tab: 'home', tabs: 'o',
      body: card('<div class="sc-label">Code</div><div class="sc-code sc-code--big" style="margin-top:10px">' + code.split('').map(function (c) { return '<span>' + c + '</span>'; }).join('') + '</div>' +
        '<div class="sc-row" style="justify-content:center;margin-top:14px">' + ic('clock', 22) + '<b data-k="cd" style="font-size:var(--fs-l);font-variant-numeric:tabular-nums">' + (p.cd || '10:00') + '</b></div>') +
        '<svg class="sc-qr" viewBox="0 0 110 110" fill="#1D2327">' + qr + '</svg>' +
        btn('New code', { kind: 'secondary' })
    });
  };

  S['o-decision'] = function (p) {
    var th = [['id', 'NIC front'], ['id', 'NIC back'], ['id', 'Licence'], ['face', 'Selfie'], ['people', 'Photo']];
    return page({
      title: 'Profile to decide', back: true, tab: 'home', tabs: 'o',
      body: card('<div class="sc-row"><span class="sc-disc" style="background:var(--c-info)">I</span><div class="grow"><b>Imran Khan</b><small>New profile</small></div></div>') +
        card('<div class="sc-label">Evidence</div><div class="sc-photos" style="margin-top:8px">' + th.map(function (x) { return '<div class="sc-photo ok">' + ic(x[0], 26) + x[1] + '</div>'; }).join('') + '</div><div class="sc-marks">' + mark('ok', 'Phone camera, signed') + '</div>') +
        '<div class="sc-btns">' + btn('Accept', { k: 'accept' }) + btn('Decline', { kind: 'secondary' }) + '</div>'
    });
  };

  S['o-live'] = function (p) {
    return page({
      title: 'Live position', back: true, tab: 'day', tabs: 'o',
      body: '<div class="sc-map" style="height:430px">' + mapSvg({ ring: 26 }) + '</div>' +
        card('<div class="sc-row"><div class="grow"><b>' + (p.line || 'Imran · on duty') + '</b><small data-k="age">' + (p.age || 'Updated just now') + '</small></div>' + mark('ok', 'Live') + '</div>')
    });
  };

  S['o-day'] = function (p) {
    var ev = p.events || [];
    return page({
      title: 'Monday', back: true, tab: 'day', tabs: 'o',
      body: card('<div class="sc-label">Today</div><div class="sc-big">' + (p.status || 'On duty') + '</div><div class="sc-marks">' + (p.marks || [['ok', 'Present']]).map(function (m) { return mark(m[0], m[1]); }).join('') + '</div>', { tone: p.tone || 'ok' }) +
        card(tl(ev), { cls: 'sc-card--flat', k: 'timeline' })
    });
  };

  S['o-errand'] = function (p) {
    if (p.stage === 'compose') {
      return page({
        title: 'Send errand', back: true, tab: 'home', tabs: 'o',
        body: '<div class="sc-label">Where</div><div class="sc-chips"><span class="sc-chipx" data-k="pl-school">School</span><span class="sc-chipx" data-k="pl-pharm">Pharmacy</span><span class="sc-chipx">Bank</span></div>' +
          '<div class="sc-label" style="margin-top:8px">When</div><div class="sc-chips"><span class="sc-chipx">Now</span><span class="sc-chipx on">11:30</span><span class="sc-chipx">Later</span></div>' +
          '<div style="flex:1"></div>' + btn('Send', { k: 'send', icon: 'send' })
      });
    }
    var s = p.state || 'requested', order = ['requested', 'accepted', 'en_route', 'at_place', 'done'];
    var lab = { requested: ['Requested', '11:02'], accepted: ['Accepted', '11:03'], en_route: ['On the way', '11:05'], at_place: ['At the pharmacy', '11:19'], done: ['Done', '11:31'] };
    var idx = order.indexOf(s);
    var items = order.map(function (o, i) { return { t: i <= idx ? lab[o][1] : '', title: lab[o][0], tone: i < idx ? 'ok' : i === idx ? (o === 'done' ? 'ok' : 'info') : '', todo: i > idx, isNew: i === idx && p.fresh !== false }; });
    return page({
      title: 'Errand', back: true, tab: 'home', tabs: 'o',
      body: card('<div class="sc-row">' + ic('errand', 28) + '<div class="grow"><b>Pharmacy, Gulberg</b><small>11:30 · Imran</small></div>' + mark(s === 'done' ? 'ok' : 'info', lab[s][0]) + '</div>') +
        card(tl(items), { cls: 'sc-card--flat' }) + (s === 'done' ? '' : btn('Cancel', { kind: 'secondary', sm: true }))
    });
  };

  S['o-find'] = function (p) {
    var close = p.mode === 'close', ended = p.mode === 'ended';
    return page({
      title: 'Find my driver', back: true, tab: 'home', tabs: 'o',
      body: '<div class="sc-ring' + (close ? ' close' : '') + '"><div class="sc-arrow" data-k="arrow" style="transform:rotate(' + (p.deg || 40) + 'deg)">' + ic('up', 90) + '</div></div>' +
        '<div style="text-align:center"><div class="sc-num" data-k="dist">' + (ended ? '—' : (p.dist || '300–400 m')) + '</div><div class="sc-sub">' + (ended ? 'Session ended' : close ? 'Close · look around' : 'Imran is that way') + '</div></div>' +
        '<div class="sc-marks" style="justify-content:center">' + (ended ? mark('neutral', 'Ended') : mark('ok', 'Live · 15 min')) + '</div>' +
        '<div class="sc-btns">' + btn('Call', { kind: 'secondary', icon: 'call' }) + btn('WhatsApp', { kind: 'secondary', icon: 'chat' }) + '</div>'
    });
  };

  S['o-flag'] = function (p) {
    var over = '';
    if (p.sheet) {
      var inner = p.sheet === 'confirm' ?
        '<div class="sc-lead">Confirm deduction</div><div class="sc-num">Rs 800</div><div class="sc-sub">Late start · 08:42 · from Imran’s pay</div>' + btn('Confirm', { k: 'sheet-ok', kind: 'urgent' }) + btn('Not now', { kind: 'secondary' }) :
        p.sheet === 'auth' ?
        '<div class="sc-lead">Confirm with your fingerprint</div><div class="sc-finger">' + ic('finger', 40) + '</div><div class="sc-sub" style="text-align:center">Rs 800 deduction</div>' :
        '<div class="sc-lead" style="color:var(--c-ok)">' + ic('check', 26) + ' Deduction posted</div><div class="sc-sub">Imran gets the evidence and a plain explanation.</div>';
      over = '<div class="sc-scrim"></div><div class="sc-sheet">' + inner + '</div>';
    }
    var started = p.started;
    return page({
      title: 'Flag', back: true, tab: 'home', tabs: 'o', over: over,
      body: card('<div class="sc-row"><div class="grow"><b>Late start</b><small>Duty not started by 08:15 + 15 min</small></div>' + mark('warn', 'Soft') + '</div>', { tone: 'urgent' }) +
        card('<div class="sc-label">Amount and rule</div><div class="sc-big">Rs 800 proposed</div><div class="sc-sub">Deducted only if you confirm</div>') +
        card('<div class="sc-row">' + ic('clock', 24) + '<div class="grow"><b data-k="ev">' + (started ? 'Duty on at ' + started : 'No duty record yet') + '</b><small>Evidence</small></div>' + ic('back', 20).replace('<svg', '<svg style="transform:scaleX(-1)"') + '</div>', { k: 'evidence', cls: started ? 'hl' : '' }) +
        '<div class="sc-btns">' + btn('Confirm', { k: 'confirm', kind: 'urgent' }) + btn('Dismiss', { kind: 'secondary' }) + '</div>'
    });
  };

  S['o-evidence'] = function (p) {
    return page({
      title: 'Evidence', back: true, tab: 'home', tabs: 'o',
      body: card(tl([
        { t: '08:00', title: 'Shift starts', tone: 'neutral' },
        { t: '08:15', title: 'Grace ends', sub: 'No duty record', tone: 'warn' },
        { t: '08:42', title: 'Duty on', sub: 'Signed on the phone', tone: 'ok' }
      ]), { cls: 'sc-card--flat' }) +
        card('<div class="sc-label">Proof</div><div class="sc-marks" style="margin-top:6px">' + mark('ok', 'Phone clock matches') + mark('ok', 'Record chain intact') + '</div>') +
        card('<div class="sc-seg" style="margin-bottom:10px"><span class="on">English</span><span>اردو</span></div><div class="sc-sub" style="font-size:var(--fs-s);color:var(--c-text)">Imran started duty 27 minutes after the shift began. You decide whether this affects his pay.</div>')
    });
  };

  S['o-payrun'] = function (p) {
    var st = p.step || 0, body;
    var stepper = steps(5, st);
    if (st === 0) {
      body = card('<div class="sc-label">Hours · 1–30 Dec</div><div class="sc-num">208 h</div><div class="sc-marks">' + mark('ok', '26 work days') + mark('ok', 'No open duty') + '</div>') + btn('Approve hours', { k: 'approve' });
    } else if (st === 1) {
      body = card('<div class="sc-label">Payslip</div>' +
        '<div class="sc-row" style="margin-top:8px"><div class="grow">Base pay</div><b>Rs 55,000</b></div>' +
        '<div class="sc-row"><div class="grow">Late start deduction</div><b style="color:var(--c-urgent)">− Rs 800</b></div><div class="sc-sep"></div>' +
        '<div class="sc-row"><div class="grow"><b>Net</b></div><b class="sc-num" style="font-size:var(--fs-xl)" data-k="net">Rs 54,200</b></div>') + btn('Run pay', { k: 'run' });
    } else if (st === 2) {
      body = card('<div class="sc-label">Release</div><div class="sc-chips" style="margin-top:8px"><span class="sc-chipx on">Pay now</span><span class="sc-chipx">Hold</span></div><div class="sc-sub" style="margin-top:10px">Rs 54,200 to Imran</div>') + btn('Release', { k: 'release' });
    } else {
      body = card('<div class="sc-lead" style="color:var(--c-ok)">' + ic('check', 24) + ' Released</div><div class="sc-sub">Now record how you paid.</div>') + btn('Record payment', { k: 'record' });
    }
    return page({ title: 'Pay run', back: true, tab: 'money', tabs: 'o', body: stepper + body });
  };

  S['o-record'] = function (p) {
    var over = '';
    if (p.sheet === 'auth') over = '<div class="sc-scrim"></div><div class="sc-sheet"><div class="sc-lead">Confirm with your fingerprint</div><div class="sc-finger">' + ic('finger', 40) + '</div><div class="sc-sub" style="text-align:center">Rs 54,200 · Bank</div></div>';
    return page({
      title: 'Record payment', back: true, tab: 'money', tabs: 'o', over: over,
      body: card('<div class="sc-label">Kind</div><div class="sc-big">Salary</div>') +
        '<div class="sc-seg"><span class="on" data-k="m-bank">Bank</span><span>Raast</span><span>Wallet</span><span>Cash</span></div>' +
        card('<div class="sc-label">Amount</div><div class="sc-num">Rs 54,200</div><div class="sc-sub">To Imran · ••• 4821</div>') +
        '<div style="flex:1"></div>' + btn('Record', { k: 'rec' })
    });
  };

  S['o-payment'] = function (p) {
    var a = p.answer || 'pending';
    var items = [{ t: '18:05', title: 'Recorded', sub: 'Bank · Rs 54,200', tone: 'ok' }];
    if (a === 'pending') items.push({ t: '', title: 'Waiting for Imran', tone: 'info', isNew: true });
    else { items.push({ t: '18:07', title: 'Imran: Received', tone: 'ok', isNew: true }); items.push({ t: '18:07', title: 'Posted', tone: 'ok', isNew: true }); }
    return page({
      title: 'Payment', back: true, tab: 'money', tabs: 'o',
      body: card('<div class="sc-label">Salary</div><div class="sc-num">Rs 54,200</div><div class="sc-marks">' + (a === 'pending' ? mark('info', 'Waiting for the driver') : mark('ok', 'Posted · received')) + '</div>', { tone: a === 'pending' ? 'info' : 'ok' }) +
        card(tl(items), { cls: 'sc-card--flat' })
    });
  };

  /* ================================================================ DRIVER (illustrative) */
  S['d-join'] = function (p) {
    var c = p.code || '';
    return page({
      title: 'Join a household',
      body: '<p class="sc-lead">Enter the owner’s code</p><div class="sc-code">' + [0, 1, 2, 3].map(function (i) { return '<span data-k="b' + (i + 1) + '">' + (c[i] || '') + '</span>'; }).join('') + '</div>' +
        '<div class="sc-sub" style="text-align:center">The owner shows it in person</div><div style="flex:1"></div>' + btn('Join', { k: 'join' }) + btn('Scan QR', { kind: 'secondary' })
    });
  };

  S['d-profile'] = function (p) {
    var ph = [['id', 'NIC front', 'nic'], ['id', 'NIC back', 'nic2'], ['id', 'Licence', 'lic'], ['face', 'Selfie', 'selfie'], ['people', 'Photo', 'photo']];
    return page({
      title: 'Your profile', tab: 'me', tabs: 'd',
      body: '<div class="sc-photos">' + ph.map(function (x) { return '<div class="sc-photo"' + k(x[2]) + '>' + ic(x[0], 26) + x[1] + '</div>'; }).join('') + '<div class="sc-photo" style="visibility:hidden"></div></div>' +
        '<div data-k="fields"><div class="sc-field"><span>NIC</span><b>35202-1234567-1</b></div><div class="sc-field"><span>Licence</span><b>LHR-0425-8891</b></div><div class="sc-field"><span>Expiry</span><b>14 Mar 2029</b></div></div>' +
        '<div style="flex:1"></div>' + btn('Send to owner', { k: 'send', icon: 'send' })
    });
  };

  S['d-status'] = function (p) {
    var acc = p.stage === 'accepted';
    return page({
      title: 'Profile', tab: 'me', tabs: 'd',
      body: '<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:16px;text-align:center">' +
        '<div style="width:110px;height:110px;border-radius:50%;display:flex;align-items:center;justify-content:center;background:' + (acc ? 'var(--c-ok)' : 'var(--c-surface-2)') + ';color:' + (acc ? '#fff' : 'var(--c-neutral)') + '">' + ic(acc ? 'check' : 'hourglass', 56) + '</div>' +
        '<div class="sc-lead">' + (acc ? 'Accepted' : 'Waiting for the owner') + '</div></div>'
    });
  };

  S['d-perm'] = function (p) {
    var w = p.which || 'notif';
    var d = { notif: ['bell', 'Notifications', 'Reminders and notices'], loc: ['pin', 'Location', 'Only while you are on duty, even when the app is closed'], batt: ['battery', 'Keep running', 'So duty is not stopped by the phone'] }[w];
    return page({
      title: 'Allow', tab: 'duty', tabs: 'd',
      body: '<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;text-align:center"><div style="color:var(--c-primary)">' + ic(d[0], 72) + '</div><div class="sc-lead">' + d[1] + '</div><div class="sc-sub" style="font-size:var(--fs-s)">' + d[2] + '</div></div>' +
        btn('Allow', { k: 'allow' }) + btn('Not now', { kind: 'secondary' })
    });
  };

  S['d-consent'] = function (p) {
    var rows = [['Location during duty', 'c1'], ['Photos for fuel and expenses', 'c2'], ['Pay records', 'c3']];
    return page({
      title: 'Your consent', tab: 'me', tabs: 'd',
      body: card(rows.map(function (r, i) { return (i ? '<div class="sc-sep"></div>' : '') + '<div class="sc-row"><div class="grow"><b style="font-size:var(--fs-s)">' + r[0] + '</b></div><span class="sc-tog" data-k="' + r[1] + '"></span></div>'; }).join('')) +
        card('<div class="sc-row">' + ic('doc', 26) + '<div class="grow"><b style="font-size:var(--fs-s)">Monitoring contract</b><small>Read and accept</small></div></div>') +
        '<div style="flex:1"></div>' + btn('Accept', { k: 'accept' })
    });
  };

  S['d-duty'] = function (p) {
    var on = !!p.on, sum = p.summary;
    var body = '<div class="sc-row"><div class="grow"><b>Imran</b><small>' + (p.line || (on ? 'Monday' : 'Shift 08:00')) + '</small></div>' + (on ? mark('ok', 'On duty') : mark('neutral', 'Off duty')) + '</div>' +
      '<div class="sc-duty' + (on ? ' on' : '') + '" data-k="duty">' + ic(on ? 'check' : 'car') + '<span>' + (on ? 'On duty' : 'Start duty') + '</span></div>';
    if (on) body += '<div class="sc-ongoing" data-k="ongoing">' + ic('car', 22) + '<div><b>My Driver · On duty</b>Location is being recorded</div></div>';
    if (p.finding) body += card('<div class="sc-row">' + ic('pin', 26) + '<div class="grow"><b style="font-size:var(--fs-s)">Your owner is finding you</b><small>Shown the whole time · 15 min</small></div></div>', { tone: 'warn', k: 'finding' });
    if (sum) body += card('<div class="sc-label">Today</div><div class="sc-row" style="margin-top:6px"><div class="grow"><div class="sc-num" style="font-size:var(--fs-xl)">7 h 40</div><div class="sc-sub">Hours</div></div><div class="grow"><div class="sc-num" style="font-size:var(--fs-xl)">62 km</div><div class="sc-sub">Distance</div></div></div>');
    if (p.end) body += '<div class="sc-btns">' + btn('End duty', { k: 'end', kind: 'secondary', sm: true }) + '</div>';
    return page({ title: 'Duty', tab: 'duty', tabs: 'd', body: body });
  };

  S['d-trip'] = function (p) {
    return page({
      title: 'Trip', tab: 'duty', tabs: 'd',
      body: '<div class="sc-map" style="height:460px" data-k="map">' + mapSvg({ ring: 22 }) + '</div>' +
        card('<div class="sc-row"><div class="grow"><b data-k="tripline">' + (p.line || 'Home → School') + '</b><small data-k="tripsub">' + (p.sub || 'Trip running') + '</small></div>' + mark(p.arrived ? 'ok' : 'info', p.arrived ? 'Arrived' : 'Driving') + '</div>')
    });
  };

  S['d-errand'] = function (p) {
    var s = p.state || 'requested', nxt = { requested: ['Accept', 'accept'], accepted: ['On my way', 'go'], en_route: ['I have arrived', 'arrive'], at_place: ['Done', 'done'], done: null }[s];
    var lab = { requested: 'New errand', accepted: 'Accepted', en_route: 'On the way', at_place: 'At the pharmacy', done: 'Done' };
    return page({
      title: 'Errand', tab: 'duty', tabs: 'd',
      body: card('<div class="sc-row">' + ic('errand', 30) + '<div class="grow"><b>Pharmacy, Gulberg</b><small>11:30</small></div></div>', { tone: s === 'done' ? 'ok' : 'info' }) +
        '<div style="text-align:center">' + mark(s === 'done' ? 'ok' : 'info', lab[s]) + '</div>' +
        '<div style="flex:1"></div>' + (nxt ? btn(nxt[0], { k: nxt[1] }) : '<div class="sc-lead" style="text-align:center;color:var(--c-ok)">' + ic('check', 28) + ' Finished</div>')
    });
  };

  S['d-cam'] = function (p) {
    var w = p.what || 'pump';
    var lab = { pump: 'Pump display', odo: 'Odometer', receipt: 'Receipt' }[w];
    var inner = w === 'pump' ? '<div class="sc-lcd"><small>LITRES</small>28.40<small>RS 8,236</small></div>' : w === 'odo' ? '<div class="sc-lcd"><small>KM</small>048,617</div>' : '<div style="background:#f7f4ea;color:#333;padding:14px 16px;border-radius:4px;font-size:13px;line-height:1.5;font-family:ui-monospace,Consolas,monospace">PETROL 28.40 L<br>@ 290.00<br><b>TOTAL 8,236.00</b></div>';
    return page({
      title: 'Fuel fill', tab: 'duty', tabs: 'd',
      body: '<div class="sc-cam" data-k="cam"><div class="sc-camlabel">' + lab + '</div><div class="sc-guide">' + inner + '</div><div class="sc-flash"></div></div>' +
        '<div class="sc-shutter" data-k="shutter"></div>'
    });
  };

  S['d-fuel'] = function (p) {
    return page({
      title: 'Confirm', back: true, tab: 'duty', tabs: 'd',
      body: card('<div class="sc-label">From the photos</div>' +
        '<div class="sc-row" style="margin-top:8px"><div class="grow">Litres</div><b class="sc-num" style="font-size:var(--fs-xl)">28.4</b></div>' +
        '<div class="sc-row"><div class="grow">Price</div><b>Rs 290</b></div>' +
        '<div class="sc-row"><div class="grow">Amount</div><b>Rs 8,236</b></div>' +
        '<div class="sc-row"><div class="grow">Odometer</div><b>48,617 km</b></div>') +
        '<div class="sc-marks">' + mark('ok', 'Full tank') + mark('ok', '3 photos') + '</div><div style="flex:1"></div>' + btn('Confirm', { k: 'confirm' })
    });
  };

  S['d-deduction'] = function (p) {
    return page({
      title: 'Pay notice', tab: 'pay', tabs: 'd',
      body: card('<div class="sc-label">Deduction</div><div class="sc-num" style="color:var(--c-urgent)">− Rs 800</div><div class="sc-sub">Late start · Tue</div>', { tone: 'urgent' }) +
        card('<div class="sc-label">Evidence</div>' + tl([{ t: '08:00', title: 'Shift starts', tone: 'neutral' }, { t: '08:15', title: 'Grace ends', tone: 'warn' }, { t: '08:42', title: 'Duty on', tone: 'ok' }]), { cls: 'sc-card--flat' }) +
        card('<div class="sc-seg" style="margin-bottom:8px"><span class="on">English</span><span>اردو</span></div><div class="sc-sub" style="font-size:var(--fs-s);color:var(--c-text)">Your duty started 27 minutes after the shift. Your owner confirmed a deduction.</div>') +
        '<div class="sc-marks" data-k="seen">' + mark('neutral', 'Delivered') + '</div>'
    });
  };

  S['d-pay'] = function (p) {
    var st = p.stage || 'sofar', body;
    if (st === 'sofar') {
      body = card('<div class="sc-label">Pay so far</div><div class="sc-num" data-k="sofar">Rs 54,200</div><div class="sc-sub">1–30 Dec · net</div>') +
        card('<div class="sc-row"><div class="grow"><b>Base pay</b></div><b>Rs 55,000</b></div><div class="sc-row" style="margin-top:6px"><div class="grow"><b>Late start</b></div><b style="color:var(--c-urgent)">− Rs 800</b></div>', { cls: 'sc-card--flat' });
    } else if (st === 'notice') {
      body = card('<div class="sc-label">Payment from your owner</div><div class="sc-num">Rs 54,200</div><div class="sc-sub">Bank · ••• 4821 · today</div>', { tone: 'info' }) +
        '<div style="flex:1"></div><div class="sc-btns">' + btn('Received', { k: 'received' }) + btn('Not received', { kind: 'secondary', k: 'notrec' }) + '</div>';
    } else if (st === 'received') {
      body = card('<div class="sc-lead" style="color:var(--c-ok)">' + ic('check', 26) + ' Received</div><div class="sc-sub">Rs 54,200 · Bank</div>', { tone: 'ok' });
    } else if (st === 'statement') {
      body = card('<div class="sc-label">Statement · 1–30 Dec</div><div class="sc-row" style="margin-top:8px"><div class="grow">Earned</div><b>Rs 55,000</b></div><div class="sc-row"><div class="grow">Deductions</div><b>− Rs 800</b></div><div class="sc-row"><div class="grow">Paid</div><b>Rs 54,200</b></div>') +
        '<div style="flex:1"></div><div class="sc-btns">' + btn('Confirmed', { k: 'confirmed' }) + btn('Not confirmed', { kind: 'secondary' }) + '</div>';
    } else {
      body = card('<div class="sc-lead" style="color:var(--c-ok)">' + ic('check', 26) + ' Confirmed</div><div class="sc-sub">Statement 1–30 Dec</div>', { tone: 'ok' });
    }
    return page({ title: 'Pay', tab: 'pay', tabs: 'd', body: body });
  };

  /* ================================================================ SECOND BUILD: incentives and further groups
     Owner screens here follow UI-PLAN (decision template, money > rewards, day > driving, household checklists).
     Driver screens are illustrative, as before. The league is NOT in the first release (DEFINITION UR-6): it is drawn
     from docs\product\design\REWARDS.md and carries a "Next release" tag. */
  var CIRC = 339.3;
  function ring(num, off) {
    return '<svg class="sc-ringsvg" width="132" height="132" viewBox="0 0 132 132"><circle cx="66" cy="66" r="54" fill="none" stroke="var(--c-surface-2)" stroke-width="12"/>' +
      '<circle class="arc" data-k="arc" cx="66" cy="66" r="54" fill="none" stroke="var(--c-primary)" stroke-width="12" stroke-linecap="round" stroke-dasharray="' + CIRC + '" style="stroke-dashoffset:' + off + '" transform="rotate(-90 66 66)"/>' +
      '<text data-k="score" x="66" y="77" text-anchor="middle" font-size="36" font-weight="700" fill="#1D2327">' + num + '</text></svg>';
  }
  function met(rows, big) { return rows.map(function (r, i) { return '<div class="sc-metric' + (big === i ? ' big' : '') + '"><span>' + r[0] + '</span><b>' + r[1] + '</b></div>'; }).join(''); }
  function chips(list) { return '<div class="sc-chips">' + list.map(function (c) { return '<span class="sc-chipx' + (c[2] ? ' on' : '') + '"' + k(c[1]) + '>' + c[0] + '</span>'; }).join('') + '</div>'; }
  function inf(tone, title, sub, m) { return card('<div class="sc-row"><div class="grow"><b>' + title + '</b><small>' + sub + '</small></div>' + (m ? mark(m[0], m[1]) : '') + '</div>', { tone: tone }); }

  /* ---- owner */
  S['o-template'] = function () {
    return page({
      title: 'Checklists', back: true, tab: 'household', tabs: 'o',
      body: card('<div class="sc-row">' + ic('list', 28) + '<div class="grow"><b>Before trip</b><small>Checklist template</small></div>' + mark('ok', 'Published') + '</div>') +
        card('<div class="sc-label">Steps</div>' + met([['Tyres look fine', 'Check'], ['Fuel is enough', 'Choice'], ['Odometer', 'Number'], ['Dashboard photo', 'Photo']])) +
        card('<div class="sc-label">Shown to the driver</div><div class="sc-big">Before every trip</div><div class="sc-marks">' + mark('ok', 'Required') + mark('neutral', 'Imran') + '</div>')
    });
  };

  S['o-dec'] = function (p) {
    return page({
      title: p.title, back: true, tab: p.tab || 'home', tabs: 'o',
      body: card('<div class="sc-row"><span class="sc-disc" style="background:var(--c-info)">I</span><div class="grow"><b>Imran Khan</b><small>' + p.sub + '</small></div></div>') +
        card('<div class="sc-label">' + (p.label || 'Details') + '</div>' + met(p.rows)) +
        (p.marks ? '<div class="sc-marks" style="margin-top:0">' + p.marks.map(function (m) { return mark(m[0], m[1]); }).join('') + '</div>' : '') +
        '<div style="flex:1"></div><div class="sc-btns">' + btn(p.ok || 'Approve', { k: 'ok' }) + btn(p.no || 'Decline', { kind: 'secondary' }) + '</div>'
    });
  };

  S['o-sos'] = function () {
    return page({
      title: 'Emergency', back: true, tab: 'home', tabs: 'o',
      body: card('<div class="sc-row">' + ic('alert', 30) + '<div class="grow"><b>Breakdown</b><small>Imran · 16:34 · on duty</small></div>' + mark('urgent', 'Urgent') + '</div>', { tone: 'urgent' }) +
        '<div class="sc-map" style="height:250px">' + mapSvg({ ring: 22 }) + '</div>' +
        card('<div class="sc-row">' + ic('pin', 24) + '<div class="grow"><b>Near Gulberg Main Blvd</b><small>Position at 16:34</small></div></div>') +
        '<div class="sc-btns">' + btn('Call Imran', { k: 'call', icon: 'call' }) + btn('WhatsApp', { kind: 'secondary', icon: 'chat' }) + '</div>'
    });
  };

  S['o-driving'] = function (p) {
    var prev = [79, 80, 78, 81, 82];
    return page({
      title: 'Driving', back: true, tab: 'day', tabs: 'o',
      body: card('<div class="sc-label">Driving score · this week</div>' + ring(p.num == null ? 0 : p.num, p.arc == null ? CIRC : p.arc) +
        '<div class="sc-bars" style="margin-top:10px">' + prev.map(function (v, i) { return '<i class="' + (i === 4 ? 'cur' : '') + '" style="height:' + Math.round((v - 74) * 7 + 30) + '%"></i>'; }).join('') + '</div><div class="sc-sub" style="text-align:center;margin-top:4px">Last 4 weeks, then this week</div>') +
        card('<div class="sc-label">Biggest change</div>' + met([['Harsh braking per 100 km', '4.1 · avg 2.3']], 0)) +
        card('<div class="sc-row"><div class="grow"><b>All 9 metrics</b></div>' + ic('back', 20).replace('<svg', '<svg style="transform:scaleX(-1)"') + '</div>', { cls: 'sc-card--flat' })
    });
  };

  S['o-rewards'] = function (p) {
    var g = p.goal || 'none', pr = p.progress || 0, goalBody;
    if (g === 'none') goalBody = '<div class="sc-sub" style="margin:4px 0 10px">No goal for this period yet</div>' + btn('Propose a goal', { k: 'propose', sm: true });
    else goalBody = '<div class="sc-big">Clean on-time days</div><div class="sc-sub">Target 24 of 26 days · reward Rs 3,000</div><div class="sc-marks">' + (g === 'proposed' ? mark('info', 'Waiting for Imran') : mark('ok', 'Accepted by Imran')) + '</div>' +
      (g === 'accepted' ? '<div class="sc-prog"><i data-k="gp" style="width:' + pr + '%"></i></div><div class="sc-sub" style="margin-top:4px">' + Math.round(pr / 100 * 24) + ' of 24 days</div>' : '');
    return page({
      title: 'Rewards', back: true, tab: 'money', tabs: 'o',
      body: card('<div class="sc-label">Budget and rules</div>' + met([['Budget', 'Rs 10,000'], ['Cap per period', 'Rs 4,000']]) + '<div class="sc-marks" style="margin-top:6px">' + mark('neutral', 'Locked once the period starts') + '</div>') +
        card('<div class="sc-label">Goal</div>' + goalBody, { k: 'goal', cls: p.hlGoal ? 'hl' : '' }) +
        (p.league ? card('<div class="sc-row">' + ic('trophy', 26) + '<div class="grow"><b>League</b><small>Only what Imran chooses to share</small></div><b data-k="lg">' + p.league + '</b></div>', { k: 'league', cls: p.hlLeague ? 'hl' : '' }) : '')
    });
  };

  S['o-recog'] = function () {
    return page({
      title: 'Thank-you', back: true, tab: 'money', tabs: 'o',
      body: '<div class="sc-label">Amount</div>' + chips([['Rs 500', 'r500'], ['Rs 1,000', 'r1000'], ['Rs 2,000', 'r2000']]) +
        '<div class="sc-label" style="margin-top:6px">Reason</div>' + chips([['Careful in the rain', 'rs'], ['On time all week', 'rt'], ['Went the extra mile', 'rx']]) +
        card('<div class="sc-sub">Paid from your reward budget · Rs 6,000 left</div>', { cls: 'sc-card--flat' }) + '<div style="flex:1"></div>' + btn('Send', { k: 'sendr', icon: 'send' })
    });
  };

  /* ---- driver (illustrative) */
  S['d-check'] = function (p) {
    var st = [['c1', 'Tyres look fine', 'Check'], ['c2', 'Fuel is enough', 'Choice'], ['c3', 'Odometer 48,617', 'Number'], ['c4', 'Dashboard photo', 'Photo']];
    return page({
      title: 'Before trip', tab: 'duty', tabs: 'd',
      body: card(st.map(function (r) { return '<div class="sc-chk' + (p.done ? ' on' : '') + '"' + k(r[0]) + '><span class="bx">' + ic('check') + '</span><div><b style="font-size:var(--fs-s)">' + r[1] + '</b><small>' + r[2] + '</small></div></div>'; }).join('')) +
        '<div style="flex:1"></div>' + (p.done ? '<div class="sc-lead" style="text-align:center;color:var(--c-ok)">' + ic('check', 28) + ' Finished</div>' : btn('Finish', { k: 'fin' }))
    });
  };

  S['d-leave'] = function (p) {
    var st = p.stage || 'form', body;
    if (st === 'form') body = '<div class="sc-label">Which days</div>' + chips([['Fri 3 Jan', 'dt1'], ['Sat 4 Jan', 'dt2'], ['Sun 5 Jan', 'dt3']]) + '<div class="sc-label" style="margin-top:6px">Kind</div>' + chips([['Casual', 'lk', true], ['Sick', 'lk2']]) + '<div style="flex:1"></div>' + btn('Send', { k: 'send', icon: 'send' });
    else body = inf(st === 'ok' ? 'ok' : 'info', 'Leave · Fri 3 – Sat 4 Jan', 'Casual', st === 'ok' ? ['ok', 'Approved'] : ['info', 'Waiting for your owner']) + (st === 'ok' ? '<div class="sc-sub" style="padding:0 4px">Approved leave does not break your streak.</div>' : '');
    return page({ title: 'Leave', tab: 'me', tabs: 'd', body: body });
  };

  S['d-alert'] = function () {
    return page({
      title: 'Traffic', tab: 'duty', tabs: 'd',
      body: card('<div class="sc-label">Alert</div><div class="sc-big">Closure near School</div><div class="sc-sub">Your 17:00 pickup may be late</div><div class="sc-marks">' + mark('warn', 'Until 19:30') + '</div>', { tone: 'warn' })
    });
  };

  S['d-sos'] = function (p) {
    var st = p.stage || 'pick';
    return page({
      title: 'Emergency', tab: 'duty', tabs: 'd',
      body: st === 'pick' ? '<div class="sc-lead">What happened?</div>' +
        '<div class="sc-sos" data-k="sos-acc">' + ic('alert', 32) + 'Accident</div><div class="sc-sos" data-k="sos-brk">' + ic('car', 32) + 'Breakdown</div><div class="sc-sos" data-k="sos-oth">' + ic('chat', 32) + 'Other</div>' :
        '<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;text-align:center"><div style="width:100px;height:100px;border-radius:50%;background:var(--c-ok);color:#fff;display:flex;align-items:center;justify-content:center">' + ic('check', 52) + '</div><div class="sc-lead">Your owner has been told</div><div class="sc-sub">Time and position were sent</div></div>' + btn('Call owner', { kind: 'secondary', icon: 'call' })
    });
  };

  S['d-face'] = function (p) {
    var st = p.stage || 'ready', say = { ready: 'Look at the camera', turn: 'Turn your head left', smile: 'Now smile', pass: 'Verified' }[st];
    return page({
      title: 'Face check', tab: 'duty', tabs: 'd',
      body: '<div class="sc-face' + (st === 'pass' ? ' pass' : '') + '" data-k="face"><div class="oval">' + ic(st === 'pass' ? 'check' : 'face') + '</div><div class="say">' + say + '</div></div>'
    });
  };

  S['d-driving'] = function () {
    return page({
      title: 'My driving', tab: 'me', tabs: 'd',
      body: card('<div class="sc-label">This week · your own figures</div>' + met([['Distance', '312 km'], ['Moving time', '14 h 20'], ['Top speed', '84 km/h'], ['Over the limit', '3 %'], ['Speeding episodes', '2'], ['Harsh braking /100 km', '4.1 · avg 2.3'], ['Harsh acceleration /100 km', '1.2 · avg 1.4'], ['Harsh cornering /100 km', '0.8 · avg 0.9'], ['Speed variation', 'Low']])) +
        '<div class="sc-sub" style="padding:0 4px">Each figure is beside your own average of the last 4 weeks.</div>'
    });
  };

  S['d-ask'] = function (p) {
    var st = p.stage || 'form';
    return page({
      title: 'Advance', tab: 'pay', tabs: 'd',
      body: st === 'form' ? card('<div class="sc-label">Available now</div><div class="sc-num">Rs 22,000</div><div class="sc-sub">Of your pay so far</div>') + '<div class="sc-label">How much</div>' + chips([['Rs 10,000', 'am1'], ['Rs 15,000', 'am2'], ['Rs 20,000', 'am3']]) + '<div style="flex:1"></div>' + btn('Ask', { k: 'send', icon: 'send' }) :
        inf(st === 'ok' ? 'ok' : 'info', 'Rs 15,000', st === 'ok' ? 'Taken from your December pay' : 'Advance request', st === 'ok' ? ['ok', 'Approved'] : ['info', 'Waiting for your owner'])
    });
  };

  S['d-expense'] = function (p) {
    var st = p.stage || 'form';
    return page({
      title: 'Expense', tab: 'pay', tabs: 'd',
      body: st === 'form' ? '<div class="sc-label">What for</div>' + chips([['Parking', 'ex1', true], ['Toll', 'ex2'], ['Other', 'ex3']]) +
        card('<div class="sc-row"><div class="grow"><small>Amount</small><b class="sc-num" style="font-size:var(--fs-xl)">Rs 1,200</b></div><div class="sc-photo ok" style="width:78px;flex:0 0 78px">' + ic('doc', 24) + 'Receipt</div></div>') +
        '<div class="sc-seg"><span class="on">Out of pocket</span><span>From the float</span></div><div style="flex:1"></div>' + btn('Send', { k: 'send2', icon: 'send' }) :
        inf(st === 'ok' ? 'ok' : 'info', 'Rs 1,200', 'Parking · receipt photo attached', st === 'ok' ? ['ok', 'Approved'] : ['info', 'Waiting for your owner']) + (st === 'ok' ? '<div class="sc-sub" style="padding:0 4px">Paid back in the next pay run.</div>' : '')
    });
  };

  S['d-goal'] = function (p) {
    return page({
      title: 'A goal', tab: 'me', tabs: 'd',
      body: p.stage === 'accepted' ? '<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;text-align:center"><div style="width:100px;height:100px;border-radius:50%;background:var(--c-ok);color:#fff;display:flex;align-items:center;justify-content:center">' + ic('check', 52) + '</div><div class="sc-lead">Goal accepted</div></div>' :
        card('<div class="sc-label">From your owner</div><div class="sc-big">Clean on-time days</div><div class="sc-sub">Target 24 of 26 scheduled days</div>', { tone: 'info' }) +
        card('<div class="sc-label">Reward if reached</div><div class="sc-num">Rs 3,000</div><div class="sc-sub">Paid after the week closes and the review window</div>') +
        '<div class="sc-sub" style="padding:0 4px">The rules were fixed before the period began. You can read them any time.</div><div style="flex:1"></div><div class="sc-btns">' + btn('Accept', { k: 'accept' }) + btn('Not now', { kind: 'secondary' }) + '</div>'
    });
  };

  S['d-progress'] = function (p) {
    return page({
      title: 'My progress', tab: 'me', tabs: 'd',
      body: card('<div class="sc-label" style="text-align:center">This week</div>' + ring(p.num == null ? 0 : p.num, p.arc == null ? CIRC : p.arc) + met([['Your baseline', '74 · provisional'], ['Against your baseline', '+4']])) +
        card('<div class="sc-row"><div class="grow"><b>Clean on-time days</b><small>Goal: 24 days · Rs 3,000</small></div><b data-k="days">' + (p.days || 0) + ' / 24</b></div><div class="sc-prog"><i data-k="gbar" style="width:' + (p.gbar || 0) + '%"></i></div>') +
        card('<div class="sc-row"><span class="sc-streak">' + ic('flame', 34) + '</span><div class="grow"><b><span data-k="streak">' + (p.streak || 12) + '</span> days in a row</b><small>1 freeze day left this month</small></div></div>')
    });
  };

  S['d-rewards'] = function (p) {
    var rows = p.rows || [];
    return page({
      title: 'My rewards', tab: 'pay', tabs: 'd',
      body: (rows.length ? rows.map(function (r) { return card('<div class="sc-row"><span class="sc-streak" style="color:var(--c-primary)">' + ic('gift', 30) + '</span><div class="grow"><b>' + r.title + '</b><small>' + r.sub + '</small></div><div style="text-align:right"><b>' + r.amt + '</b>' + mark(r.tone, r.label) + '</div></div>', { tone: r.tone === 'ok' ? 'ok' : 'info', cls: r.isNew ? 'hl' : '' }); }).join('') :
        card('<div class="sc-sub">No reward yet. Your goal is on the Me tab.</div>', { cls: 'sc-card--flat' })) +
        '<div style="flex:1"></div>' + btn('Read the rules', { kind: 'secondary', sm: true })
    });
  };

  var HANDLES = ['QuietFalcon', 'BrightOtter', 'SwiftLynx', 'GentleRaven', 'NobleKite', 'CalmWren', 'SunnyIbis', 'RapidHeron', 'MellowFox', 'SteadyCrane', 'LuckyMoth', 'BoldPika'];
  S['d-league'] = function (p) {
    if (p.stage === 'optin') {
      return page({
        title: 'League', tab: 'me', tabs: 'd',
        body: card('<div class="sc-row"><span style="color:var(--c-primary)">' + ic('trophy', 34) + '</span><div class="grow"><b>Weekly league</b><small>Drivers from other homes</small></div><span class="sc-soon">Next release</span></div>') +
          card('<div class="sc-sub" style="color:var(--c-text)">Anonymous. Off until you join. Leave any time. Nobody sees your name, home or photo.</div>') +
          card('<div class="sc-row"><div class="grow"><b>Join the league</b></div><span class="sc-tog" data-k="opt"></span></div>') + '<div style="flex:1"></div>' + btn('Join', { k: 'join' })
      });
    }
    var pos = p.pos || 9, others = HANDLES.slice(), me = 'AmberHeron', rowsH = '';
    for (var q2 = pos - 3; q2 <= pos + 3; q2++) {
      if (q2 === pos) rowsH += '<div class="sc-lg me"><span class="pos">' + q2 + '</span><span class="hd">' + me + ' · you</span></div>';
      else { var idx = q2 < pos ? q2 - 1 : q2 - 2; rowsH += '<div class="sc-lg"><span class="pos">' + q2 + '</span><span class="hd">' + others[idx] + '</span></div>'; }
    }
    return page({
      title: 'League', tab: 'me', tabs: 'd',
      body: card('<div class="sc-row"><span class="sc-tier">Silver</span><div class="grow"><b>Top 30 % this week</b><small>Gap to the next place: 2</small></div><span class="sc-soon">Next release</span></div>') +
        '<div style="display:flex;flex-direction:column;gap:6px">' + rowsH + '</div>' +
        card('<div class="sc-row"><div class="grow"><b style="font-size:var(--fs-s)">Share my tier with my owner</b></div><span class="sc-tog" data-k="share"></span></div>', { cls: 'sc-card--flat' })
    });
  };

  SC.ic = ic; SC.ROUTE = ROUTE;
})();

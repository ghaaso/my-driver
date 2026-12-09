/* =====================================================================
   My Driver owner-UI: window.MDTiles, the offline map layer and place search (md-x-int-maps-pack).
   MOV-038 (tiles from the phone's own disk), FIND-004, MOV-048 (offline place search and reverse lookup).
   Classic script. Reads the road tiles the phone fetched (md-client `packs`) through the shell's optional bridge methods:
     MDNative.packTile(key)            -> base64 of the tile bytes ("" when the phone holds none)   key = <level>_<row>_<col>
     MDNative.packSearch(prefix, n)    -> JSON text, an array of {kind,name_en,name_ur,lat_e7,lon_e7}
     MDNative.packReverse(latE7,lonE7) -> JSON text {road,place}, each a hit or null
   With no such bridge (the stand-in prototype, a browser) every call answers "nothing": layer() is null, search() is [],
   reverse() is null, and the pages keep the sketch they drew before. Nothing here talks to a network.

   Tile layout (md-maps road pack, little-endian): header 52 bytes (magic MDRP, format u16, level u8, pad u8, version u32,
   edge count u32 at 12, payload length u32, SHA-256), then edges: way u64, class u8, oneway u8, speed u16, confidence u8,
   length u32, name (u16 length + UTF-8), point count u16, points (lat e7 i32, lon e7 i32).
   Grid (md-mapbuild): level 0 cells of 4 degrees, level 1 of 1 degree, level 2 of 0.25 degree, rows from -90, columns from -180.
   ===================================================================== */
(function () {
  'use strict';

  var NS = 'http://www.w3.org/2000/svg';
  var CELL = [4, 1, 0.25];
  var MAX_TILES_PER_LEVEL = 16;
  var MAX_EDGES = 4000;
  var cache = {};

  function native() {
    var n = window.MDNative;
    return n && typeof n.packTile === 'function' ? n : null;
  }

  function available() { return native() !== null; }

  function lang() { return (window.MD && window.MD.lang) || 'en'; }

  function b64ToBytes(text) {
    var bin = window.atob(text);
    var out = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  }

  /* The edges of one tile as [{cls, pts:[[lat,lon],..]}], or null when the bytes are not a tile this reader knows. */
  function parseTile(bytes) {
    try {
      if (bytes.length < 52 || String.fromCharCode(bytes[0], bytes[1], bytes[2], bytes[3]) !== 'MDRP') return null;
      var v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
      if (v.getUint16(4, true) !== 1) return null;
      var count = v.getUint32(12, true);
      var at = 52, edges = [];
      for (var e = 0; e < count; e++) {
        var cls = v.getUint8(at + 8);
        at += 8 + 1 + 1 + 2 + 1 + 4;
        at += 2 + v.getUint16(at, true);
        var n = v.getUint16(at, true); at += 2;
        var pts = [];
        for (var i = 0; i < n; i++) {
          pts.push([v.getInt32(at, true) / 1e7, v.getInt32(at + 4, true) / 1e7]);
          at += 8;
        }
        edges.push({ cls: cls, pts: pts });
      }
      return at === bytes.length ? edges : null;
    } catch (err) { return null; }
  }

  function tileEdges(key) {
    if (Object.prototype.hasOwnProperty.call(cache, key)) return cache[key];
    var n = native(), edges = null;
    try {
      var text = n ? n.packTile(key) : '';
      edges = text ? parseTile(b64ToBytes(text)) : null;
    } catch (err) { edges = null; }
    cache[key] = edges;
    return edges;
  }

  function keysFor(level, south, north, west, east) {
    var cell = CELL[level], keys = [];
    var r0 = Math.floor((south + 90) / cell), r1 = Math.floor((north + 90) / cell);
    var c0 = Math.floor((west + 180) / cell), c1 = Math.floor((east + 180) / cell);
    for (var r = r0; r <= r1; r++) {
      for (var c = c0; c <= c1; c++) {
        if (keys.length < MAX_TILES_PER_LEVEL) keys.push(level + '_' + r + '_' + c);
      }
    }
    return keys;
  }

  /* An SVG <g> with the roads inside a window, or null when there is no bridge or no road in the window.
     o = { lat, lng (centre, degrees), spanLat (window height in degrees), spanLng (window width in degrees; optional, else the
           width that keeps the ground square), width, height (the svg viewBox) } */
  function layer(o) {
    if (!available() || !o || !isFinite(o.lat) || !isFinite(o.lng) || !(o.spanLat > 0)) return null;
    var spanLng = o.spanLng > 0 ? o.spanLng : o.spanLat * (o.width / o.height) / Math.max(0.2, Math.cos(o.lat * Math.PI / 180));
    var south = o.lat - o.spanLat / 2, north = o.lat + o.spanLat / 2, west = o.lng - spanLng / 2, east = o.lng + spanLng / 2;
    var groups = { major: [], mid: [], minor: [] }, drawn = 0;
    for (var level = 0; level < 3 && drawn < MAX_EDGES; level++) {
      keysFor(level, south, north, west, east).forEach(function (key) {
        (tileEdges(key) || []).forEach(function (edge) {
          if (drawn >= MAX_EDGES) return;
          var inside = edge.pts.some(function (p) { return p[0] >= south && p[0] <= north && p[1] >= west && p[1] <= east; });
          if (!inside) return;
          var d = edge.pts.map(function (p, i) {
            var px = (p[1] - west) / spanLng * o.width, py = (north - p[0]) / o.spanLat * o.height;
            return (i ? 'L' : 'M') + px.toFixed(1) + ' ' + py.toFixed(1);
          }).join(' ');
          groups[edge.cls <= 1 ? 'major' : edge.cls <= 3 ? 'mid' : 'minor'].push(d);
          drawn++;
        });
      });
    }
    if (!drawn) return null;
    var g = document.createElementNS(NS, 'g');
    g.setAttribute('class', 'md-tiles');
    g.setAttribute('aria-hidden', 'true');
    [['minor', 0.8], ['mid', 1.5], ['major', 2.2]].forEach(function (s) {
      if (!groups[s[0]].length) return;
      var p = document.createElementNS(NS, 'path');
      p.setAttribute('d', groups[s[0]].join(' '));
      p.setAttribute('fill', 'none');
      p.setAttribute('stroke', 'var(--c-border, #b9bfc6)');
      p.setAttribute('stroke-width', String(s[1]));
      p.setAttribute('stroke-linecap', 'round');
      p.setAttribute('stroke-linejoin', 'round');
      g.appendChild(p);
    });
    return g;
  }

  /* The same layer as SVG markup text ('' when there is none), for pages that build their svg as a string. */
  function layerMarkup(o) {
    var g = layer(o);
    return g ? new window.XMLSerializer().serializeToString(g) : '';
  }

  function parse(text) {
    if (typeof text !== 'string' || text === '') return null;
    try { return JSON.parse(text); } catch (err) { return null; }
  }

  /* Places and roads whose name starts with the typed text: [{kind,name_en,name_ur,lat,lng}] (degrees). */
  function search(prefix, limit) {
    var n = window.MDNative;
    if (!n || typeof n.packSearch !== 'function' || !String(prefix || '').trim()) return [];
    var hits = parse(n.packSearch(String(prefix), limit || 8));
    return Array.isArray(hits) ? hits.map(toDegrees) : [];
  }

  function toDegrees(h) {
    return { kind: h.kind, name_en: h.name_en, name_ur: h.name_ur, lat: h.lat_e7 / 1e7, lng: h.lon_e7 / 1e7 };
  }

  /* "Near X, on Y road" for a point in degrees: {road, place} (each a hit or null), or null with no bridge. */
  function reverse(lat, lng) {
    var n = window.MDNative;
    if (!n || typeof n.packReverse !== 'function' || !isFinite(lat) || !isFinite(lng)) return null;
    var r = parse(n.packReverse(Math.round(lat * 1e7), Math.round(lng * 1e7)));
    if (!r || typeof r !== 'object') return null;
    return { road: r.road ? toDegrees(r.road) : null, place: r.place ? toDegrees(r.place) : null };
  }

  function nameOf(hit) {
    var ur = lang() === 'ur';
    return (ur ? hit.name_ur || hit.name_en : hit.name_en || hit.name_ur) || '';
  }

  /* A line of text for a reverse lookup, or '' when nothing is known: "Near Lahore, on Mall Road". */
  function describe(lat, lng) {
    var r = reverse(lat, lng);
    if (!r || (!r.road && !r.place)) return '';
    var ur = lang() === 'ur';
    var parts = [];
    if (r.place) parts.push((ur ? 'قریب ' : 'Near ') + nameOf(r.place));
    if (r.road) parts.push((ur ? 'سڑک ' : 'on ') + nameOf(r.road));
    return parts.join(ur ? '، ' : ', ');
  }

  /* A search box: a text field and a short list of matches. onPick(hit) gets {lat, lng, name}. null with no bridge. */
  function searchBox(o) {
    var n = window.MDNative;
    if (!n || typeof n.packSearch !== 'function') return null;
    var ur = lang() === 'ur';
    var wrap = document.createElement('div');
    wrap.className = 'md-tiles-search';
    var input = document.createElement('input');
    input.type = 'search';
    input.className = 'md-tiles-input';
    input.setAttribute('aria-label', ur ? 'جگہ تلاش کریں' : 'Search a place');
    input.placeholder = ur ? 'جگہ تلاش کریں' : 'Search a place';
    input.style.cssText = 'width:100%;box-sizing:border-box;padding:8px;font:inherit';
    var list = document.createElement('ul');
    list.className = 'md-tiles-list';
    list.style.cssText = 'list-style:none;margin:4px 0 0;padding:0';
    input.addEventListener('input', function () {
      list.textContent = '';
      search(input.value, 6).forEach(function (hit) {
        var li = document.createElement('li');
        var b = document.createElement('button');
        b.type = 'button';
        b.style.cssText = 'width:100%;text-align:start;padding:8px;font:inherit;background:none;border:0;border-bottom:1px solid var(--c-border, #ddd)';
        b.textContent = nameOf(hit);
        b.addEventListener('click', function () {
          list.textContent = '';
          input.value = nameOf(hit);
          if (o && typeof o.onPick === 'function') o.onPick({ lat: hit.lat, lng: hit.lng, name: nameOf(hit) });
        });
        li.appendChild(b);
        list.appendChild(li);
      });
    });
    wrap.appendChild(input);
    wrap.appendChild(list);
    return wrap;
  }

  window.MDTiles = {
    available: available,
    layer: layer,
    search: search,
    reverse: reverse,
    describe: describe,
    searchBox: searchBox,
    layerMarkup: layerMarkup,
    parseTile: parseTile,
    clear: function () { cache = {}; }
  };
})();

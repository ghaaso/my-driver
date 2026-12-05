# P31 state: decision record for ADR-003 offline maps

Session 18b6d3bb, kind analyse (P31, `analyse: P31 learn-offline-maps`, Opus high).
Form: decision record (product-timeline §6.5.8), chosen because the window is past 205 K (learners' own estimates ran 65-80 K low). Read for this step: P31-step2.md §1-§2, product-timeline §3.0 L67-93, and the orchestrator's step-2 message with rulings UR-1 to UR-27 (they outrank the brief). Not read: the design papers' appendices and reviews, the domain maps (the successor maps requirement ids). `[n]` cites a row of `docs\learning\P31-learning-record.md` ("What I now hold" item `H n` or resource `#n`).

## Problem

Maps, tiles, distance and map matching on the phones, for Pakistan (A1), with no paid map API and no third-party cloud API (A7; UR-1 bans Google Maps cloud APIs; phone location services allowed). Phones hold the data (A7, A10); low server cost (X2). New needs from tonight's rulings: speed against the posted limit for driving performance (UR-22), traffic alerts on the car's trips from public sources fetched by our server (UR-24), and guiding the owner on foot to the waiting car and driver (UR-25).

## Decisions

**D1. Map data: OpenStreetMap only, built on our server from the Geofabrik Pakistan extract.** The Pakistan `.osm.pbf` is 151 MB, cut daily by a buffered polygon [#17, H4]. Our server pulls it on a schedule and builds every map artefact below. Rejected: Google Maps/Places APIs (UR-1, A7); tile.openstreetmap.org (offline use and prefetch are banned and blocked [#14, H10]); public Nominatim (no autocomplete, no systematic or periodic app use, 1 req/s [#14, H18]); commercial tile or map vendors (paid, third-party cloud, A7).

**D2. Basemap: vector tiles (MVT) in PMTiles files, served as static files from our own cheap storage.** Built with Planetiler from the PBF (no database; RAM ≈ 0.5× PBF and disk 5-10× PBF, seconds to minutes for a 151 MB input [#6, H8]). We publish one file per region: a country file at low zoom, plus a file per city (bbox or polygon extract, `pmtiles extract`, cheap on a clustered archive [#5, H7]). The phone downloads the files it needs once over HTTP and refreshes them by whole-file replacement, because PMTiles is read-only [H7]. Zoom is capped per file (each zoom about doubles the size [H7]). Rejected:
- MapLibre offline packs: 6,000-tile default cap, a SQLite pack tied to a style URL, and the 50 MB ambient cache shared with packs [#15, H9].
- MBTiles: built for a server process; no stated advantage on the phone here [H7].
- Raster tiles: larger, and no restyling or Urdu labels.
- Our own tile server: running cost (X2).

**D3. Rendering: MapLibre Native on Android and iOS with a local `pmtiles://file://` source.** Glyph PBF ranges (Latin, plus Arabic-script fonts through `font-faces` for Urdu) and sprites (@1x, @2x) ship in the app assets, because Native has no local-font fallback [#15, H9]. PMTiles sources bypass offline packs and caching, which is what we want [#15]. This is the machinery only; no map screen is designed (X1). The Rust core does not render; it supplies data and positions.

**D4. Road pack: our own compact routable road graph, built on the server from OSM and read by the Rust core on the phone.** The pack holds, per edge:
- geometry and geodesic length;
- `highway` class, `oneway` (including the implied cases), `access`, `junction`, name and ref;
- the speed limit (D6);
- the OSM way id;
- turn restrictions from relations [#1, H1-H2].

It is split into hierarchical tiles on Valhalla's grid: level 0 at 4° (motorway, trunk, primary), level 1 at 1° (secondary, tertiary), level 2 at 0.25° (local). A phone keeps the whole-country levels 0-1 and level-2 tiles only around its own city, and each tile is replaced on its own [#8, H14]. Each tile carries an R-tree over edge bounding boxes for candidate search, used filter-then-refine [#11, H20].

Rejected:
- Valhalla on the device (`valhalla-mobile`): proven, but C++ beside a Rust core (A11), a larger tile format with data we do not need, and a second engine to ship on both platforms. It is kept as the fallback if D5 under-performs.
- OSRM: server-centred, with no documented on-device mode [#7, H14].
- GraphHopper: Java, and Android offline is "no longer officially supported" [#9, H14].
- OsmAnd OBF: a custom format with routing internals not documented [#17].

**D5. Map matching runs on the driver's phone in the Rust core: an HMM per Newson-Krumm as Valhalla Meili documents it [#8, H15-H16].**
- Candidates come from edges within the search radius (start 50 m, capped at 100 m; widened by the fix's reported accuracy). Fixes closer than 10 m are interpolated. Gaps over 2,000 m (or long time gaps) break the trace.
- Emission: Gaussian with σ_z (start 4.07 m). Transition: exp(-|route distance - great-circle distance| / β) with β = 3.
- Solved by the lazy Dijkstra-style Viterbi, with route distances from a bounded A* on the road pack (search limit 5× the distance between fixes).
- It runs in batch at trip end and incrementally during a trip, cutting the trace at unambiguous points [#7, H15].
- Output per fix: matched / interpolated / unmatched, the edge, offset and distance from the trace; plus a match confidence (D-type output like OSRM's 0-1 [#7]).
- The raw trace stays on the phone (A7, A10). Matched trips are stored as edge-id sequences with the pack version, because ids change between builds [#9].

Rejected:
- Server-side matching with OSRM or Valhalla: server CPU cost per trip, and the trace would have to leave the phone, against X2 (UR-7 keeps location on our server, but matching there is not needed for it).
- Snap-to-nearest-road: wrong at junctions and parallel roads [H16].

**D6. Speed limits (UR-22): from the OSM `maxspeed` tags in the road pack, with a confidence level.** `posted` means the way carries `maxspeed` (km/h by default; `mph` and conditional forms parsed). `inferred` means it is filled from a per-`highway`-class default table for Pakistan, kept as data on the server and versioned [#1, H2]. A speed-over-limit event is raised only on matched edges with match confidence above a threshold, and is labelled posted or inferred, so the employer sees how sure it is (UR-10: every flag goes to the employer; pay is cut only on the employer's confirmation). How speed, speed variation, harsh acceleration, braking and cornering are detected is P38's decision; this ADR supplies only matched edge, limit and confidence per fix.

**D7. Distance: trip distance is the sum of matched edge lengths, partial edges included.** Unmatched stretches are measured by the geodesic (haversine) sum over filtered fixes. Never planar degrees [#11, H19]. Each trip records which method covered how much of it.

**D8. Traffic alerts (UR-24): our server joins public alerts to each car's route corridor; the phone filters again.**
- Sources, in order:
  - (a) public closure, jam and incident feeds from Pakistani traffic authorities, fetched by our server (UR-24 allows this); which feeds exist is unknown (open risk OR-6);
  - (b) OSM construction and closure tags from the daily extract [#1];
  - (c) crowd jams from our own fleet: phones upload per-edge speed summaries (edge id, time bucket, speed) and the server flags edges far below their usual speed. This is our own data, not a third-party API.
- Relevance: each car's corridor is the set of H3 cells (resolution 8, about 0.74 km² [#12, H20]) along its recent matched trips, plus any planned trip. An alert's geometry maps to cells too, and a cell-set intersection selects the cars.
- The phone re-checks against the exact edges and passes the hits to the watchdog ranking (UR-23; ranking and delivery belong to the notifications ADR-005, P33).
- Rejected: Google traffic (UR-1); routing-based traffic modelling (needs CH/MLD on a server; no gain for alerts).

**D9. Find my driver (UR-25): bearing and distance, on foot, from two phone locations, with no routing.**
- The driver's phone sends its live fix and accuracy through our server's relay (transport is ADR-005's) for the duration of the "find" session only.
- The owner's phone computes geodesic distance and initial bearing from its own fix and points by its compass heading. It also shows both points on the D3 basemap.
- Poor GPS in parking areas:
  - (1) at the trip's last stop the driver's phone saves a "parked" fix, the best-accuracy fix of the stop's first minutes before the signal degrades. It is used whenever the live fix is worse than it.
  - (2) Both accuracy radii are always shown, and the distance is shown as a range.
  - (3) Within about 50 m, or when the radii overlap, it switches to "close": the parked fix plus one-tap call and WhatsApp (UR-26).
- No walking routing in R1: OSM footways and parking aisles are sparse, and a straight bearing is what the owner needs on foot.

**D10. Geofences: geometry tests run in the Rust core; platform geofences serve only as wake-up triggers.**
- Circles use a haversine distance against the radius. Polygons use the winding-number test with a bounding-box prefilter and an epsilon band reported as "on the boundary" [#16, H22]. Polygons are validated on entry [#11, H21].
- Platform fences (Android: 100 per app, ≥100-150 m radius, minutes of latency; iOS: 20 regions, about a 200 m cushion) only wake the app [#13, #16, H23].
- The fence semantics (what a fence means for presence) belong to the location-presence design.

**D11. Geocoding offline: a small place index in the road pack, no address geocoder in R1.**
- Contents: place nodes (city to hamlet), named roads and named POIs, with English and Urdu names (A1). It is built on the server and tiled with the road pack.
- Reverse geocoding ("near X, on Y road") returns the nearest named road on the matched edge plus the containing or nearest place.
- Forward search is name prefix search over the same index.
- Rejected: Nominatim or Photon on the phone (planet-scale PostgreSQL, or a 95 GB planet / Java 21 [#10, H17-H18]); libpostal (1.8 GB model, and not a geocoder [H18]); public Nominatim (policy, A7).

**D12. Licence (ODbL).**
- Both apps show "© OpenStreetMap contributors", linked to the copyright page, on every map view. It may collapse after 5 s and must stay findable [#14, H11].
- The basemap, road pack and place index are Derivative Databases or Produced Works of OSM. Our server offers them under ODbL on request; they are pure OSM derivatives.
- Our own data (trips, crowd speeds, speed-limit defaults, alerts) is kept in separate layers, so it forms a Collective Database. We never merge our corrections into OSM-derived features of the same type (the horizontal-layers rule) [#14, H11].

## Requirements in outline (`MAP-` ids)

- MAP-01 (R1) Server pulls the Geofabrik Pakistan extract on a schedule and records its timestamp.
- MAP-02 (R1) Server builds PMTiles basemaps (country low-zoom, per-city) and publishes them as static files with version and hash.
- MAP-03 (R1) Server builds the tiled road pack (3 levels) with the place index and the speed-limit defaults table; per-tile versions.
- MAP-04 (R1) Phones download and replace map files per region by version; storage use is reported.
- MAP-05 (R1) MapLibre Native renders the local PMTiles with bundled glyphs (English, Urdu) and sprites; no network needed.
- MAP-06 (R1) Rust core: candidate search over the road pack (R-tree), bounded A* route distance.
- MAP-07 (R1) Rust core: HMM map matching (batch at trip end, incremental during trips) with per-fix status and match confidence.
- MAP-08 (R1) Matched trips are stored as edge-id sequences with the pack version and OSM way ids.
- MAP-09 (R1) Speed limit per matched fix with posted/inferred confidence, supplied to P38's detectors.
- MAP-10 (R1) Trip distance from matched edges with a geodesic fallback; method shares recorded.
- MAP-11 (R1) Per-edge speed summaries uploaded for crowd jam detection.
- MAP-12 (R1) Server fetches public traffic sources and OSM closures, maps alerts to H3 res-8 cells, and selects cars by corridor.
- MAP-13 (R1) Phone re-checks alerts against exact corridor edges and hands them to the watchdog ranking (ADR-005).
- MAP-14 (R1) Find-my-driver: live fix relay, parked fix at the trip's last stop, geodesic distance and bearing with accuracy ranges, a close-range mode.
- MAP-15 (R1) Geofence geometry (circle, polygon with holes) in the Rust core; platform fences as triggers only.
- MAP-16 (R1) Offline reverse geocoding and name search from the place index, in English and Urdu.
- MAP-17 (R1) OSM attribution on every map view; ODbL offer of derived databases; own data in separate layers.
- MAP-18 (later) Walking guidance inside parking structures, if a source of indoor data appears.
- MAP-19 (later) In-app turn-by-turn navigation (see proposal P-1).

## Dependencies (assumptions where not written)

- ADR-005 notifications (P33): relay and transport for find-my-driver, and alert delivery and ranking (UR-23).
- The local-first data ADR (P30): storage of traces, matched trips and map files on the phone; sync of speed summaries.
- The client technology ADR (P29): MapLibre Native from the Rust-core app on Android and iOS.
- The server ADR (P32): the scheduled build jobs and static file hosting on our cheap storage (UR-7).
- P38: driving-event detection consumes MAP-09.
- The location-presence design (P21): fence semantics, and the sampling rate that feeds MAP-07.

## Open risks (each by name; device claims are open until shown on drivers' phones, DOC §6)

- OR-1 `maxspeed` coverage of Pakistani OSM roads: unknown. Without it most limits are inferred.
- OR-2 Pakistan's legal default speed limits per road class: not learned. The defaults table needs a source.
- OR-3 Map-file sizes for Pakistan (basemap per zoom; road pack): not measured. The only basis is the planet ratio (PBF 92 GB to PMTiles 81 GB, #6).
- OR-4 Matching quality on Pakistani roads with phone GNSS (urban canyons, sparse sampling, OSM gaps): Meili defaults come from elsewhere [H16].
- OR-5 GPS in parking areas and multi-storey or underground parking: the parked-fix method of D9 is unproven on devices.
- OR-6 Which public traffic feeds exist for Pakistani cities, their formats and terms: not studied.
- OR-7 Crowd jam detection needs enough cars per edge; its density at 10,000-30,000 users is unknown.
- OR-8 Urdu (Arabic-script, Nastaliq) label rendering in MapLibre Native: not verified [#15 font-faces only].
- OR-9 Learning gaps carried by name: the ODbL legal text and the OSMF Geocoding and Collective Database guidelines; the OpenMapTiles schema; the OSM multipolygon page; CH vs MLD figures; OsmAnd HH internals; Nominatim on SQLite; the current iOS CLMonitor docs (iOS limits are from Apple's 2016 guide); PNPOLY; MBTiles in MapLibre Native.
- OR-10 Building our own matcher and road pack is new code, held only by tests. The fallback is `valhalla-mobile` (D4).
- OR-11 The design papers' appendix A ids were not read in this form. The successor maps MAP- ids to them and lists any conflict for the orchestrator.

## Proposals (X3)

- P-1 Navigation for the driver by hand-off to the phone's own maps app (as UR-26 does for calls), instead of building turn-by-turn in R1.
- P-2 At park, the driver's phone saves the parked fix automatically; an optional one-tap photo of the level or pillar sign makes find-my-driver work underground.
- P-3 Our own fleet as a traffic source (D8c) makes alerts work where no public feed exists. It is also a selling point ("your car's usual routes, watched").

## Next step

A successor writes `C:\Users\User\OneDrive\Documents\My Driver\docs\architecture\adr\ADR-003-offline-maps.md` from this file and changes no decision.

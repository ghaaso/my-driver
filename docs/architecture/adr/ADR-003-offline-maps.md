# ADR-003: Offline maps, tiles, road data, map matching, distance and geofences

Deliverable of the successor write-up session for P31. Every decision below (D1-D12) was made by session P31 (`analyse: P31 learn-offline-maps`, session 18b6d3bb, Opus high) and handed over in `archive\.harness\P31-STATE.md`. This write-up changes none of them. Where a decision contradicts a source read for the write-up, the decision stands and the contradiction is listed under "Conflicts found". The orchestrator's rulings on P31's three proposals are recorded under "Proposals". Evidence marks: `[Pn]` = a row of P31's learning record `docs\learning\P31-learning-record.md` as cited in the decision record (resource `#n`, "What I now hold" item `Hn`); this write-up did not re-read that record, so those marks are carried, not re-verified. `PS` = `archive\.harness\P31-STATE.md`. `LP` = `docs\product\design\LOCATION-PRESENCE.md`; `FM` = `docs\product\design\FUEL-MILEAGE.md`; `INT` = `INTEGRITY.md`; `PRV` = `PRIVACY.md`; `PT` = `docs\plan\product-timeline.md`. Verified = read in this write-up at the cited line.

## 1. Status

Proposed by P31; written up by the successor session. Orchestrator's rulings P-1, P-2, P-3: ACCEPTED (section 9). Not reviewed (no review sessions, ORCHESTRATION §1 decision 10). Correctness comes later from tests, clippy and the landing check. Device claims are open risks until shown on drivers' phones (ORCHESTRATION §6, "Code yields candidates; device evidence yields conclusions").

## 2. Context

The problem (PS "Problem"): maps, tiles, distance and map matching on the phones, for Pakistan (A1: PT:77), with no paid map API and no third-party cloud API (A7: PT:83). The phones hold the data (A7, A10: PT:83, PT:86); the operating cost must stay low (X2: PT:92). The user bans Google Maps cloud APIs and allows the phone's own location services (UR-1; `.harness\ORCHESTRATOR-STATE.md:18`).

New needs from the user's rulings of 2026-12-05 (`.harness\ORCHESTRATOR-STATE.md:33-38`, verified; read as data):
- UR-22: driving performance from phone sensors, including speed against the posted limit. This ADR supplies the limit, the matched edge and a confidence per fix; P38 decides detection.
- UR-24: traffic alerts on the car's trips, from public sources fetched by our server, with no Google Maps cloud APIs.
- UR-25: find my driver, guiding the owner on foot to the waiting car and driver.
- Related: UR-7 keeps location on our own cheap-storage server (PS D5); UR-9 sets no privacy limits; UR-10 sends every flag to the employer, with pay cut only on the employer's confirmation; UR-23 ranks owner notifications as a watchdog; UR-26 gives one-tap call and WhatsApp through the phone's apps.

What the design papers already hold on this subject (verified):
- LP:227 MOV-038 "Map tiles come from a self-hosted or bundled offline source."; LP:235 MOV-046 forbids every Google Maps cloud API.
- LP:264-265 (Appendix C): reverse geocoding "Named places in R1; no third-party geocoder"; map matching "None in R1 (OBJ-1)".
- FM:303 FUEL-019 map matching is "later", dependent on the "offline-maps design"; FM:307-308 FUEL-023 and FUEL-024 set the R1 haversine path-sum.
- This ADR replaces plan item P05 (maps and tiles) of the earlier plan (`archive\docs\plan\briefs\P31-step2.md:28`).

X1: no map screen is designed here; screens are named only as consumers of the machinery.

## 3. Options considered

Cost "against X2" is what P31's record states; where it states nothing, this is said. Marks: `[Pn]` carried from P31's record.

### 3.1 Map data source (D1)
| Option | Evidence | Against X2 and the rules | Outcome |
|---|---|---|---|
| OpenStreetMap, built on our server from the Geofabrik Pakistan extract | PBF 151 MB, cut daily by a buffered polygon [#17, H4] | free data; one scheduled server job; no per-use cost | CHOSEN (D1) |
| Google Maps / Places APIs | | banned by UR-1 and A7 | rejected |
| tile.openstreetmap.org as the tile source | offline use and prefetch are banned and blocked [#14, H10] | not usable for offline phones | rejected |
| Public Nominatim | no autocomplete, no systematic or periodic app use, 1 request/s [#14, H18] | policy bars app use; A7 | rejected |
| Commercial tile or map vendors | | paid third-party cloud, against A7 | rejected |

### 3.2 Basemap format and delivery (D2)
| Option | Evidence | Against X2 | Outcome |
|---|---|---|---|
| Vector tiles (MVT) in PMTiles files, static files on our own cheap storage, built with Planetiler | Planetiler needs no database; RAM about 0.5x the PBF, disk 5-10x, seconds to minutes for a 151 MB input [#6, H8]; `pmtiles extract` is cheap on a clustered archive [#5, H7]; each zoom about doubles the size [H7] | static hosting only; no tile server to run | CHOSEN (D2) |
| MapLibre offline packs | 6,000-tile default cap; a SQLite pack tied to a style URL; the 50 MB ambient cache is shared with packs [#15, H9] | limits and coupling to a style URL | rejected |
| MBTiles | built for a server process; no stated advantage on the phone here [H7] | no gain stated | rejected |
| Raster tiles | larger; no restyling or Urdu labels | larger downloads | rejected |
| Our own tile server | | running cost (X2) | rejected |

### 3.3 Rendering (D3)
Chosen: MapLibre Native on Android and iOS with a local `pmtiles://file://` source. Evidence: PMTiles sources bypass offline packs and caching [#15]; Native has no local-font fallback, so glyphs and sprites ship in the app [#15, H9]. P31 lists no rejected rendering engine; the alternative rejected in effect is the offline-pack route of 3.2.

### 3.4 Road data and routing engine (D4)
| Option | Evidence | Outcome |
|---|---|---|
| Our own compact routable road graph, built on the server from OSM, tiled on Valhalla's grid, read by the Rust core | Valhalla's hierarchy: level 0 at 4 degrees, level 1 at 1 degree, level 2 at 0.25 degrees [#8, H14]; R-tree per tile, filter-then-refine [#11, H20] | CHOSEN (D4) |
| Valhalla on the device (`valhalla-mobile`) | proven; but C++ beside a Rust core (A11: PT:87), a larger tile format with data we do not need, a second engine on both platforms | rejected; kept as the fallback if D5 under-performs (OR-10) |
| OSRM | server-centred, no documented on-device mode [#7, H14] | rejected |
| GraphHopper | Java; Android offline "no longer officially supported" [#9, H14] | rejected |
| OsmAnd OBF | custom format, routing internals not documented [#17] | rejected |

### 3.5 Map matching (D5)
| Option | Evidence | Outcome |
|---|---|---|
| HMM per Newson-Krumm, as Valhalla Meili documents it, in the Rust core on the driver's phone | Meili parameters and the lazy Dijkstra-style Viterbi [#8, H15-H16]; OSRM's 0-1 confidence output as the model for a match confidence [#7] | CHOSEN (D5) |
| Server-side matching (OSRM or Valhalla) | server CPU per trip; the trace would have to leave the phone, against X2 (UR-7 keeps location on our server, but matching there is not needed for it) | rejected |
| Snap-to-nearest-road | wrong at junctions and parallel roads [H16] | rejected |

### 3.6 Offline geocoding (D11)
Chosen: a small place index in the road pack. Rejected: Nominatim or Photon on the phone (planet-scale PostgreSQL, or a 95 GB planet and Java 21 [#10, H17-H18]); libpostal (1.8 GB model, and not a geocoder [H18]); public Nominatim (policy, A7).

### 3.7 Traffic alerts (D8)
Chosen: server-side join of public alerts to each car's corridor, with the phone filtering again. Rejected: Google traffic (UR-1); routing-based traffic modelling (needs CH/MLD on a server; no gain for alerts).

### 3.8 Find my driver (D9)
Chosen: bearing and distance from two phone locations, with no routing. Rejected in effect: walking routing, because OSM footways and parking aisles are sparse and a straight bearing is what the owner needs on foot (PS D9).

## 4. Decision

### D1. Map data: OpenStreetMap only, built on our server from the Geofabrik Pakistan extract
The Pakistan `.osm.pbf` is 151 MB, cut daily by a buffered polygon [#17, H4]. Our server pulls it on a schedule and builds every map artefact below. Rejected options: section 3.1.

### D2. Basemap: vector tiles (MVT) in PMTiles files, served as static files from our own cheap storage
Built with Planetiler from the PBF (no database; RAM about 0.5x the PBF and disk 5-10x, seconds to minutes for a 151 MB input [#6, H8]). One file per region is published: a country file at low zoom, plus a file per city (bbox or polygon extract with `pmtiles extract`, cheap on a clustered archive [#5, H7]). The phone downloads the files it needs once over HTTP and refreshes them by whole-file replacement, because PMTiles is read-only [H7]. Zoom is capped per file (each zoom about doubles the size [H7]).

### D3. Rendering: MapLibre Native on Android and iOS with a local `pmtiles://file://` source
Glyph PBF ranges (Latin, plus Arabic-script fonts through `font-faces` for Urdu) and sprites (@1x, @2x) ship in the app assets, because Native has no local-font fallback [#15, H9]. PMTiles sources bypass offline packs and caching, which is wanted [#15]. This is the machinery only; no map screen is designed (X1). The Rust core does not render; it supplies data and positions.

### D4. Road pack: our own compact routable road graph, built on the server from OSM and read by the Rust core on the phone
Per edge the pack holds:
- geometry and geodesic length;
- `highway` class, `oneway` (including the implied cases), `access`, `junction`, name and ref;
- the speed limit (D6);
- the OSM way id;
- turn restrictions from relations [#1, H1-H2].

It is split into hierarchical tiles on Valhalla's grid: level 0 at 4 degrees (motorway, trunk, primary), level 1 at 1 degree (secondary, tertiary), level 2 at 0.25 degrees (local). A phone keeps the whole-country levels 0-1 and level-2 tiles only around its own city, and each tile is replaced on its own [#8, H14]. Each tile carries an R-tree over edge bounding boxes for candidate search, used filter-then-refine [#11, H20].

### D5. Map matching runs on the driver's phone in the Rust core: an HMM per Newson-Krumm, as Valhalla Meili documents it [#8, H15-H16]
- Candidates come from edges within the search radius (start 50 m, capped at 100 m; widened by the fix's reported accuracy). Fixes closer than 10 m are interpolated. Gaps over 2,000 m (or long time gaps) break the trace.
- Emission: Gaussian with sigma_z (start 4.07 m). Transition: exp(-|route distance - great-circle distance| / beta) with beta = 3.
- Solved by the lazy Dijkstra-style Viterbi, with route distances from a bounded A* on the road pack (search limit 5x the distance between fixes).
- It runs in batch at trip end and incrementally during a trip, cutting the trace at unambiguous points [#7, H15].
- Output per fix: matched / interpolated / unmatched, the edge, offset and distance from the trace; plus a match confidence (like OSRM's 0-1 output [#7]).
- The raw trace stays on the phone (A7, A10). Matched trips are stored as edge-id sequences with the pack version, because ids change between builds [#9].

### D6. Speed limits (UR-22): from the OSM `maxspeed` tags in the road pack, with a confidence level
`posted` means the way carries `maxspeed` (km/h by default; `mph` and conditional forms parsed). `inferred` means it is filled from a per-`highway`-class default table for Pakistan, kept as data on the server and versioned [#1, H2]. A speed-over-limit event is raised only on matched edges with match confidence above a threshold, and is labelled posted or inferred, so the employer sees how sure it is (UR-10: every flag goes to the employer; pay is cut only on the employer's confirmation). How speed, speed variation, harsh acceleration, braking and cornering are detected is P38's decision; this ADR supplies only the matched edge, the limit and the confidence per fix.

### D7. Distance: trip distance is the sum of matched edge lengths, partial edges included
Unmatched stretches are measured by the geodesic (haversine) sum over filtered fixes. Never planar degrees [#11, H19]. Each trip records which method covered how much of it.

### D8. Traffic alerts (UR-24): our server joins public alerts to each car's route corridor; the phone filters again
Sources, in order:
- (a) public closure, jam and incident feeds from Pakistani traffic authorities, fetched by our server (UR-24 allows this); which feeds exist is unknown (OR-6);
- (b) OSM construction and closure tags from the daily extract [#1];
- (c) crowd jams from our own fleet: phones upload per-edge speed summaries (edge id, time bucket, speed) and the server flags edges far below their usual speed. This is our own data, not a third-party API. Orchestrator ruling P-3: our own fleet's slow-speed reports are a traffic source (section 9).

Relevance: each car's corridor is the set of H3 cells (resolution 8, about 0.74 km2 [#12, H20]) along its recent matched trips, plus any planned trip. An alert's geometry maps to cells too, and a cell-set intersection selects the cars. The phone re-checks against the exact edges and passes the hits to the watchdog ranking (UR-23; ranking and delivery belong to the notifications ADR-005, P33).

### D9. Find my driver (UR-25): bearing and distance, on foot, from two phone locations, with no routing
- The driver's phone sends its live fix and accuracy through our server's relay (transport is ADR-005's) for the duration of the "find" session only.
- The owner's phone computes geodesic distance and initial bearing from its own fix and points by its compass heading. It also shows both points on the D3 basemap.
- Poor GPS in parking areas:
  1. At the trip's last stop the driver's phone saves a "parked" fix, the best-accuracy fix of the stop's first minutes before the signal degrades. It is used whenever the live fix is worse than it. Orchestrator ruling P-2: the parked location is saved automatically at the trip's last stop, with an optional photo of the level or pillar sign (section 9).
  2. Both accuracy radii are always shown, and the distance is shown as a range.
  3. Within about 50 m, or when the radii overlap, it switches to "close": the parked fix plus one-tap call and WhatsApp (UR-26).
- No walking routing in R1: OSM footways and parking aisles are sparse, and a straight bearing is what the owner needs on foot.

### D10. Geofences: geometry tests run in the Rust core; platform geofences serve only as wake-up triggers
Circles use a haversine distance d against the radius r, judged with the fix's accuracy a as the three-state verdict of INT-21 and MOV-020: inside if d+a <= r, outside if d-a > r, otherwise uncertain (orchestrator's ruling on conflict C7, 2026-12-05). Polygons use the winding-number test with a bounding-box prefilter and an epsilon band reported as "on the boundary" [#16, H22]. Polygons are validated on entry [#11, H21]. Platform fences (Android: 100 per app, at least 100-150 m radius, minutes of latency; iOS: 20 regions, about a 200 m cushion) only wake the app [#13, #16, H23]. The fence semantics (what a fence means for presence) belong to the location-presence design.

### D11. Geocoding offline: a small place index in the road pack, no address geocoder in R1
- Contents: place nodes (city to hamlet), named roads and named POIs, with English and Urdu names (A1). It is built on the server and tiled with the road pack.
- Reverse geocoding ("near X, on Y road") returns the nearest named road on the matched edge plus the containing or nearest place.
- Forward search is name prefix search over the same index.

### D12. Licence (ODbL)
- Both apps show "(c) OpenStreetMap contributors", linked to the copyright page, on every map view. It may collapse after 5 s and must stay findable [#14, H11].
- The basemap, road pack and place index are Derivative Databases or Produced Works of OSM. Our server offers them under ODbL on request; they are pure OSM derivatives.
- Our own data (trips, crowd speeds, speed-limit defaults, alerts) is kept in separate layers, so it forms a Collective Database. We never merge our corrections into OSM-derived features of the same type (the horizontal-layers rule) [#14, H11].

## 5. Consequences

All marks below are `inferred` from the decisions unless a source is cited.

- The server gains scheduled build jobs: pull the extract, build PMTiles, build the road pack and place index, build the speed-limit defaults table (MAP-01 to MAP-03). Its output is static files on cheap storage (D2; UR-7), with version and hash. There is no tile server and no database for maps (X2).
- Map files are downloaded per region and replaced whole by version; the phone's storage use is reported (MAP-04). The sizes for Pakistan are not measured (OR-3).
- The Rust core gains new code held only by tests: the candidate search, the bounded A*, the HMM matcher, the geofence geometry and the place index reader (OR-10). The fallback is `valhalla-mobile` (D4).
- Matched trips are stored as edge-id sequences tied to a pack version (MAP-08), so a pack update does not silently re-map stored trips.
- P38 (driving telematics) consumes the per-fix speed limit and its confidence (MAP-09); how events are detected is not decided here.
- Trip distance changes in kind from the design papers' R1 haversine path-sum to matched-edge lengths with a geodesic fallback (D7); see Conflicts found, C4.
- Matching on the phone moves battery cost to the phone and server CPU cost to zero for matching (D5); the battery cost is not measured (OR-4, OR-5).
- Crowd jam detection needs speed summaries from phones to reach our server (MAP-11); this sends location-derived data to the server, which UR-7 and UR-9 allow and the design papers' R1 text did not (Conflicts found, C6).
- Find my driver adds a live-fix relay session on duty-end, which the design papers' R1 text excluded (Conflicts found, C5).
- Both apps carry the OSM attribution on every map view and the product offers ODbL derived databases on request (MAP-17). The ODbL legal text itself was not studied in full (OR-9).
- Navigation is handed to the phone's own maps app, so R1 builds no turn-by-turn (P-1, section 9). The phone's maps app is outside this ADR's control: what it calls in the cloud is not ours to choose (inferred; for the orchestrator to weigh against UR-1, which bans our use of Google Maps cloud APIs).

## 6. Requirements served

### 6.1 This ADR's own requirement ids (from PS)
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
- MAP-14 (R1) Find-my-driver: live fix relay, parked fix at the trip's last stop (automatic, with an optional photo of the level or pillar sign, P-2), geodesic distance and bearing with accuracy ranges, a close-range mode.
- MAP-15 (R1) Geofence geometry (circle, polygon with holes) in the Rust core, with the three-state verdict using the fix's accuracy (inside if d+a <= r, outside if d-a > r, otherwise uncertain; orchestrator's ruling on C7); platform fences as triggers only.
- MAP-16 (R1) Offline reverse geocoding and name search from the place index, in English and Urdu.
- MAP-17 (R1) OSM attribution on every map view; ODbL offer of derived databases; own data in separate layers.
- MAP-18 (later) Walking guidance inside parking structures, if a source of indoor data appears.
- MAP-19 (later) In-app turn-by-turn navigation (P-1: in R1 navigation is handed off to the phone's own maps app).

### 6.2 Map of MAP- ids to the design papers' appendix A ids (OR-11)
Done in this write-up by searching the appendices A of the eight design papers for map, tile, geofence, geocode, road, route, distance, speed, polygon, parking and related terms, then reading the matching rows (verified at the lines given). The other six papers (FACE-CHECKS, PAY-LEDGER, REWARDS, WORKFLOW, PRIVACY, INTEGRITY) hold only the rows listed; no row of FACE-CHECKS or PAY-LEDGER bears on maps. The relation is: serves (the MAP- requirement delivers what the row needs), consumes (the row's feature uses the MAP- output), or conflicts (section 10).

| MAP- id | Design-paper appendix A ids | Relation and note | Source line |
|---|---|---|---|
| MAP-01, MAP-02, MAP-03 | MOV-038, MOV-046; FUEL-019 (offline road data), FUEL-022 (offline map data for stations) | serves: MOV-038 "self-hosted or bundled offline source"; MOV-046 no Google Maps cloud API. FUEL-019 and FUEL-022 are "later" in FM and become possible here | LP:227, LP:235; FM:303, FM:306 |
| MAP-04 | MOV-038 | serves: download per region by version is the "self-hosted" source | LP:227 |
| MAP-05 | MOV-026, MOV-042, MOV-038, MOV-046 | consumes: the employer's place editor and the trip detail are screens named only (X1); this ADR supplies the render machinery | LP:215, LP:231, LP:227, LP:235 |
| MAP-06, MAP-07 | FUEL-019; LP Appendix C "Map matching" row; MOV-006 with OBJ-1 | serves FUEL-019 (map matching, "later" in FM) and gives the on-device matcher OBJ-1 found missing: conflict C1 | FM:303; LP:265; LP:195; LP:311 |
| MAP-08 | MOV-010, MOV-036, FUEL-019 | serves: the trip record and trail gain matched edge ids; the trail rule (90 days, on the phone) is unchanged | LP:199, LP:225; FM:303 |
| MAP-09 | none (new need, UR-22). Related: RWD-15 (impossible speeds, "later") | no design-paper id: supplies P38 | REWARDS.md:183 |
| MAP-10 | MOV-012, MOV-013, FUEL-005, FUEL-006, FUEL-023, FUEL-024, FUEL-030 (later) | serves and changes: matched-edge distance with the haversine fallback of FUEL-023 as the unmatched case: conflict C4 | LP:201-202; FM:289-290, FM:307-308, FM:314 |
| MAP-11 | none (new need, UR-24). Related: LP Appendix B note that the server stores no trail | conflict C6 | LP:253 |
| MAP-12, MAP-13 | none (new needs, UR-24, UR-23) | no design-paper id | none |
| MAP-14 | MOV-035 (live position relay), MOV-002 (no "locate now"), MOV-009, MOV-010 (stops and trips), MOV-017 (places), PRV-007 | consumes MOV-009/010 for the "last stop"; conflicts C5 | LP:224, LP:191, LP:198-199, LP:206; PRIVACY.md:262 |
| MAP-15 | MOV-017, MOV-018 (polygons, "later"), MOV-019, MOV-020, MOV-021, MOV-022, MOV-024, INT-21, INT-22, INT-23, FUEL-026 (per-vehicle fences), WF-27 (shared constants table) | serves: geometry only; presence semantics stay with LP and INT. Conflicts C3 and C7 | LP:206-213; INTEGRITY.md:201-203; FM:310; WORKFLOW.md:136 |
| MAP-16 | LP Appendix C "Reverse geocoding" row; MOV-017; FUEL-022; FUEL-009 (location at a station) | serves: the R1 text says named places only; conflict C2 | LP:264, LP:206; FM:306, FM:293 |
| MAP-17 | MOV-046, MOV-038 | serves | LP:235, LP:227 |
| MAP-18, MAP-19 | none | no design-paper id | none |

## 7. Dependencies on other ADRs (assumptions where not yet written)

- ADR-005 notifications (P33): the relay and transport for find-my-driver, and alert delivery and ranking (UR-23). Assumes ADR-005 provides a live-fix relay for a bounded "find" session; if not: D9's live fix falls back to the parked fix only.
- The local-first data ADR (P30): storage of traces, matched trips and map files on the phone; sync of speed summaries. Assumes P30 holds map files and the 90-day trail on the phone; if not: MAP-04 and MAP-08 change storage.
- The client technology ADR (P29): MapLibre Native from the Rust-core app on Android and iOS. Assumes MapLibre Native is usable from the chosen app technology; if not: D3 changes and `valhalla-mobile` is unaffected.
- The server ADR (P32): the scheduled build jobs and static file hosting on our cheap storage (UR-7). Assumes cheap static hosting; if not: D2's delivery changes.
- P38 (driving telematics): consumes MAP-09.
- The location-presence design (P21, `LOCATION-PRESENCE.md`): fence semantics, and the sampling rate that feeds MAP-07.
(Source: PS "Dependencies". ADR numbers other than 003 and 005 are the ones P31 named by phase id; the numbering of those ADRs was not checked in this write-up.)

## 8. Open risks (device claims stay open until shown on drivers' phones; ORCHESTRATION §6)

- OR-1 `maxspeed` coverage of Pakistani OSM roads: unknown. Without it most limits are inferred.
- OR-2 Pakistan's legal default speed limits per road class: not learned. The defaults table needs a source.
- OR-3 Map-file sizes for Pakistan (basemap per zoom; road pack): not measured. The only basis is the planet ratio (PBF 92 GB to PMTiles 81 GB, #6).
- OR-4 Matching quality on Pakistani roads with phone GNSS (urban canyons, sparse sampling, OSM gaps): Meili defaults come from elsewhere [H16].
- OR-5 GPS in parking areas and multi-storey or underground parking: the parked-fix method of D9 is unproven on devices.
- OR-6 Which public traffic feeds exist for Pakistani cities, their formats and terms: not studied.
- OR-7 Crowd jam detection needs enough cars per edge; its density at 10,000-30,000 users is unknown.
- OR-8 Urdu (Arabic-script, Nastaliq) label rendering in MapLibre Native: not verified [#15 font-faces only].
- OR-9 Learning gaps carried by name: the ODbL legal text and the OSMF Geocoding and Collective Database guidelines; the OpenMapTiles schema; the OSM multipolygon page; CH vs MLD figures; OsmAnd HH internals; Nominatim on SQLite; the current iOS CLMonitor docs (iOS limits are from Apple's 2016 guide); PNPOLY; MBTiles in MapLibre Native. Every legal point (ODbL, attribution, Collective Database) is an open legal risk: certainty low, until the texts are read.
- OR-10 Building our own matcher and road pack is new code, held only by tests. The fallback is `valhalla-mobile` (D4).
- OR-12 (orchestrator's ruling on C4, for P09) Whether and how fixes closer than 10 m are interpolated in matching, against the design papers' dropping of segments under 10 m and the 50 m accuracy and 35 m/s filters (MOV-012, FUEL-024): a detail for the architecture, not decided here.
- OR-11 The design papers' appendix A ids were not read by P31 in this form. Closed by this write-up for the id mapping (6.2); the conflicts found are in section 10. Not closed: the papers' appendix D and the reviews were not read here.

## 9. Proposals (X3) and the orchestrator's rulings

All three were proposed by P31 and ACCEPTED by the orchestrator; they are now part of the decisions above (D8c, D9) and of MAP-14 and MAP-19.

- P-1 ACCEPTED. Navigation is handed off to the phone's own maps app (as UR-26 does for calls); there is no turn-by-turn in R1. MAP-19 (in-app turn-by-turn) stays "later".
- P-2 ACCEPTED. The parked location is saved automatically at the trip's last stop, with an optional photo of the level or pillar sign (P31's wording: an optional one-tap photo, so find-my-driver works underground).
- P-3 ACCEPTED. Our own fleet's slow-speed reports are a traffic source (D8c). P31 also notes it makes alerts work where no public feed exists, and is a selling point ("your car's usual routes, watched").

## 10. Conflicts found

Each is a place where a decision above contradicts, or leaves out, a source read for this write-up. No decision was changed. "UR" rulings postdate the design papers (written before the 2026-12-05 evening rulings) and outrank them (`docs\orchestration\ORCHESTRATION.md:7`, precedence rule 1).

C1. Map matching in R1.
- Decision: D5 and MAP-07 are R1.
- Source: `docs\product\design\FUEL-MILEAGE.md:303` — "FUEL-019 | The core map-matches traces on the phone (HMM/Viterbi) over offline road data. | later | ... | offline-maps design". `docs\product\design\LOCATION-PRESENCE.md:265` — "Map matching | none in R1; on-device matching later (inferred)". `LOCATION-PRESENCE.md:117` — "no map matching is done in R1 (appendix C)". `LOCATION-PRESENCE.md:311` (OBJ-1) — "The 5 s HIGH interval rests on map matching, which R1 does not do." The ADR (with UR-22's need for matched edges) supplies the matcher OBJ-1 found missing.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. Map matching is in R1 because UR-22 (speed against the limit) needs it. FUEL-019 and the related lines are superseded.

C2. Offline reverse geocoding in R1.
- Decision: D11 and MAP-16 are R1 (place index, English and Urdu).
- Source: `LOCATION-PRESENCE.md:264` — "Reverse geocoding | the employer's named places; offline OSM-derived data later (inferred) | ... | Named places in R1; no third-party geocoder".
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. The small offline place index is in R1.

C3. Polygon places.
- Decision: D10 and MAP-15 include polygons with holes in R1.
- Source: `LOCATION-PRESENCE.md:207` — "MOV-018 | Places can be polygons. | later".
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. Polygon places are in R1. MOV-018's "later" is superseded.

C4. Trip distance method.
- Decision: D7 and MAP-10: trip distance is the sum of matched edge lengths, with the haversine sum as the fallback for unmatched stretches; D5 interpolates fixes closer than 10 m.
- Source: `LOCATION-PRESENCE.md:201` — "MOV-012 | Trip distance is a path-sum that drops mock fixes, fixes over 50 m accuracy, segments under 10 m and segments over 35 m/s, and needs >=5 samples. | R1". `FUEL-MILEAGE.md:307` — "FUEL-023 | The core computes trace distance in-house from haversine segments, with no routing or snap-to-road API. | R1". `FUEL-MILEAGE.md:308` — "FUEL-024 | The path-sum needs at least 5 trusted samples. It excludes ... segments under 10 m and segments implying over 35 m/s." The R1 papers say path-sum, not matched edges; the filters (mock, accuracy over 50 m, 35 m/s) are not restated in D5/D7.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. Distance is the sum of matched road lengths, with the haversine path-sum for unmatched stretches. Interpolating under-10 m fixes is a detail for the architecture; it is recorded as open risk OR-12 for P09.

C5. Live location outside the shift and "no locate now".
- Decision: D9 and MAP-14: the driver's phone sends its live fix through the relay for a "find" session, started by the owner (UR-25), at a trip's last stop.
- Source: `LOCATION-PRESENCE.md:191` — "MOV-002 | No location is collected while off duty, and no "locate now" function exists. | R1". `LOCATION-PRESENCE.md:224` — "MOV-035 | The employer sees the driver's live position through the product's own relay only while the driver is on duty. | R1". `docs\product\design\PRIVACY.md:262` — "PRV-007 | Location is captured only between shift start and shift end. | R1". UR-25 and UR-9 ("no privacy limits") postdate the papers; whether D9's find session runs only while the driver is on duty is not stated in the decision record.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. UR-25 and UR-9 are later than MOV-002, MOV-035 and PRV-007 and supersede them.

C6. The server holds no location-derived data.
- Decision: MAP-11 and D8c: phones upload per-edge speed summaries to our server.
- Source: `LOCATION-PRESENCE.md:253` — "The product server stores none of these in R1 (A7); the 2-3-year server goal of A10 is later and belongs to P09." UR-7 (location kept on our own cheap-storage server) postdates it and outranks it.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. UR-7 and UR-9 supersede LOCATION-PRESENCE.md:253.

C7. Geofence verdict rule (gap, partial).
- Decision: D10 tests a circle by "a haversine distance against the radius" and a polygon by winding number with an epsilon band reported as "on the boundary"; it states no accuracy term.
- Source: `docs\product\design\INTEGRITY.md:201` — "INT-21 | The three-state geofence verdict rule (inside if d+a <= r, outside if d-a > r, else unknown) runs from one Rust implementation with cross-runtime test vectors. | R1". `LOCATION-PRESENCE.md:209` — "MOV-020 ... judged unknown / inside (d+a <= r) / outside (d-a > r), unknown when accuracy is missing, <=0, >100 m or mock." D10 does not say it keeps the three-state rule; the build must not drop INT-21 and MOV-020 when it builds MAP-15. D10 itself says "the fence semantics ... belong to the location-presence design", which is consistent if MAP-15 supplies geometry (distance and containment) only.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): fix the gap. D10 adopts the three-state verdict with the accuracy term of INT-21 and MOV-020 (inside if d+a <= r, outside if d-a > r, otherwise uncertain). D10 and MAP-15 are edited to say so (marked "orchestrator's ruling" in each).

Not conflicts but noted: MOV-006 (5 s HIGH sampling, LP:195) rests on map matching per OBJ-1; D5 supplies it, so OBJ-1's open risk is answered by this ADR if the matcher passes its device test (OR-4). D1's Geofabrik download is a file pull by our server, not a cloud API call; it was read as consistent with A7 (inferred).

## 11. Journal (decisions / ruled out / corrections)

- Decisions: all of D1-D12 and MAP-01 to MAP-19 are P31's, from `archive\.harness\P31-STATE.md`; none changed here.
- Ruled out: the options in section 3, as P31 recorded them.
- Orchestrator's rulings recorded: P-1, P-2, P-3 ACCEPTED (section 9).
- Corrections: the write-up mapped MAP- ids to appendix A ids (6.2) and found 7 conflicts (section 10). It added two items P31 did not write: the note on the phone's maps app in section 5, and the carried-not-reverified remark on `[#n, Hn]` marks.
- Not read in this write-up: the design papers' appendices B-D beyond the ranges named; the reviews `archive\docs\product\reviews\P12-*` and `P13-*`; the learning record.

DONE 2026-12-05 20:15:06 PST

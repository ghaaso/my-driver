# replan2-records-b: gaps in learning records P29-P36 against brief scope

Source: `docs\learning\P<n>-learning-record.md` (line numbers are those files); scope lines from `docs\plan\briefs\P<n>-learn-*.md` line 31. Gap text is data. Shortfall is the one judgement column.

## P29 (client technology: shared Rust core mobile apps)
- Window (record 151-153): "about 175-185 K tokens as far as I can tell"; "about 4.3 M of the 6.0 M limit". Tool calls (153): "40". Last line (155): `LEARNING DONE 2026-12-05 15:12:07 +05:00`.
- Scope uncovered phrases: "all-Rust UI toolkits and their maturity"; "app size, start-up time, memory and battery on low-cost Android phones"; "background services and OS integration from a Rust core"; "build, signing and release toolchains"; "iOS app lifecycle".
- Gaps:
  - 135 "Mozilla application-services ... Not studied." Cause: empty index / landing page only (fetch result). Uncovered: Rust-core packaging/FFI rules (binding generators).
  - 136 "Makepad and areweguiyet ... unreachable"; egui README unreachable. Cause: github.com / areweguiyet.com ECONNREFUSED/ENOTFOUND (DNS). Uncovered: all-Rust UI toolkits and maturity (egui via crate docs only).
  - 137 "Battery and power guidance on Android ... returned a Connectivity landing page". Cause: wrong page served. Uncovered: battery.
  - 138 "Measured figures for app size, start-up and memory ... none in the official sources read". Cause: not found in sources. Uncovered: app size, start-up, memory on low-cost phones.
  - 139-144 iOS details (memory warnings/termination, significant-change/visits/region monitoring, certificates/provisioning, XCFramework via uniffi-bindgen-swift). "Not fetched, for time and window." Cause: time/window. Uncovered: iOS lifecycle, signing, background OS integration.
  - 145 Play testing tracks, APK signature scheme v4: "linked, not fetched". Cause: not attempted/time. Uncovered: release toolchains (sub-item).
  - 146 swift-bridge in depth, Diplomat book, Kotlin Multiplatform (Gobley): "not read". Cause: not attempted. Uncovered: binding-generator alternatives (sub-item).
  - 147 RUSTFLAGS 16 KB, panic=abort vs catch_unwind: inferences, not quoted. Cause: no Rust-specific source.
- Wave-1 context (line 8-ish of header): all 12 helpers refused by shared domain-check rate limit; retried and worked (header list, record lines 7-13).
- Shortfall: minor (borderline). Main items each have some coverage, but measured size/start-up/memory/battery figures and iOS background services are thin.
- Documents wanted: Android Developers "Battery/power" (developer.android.com/topic/performance/power, real page); Mozilla application-services book; egui README, Makepad, areweguiyet.com; any measured size/start-up/memory report for Rust cores on low-cost Android phones (none named); Apple docs on memory warnings, significant-change/visits/region monitoring, certificates and provisioning profiles; Google Play testing tracks; APK signature scheme v4; UniFFI `uniffi-bindgen-swift` docs; swift-bridge book; Diplomat book; Gobley (KMP).

## P30 (local-first data)
- Window (148-151): "about 175-185 K tokens" (own estimate); "about 2.2 M tokens used of the 6.0 M limit". Tool calls (150): "29 including this fix". Last line (153): `LEARNING DONE 2026-12-05 15:03:29 +05:00`.
- Scope uncovered: "CRDTs at course or textbook level"; "the textbook treatment of data-intensive systems (replication, partitioning, consistency)"; "Rust-native embedded stores"; "backup and recovery of device-held data" (iOS part); "delta and polyline encodings, columnar formats" (parts).
- Gaps:
  - 129-132 textbook treatment not covered; partitioning "not covered at all"; consistency models vendor docs only; consensus not covered. Cause: Cambridge notes PDF unreadable (WebFetch returned compressed streams; Read needs `pdftoppm`, install ruled out); DDIA no open copy.
  - 133 CRDTs at course/textbook level "not covered". Cause: same unreadable PDF; papers excluded by brief.
  - 134 Rust-native stores other than redb (sled, fjall, rusqlite/libsql, LMDB-style) "not read". Cause: time and window.
  - 135-138 parts read only in summary (SQLite file-format after pointer-map pages; redb design.md tail; pragma wording). Cause: page cut at 40K chars.
  - 139-141 Automerge sync mechanics; Parquet rationale/page detail "not on the pages read". Cause: not on pages.
  - 142 Backup on iOS not covered. Cause: time and window.
  - 143 Gorilla XOR bit layout via guide only. Cause: primary is a paper.
  - 144 Polyline variants not on page read.
- Shortfall: material. CRDTs at course level (a named main item) and the textbook treatment (partitioning, consensus) are uncovered because the one open course PDF was unreadable.
- Documents wanted: Kleppmann, Cambridge distributed-systems / CRDT lecture notes (PDF, saved copy was unreadable; as text or readable PDF); *Designing Data-Intensive Applications* chapters (Kleppmann, no open copy); docs for sled, fjall, rusqlite/libsql, LMDB; Automerge sync-protocol and binary-format docs; Parquet format pages; Apple iCloud backup / file protection classes docs; Gorilla paper (Facebook, VLDB 2015); Google polyline algorithm variants page; SQLite file-format full pages (cut sections).

## P31 (offline maps and routing)
- Window (74-75): "about 175-185 K tokens as far as I can tell". Tool calls (75): "33 (including 21 web-fetch helper starts, 4 of which were cut by the usage limit and re-run)". Last line (77): `LEARNING DONE 2026-12-05 15:07:24 +05:00`.
- Scope uncovered: "offline geocoding" (Nominatim offline sizes); "routing engines and offline routing" (CH vs MLD figures, OsmAnd); "offline map rendering on mobile" (iOS); "OSM data model and its licence (ODbL)" (legal text); "geofence geometry" (PNPOLY holes); "GIS fundamentals".
- Gaps:
  - 60 ODbL legal text and OSMF guidelines "not read (time and window)". Cause: time.
  - 61 Relation:multipolygon and route-relation pages "not read". Cause: not attempted.
  - 62 OpenMapTiles schema: "refused by the shared rate limit in wave 1, not retried". Cause: rate limit.
  - 63 CH vs MLD figures, OSRM/GraphHopper memory: not on pages read.
  - 64 OsmAnd HH internals / OBF layout: routing page 404, OBF page no detail. Cause: 404.
  - 65 Nominatim on SQLite, import sizes: "page not read". Cause: not attempted.
  - 66 iOS CoreLocation (CLMonitor) JS pages returned title only; iOS MapLibre offline API not read. Cause: JS-rendered pages / not attempted.
  - 67 PNPOLY (Franklin): "bot check". Cause: refused (bot check). Uncovered: point-in-polygon with holes/bbox.
  - 68 MBTiles sources in MapLibre Native: "no page found".
  - 69 no university course/open textbook beyond PostGIS workshop.
  - 70 long pages truncated at ~40K chars (rows 1, 3, 7, 10, 12, 15).
- Shortfall: minor. Every main item has official docs; gaps are sub-items (figures, iOS, legal text).
- Documents wanted: ODbL 1.0 full text and OSMF Collective Database / Geocoding / Regional Cuts / Trivial Transformations guidelines; OSM wiki Relation:multipolygon, route relations; OpenMapTiles schema (openmaptiles.org); OSRM/GraphHopper CH-vs-MLD memory/speed figures; OsmAnd OBF binary format and HH routing; Nominatim offline/import-size docs; Apple CoreLocation CLMonitor docs, MapLibre iOS offline API; W. R. Franklin PNPOLY page; MapLibre Native `mbtiles://` doc.

## P32 (small-footprint server)
- Window (77-78): "about 185-190 K tokens ... the brief's stop line of 190 K reached". Tool calls (78): "36 in all, including 17 web-fetch helper starts (3 of them cut by the 5-hour usage limit". Last line (80): `LEARNING DONE 2026-12-05 15:07:00 +05:00`.
- Scope uncovered: "hosting choices"; "deployment ... monitoring and upgrades"; "capacity planning"; "multi-tenancy and isolation"; "protocol design for mobile clients (HTTP, WebSocket, versioning)"; "site reliability engineering practice".
- Gaps:
  - 67 AWS SaaS Tenant Isolation Strategies whitepaper (landing page only); PgBouncer pool modes (cut by usage limit, not refetched). Cause: wrong page / usage limit / window.
  - 68 USE method (Gregg), Prometheus docs, Rust `tracing` docs "cut by the usage limit and not refetched". Cause: usage limit, window. No Little's law resource.
  - 69 RFC 6455 5.5, RFC 9110 9.2.2 summary only; 412 and 503 sections not read; HTTP/2-3 on mobile, SSE, axum `ws` not read. Cause: truncation/not attempted.
  - 70 hosting/VPS choice, systemd hardening, reverse proxy/TLS, OS patching: "no resource read". Cause: window budget.
  - 71 PostgreSQL `recovery_target_*`, autovacuum defaults (pages not fetched). Cause: window.
  - 72 SRE ch. 22 tail, ch. 21 formula: summary/unrendered image.
  - 73 Litestream v0.3 concepts: not on pages.
- Shortfall: material. "Hosting choices" (a main item) has no resource read; monitoring tooling and tenant-isolation detail also thin.
- Documents wanted: AWS "SaaS Tenant Isolation Strategies" whitepaper; PgBouncer pool-modes docs; Gregg "USE Method"; Prometheus instrumentation/alerting/histogram docs; Rust `tracing` docs; RFC 6455 s5.5 and 7.1.2+, RFC 9110 s9.2.2, s15.5.13, s15.6.4; PostgreSQL runtime-config-wal and runtime-config-vacuum pages; Google SRE book ch. 21-22 (verbatim); a hosting/VPS, systemd, reverse-proxy/TLS, patching guide (none named); axum `ws` docs.

## P33 (notifications without a vendor push service)
- Window (68-69): "about 150 K tokens by my estimate"; "about 1.1 M in total" (helpers). Tool calls (69): "24". Last line (71): `LEARNING DONE 2026-12-05 15:03:24 PST`.
- Scope uncovered: "battery and data cost" (LTE/5G); "Android background limits" (Doze intervals); "delivery guarantees, retries and ordering" (Kafka); "iOS limits on background delivery"; "SMS".
- Gaps:
  - 55 LTE/5G radio tail times, carrier NAT idle timeouts, measured keepalive energy: "no official open page found". Cause: not found.
  - 56 Doze maintenance-window intervals, light vs deep Doze: pages give no numbers.
  - 57 Kafka `max.in.flight.requests.per.connection`: Apache pages returned JS redirect stub (4 URLs); Confluent version lacked it.
  - 58 Firebase concept-options: 404.
  - 59 Android alarms URL: 404 (substitute read).
  - 60 SMS latency, sender-ID rules, price lists: not found; guessed Twilio URL 404.
  - 61 iOS `BGTaskScheduler` pages and Apple "Maintaining a Reliable Network Connection": "not read".
  - 62 MQTT on mobile battery (HiveMQ); MQTT 5 reason codes, flow control: not read.
  - 63 truncation (ntfy config, Apple sending-requests, Wikipedia SMS, Twilio message resource, RFC 6455 7.1.2+).
  - 64 digests, not raw pages (method limit).
- Shortfall: minor. All listed alternatives covered; gaps are numbers and a few iOS/SMS details.
- Documents wanted: Apple `BGTaskScheduler` class pages; Apple "Maintaining a Reliable Network Connection"; Apache Kafka producer-config docs (JS-rendered); HiveMQ/MQTT 5 reason codes and flow control; SMS latency/sender-ID/price sources (Twilio message docs, correct URLs); RFC 5382 NAT guidance; LTE/5G RRC timer and keepalive-energy measurements (none named); Android Doze maintenance-window intervals.

## P34 (money movement, Pakistan) -- PARTIAL
- Window (74-75): "249 K per the window-ceiling hook's notice ... past the brief's 190 K stop line". Tool calls (75): "about 57 in this session (including 23 web-fetch helper starts, 11 WebSearch calls, 1 direct PDF read)". Last line (77): `LEARNING DONE 2026-12-05 15:09:30 +05:00`. Note: the last line is DONE; PARTIAL is not stated in the record. The incompleteness is in the Gaps (63: "These are the largest gap").
- Exact ask (63, end): "These are the largest gap; reading them needs a route other than WebFetch (for example the user providing the PDFs, or a browser tool)."
- Scope uncovered: "the State Bank of Pakistan's published rules"; "holding customers' funds (licensing of electronic money institutions and payment system operators, escrow and trust accounts, KYC and AML duties)"; "mobile wallets and branchless banking"; "payment aggregators and how apps integrate them"; "a payments course or textbook".
- Gaps:
  - 63 SBP rule texts not read. Cause: sbp.org.pk HTTP 403 after a rate-limit refusal ("two refusals, then recorded"; fetch log 9-10). Consequently not studied: "EMI capital, licensing stages, float safeguarding percentage and trust-account rules; wallet level limits and biometric KYC rules; STR/CTR thresholds and record-keeping periods; merchant onboarding tiers; complaint timelines".
  - 64 World Bank Fast Payments Toolkit Raast case study (May 2022): HTTP 403.
  - 65 payments course/textbook: none open reached; BIS CPMI "Fast payments" (2016) PDF retrieved but "not read" (90 pages, too large for window); card economics, reason codes, 3DS beyond #8 not studied. Cause: size/window.
  - 66 JazzCash/Easypaisa/aggregator docs: "not reached" (Paymob docs host did not resolve = DNS). Settlement timing, fees, refund APIs, wallet timeouts: unknown.
  - 67 Raast operating rules: "not published in what was reachable".
  - 68 1-LINK IBFT rules and fees: not studied.
  - 69 Stripe error handling/idempotency blog: DNS/timeouts (fetch log 13: stripe pages timeouts then DNS failure; Adyen 404; regalert.today HTTP 429).
  - 70 "Cause across all gaps: refused or failing fetches and the window stop line; nothing was filled from memory."
- Shortfall: material. The SBP rules, licensing/float/KYC-AML duties and wallet limits (main scope items) are entirely unstudied.
- Documents wanted (63-64, as PDFs the user could supply; issuer SBP unless stated; no URLs given in the record):
  1. Regulations for Electronic Money Institutions (2019; revised 21 Jun 2023, PSPOD Circular 03 of 2023)
  2. Rules for Payment System Operators / Payment Service Providers (2014, PSD Circular 03 of 2014)
  3. Branchless Banking Regulations (BPRD Circular 10 of 2019), with account levels and limits
  4. AML/CFT/CPF Regulations for SBP Regulated Entities (2022 consolidation)
  5. Consolidated Customer Onboarding Framework (BPRD Circular 01 of 2025)
  6. Regulations for Digital On-Boarding of Merchants (2019)
  7. Raast Participation Criteria (Feb 2025)
  8. Technology Risk Management Framework for Payment Institutions (PSP&OD Circular 04 of 2025)
  9. Open Banking Regulations (draft)
  10. Annual Payment Systems Review FY26
  11. World Bank Fast Payments Toolkit, Raast case study (May 2022; fastpayments.worldbank.org, 403)
  12. BIS CPMI "Fast payments" report (2016, PDF, saved but unread, a readable/paged copy)
  13. Raast operating rules; 1-LINK IBFT rules and fees; JazzCash/Easypaisa/aggregator (Paymob) docs; Stripe error-handling/idempotency guide (named in 66-69, issuer/URL not given)

## P35 (identity, keys, cryptography)
- Window (66-67): "about 150-165 K tokens as far as I can tell"; "about 4.0 M of the 6.0 M limit". Tool calls (66): "26 (17 web-fetch helpers of which 2 died at the usage limit". Last line (69): `LEARNING DONE 2026-12-05 15:03:27 +05:00`.
- Scope uncovered: "authorization models (roles, scoped access)" (NIST RBAC); "key backup and recovery" (WhatsApp backup); "signatures on records" (COSE, JSON canonicalization); "phone-number verification options"; "an applied-cryptography course or textbook".
- Gaps:
  - 53 WebAuthn 7.2 steps 7+, section 13, 14.6 not read verbatim. Cause: w3.org page truncated; retry cut by usage limit (covered in substance).
  - 54 OWASP MASVS control text, MASTG authentication chapter: nav only; retry cut by usage limit.
  - 55 Apple platform security / "Supporting passkeys": JS pages failed, recovered via JSON (#14).
  - 56 MASTG network chapter body failed; HPKP history one line.
  - 57 WhatsApp backup whitepaper PDF "unreadable"; OPAQUE, attempt-limit numbers not covered; Signal SVR3 post not found.
  - 58 RFC 9052 (COSE), RFC 8785, transparency.dev witness/gossip pages: not read.
  - 59 NIST RBAC definitions / separation of duty: archived overview; INCITS 359 not openly available.
  - 60 Boneh-Shoup textbook not read; #8 used, with stub chapters.
  - 61 Phone verification: no prices, operator coverage, GSMA TS.43 text.
  - 62 digests via helpers, long pages part-summary.
- Shortfall: minor. Record says every scope item was covered; gaps are verification detail and a textbook.
- Documents wanted: WhatsApp encrypted backup whitepaper (PDF); NIST RBAC standard INCITS 359; WebAuthn L2/L3 s7.2, s13, s14.6 (full); OWASP MASVS and MASTG authentication/network chapters; RFC 9052, RFC 8785; transparency.dev witness/gossip; Boneh-Shoup *A Graduate Course in Applied Cryptography*; GSMA TS.43; Signal SVR3 post; OPAQUE protocol; phone-verification price/coverage sheets.

## P36 (Rust architecture)
- Window (72-74): "about 150 K tokens by my own estimate ... Not measured". Tool calls (73): "22". Last line (76): `LEARNING DONE 2026-12-05 15:03:27 PST`.
- Scope uncovered: "domain-driven design at book level"; "sharing one core between mobile clients and a server"; "testing strategy by layer"; "error handling across crate boundaries" (later parts); "software architecture textbooks (documenting architecture, ADRs, quality attributes)"; "dependency direction" (build times).
- Gaps:
  - 62 Evans *DDD Reference* PDF: "binary with no text layer". Cause: unreadable PDF. Not covered: shared kernel, conformist, big ball of mud, supple design, factories, DDD repositories, modules, distillation beyond core/supporting/generic.
  - 63 Palmieri, Morrison, Vocke later parts known by tool summary only (thiserror/anyhow, logging, async traits, generics vs dyn, crate template, contract/UI/end-to-end tests). Cause: 40K-char truncation.
  - 64 Packaging a shared core per platform and running the same core in a server shell "not described in what was read"; Crux type generation, UniFFI types not read. Cause: not read.
  - 65 Mozilla application-services: landing page only.
  - 66 Compile-time architecture (crate splitting for build times): not covered.
  - 67 Bass/Clements/Kazman (no open copy sought); MADR template; C4 per-level pages; arc42 sections 2, 3, 5-8, 12: not read.
  - 68 "Reason for all remaining gaps: the stop line (window near 170 K) ... plus the fetch failures above."
- Shortfall: material. "Sharing one core between mobile clients and a server" is a main scope item and is not described; DDD book-level source unreadable.
- Documents wanted: Evans *Domain-Driven Design Reference* (PDF, readable text); Bass, Clements, Kazman *Software Architecture in Practice*; MADR template; C4 model per-level pages; arc42 sections 2, 3, 5-8, 12; Mozilla application-services book; Crux docs (type generation); UniFFI supported-types list; Palmieri, Morrison, Vocke full later parts; a source on Rust crate splitting for build times (none named).

## Summary table

| Id | Window | Shortfall | Documents wanted |
|---|---|---|---|
| P29 | ~175-185 K; 4.3 M of 6.0 M; 40 calls | minor (borderline: measured size/battery/start-up absent) | Android power page; Mozilla app-services; egui/Makepad/areweguiyet; Apple background-location, signing docs; Play tracks, APK v4; swift-bridge, Diplomat, Gobley |
| P30 | ~175-185 K; ~2.2 M; 29 calls | material (CRDTs at course level, DDIA textbook, partitioning, consensus) | Kleppmann Cambridge notes (readable); DDIA; sled/fjall/rusqlite/LMDB; Automerge, Parquet; Apple backup docs |
| P31 | ~175-185 K; 33 calls | minor | ODbL text + OSMF guidelines; OpenMapTiles; OSRM/GraphHopper figures; OsmAnd OBF; Nominatim offline; CLMonitor; PNPOLY |
| P32 | ~185-190 K (stop line reached); 36 calls | material (hosting choices unread; monitoring thin) | AWS tenant isolation; PgBouncer; USE method; Prometheus; tracing; RFC 6455/9110 sections; PG config pages; SRE ch. 21-22 |
| P33 | ~150 K; ~1.1 M helpers; 24 calls | minor | BGTaskScheduler; Apple network article; Kafka config; MQTT 5; SMS sources; LTE/5G timers |
| P34 | 249 K, past 190 K stop line; ~57 calls | material (SBP rules, licensing, KYC/AML, wallets unread) | 12 SBP/World Bank/BIS documents listed above (PDFs) |
| P35 | ~150-165 K; ~4.0 M; 26 calls | minor | WhatsApp backup PDF; INCITS 359; WebAuthn s13; MASVS/MASTG; RFC 9052/8785; Boneh-Shoup |
| P36 | ~150 K (not measured); 22 calls | material (shared core mobile+server not described; Evans unreadable) | Evans DDD Reference; Bass et al.; MADR; C4; arc42; Mozilla app-services; Crux |

DONE

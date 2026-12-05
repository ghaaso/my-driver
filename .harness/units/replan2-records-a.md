# replan2-records-a: gaps in P21-P28 learning records against brief scope

Source: `docs\learning\P2N-learning-record.md` (R) and `docs\plan\briefs\P2N-learn-*.md` line 31 "Scope" (B). Line numbers are the record's. Shortfall is the only judgement column.

## P21 (location engineering, Android)
- Window (R:75): "about 150 K tokens by my count ... under the 190 K stop line. A creep-gate hook notice reported 1.9 M tokens spent across this session and its helpers before the last batch." Tool calls (R:76): 33.
- Last line (R:78): "LEARNING DONE 2026-12-05 13:57:43 PST"
- Gaps:
  - R:62 GNSS error budget per source, A-GNSS mechanics, TTFF seconds: "Navipedia pages ... returned 404"; search snippets not read. Cause: 404. Scope left thin: "with what accuracy" (covered qualitatively only).
  - R:63 GNSS duty cycling, dual-frequency power cost: "only sources found were research papers, excluded by the brief". Cause: no non-paper source. Scope: "energy cost of location sampling".
  - R:64 measured energy of sampling on real phones: "no open non-paper source found". Cause: none found. Scope: "energy cost of location sampling and how production apps trade accuracy against battery".
  - R:65 low-cost phones: "not covered in depth". Cause: none found. Scope: "on low-cost phones".
  - R:66 Xiaomi HyperOS, ColorOS, vivo/realme/OnePlus/Tecno vendor pages: "not fetched (time and window budget)". Cause: time. Scope: "vendor battery-saving behaviour across the Android versions in current use".
  - R:67 Transistor options outside GeoConfig: "not fetched". Cause: not attempted. Scope: stop and trip detection (detail only).
  - R:68 Android 12 approximate-location, Android 16 behaviour changes: "served the general permissions page"; 16 "not fetched". Cause: wrong page served; not attempted. Scope: "Android versions in current use".
  - R:69 Apple location capabilities page: 404; numeric iOS figures absent. Cause: 404. Scope: wider item "location on iOS".
  - R:70 Battery Historian / Power Profiler: "served unrelated content". Cause: wrong page. Scope: energy cost.
  - R:71 Kalman filter: "overview only". Cause: not read. Scope: stop and trip detection from location streams (outlier rejection).
- Shortfall: minor. Every main item has material, but the energy figures, low-cost phones and several vendor pages are thin.
- Documents wanted: Navipedia GNSS error budget and A-GNSS/TTFF pages (ESA Navipedia, URLs not given); Apple "Choosing the location services authorization to request"/capabilities page (Apple, no URL given); Android behavior-changes-16 and Android 12 approximate-location pages (developer.android.com, no URL given); Xiaomi HyperOS, ColorOS, vivo, realme, OnePlus, Tecno battery-restriction pages (no URL given); Android Power Profiler / Battery Historian page (no URL given); Transistorsoft background-geolocation options pages (no URL given).

## P22 (location and device integrity)
- Window (R:60): "About 150-165 K tokens at the end, as far as I can tell (no window-ceiling notice seen)." Tool calls (R:60): "About 50".
- Last line (R:62): "LEARNING DONE 2026-12-05 15:09:55 +05:00"
- Gaps:
  - R:48 threat modelling (OWASP cheat sheet, STRIDE): "failed DNS twice; the GitHub raw source timed out twice". Cause: DNS, timeout. Scope: wider "threat modelling".
  - R:49 practitioner guide on location-spoofing methods (iamjosephmj AndroidRedTeam ch. 08): "DNS failure twice". Cause: DNS. Scope: "how location and time can be falsified".
  - R:50 Play Integrity API pages, Galileo OSNMA (EUSPA): "DNS failure ... two attempts each". Cause: DNS. Scope: "detect or resist it" (Play Integrity is vendor attestation, scope says without it); OSNMA as resistance.
  - R:51 plausibility checks over sensor and network data: "only research papers and patents turned up ... no course or practitioner guide found or read". Cause: none found. Scope: "plausibility checks over sensor and network data" (a named main item).
  - R:52 spoofing hardware: "no non-paper resource read". Cause: none found. Scope: "spoofing hardware".
  - R:53 newer MASTG: "pages return only the sidebar to the fetch tool; v1.5.0 read instead". Cause: unreadable page. Scope: wider MASVS/MASTG.
  - R:54 Verified Boot internals, APK v3.1/v4, AOSP network-time: "not read" (network-time 404). Cause: not attempted, 404. Scope: "app signing", "trusted time".
  - R:55 RFC 6962/9162: "not read". Cause: not attempted. Scope: "Merkle structures".
  - R:56 tool note: web-fetch helper read pages; "rate-limited 13:55-14:00 ... failed with DNS / connection errors from about 15:00".
- Shortfall: material. Plausibility checks, a named main scope item, are held only from the scope's own signal list; spoofing hardware and the practitioner spoofing guide are also not read.
- Documents wanted: OWASP Threat Modeling Cheat Sheet (OWASP, cheatsheetseries.owasp.org); AndroidRedTeam chapter 08 on location spoofing (iamjosephmj, GitHub); Play Integrity API pages (developer.android.com); Galileo OSNMA information (EUSPA, euspa.europa.eu); current MASTG pages (mas.owasp.org); Android Verified Boot pages (source.android.com); RFC 6962 / RFC 9162 (IETF); a practitioner guide to GNSS or Wi-Fi spoofing hardware and plausibility scoring (none named).

## P23 (fuel consumption and fleet fuel management)
- Window (R:81): "about 150-170 K tokens by my estimate ... There was no window-ceiling hook notice. Stopped under the brief's 190 K stop line." Tool calls (R:82): "about 47".
- Last line (R:84): "LEARNING DONE 2026-12-05 15:18:29 +05:00"
- Gaps:
  - R:67 GPS error sizes, official figures, smartphone accuracy, stationary drift, Kalman: "gps.gov returned 404; Penn State GEOG 482 chapter returned 404; Apple's docs returned only a title". Cause: 404, JS page. Scope: "GPS error and distance drift" (kinds covered, no figures).
  - R:68 odometer tolerances (UNECE R39), rollback fraud: "NHTSA page returned 403; no other source tried (time and window)". Cause: 403, time. Scope: "odometer readings".
  - R:69 NRCan testing, wltpfacts.eu: "empty HTTP 202 twice"; covered by [6]; NEDC not read. Cause: empty response. Scope: "rated economy".
  - R:70 5-cycle weights (40 CFR 600.209-12), EPA FAQ PDF: "HTTP 301, no target". Cause: redirect. Scope: "rated economy".
  - R:71 WEX fuel-card fraud page: "timed out after rate limits"; SparkFun OBD-II: "403"; Element lists: "lost in extraction". Cause: rate limit, 403, extraction. Scope: "fuel cards ... fraud patterns"; wider OBD-II.
  - R:72 tank-level-sensor accuracy, telematics theft detection: "only vendor search snippets, no page read". Cause: not read. Scope: how fleets detect fraud.
  - R:73 fuel receipts as evidence: "no source covers receipts". Cause: none found. Scope: "receipts".
  - R:74 statistics beyond handbook: ESD test, box-plot fences, seasonal/regression, multivariate: "Out of time and window". Cause: time. Scope: "statistics for spotting anomalies".
  - R:75-77 MAF formula unsourced; some formulas reconstructed by helper; "All fleet-fraud percentages and thresholds [13-16] are vendor self-reported." (quality caveats, not missing documents).
- Shortfall: minor. All four main items have sources; distance-error figures, odometer tolerance, receipts and wider statistics are thin.
- Documents wanted: GPS.gov accuracy page (US government, gps.gov); Penn State GEOG 482 GPS error chapter (new host, URL not given); NHTSA odometer fraud page; UNECE Regulation 39; Natural Resources Canada fuel consumption testing page; wltpfacts.eu; 40 CFR 600.209-12 (eCFR); EPA fuel economy FAQ PDF; WEX fuel-card fraud page; SparkFun OBD-II tutorial; a source on fuel receipt alteration/matching (none named).

## P24 (on-device face verification and liveness)
- Window (R:145-148): "Context at the end: 236 K tokens, as the window-ceiling hook reported on the final write (checkpoint 154 K, hard line 261 K)." Own estimate "about 165 K ... undercounted, so the study ran past the brief's 190 K stop line". Tool calls (R:148): "About 55".
- Last line (R:151): "LEARNING DONE 2026-12-05 15:06:03 PST"
- Gaps:
  - R:126 ISO/IEC 30107-1/-3: "Paywalled"; previews "refused by the fetch rate limit". Cause: paywall, rate limit. Scope: "standard (ISO/IEC 30107)" (held via FIDO and Android quotes).
  - R:127 NIST FATE PAD (NISTIR 8491): "rendered by JavaScript ... PDF was rate-limited". Cause: JS page, rate limit. Scope: PAD methods evidence.
  - R:128 PAD internals (texture, moire, rPPG): "learnopencv was rate-limited". Cause: rate limit. Scope: "presentation-attack (liveness) detection methods".
  - R:129 loss functions, mobile backbones: "rate-limited". Cause: rate limit. Scope: "embeddings".
  - R:130 speed on low-cost Android phones: "No documented latency ... on a low-end device". Cause: none found. Scope: "speed on low-cost Android phones".
  - R:131 ISO/IEC 29794-5 / OFIQ: "BSI, eu-LISA and GitHub were rate-limited; NIST IFPC slides image-only". Cause: rate limit, image-only. Scope: wider "enrolment quality".
  - R:132 camera exposure and skin tone (Monk scale, Real Tone, DHS Rally): "Rate-limited". Cause: rate limit. Scope: "failure modes across lighting, cameras and skin tones".
  - R:133 Apple Face ID security guide: "Rate-limited". Cause: rate limit. Scope: platform context.
  - R:134 UK ICO biometric guidance: "HTTP 403"; Illinois BIPA: "connection refused"; India DPDP Act: "not attempted". Cause: 403, refused, not attempted. Scope: "consent and the handling of biometric data" (only GDPR/EDPB held).
  - R:135 EDPB Guidelines 05/2022: "extracted but not read, to stay under the window stop line". Cause: time/window. Scope: biometric data handling.
  - R:136 CDD 7.3.10: "fetcher's paraphrase"; lockout numbers unconfirmed. Cause: second-hand.
  - R:137-140 course/textbook: Moreira slides "image-based PDFs"; Jain/Ross/Nandakumar and Handbook of Biometric Anti-Spoofing "no open copy found". Cause: image-only PDF, none open. Scope: wider evaluation (FMR/FNMR).
  - R:141 rows 1-8 read through helper notes, not raw pages.
- Shortfall: minor. Main items are covered through specifications and official docs; the ISO standard text, PAD internals, low-end speed and skin-tone data are thin (borderline material for low-cost phone speed).
- Documents wanted: ISO/IEC 30107-1 and -3 (ISO, paid); NISTIR 8491 FATE PAD report (NIST); ISO/IEC 29794-5 / OFIQ (BSI); Monk Skin Tone scale site and Google Real Tone page; Apple Platform Security guide, Face ID section; UK ICO biometric recognition guidance; Illinois BIPA text; India DPDP Act; EDPB Guidelines 05/2022 (already extracted, unread); Moreira biometrics course slides lectures 02, 03, 09, 10, 12, 13 (text form); Jain, Ross, Nandakumar "Introduction to Biometrics"; Handbook of Biometric Anti-Spoofing; a latency benchmark of MobileFaceNet or liveness models on low-end Android (none named).

## P25 (workflow, checklists, working-time records)
- Window (R:92): "about 150-165 K tokens by my estimate ... no compaction occurred ... this is an estimate, not a reading." Tool calls (R:93): "about 36"; helper tokens "about 2.5 M in all".
- Last line (R:95): "LEARNING DONE 2026-12-05 15:05:48 PST"
- Gaps:
  - R:78 checklist design: "WHO implementation manual (iris.who.int 403), FAA AC 120-71B (faa.gov 403), NASA Ames (connection refused), SKYbrary (bot challenge), checklist for checklists (HTTP 500)"; Gawande no open copy; read-do vs do-confirm "only from a search-result summary". Cause: 403, refused, bot check, 500. Scope: "task and checklist models".
  - R:79 workflowpatterns.com: "refused TLS on every page". Cause: TLS. Scope: "process models".
  - R:80 BPMN details (gateways, task semantics, data objects): "not read"; Camunda second half via helper extract. Cause: not read. Scope: "BPMN at course level".
  - R:81 statecharts benefits/drawbacks: "404". Cause: 404. Scope: "state machines".
  - R:82 second field-service product (Salesforce Field Service): "developer docs 403, help pages render only with JavaScript". Cause: 403, JS. Scope: wider "field-service management".
  - R:83 SafetyCulture, Onfleet: "redirected to another host (not followed)", "refused TLS". Cause: redirect, TLS. Scope: "evidence capture in field-service and inspection apps".
  - R:84 next-occurrence generation for recurring tasks: "neither task API documents it". Cause: not documented. Scope: "recurrence and scheduling".
  - R:85 EU Working Time Directive: "EUR-Lex returned empty 202 twice"; only UK and US studied. Cause: empty response. Scope: "time-and-attendance ... shifts, hours, overtime and rest days".
  - R:86 US Fact Sheet #23: "404"; eCFR "redirected"; 29 CFR 516, 785.23, 778.301-302 "not read". Cause: 404, redirect. Scope: overtime computation.
  - R:87 rounding/tolerance rules in a product: "no product page documents rounding". Cause: none found. Scope: time-and-attendance.
  - R:88 scheduling/dispatch optimisation: "no optimisation material studied". Cause: not attempted. Scope: "recurrence and scheduling" (loosely).
- Shortfall: minor. State machines, BPMN, field-service, offline apps and overtime rules are covered; checklist design as a discipline and a second jurisdiction are thin.
- Documents wanted: WHO surgical safety checklist implementation manual (WHO, iris.who.int); FAA Advisory Circular 120-71B (FAA); NASA Ames checklist design guidance; SKYbrary checklist and SOP articles; workflowpatterns.com pattern pages; Salesforce Field Service developer/help docs; SafetyCulture and Onfleet help pages; EU Working Time Directive 2003/88/EC (EUR-Lex); US DOL Fact Sheet #23; 29 CFR 516, 785.23, 778.301-302; Gawande, "The Checklist Manifesto".

## P26 (ledgers and payroll)
- Window (R:159-163): "about 165-175 K tokens, an estimate ... It was not measured". Tool calls (R:160): "about 34". Helper tokens (R:161): "about 0.9 M across 18 web-fetch helpers ... Limit 6.0 M." R:162 "Studying stopped at about the 190 K stop line". R:163 usage-limit cut after the record, before the done line; nothing refetched.
- Last line (R:165): "LEARNING DONE 2026-12-05 15:03:23 +05:00"
- Gaps:
  - R:148 payroll holds and releases in payroll software: "Gusto host refused the fetch (403) and the Xero article rendered empty". Cause: 403, empty. Scope: "deductions, holds and releases".
  - R:149 bank reconciliation (OpenStax ch. 8): "two slugs tried returned 404". Cause: 404. Scope: "reconciliation".
  - R:150 FCA ch. 10 and CASS 15: "PDF returned compressed bytes with no text, and the Handbook is JavaScript-rendered". Cause: unreadable PDF, JS. Scope: "segregated balances, settlement".
  - R:151 money allocation (PoEAA ch. 18): "behind a login"; Money type "only by a stub". Cause: login wall. Scope: "money as integer minor units".
  - R:152 payslip design/audit trail outside UK; second jurisdiction: "US is covered only as the textbook example". Cause: not covered. Scope: "payslips, audit trails"; wider jurisdiction.
  - R:153 cumulative vs Week 1/Month 1 tax basis: "Not explained on the pages fetched"; 2026-27 rates NI only. Cause: not on pages. Scope: "gross to net".
  - R:154 partly read pages: OpenStax 3.5 truncated, Stripe Payouts partly summarised, image-only tables. Cause: truncation, images. Scope: double-entry, wallets.
  - R:155 every page via helper, not page text.
- Shortfall: minor. Ledger, gross-to-net, wallet money are covered; payroll holds/releases and a tax-basis detail are thin.
- Documents wanted: Gusto or Xero payroll help on holds/releases (no URL); OpenStax Principles of Accounting ch. 8 bank reconciliation (OpenStax); FCA Approach Document ch. 10 and CASS 15 (FCA Handbook); Fowler, "Patterns of Enterprise Application Architecture" ch. 18 Money; HMRC pages on tax-code cumulative vs Week 1/Month 1 and 2026-27 rate tables; Stripe Payouts docs (full page).

## P27 (incentives and gamification)
- Window (R:64): "About 140 K tokens of context at the end (estimate ...; no hook notice seen). 39 tool calls; 15 web-fetch helpers (Sonnet)." "about 3.4 M of the 6.0 M limit used at the resume."
- Last line (R:66): "LEARNING DONE 2026-12-05 15:03:54 +0500"
- Gaps:
  - R:52 anonymity in leagues theory: "ICO anonymisation and pseudonymisation guidance refused (HTTP 403); the Nectar HR article body was not served"; no source on re-identification tests. Cause: 403, body not served. Scope: "anonymity in leagues".
  - R:53 handicapping: "usga.org refused every fetch (403)"; SCGA PDF read instead; Rule 6 and Appendix G not read. Cause: 403. Scope: "handicapping and normalising scores".
  - R:54 Glicko/Glicko-2: "bot-check page". Cause: bot check. Scope: normalising scores.
  - R:55 behavioural-economics: "index not served (JavaScript)"; loss aversion, present bias, commitment devices, lotteries "not read". Cause: JS page. Scope: wider behavioural economics.
  - R:56 reward-undermining taxonomy, competition and intrinsic motivation: "Ryan & Deci excerpt (TLS failure) and ISU Pressbooks chapter (403)". Cause: TLS, 403. Scope: "extrinsic and intrinsic".
  - R:57 reward fraud depth: "both EY reports returned 404; collusion, holds/vesting, velocity limits, caps and separation of duties are not covered by a source". Cause: 404, none found. Scope: "anti-gaming and fraud resistance in reward systems".
  - R:58 park adjustments: "Baseball-Reference (403), MLB Statcast (406)". Cause: 403, 406. Scope: normalising scores.
  - R:59 Riot "state of ranked": "redirected to the home page". Cause: redirect. Scope: leagues.
  - R:60 usage-limit cut about 13:58; resumed part read only local PDF text.
- Shortfall: material. Anti-gaming and fraud resistance, a named main item, has no source read; anonymity theory and Ryan and Deci contingency material are also missing.
- Documents wanted: Ryan and Deci, self-determination / reward-undermining excerpt (publisher, no URL); ISU Pressbooks motivation chapter; EY reports on reward/incentive fraud (EY, 404); ICO anonymisation and pseudonymisation guidance (ICO); USGA World Handicap System Rules of Handicapping Rule 6 and Appendix G (usga.org / randa.org); Glickman, Glicko-2 specification (glicko.net); Baseball-Reference park adjustments; MLB Statcast park factors; Riot "state of ranked" 2019 post; BehavioralEconomics.com incentives pages.

## P28 (privacy engineering and data-protection law)
- Window (R:72-73): "about 165-175 K tokens by my count ... under the 190 K stop line. Studying stopped at the line, with gaps listed rather than pursued." Tool calls: "about 45".
- Last line (R:75): "LEARNING DONE 2026-12-05 15:06:17 +05:00"
- Gaps:
  - R:60 ICO "Monitoring workers" (Oct 2023): "HTTP 403. The archive.org fetch was refused by the auto-mode classifier." Cause: 403, refused. Scope: "employee-monitoring law and practice".
  - R:61 Pakistan statute text (PECA 2016, 2025 amendment, PDP Bill 2023): "TLS failures on na.gov.pk and pakistancode.gov.pk, bot checks on sja.gos.pk and nchr.gov.pk, Cyrilla PDF has no text layer ... TLS failure on moitt.gov.pk". Cause: TLS, bot check, unreadable PDF. Scope: "data-protection and electronic-crimes law of Pakistan, including draft bills" (practitioner guides only; "s. 24's exact limbs are unknown").
  - R:62 domestic workers Acts: "statute text was not read; only two secondary guides [9], which conflict". Cause: not attempted/none. Scope: outside stated scope.
  - R:63 privacy-engineering texts (Hoepman, NIST Privacy Framework 1.0, NISTIR 8062): "unreadable as PDFs, with no extractor and no install allowed"; LINDDUN "not attempted". Cause: unreadable PDF, not attempted. Scope: "privacy by design and privacy engineering".
  - R:64 access and export requests: "EDPB Guidelines 01/2022 ... PDF was unreadable". Cause: unreadable PDF. Scope: "access and export requests".
  - R:65 information privacy law course (wider): "Helsinki MOOC ... not fetched; FRA/CoE Handbook 2018 PDF unreadable"; reason "time and budget left after the usage-limit stop". Cause: time, unreadable PDF. Scope: wider item.
  - R:66 comparative employee-monitoring law (NY 52-c, Connecticut 31-48d, CCPA): "helper died at the usage limit and was not re-run". Cause: usage limit. Scope: "employee-monitoring law" (record says wider than brief).
  - R:67 Apple Core Location authorization docs: "JS-rendered and returned no body". Cause: JS page. Scope: "Apple's App Review Guidelines" (app-store policies).
  - R:68 Google Jan 2027 location changes preview and Device and Network Abuse policy: "not fetched". Cause: not attempted. Scope: "Google Play's location, background-location and monitoring-app policies".
- Shortfall: material. Pakistan law, a named main item, is held only from practitioner guides and an index; no statute or bill text was read, and the ICO monitoring guidance was also missing.
- Documents wanted: Prevention of Electronic Crimes Act 2016 and 2025 amendment (Pakistan National Assembly na.gov.pk / pakistancode.gov.pk); Personal Data Protection Bill 2023 (MoITT, moitt.gov.pk); ICO "Monitoring workers" guidance (ICO); EDPB Guidelines 01/2022 on right of access (EDPB); NIST Privacy Framework 1.0 and NISTIR 8062 (NIST); Hoepman "Privacy Design Strategies (the little blue book)"; LINDDUN documentation; FRA/CoE Handbook on European data protection law 2018; University of Helsinki privacy-law MOOC; NY Civil Rights Law 52-c, Connecticut 31-48d; Apple Core Location authorization docs; Google Play Device and Network Abuse policy and Jan 2027 location policy preview (Play Console Help answer 16909972); Pakistan domestic-workers Acts.

## Summary table

| Id | Window | Shortfall | Documents wanted |
|---|---|---|---|
| P21 | ~150 K by own count, under 190 K line; 33 tool calls | minor | Navipedia GNSS error and TTFF pages; Apple location capabilities; Android 12 and 16 location changes; Xiaomi, ColorOS, vivo, realme, OnePlus, Tecno battery pages; Power Profiler; Transistorsoft options |
| P22 | ~150-165 K, no hook notice; ~50 calls | material | OWASP threat modelling cheat sheet; AndroidRedTeam ch. 08; Play Integrity pages; Galileo OSNMA; current MASTG; Verified Boot pages; RFC 6962/9162; spoofing hardware and plausibility-check guides |
| P23 | ~150-170 K, under 190 K line; ~47 calls | minor | gps.gov accuracy; GEOG 482 GPS error chapter; NHTSA odometer; UNECE R39; NRCan and wltpfacts; 40 CFR 600.209-12; EPA FAQ; WEX fraud page; SparkFun OBD-II; receipt-fraud source |
| P24 | 236 K by hook (past 190 K line, hard line 261 K); ~55 calls | minor | ISO/IEC 30107-1/-3; NISTIR 8491; ISO/IEC 29794-5/OFIQ; Monk scale and Real Tone; Apple Face ID guide; ICO biometrics; BIPA; DPDP Act; EDPB 05/2022; Moreira slides; Jain et al. books; low-end Android latency data |
| P25 | ~150-165 K estimate; ~36 calls | minor | WHO checklist manual; FAA AC 120-71B; NASA Ames; SKYbrary; workflowpatterns.com; Salesforce Field Service docs; SafetyCulture, Onfleet; EU WTD 2003/88/EC; DOL Fact Sheet #23; 29 CFR 516/785/778; Gawande |
| P26 | ~165-175 K estimate; ~34 calls | minor | Gusto/Xero holds pages; OpenStax ch. 8; FCA ch. 10 and CASS 15; PoEAA ch. 18; HMRC tax-code basis and 2026-27 tables; Stripe Payouts |
| P27 | ~140 K estimate; 39 calls | material | Ryan and Deci excerpt; ISU Pressbooks chapter; EY reward-fraud reports; ICO anonymisation guidance; USGA Rule 6 and App. G; Glicko-2 spec; park-factor pages; Riot ranked post; BehavioralEconomics.com |
| P28 | ~165-175 K, stopped at line; ~45 calls | material | PECA 2016 and 2025 amendment; PDP Bill 2023; ICO Monitoring workers; EDPB 01/2022; NIST Privacy Framework and NISTIR 8062; Hoepman; LINDDUN; FRA/CoE Handbook; Helsinki MOOC; NY 52-c, CT 31-48d; Apple Core Location; Google Play policies; domestic-workers Acts |

DONE

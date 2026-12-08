# ADR-005: Notifications (how notices reach drivers and employers)

Written up by a build helper (lean-build, Sonnet) from the decision record `archive\.harness\P33-STATE.md` (session P33, kind analyse, Opus). **Every decision below was made by P33; this write-up changes none.** Where a decision disagrees with another source, it is listed under "Conflicts found" and the decision stands.

Citation marks: `PS` = `archive\.harness\P33-STATE.md`; `[n]` = row n of the resource table of `docs\learning\P33-learning-record.md` (L9-25), as P33 cited it; `LR-n` = item n of "What I now hold" there (L31-51); `PT` = `docs\plan\product-timeline.md`; `DEF` = `docs\product\DEFINITION.md`. Marks: (v) verified by reading the cited line in this run; (P33) taken from P33's record and not re-read against the web here; (inferred) P33's or this write-up's reading.

## 1. Status

Proposed by P33; decided by P33 under UR-11 (planners decide minor proposals themselves, `DEF:71`). No review follows (UR-12, ORCHESTRATION §1 decision 10). It resolves open risk P11-R-2 (`docs\product\OPEN-RISKS.md:326`) and the push exception recorded in the EMS port ledger (`docs\product\EMS-PORT-LEDGER.md:84`, row S1-13, and DNP-11 at `:571`) (v).

**The Google push exception, stated once.** Google push (FCM **data** messages) is used for the **employer's Android app only**. The driver app has no Google push. This is an exception to the EMS ledger's "do not port" verdict for FCM (S1-13, S10-01), decided by P33 under UR-11 and recorded in the ledger (`EMS-PORT-LEDGER.md:84`). The orchestrator relays it to P01 (`PS:35`, `PS:111`).

**iPhone differs from P29's text.** P29 proposed "data-only" push for the employer app (`archive\.harness\P29-STATE.md:137`; the ADR-005 assumption at `:68` says "APNs/FCM data messages"). On Android that agrees with this ADR. **On iPhone this ADR overrides any reading of P29 that implied silent or data-only pushes**: a background (content-available) push is throttled to about 2-3 an hour and dropped after a force-quit [2], LR-3, LR-15, so it cannot carry urgent watchdog alerts. iPhone uses **APNs alert pushes** (priority 10 for urgent, 5 for the rest), D4 below (`PS:132`).

## 2. Context

The product is two apps over one shared Rust core with one small own server (`DEF:154`; PR-4 `docs\product\PRINCIPLES.md:20`). Answers that bind this ADR:

- **A2**: driver app on Android; employer app on Android **and** iPhone (`PT:78`) (v).
- **A7**: data lives on the phones; no big servers; low operating cost; 10,000 to 30,000 users; no third-party cloud APIs; Google push "skipped if possible; using them is acceptable only if skipping costs more than it saves (the architects show the trade-off)" (`PT:83`, `DEF:45`, PR-5 `PRINCIPLES.md:21`) (v).
- **A8**: the app flags with evidence; the employer confirms; the driver is then notified with all the evidence (`PT:84`) (v).
- **X1** (no UI designed), **X2** (efficiency first, low operating cost), **X3** (improvements are proposals) (`PT:91-93`) (v).
- **UR-9** no privacy limits (`DEF:69`; v); **UR-10** every flag goes to the employer, pay is cut only on the employer's confirmation; **UR-18** payment handshake; **UR-21** owner first; **UR-22** driving events from sensors (method is P38's); **UR-23** owner notifications as a ranked watchdog; **UR-24** traffic alerts, public sources through our server; **UR-25** find my driver; **UR-26/27** later (`DEF:61-87`) (v).

The problem: deliver notices on time (owner's watchdog, UR-23; payment and deduction notices to the driver, UR-18, A8) without Google push if skipping costs less than it saves (A7), including to the employer's iPhone (A2). The EMS system used FCM directly; the ledger marked that "do not port" and sent the delivery question here (`EMS-PORT-LEDGER.md:84`, `:314-315`, `:320`, `:396`; `:457` "how, without Google push, is ADR-005") (v).

Other design papers already decided what is **not** a server notice: prompts and reminders are **local notifications** needing no server (`LOCATION-PRESENCE.md:88`, `:266`; MOV-016 `:205`, MOV-041 `:230`) and the rewards set is scheduled on the device (`REWARDS.md:116`, RWD-09 `:177`) (v). They stay local; this ADR covers server-originated notices only.

## 3. Options considered

Cost is judged against X2 (efficient, low operating cost). Evidence is by P33 record number.

| # | Option | Evidence | Cost against X2 | Verdict |
|---|---|---|---|---|
| O1 | Vendor push as the record and the channel for everyone (FCM for Android, APNs for iPhone, drivers included) | FCM keeps at most 100 stored messages and then drops all; APNs stores one per app per device, best effort, reordered [1, 2], LR-2; priority is policed [1, 3], LR-3 | Cheapest to run (no held connections), but a Google dependency in the driver app, which A7 says to skip if possible; the payload would be the only record | Rejected as the record (D1). Rejected for drivers (D2). Taken for the employer's phones as a wake channel (D3, D4) |
| O2 | Own persistent connection (foreground service plus socket) for every app, all day | A persistent connection needs a foreground service with a visible notification [4, 7], LR-5; Play allows the battery-optimisation exemption only where FCM cannot be used [3], LR-6; OEM killers [11], LR-7; dataSync capped 6 h per 24 h [5] | Radio cost follows wake-ups [11], LR-9; about one held connection per employer on our server; permanent notification | Taken for drivers **on duty only**, where a foreground location service already runs (D2). Rejected as a 24-hour socket and for employers |
| O3 | Polling only (WorkManager, BGAppRefresh) | Doze defers to maintenance windows, possibly hours [3, 4], LR-4, LR-8; BGAppRefresh runs when the system chooses [12], LR-15 | Cheapest | Kept as the backstop everywhere and as the off-duty path for drivers (D2). Rejected as the only path for the employer (breaks UR-23) |
| O4 | UnifiedPush / self-hosted distributor (ntfy) | The employer must install a distributor; no iOS version [6, 7], LR-13, LR-14 | No Google; friction on the employer (UR-21 simple) | Used in preference to FCM **where a distributor is present** (D3); not required |
| O5 | MQTT broker | QoS is per hop, not end to end; adds a broker [8], LR-11 | Another system to run | Rejected (D2) |
| O6 | SSE | One-way only; uploads and live sessions need both directions [7, 10], LR-10 | Cheap but insufficient | Rejected (D2) |
| O7 | SMS | Per-segment cost, third-party gateway (against A7), unencrypted, no ordering [15], LR-16 | Ongoing cost per notice | Rejected (D2) |
| O8 | Local Push Connectivity (iOS) | Only on configured Wi-Fi SSIDs, by Apple entitlement [12], LR-15 | Not usable away from known Wi-Fi | Rejected (D4) |
| O9 | Background (silent) pushes as the main iPhone path | Throttled to about 2-3 an hour, dropped after force-quit [2, 12], LR-3, LR-15 | Cheap, but cannot deliver urgent alerts | Rejected (D4) |
| O10 | APNs through FCM | Adds Google to the iPhone path for nothing | Extra dependency | Rejected (D4) |
| O11 | Ranking on the owner's phone, a learned ranker, push everything | The owner's phone is not awake; one place is needed across cars and drivers; no data yet; floods the owner against UR-23 | ML cost; no data | Rejected (D5) |

The A7 trade-off for the employer's Android app, as P33 showed it (`PS:25-35`): skipping Google push there leaves three options, each of which breaks UR-23 or adds friction UR-21 forbids (a permanent foreground service and socket; a UnifiedPush distributor the employer must install; polling that Doze defers [3, 4, 6, 7, 13], LR-4 to LR-8, LR-13). FCM costs no money, holds no connection on our server, wakes through Doze when the message leads to a visible notification [3], and carries only a display line and a sequence number. Its costs are a Firebase project and the FCM SDK in the employer app (a Google dependency) and that Google sees metadata and the display line; UR-9 removes the privacy objection.

## 4. Decision

Nine decisions (D1 to D9), as P33 made them (`PS:9-81`).

**D1. One source of truth: a per-recipient server outbox; every push channel only wakes the app.**
- Each notice is a row in a per-recipient outbox on our server: message id, per-recipient monotonic sequence number, class (D5), expiry, payload. It is written in the same database transaction as the event that causes it (transactional outbox) [13], LR-18.
- On every wake, on app open and on reconnect the app runs "sync since my last acked sequence", orders by sequence (not arrival), dedupes by message id and acks by sequence. The server prunes acked rows after a short retention, which keeps the server small (A7). A push payload carries a short display line plus the sequence number, so a lost, collapsed or reordered push costs only latency, never a notice.
- Rejected: the push payload as the record [1, 2, 21]; exactly-once transport (at-least-once plus an idempotent receiver is the standard [17, 18]).
- Basis: [1, 2, 13, 14, 17, 18, 19, 21]; the ntfy `since=<id>` model [7]; RFC 8030's ack-until-expiry [12].
- Relation to P30: the outbox is transient delivery state on the server, not a second copy of the records, which live on the phones (P30); it is pruned after ack (NTF-14) (`PS:133`).

**D2. Driver role (Android only, A2): no Google push. Wake channel is our own WebSocket while on duty, and polling off duty.**
- Ruling (orchestrator, 2026-12-05, on the user's delegation; C3): there is one Android app (ADR-001 D12) with the driver and owner roles. The FCM SDK ships in that package, but only the owner role registers a push token. The driver role never registers a token and never receives Google push.
- On duty: the driver app already runs a foreground service for location (UR-7 no pause, UR-8 trails kept, UR-22 sensors, UR-25). One WebSocket over TLS to our server rides in that same service. It carries location and sensor uploads up and outbox notices and live traffic alerts down. It adds no second service and no second radio schedule: heartbeats ride on the location upload cadence; an extra ping goes out only when no upload has gone for a set interval [9, 10].
- Off duty: a WorkManager periodic sync (15-minute floor, deferred by Doze and standby [4, 8]), plus a sync on app open and at duty start.
- Rejected: FCM for drivers (A7 says skip it); a 24-hour off-duty socket (permanent notification, the battery-optimisation exemption which Play allows only where FCM cannot be used [6], OEM kills [7]); MQTT; SSE; SMS (above).

**D3. Employer app on Android: FCM as a wake-only channel; UnifiedPush where the employer has a distributor; polling always.**
- FCM is used for the employer's Android role **only** (orchestrator's ruling, C3: one Android app, ADR-001 D12; the FCM SDK is in the package but only the owner role registers a push token; the driver role never registers one and never receives Google push), behind one interface. It carries a **data message** with the display line and sequence number; the app syncs and posts its own local notification (`PS:131`). High priority is used only for notices that show a notification at once (else FCM deprioritises [3]); normal priority and collapse keys for the rest. If the employer's phone has a UnifiedPush distributor, the app registers with it in preference to FCM (the fallback ladder [13]). Polling stays as the backstop.
- Ledger: this differs from the ledger's "Google push: do not port" for the employer's Android role only; the driver role stays Google-free (`PS:35`; `EMS-PORT-LEDGER.md:84`).

**D4. Employer app on iPhone (A2): APNs, sent direct from our server.**
- Our server sends to APNs over HTTP/2 with token auth (a .p8 key, JWT refreshed every 20-60 minutes). No Firebase or other relay. **Alert pushes** go out at priority 10 for immediate notices and priority 5 for the rest, with `apns-collapse-id` for collapsible classes and `apns-expiration` from the class's expiry. On open the app syncs the outbox (D1).
- Rejected: background (silent) pushes as the main path [3, 15]; Local Push Connectivity [15]; BGAppRefresh polling alone [15]; routing APNs through FCM.
- Basis: iOS has no other path to a timely background notice [15], LR-15. APNs is Apple's service, not Google's; A7 names Google push. It is used because A2 requires the iPhone employer app and UR-23 requires timely alerts.

**D5. The owner's watchdog (UR-23): the watchdog rules and baselines live in the shared Rust core (D-32, PR-8); the server runs them as the router, which ranks every notice into three tiers, with grouping and a rate cap.**
- Ruling (orchestrator, 2026-12-05, on the user's delegation; C4): the tiers and the grouping window are D-32's (`DEF:126`; WATCH-001 `DEF:563`, WATCH-003 `DEF:565`), replacing P33's Now / Soon / Digest and its "short window". Everywhere this ADR said Now it now reads urgent; Digest reads daily; P33's Soon items take the tier the WATCH and TRAF rows give them (urgent or daily).
- **Urgent** (pushed to the employer's phone at once): a failed face check (UR-5), the car moving outside duty or without a check-in, a severe driving event (UR-22), a flag that needs the employer's confirmation to deduct pay (UR-10, A8), a "not received" payment answer (PAY-034), an emergency the driver raises. The default urgent list is WATCH-002 (`DEF:564`); the employer can change it.
- **Daily** (in the daily "needs attention" digest, WF-34 `WORKFLOW.md:143`): a trip-end driving summary, the driver's "received" confirmation (UR-18), a traffic alert not on a trip in progress or a pickup within 2 hours (TRAF-003 `DEF:577`), the day's trips, driving score trend, minor events, attendance.
- **Record** (in the app, no notice; city-only traffic items are here, D-34 `DEF:128`).
- Ranking: severity times relevance to the owner's own car (UR-21). Urgent items of one kind about one driver within 30 minutes of the first are grouped into the first push, which shows their count; nothing is dropped (WATCH-003). A per-owner hourly cap applies to urgent pushes (P33); overflow is folded into one "N more" notice. Owner quiet hours apply to daily and record, never to urgent. **Every flag still reaches the employer (UR-10); ranking changes how and when, never whether.**
- R1 smartness: a fixed, owner-tunable rule table with three sensitivity levels per category plus each driver's own baselines, computed by the shared Rust core (PR-8, WATCH-005); no machine learning; cheap per-owner state on the small server (A7, X2). Each item stores its kind, tier and the employer's action (WATCH-005). Event detection stays on the driver's phone (P38 decides the method, UR-22). The "class" field of the outbox row (D1) holds the tier.
- Periodic sweep (NTF-8a): raises absence-type notices no incoming fact triggers, such as "no check-in by duty start", "driver's phone silent during duty", "payment not confirmed after N days". P32 owns the router's runtime (on each fact plus a sweep, ranked, deduplicated, rate-limited per owner: P32 D7, `archive\.harness\P32-STATE.md:75-80`); this ADR owns the classes, ranking, coalescing, caps and channels (`PS:135`).
- Rejected: push everything; evaluate on the owner's phone; a learned ranker in R1.
- Basis: UR-21, UR-23, A7, X2; expiry, coalescing and dead-letter handling [13], [12], LR-20.

**D6. Payment handshake (UR-18, UR-19).**
- The employer's receipt upload, or the employer's cash entry, writes the payment record and an outbox notice to the driver in one transaction (D1).
- The driver answers with one of two taps, "received" or "not received" (PAY-033 `DEF:420`). Each is an idempotent request keyed by the notice's message id [17]. It records the answer on both sides. Duplicate taps or retries change nothing.
- "Received" writes a daily-tier notice to the employer. "Not received" writes an **urgent** notice to the employer with the payout and its receipt, and changes no ledger entry (PAY-034 `DEF:421`, WATCH-002).
- The driver gets a reminder once a day until the answer is given (PAY-034). The employer also gets an alert when a payout stays unanswered past the window that ADR-006 sets (default 72 h, PAY-034's "default 3" days); the periodic sweep (NTF-8a) raises it.
- Ruling (orchestrator, 2026-12-05, on the user's delegation; C6): this paragraph replaces P33's "received" only text.
- Pay-deduction notices to the driver (A8) carry the flag id; the evidence is fetched by sync, never pushed. Off-duty delivery to the driver follows D2 (next sync or next duty start).

**D7. Traffic alerts (UR-24).**
- Our server fetches the public sources (which sources: the maps/traffic ADR's choice) and matches incidents to each active trip's corridor. Matches go to the driver on duty over the duty socket and to the owner by the TRAF-003 rule: urgent when the item affects a trip in progress or a pickup within 2 hours, daily otherwise, and record for city-only items (D-34).
- Each alert has a collapse topic per road segment (RFC 8030 Topic, FCM collapse key, `apns-collapse-id` [1, 2, 12]) so a newer status replaces an undelivered one, and a short expiry so a stale alert is dropped, never delivered late [12, 20].

**D8. Find my driver (UR-25).** A foreground live session, not a notification. While the owner's find screen is open, the owner app holds a WebSocket to our server; the server relays the driver's location from the duty socket (D2) at a higher rate for the length of the session, then drops back. Latest value wins: no queue and no outbox row for positions (this is P32's latest-value channel, `archive\.harness\P32-STATE.md:106-110`). No background work on the owner's phone.

**D9. Transport details.**
- WebSocket over TLS on 443. Every message carries an application-level id, sequence number and ack, because WebSocket has none [10].
- Reconnect after a 1006 close or a network change with a random initial delay and exponential backoff [10, 9]; a network change kills sockets [9].
- The server marks a driver connection dead after about 2.5 missed heartbeat intervals [11].
- Payloads stay under 4 KB (the push-service guaranteed size [1, 2, 12]); anything larger is fetched by sync.
- The server is one Rust process holding the duty sockets. At 10,000-30,000 users, concurrent on-duty drivers stay within one small server's connection range (ntfy's figure is about 63,000 per listen address [7]). **This is an assumption until measured** (R-j).

## 5. Consequences

- A lost, collapsed or reordered push never loses a notice; it only delays one (NTF-3). Correctness comes from the outbox sync; the wake channel decides latency only (LR-21).
- The driver role never registers a push token or receives Google push (the one Android app ships the FCM SDK, the owner role alone registers; ruling on C3); its on-duty delivery rides the existing location service (no second service, no second radio schedule). Off duty its latency is bounded by WorkManager and Doze, possibly hours (R-b).
- The employer's Android app gains a Firebase project and the FCM SDK (a Google dependency; Google sees metadata and the display line). The iPhone path needs an Apple developer account and a .p8 key on our server. These third-party dependencies are listed as R-f.
- A `WakeChannel` interface (NTF-7) lets a channel be added or removed without touching producers; this is also the seam for proposal P-1.
- The server keeps per-recipient outbox state, pruned after ack, and the held connections of on-duty drivers (R-j).
- Producers write outbox rows in their own transaction. Later features reuse them: in-app calling or chat (UR-26) and professional-network notices (UR-27) use the same outbox and classes; a payment gateway's events (UR-18 later) enter as producers (NTF-16, NTF-17).
- The EMS ledger's FCM verdict now has a stated exception; P01 is told through the orchestrator.

## 6. Requirements served

NTF- ids are P33's (`PS:83-101`), all R1 unless marked. Design-paper appendix A ids that each serves were traced in this run (v) at the cited line.

| NTF id | Requirement | Appendix A / answer ids served |
|---|---|---|
| NTF-1 | Every notice is an outbox row with id, per-recipient sequence, class, expiry, written in the event's transaction | A7 (`PT:83`); PAY-LEDGER.md:219 (driver told at next sync until ADR-005) |
| NTF-2 | Apps sync since last-acked sequence on wake, open, reconnect, duty start; order by sequence; dedupe by id | PAY-012 (`PAY-LEDGER.md:172`), PAY-013 (`:173`), FUEL-014 (`FUEL-MILEAGE.md:298`), WF-33 (`WORKFLOW.md:142`): the driver is notified with the evidence |
| NTF-3 | Push payload holds only a display line and the sequence number; loss of a push loses no notice | A7; PRV-011 (`PRIVACY.md:266`) (evidence reaches the driver by sync) |
| NTF-4 | Driver app: no Google push; wake over the duty WebSocket inside the duty foreground service; off duty WorkManager periodic sync | A7, A2; MOV-004 (`LOCATION-PRESENCE.md:193`, persistent notification while on duty), MOV-035 (`:224`, live position only while on duty); D-D1 (`WORKFLOW.md:199`, `OPEN-RISKS.md:192`) as risk R-a |
| NTF-5 | Employer Android: FCM wake-only; UnifiedPush preferred when a distributor is present; polling backstop | A7, A2; WORKFLOW.md:180 ("Notifying the employer of a flag: P13's channel / Google push / P13 decides"); FACE-CHECKS.md:274; LOCATION-PRESENCE.md:262 |
| NTF-6 | Employer iPhone: APNs direct, alert pushes; collapse id and expiry per class | A2; UR-23 |
| NTF-7 | One `WakeChannel` interface (duty socket, FCM, APNs, UnifiedPush, poll) | A7 (a channel can be removed) |
| NTF-8, NTF-8a | Watchdog router (rules in the shared Rust core, run by the server): tiers urgent / daily / record; 30-minute grouping; severity times relevance; coalescing; per-owner hourly cap with "N more"; quiet hours except urgent; three sensitivity levels per category; periodic sweep | UR-23 (`DEF:83`); D-32 (`DEF:126`); WF-34 (`WORKFLOW.md:143`, per-day "needs attention" digest); X2 |
| NTF-9 | Every flag reaches the employer; ranking never suppresses a flag | UR-10 (`DEF:70`); WF-33 (`WORKFLOW.md:142`); INT-12 (`INTEGRITY.md:192`); FACE-08 (`FACE-CHECKS.md:233`), FACE-10 (`:235`); FUEL-013 (`FUEL-MILEAGE.md:297`); PAY-012; PRV-011; A8 |
| NTF-10 | Payment handshake notices and the driver's idempotent one-tap confirmation | UR-18 (`DEF:78`); PAY-032 (`DEF:419`), PAY-033 (`DEF:420`), PAY-034 (`DEF:421`, see Conflicts found C6) |
| NTF-11 | Traffic alerts: corridor match, per-segment collapse topic, short expiry | UR-24 (`DEF:84`); TRAF ids named by P37 (`DEF:84`), see note below |
| NTF-12 | Find-my-driver live relay while the owner's screen is open | UR-25 (`DEF:85`); MOV-007 amended (`DEF:188`); MOV-035; FIND ids named by P37, see note below |
| NTF-13 | Reconnect with jittered exponential backoff; reconnect on network change; dead-connection timeout | none of the appendix A rows; [9, 10, 11] |
| NTF-14 | Server prunes acked outbox rows after a short retention; expired rows never delivered | A7, X2 |
| NTF-15 | Delivery telemetry per channel (sent, acked by sync, latency) so device evidence can tune D2/D3 | D-D1 (`WORKFLOW.md:199`); OR-8 (`REWARDS.md:255`, local notification delivery needs device evidence) |
| NTF-16 (later) | In-app calling or chat (UR-26) and professional-network notices (UR-27) use the same outbox and classes; room kept | UR-26 (`DEF:86`), UR-27 (`DEF:87`); PROF-005, PROF-006 later |
| NTF-17 (later) | A payment gateway's events (UR-18 later) enter as outbox producers; room kept | PAY-040 (`DEF:427`), PAY-017 |

Notes on ids.
- **Not served by this ADR, by decision:** RWD-09 (`REWARDS.md:177`), MOV-016 (`LOCATION-PRESENCE.md:205`), MOV-039 (`:228`), MOV-041 (`:230`) are local notifications scheduled on the device and need no server; they use no outbox row. RWD-24 (daily push on an increase of gross) is later (`DEF:431`, D-11 `DEF:105`); if built it enters as an outbox producer.
- **Ids not in a file at read time.** `DEF:126` (D-32) names WATCH-002, WATCH-005 and WATCH-007, and `DEF:84-85` names TRAF-001 to TRAF-004, FIND-001 to FIND-005 and DRIVE-001 to DRIVE-006, but no row with those ids existed in `DEFINITION.md` when this ADR was written (`grep` finds none); P37's amendment was "In progress" (`archive\docs\product\work\P37\amendment.md:31`). The mapping of NTF-8, NTF-11 and NTF-12 to those rows must be redone once they land (R-k). Later in the run WATCH-001 to WATCH-007 and TRAF-002, TRAF-003 appeared at `DEF:563-577` and are cited in D5 and D7; the full re-map stays a P09 task.
- PRV-023 ("any relay or server is hosted in Pakistan", `PRIVACY.md:278`) is "out" under UR-9 (`DEF:459`); FCM and APNs run outside Pakistan, and UR-9 removes the objection (`PS:33`).

## 7. Dependencies on other ADRs

Numbers as assumptions where not yet written (`PS:133-135`; the state files of P29, P30, P32 were read for this write-up only where cited).

- **ADR-001 client technology (P29):** assumes the shells host the push SDKs and the duty socket; the duty socket lives in the location foreground service, whose type and Play review are ADR-001's and the location design's (R-d). P29 D4 sends bytes through the `NetTransport` foreign trait (`archive\.harness\P29-STATE.md:45`); the duty WebSocket and the FCM/APNs registration must also be carried by the shells. Assumes ADR-001 accepts that; if not: the duty socket cannot ride the location service and D2 falls back to batched HTTPS plus polling.
- **ADR-002 local-first data (P30):** the outbox is transient server delivery state, not a second copy of records (`archive\.harness\P30-STATE.md:52`: "Push wake-up is ADR-005's decision (P33); assumed optional.").
- **ADR-004 small server (P32):** hosts the outbox, the duty sockets (D9, R-j), the watchdog runtime and the find-my-driver latest-value channel (`archive\.harness\P32-STATE.md:75-80`, `:106-110`, `:182`). Its protocol is HTTPS + JSON with `Idempotency-Key` (`:100`); D6's confirmation uses that key.
- **ADR-003 offline maps / the maps and traffic ADR:** chooses the public traffic sources of D7 (assumption).
- **P38 / ADR-008 driving telematics:** decides how severe driving events are detected on the phone (UR-22); this ADR consumes the events and ranks them.
- **P36 architecture:** assembles the crates; `WakeChannel` (NTF-7) is a contract it must place.
- **P26 pay ledger:** owns the payment records and the handshake states PAY-032 to PAY-034; D6 supplies only the notices.

## 8. Open risks

Device claims are open risks for the build or field test, not conclusions (DOC §6, `ORCHESTRATION.md:159`).

- **R-a Device evidence (device).** OEM battery managers on brands common in Pakistan (Xiaomi, Oppo, Vivo, Infinix, Tecno, Samsung) may kill the driver's duty service [11], LR-7. Needs device evidence; shared with the location design (D-D1).
- **R-b Off-duty latency for drivers (device).** WorkManager under Doze and standby can defer a sync by hours [4, 8], LR-4, LR-8. If field latency for payment or deduction notices is unacceptable, see P-1.
- **R-c Carrier NAT idle timeouts in Pakistan** and LTE/5G radio tails are unknown (learning gap). The heartbeat interval stays a tunable until measured.
- **R-d Play policy.** The duty socket lives in the location foreground service; its declared type and Play review belong to the client ADR and the location design. The dataSync type is avoided because of its 6 h/24 h cap [5], LR-5.
- **R-e FCM deprioritisation** if the employer disables notifications or a high-priority message shows none [3]; an APNs notice is lost if the employer disables notifications [2]. The outbox sync on open covers the loss, not the latency.
- **R-f Operating dependencies.** FCM needs a Firebase project; APNs needs an Apple developer account and a .p8 key on our server. Third-party dependencies under A7, decided in D3 and D4; the orchestrator may put them to the user.
- **R-g Ledger difference** (P11-R-2): D3 uses Google push on the employer's Android app, against the ledger's "do not port". Relayed to P01 by the orchestrator.
- **R-h Learning gaps** (`P33-learning-record.md:55-64`): Doze window intervals, LTE/5G tails, Kafka retry reordering (not needed: ordering is by outbox sequence), Apple BGTaskScheduler class pages, SMS latency and Pakistan SMS rules (SMS is not used).
- **R-i Design papers** were not read by P33 in its step (window); requirement ids were traced here without changing a decision. Conflicts are in section 10.
- **R-j One-server capacity** for concurrent duty sockets is an assumption [7] until measured.
- **R-k Re-map of requirement ids (a P09 task; orchestrator's ruling).** Re-map NTF-8, NTF-11 and NTF-12 to the new WATCH-, TRAF-, FIND- and DRIVE- rows once P37's amendment lands.
- **Legal:** none decided here. Metadata exposure to Google and Apple is accepted under UR-9 (`PS:33`).

## 9. Proposals (X3)

Not applied; for the orchestrator, who may put them to the user.

- **P-1** If device evidence shows off-duty driver notices arrive too late, allow an optional FCM wake for drivers too, through the same `WakeChannel` (NTF-7). This changes the application of A7 for drivers, so it is the user's decision.
- **P-2** A weekly owner report ("your car this week": trips, driving trend, fuel, payments) as a daily-tier variant. Cheap, owner-first (UR-21), found in few apps.
- **P-3** "Driver is X min from you" proximity notices after a drop-off, built on the D8 relay (UR-25). Owner convenience at no extra infrastructure cost.

## 10. Conflicts found

Each entry: the decision, the source, the quote, then the orchestrator's ruling. Where a ruling says "fix", the body was edited and is marked as the orchestrator's ruling; otherwise nothing was changed.

- **C1. Server-to-driver data on duty.** Decision D2 (`PS:15`): the duty WebSocket "carries location and sensor uploads up, and outbox notices and live traffic alerts down." P29 `archive\.harness\P29-STATE.md:61`: "No Google push (A7): the server cannot wake the driver app. Live data flows outward from the running service only (UR-25)." The two agree that the server cannot wake a stopped driver app, but P29's "outward only" does not provide for notices flowing down to the running service. ADR-001 should state the downlink.
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. D2 is P33's later decision and supersedes that P29 line; ADR-001 CLI-16 already uses the duty-time connection.
- **C2. iPhone and Android employer push type.** P29 `archive\.harness\P29-STATE.md:68`: "Assumes ADR-005 allows APNs/FCM data messages for the employer app if timely watchdog alerts are required"; the same file `:137`: "P-2: allow push (FCM/APNs) data-only messages for the employer app only". D4 (`PS:38`) uses APNs **alert** pushes on iPhone; background data-only pushes are throttled and dropped after force-quit (`PS:132`). Decision stands; Android data messages agree with P29. P29 `:68` also decides "notifications are delivered by polling when the app is opened, plus best-effort background refresh" as the fallback; that fallback is now only the backstop.
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): ADR stands. D4 is P33's later decision and supersedes those P29 lines.
- **C3. One Android app versus the driver-free-of-Google rule.** Decisions D2 and D3 (`PS:14`, `PS:34-35`) say FCM is used on "the employer's Android app" and "Drivers stay Google-free". The orchestrator's ruling, `.harness\ORCHESTRATOR-STATE.md:49`: "one Android app with driver/owner picked at sign-up". P29 `:97-99` still states "two Android application modules" per A2, with the single-app idea only as its proposal P-1. If the build uses one Android app, the FCM SDK ships in the driver's installed app too. The role-picked driver would never register an FCM token, but the dependency would be in the package. This write-up cannot settle it; ADR-001 and the build plan must say whether FCM is a separate module or flavour. The A7 wording "no Google push in the driver app" is met only if the driver role never uses it.
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. There is one app (ADR-001 D12). The FCM SDK ships in the package, but only the owner role registers a push token. The driver role never registers one and never receives Google push. D2 and D3 are edited accordingly (marked as this ruling).
- **C4. How smart the watchdog is, and where it runs.** D5 (`PS:46-52`): a rule-based router **on our server**, classes Now / Soon / Digest. `DEF:126` (D-32): "deterministic rules plus each driver's own baselines in the shared Rust core (PR-8), three tiers (urgent, daily, record), 30-minute grouping, a default urgent list the employer can change; ... no model on the small server (cost line)". Differences: the tier names and the third tier ("record" against Now / Soon / Digest), a fixed 30-minute grouping against "a short window", baselines per driver, and the PR-8 shared-core rule. `PRINCIPLES.md:24` (PR-8) says "the same input gives the same result on every device and on the server", which the router in D5 can meet only if its rules live in the shared core (assumption).
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. The watchdog rules and baselines live in the shared Rust core (D-32), and the server runs them as the router (D5). D-32's tiers (urgent, daily, record) and its 30-minute grouping replace Now, Soon and Digest. D5 is edited accordingly (marked as this ruling); the other sections read urgent, daily, record.
- **C5. Numbering of UR ids.** D5 (`PS:49`) cites "a failed face check (UR-4)". `DEF:64-65` has UR-4 = "Face-check evidence photos are deleted 30 days after the flag closes" and UR-5 = "A failed face check goes to the employer as a flag". This ADR cites UR-5. P32 has the same shift (`archive\.harness\P32-STATE.md:40`: "A deletion job enforces UR-3 (face-check photos deleted 30 days after the flag closes)"; `DEF:63` has UR-3 = no legal deduction floor).
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): the definition's §1.2 numbering wins. This ADR cites definition numbers; P37 is reconciling the lists.
- **C6. The payment handshake covers one answer, not two.** D6 (`PS:61`): "The driver's one-tap 'received' ... writes a 'Soon' notice to the employer." `DEF:420-421` (PAY-033, PAY-034): "the driver answers with one of two taps, 'received' or 'not received'" and "A 'not received' answer reaches the employer as an urgent watchdog item (WATCH-002) ... the driver is reminded once a day until it is answered". D6 has no "not received" path, no Now-class notice for it, no daily reminder and no unconfirmed-after-N-days list; the sweep (NTF-8a "payment not confirmed after N days") partly covers the last. The producer in P26 and the router must add them.
  - Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. D6 covers both taps. "Not received" is urgent to the employer, and the driver gets a daily reminder until they answer (PAY-033, PAY-034). The employer also gets an alert after the window that ADR-006 sets (default 72 h). D6 is edited accordingly (marked as this ruling).
A check of LOCATION-PRESENCE, WORKFLOW, REWARDS, PAY-LEDGER, PRIVACY, INTEGRITY and FACE-CHECKS found agreement, for example `PAY-LEDGER.md:219` "delivered at the driver's next sync", `REWARDS.md:116` "scheduled locally on the device", `LOCATION-PRESENCE.md:262` "Own relay; push only if skipping costs more than it saves (A7); P09 decides".

**Count of conflicts: 6 (C1 to C6).**

## 11. Journal (decisions / ruled out / corrections)

- Decisions: D1 to D9 as in `PS:9-81`; the sweep (NTF-8a) adopted after P32's text (`PS:135`).
- Ruled out (by P33): MQTT broker, SSE, SMS, Local Push Connectivity, background-push-only iOS, FCM for drivers, a 24-hour driver socket, an ML ranker in R1 (`PS:125`).
- Corrections: P33 used the decision-record form because its window passed the 205 K line (product-timeline §6.5.8); review steps dropped (UR-12, ORCHESTRATION §1 decision 10) (`PS:124-126`). This ADR follows the form of `archive\docs\plan\briefs\P33-step2.md` §4 (L47).
- Orchestrator's rulings of 2026-12-05 on C1 to C6 applied (section 10): D2, D3, D5, D6 and D7 edited, tiers renamed urgent / daily / record, open risk R-k added.
- This write-up: appendix A ids traced without reading whole papers (searched by id; ranges read). Conflicts C1 to C6 recorded; no decision changed. The ledger already carries the exception (`EMS-PORT-LEDGER.md:84`, `:571`).
DONE 2026-12-05 20:17

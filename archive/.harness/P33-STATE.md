Session 1f835728, kind analyse

# P33 decision record: ADR-005 notifications (decision-record form, product-timeline §6.5.8)

Paper to be written by a successor: `C:\Users\User\OneDrive\Documents\My Driver\docs\architecture\adr\ADR-005-notifications.md` (P33-step2.md L1). Bracketed numbers are items of "What I now hold" in `docs\learning\P33-learning-record.md`. Inputs read for this step: P33-step2.md §1-§2; product-timeline §3.0 (A2, A7, A8, X1-X3) and §6.5.4/§6.5.7; the orchestrator's step-2 message (UR-1 to UR-27). Design papers and reviews were **not** read (window): the successor traces requirement ids from their appendices A without changing a decision.

## Decisions

**D1. One source of truth: a per-recipient server outbox; every push channel only wakes the app.**
- Choice: each notice is a row in a per-recipient outbox on our server. The row has a message id, a per-recipient monotonic sequence number, a class (D5), an expiry and the payload. It is written in the same database transaction as the event that causes it (transactional outbox). On every wake, on app open and on reconnect, the app runs "sync since my last acked sequence", orders by sequence (not arrival), dedupes by message id and acks by sequence. The server prunes acked rows after a short retention, which keeps the server small (A7). Push payloads carry a short display line plus the sequence number, so a lost, collapsed or reordered push costs only latency, never a notice.
- Rejected: the push payload as the record. FCM keeps at most 100 stored messages and then drops them all; APNs stores one per app per device, best effort and reordered; neither guarantees order [1, 2, 21]. Exactly-once transport is also rejected: at-least-once plus an idempotent receiver is the standard [17, 18].
- Reason: [1, 2, 13, 14, 17, 18, 19, 21]; the ntfy `since=<id>` catch-up model [7]; RFC 8030's ack-until-expiry [12].

**D2. Driver app (Android only, A2): no Google push. The wake channel is our own WebSocket while on duty, and polling off duty.**
- On duty: the driver app already runs a foreground service for location (UR-7 no pause, UR-8 trails kept, UR-22 sensors, UR-25 find-my-driver). One WebSocket over TLS to our server rides in that same service. It carries location and sensor uploads up, and outbox notices and live traffic alerts down. It adds no second service and no second radio schedule: heartbeats ride on the location upload cadence, the radio is already awake for those uploads, and an extra WebSocket ping is sent only when no upload has gone out for a set interval [9, 10].
- Off duty: a WorkManager periodic sync (15-minute floor, deferred by Doze and standby [4, 8]), plus a sync on app open and at duty start.
- Rejected:
  - FCM for drivers: possible to skip, so A7 says skip it.
  - A 24-hour off-duty socket: it needs a permanent notification, the battery-optimisation exemption (Play allows that only where FCM cannot be used [6]) and OEM-kill handling [7]. That costs more than it saves for notices that can wait.
  - MQTT: QoS is per hop, not end to end, and it adds a broker; the outbox already gives end-to-end at-least-once [11].
  - SSE: one-way only, and uploads and live sessions need the other direction [7, 10].
  - SMS: costs per segment, needs a third-party gateway (A7), and is unencrypted with no ordering [16].
- Reason: [3, 4, 5, 8, 9, 10, 11, 16]; A7 ("skip … if possible").

**D3. Employer app on Android: FCM as a wake-only channel (the A7 trade-off, shown and decided). UnifiedPush where the employer has a distributor; polling always.**
- Trade-off:
  - Skipping Google push on the employer's phone, which has no on-duty service, leaves three options.
    - A permanent foreground service and socket: a visible permanent notification, the battery-optimisation exemption (Play's table rules it "not acceptable" for apps that can use FCM [6]), OEM kills on the brands that dominate Pakistan's market [7], and about one held connection per employer on our server.
    - A UnifiedPush distributor: the employer has to install and configure one [13].
    - Polling: Doze defers it to maintenance windows, which can be hours [4, 8].
  - Each of these breaks UR-23 (the owner's watchdog must tell them what matters, promptly) or adds friction that UR-21 forbids.
  - FCM costs no money, holds no connection on our server, wakes through Doze when the message leads to a visible notification [3], and carries only a display line and a sequence number (D1).
  - Its costs: a Firebase project and the FCM SDK in the employer app (a Google dependency), and Google sees metadata and the display line. UR-9 removes the privacy objection.
- Decision: skipping costs more than it saves for the employer's Android app, so FCM is used there and only there, as a wake channel behind one interface. High priority is used only for notices that show a notification at once (else FCM deprioritises [3]); normal priority and collapse keys are used for the rest. If the employer's phone has a UnifiedPush distributor, the app registers with it in preference to FCM (the UnifiedPush fallback ladder [13]). Polling stays as the backstop.
- Ledger (P11 open risk R-2): this **differs from the ledger's "Google push: do not port"** for the employer's Android app only. Drivers stay Google-free. The orchestrator relays this to P01.

**D4. Employer app on iPhone (A2): APNs, sent direct from our server.**
- Choice: our server sends to APNs over HTTP/2 with token auth (a .p8 key, JWT refreshed every 20-60 minutes). There is no Firebase or other relay in between. Alert pushes go out at priority 10 for immediate notices and at priority 5 for the rest, with `apns-collapse-id` for collapsible classes and `apns-expiration` from the class's expiry. On open the app syncs the outbox (D1).
- Rejected:
  - Background (silent) pushes as the main path: throttled to about 2-3 an hour and dropped after a force-quit [3, 15].
  - Local Push Connectivity: only on configured Wi-Fi, by Apple's entitlement [15].
  - BGAppRefresh polling alone: runs when the system chooses [15].
  - Routing APNs through FCM: adds Google to the iPhone path for nothing.
- Reason: iOS has no other path to a timely background notice [15]. APNs is Apple's service, not Google's; A7 names Google push. It is used because A2 requires the iPhone employer app and UR-23 requires timely alerts.

**D5. The owner's watchdog (UR-23): a rule-based router on our server ranks every notice into three classes, with coalescing and a rate cap.**
- Classes:
  - **Now**: pushed at once. Examples: a failed face check (UR-4), the car moving outside duty or without a check-in, a severe driving event (UR-22), a flag that needs the employer's confirmation to deduct pay (UR-10, A8), and an emergency the driver raises.
  - **Soon**: pushed, but collapsible and batched over a short window. Examples: a trip-end driving summary, the driver's payment confirmation (UR-18), and a traffic alert on the car's current trip (UR-24).
  - **Digest**: one daily owner summary. Examples: the day's trips, the driving score trend, minor events, and attendance.
- Ranking: severity × relevance to the owner's own car (UR-21). Repeats of the same kind for the same car within a window are coalesced into one notice ("3 harsh brakes on this trip"). A per-owner cap applies to "Now" pushes per hour; overflow is folded into one "N more" notice. Owner quiet hours apply to "Soon" and "Digest", never to "Now". Every flag still reaches the employer (UR-10); ranking changes how and when, never whether.
- R1 smartness: a fixed, owner-tunable rule table with three sensitivity levels per category. There is no machine learning. It runs as cheap per-owner state on the small server (A7, X2), and event detection stays on the driver's phone (P38 decides the method, UR-22).
- Rejected:
  - Push everything: floods the owner, against UR-23.
  - Evaluate on the owner's phone: the owner's phone is not awake, and ranking across several cars and drivers needs one place.
  - A learned ranker in R1: cost, and no data yet.
- Reason: UR-21, UR-23, A7, X2; expiry, coalescing and dead-letter handling come from [12, 20].

**D6. Payment handshake (UR-18, UR-19).**
- The employer's receipt upload, or the employer's cash entry, writes the payment record and a "Soon" outbox notice to the driver in one transaction (D1).
- The driver's one-tap "received" is an idempotent request keyed by the notice's message id [17]. It records the confirmation on both sides and writes a "Soon" notice to the employer.
- Duplicate taps or retried requests change nothing.
- Pay-deduction notices to the driver (A8) carry the flag id. The evidence is fetched by sync, never pushed.
- Off-duty delivery to the driver follows D2: the next sync or the next duty start.

**D7. Traffic alerts (UR-24).**
- Our server fetches the public sources; which sources is the maps/traffic ADR's choice.
- The server matches incidents to each active trip's corridor. Matches go to the driver on duty over the duty socket, and to the owner as "Soon" (current trip) or "Digest" (pattern).
- Each alert has a collapse topic per road segment, so a newer status replaces an undelivered one (RFC 8030 Topic, FCM collapse key, `apns-collapse-id` [1, 2, 12]). Each has a short expiry, so a stale alert is dropped, never delivered late [12, 20].

**D8. Find my driver (UR-25).**
- This is a foreground live session, not a notification. While the owner's find screen is open, the owner app holds a WebSocket to our server.
- The server relays the driver's location from the duty socket (D2) at a higher rate for the length of the session, then drops back.
- There is no background work on the owner's phone.

**D9. Transport details.**
- WebSocket over TLS on 443. Every message carries an application-level id, sequence number and ack, because WebSocket has none [10].
- Reconnect after a 1006 close or a network change with a random initial delay and exponential backoff [10, 9]. A network change kills sockets [9].
- The server marks a driver connection dead after about 2.5 missed heartbeat intervals [11].
- Payloads stay under 4 KB (the push-service guaranteed size [1, 2, 12]); anything larger is fetched by sync.
- The server is one Rust process that holds the duty sockets. At 10,000-30,000 users, concurrent on-duty drivers stay within one small server's connection range (ntfy's figure is about 63,000 per listen address [7]). This is an assumption until measured.

## Requirements in outline (NTF-)

- NTF-1 (R1) Every notice is an outbox row with id, per-recipient sequence, class, expiry, written in the event's transaction.
- NTF-2 (R1) Apps sync since last-acked sequence on wake, open, reconnect and duty start; order by sequence; dedupe by id.
- NTF-3 (R1) Push payload holds only a display line and the sequence number; loss of a push loses no notice.
- NTF-4 (R1) Driver app: no Google push; wake over the duty WebSocket inside the duty foreground service; off duty WorkManager periodic sync.
- NTF-5 (R1) Employer Android: FCM wake-only; UnifiedPush preferred when a distributor is present; polling backstop.
- NTF-6 (R1) Employer iPhone: APNs direct from our server with token auth; alert pushes; collapse id and expiry per class.
- NTF-7 (R1) One `WakeChannel` interface (duty socket, FCM, APNs, UnifiedPush, poll) so a channel can be added or removed without touching producers.
- NTF-8 (R1) Watchdog router: classes Now / Soon / Digest; severity × relevance ranking; coalescing per car and kind; per-owner hourly cap with an "N more" fold; quiet hours except Now; owner sensitivity in three levels per category.
- NTF-9 (R1) Every flag reaches the employer (UR-10); ranking never suppresses a flag.
- NTF-10 (R1) Payment handshake notices and the driver's idempotent one-tap confirmation (UR-18).
- NTF-11 (R1) Traffic alerts: corridor match, per-segment collapse topic, short expiry (UR-24).
- NTF-12 (R1) Find-my-driver live relay while the owner's screen is open (UR-25).
- NTF-13 (R1) Reconnect with jittered exponential backoff; reconnect on network change; dead-connection timeout.
- NTF-14 (R1) Server prunes acked outbox rows after a short retention; expired rows never delivered.
- NTF-15 (R1) Delivery telemetry per channel (sent, acked by sync, latency) so device evidence can tune D2/D3.
- NTF-16 (later) In-app calling or chat (UR-26) and professional-network notices (UR-27) use the same outbox and classes; room kept.
- NTF-17 (later) A payment gateway's events (UR-18 later) enter as outbox producers; room kept.

## Open risks

- R-a: **Device evidence.** OEM battery managers on the brands common in Pakistan (Xiaomi, Oppo, Vivo, Infinix, Tecno, Samsung) may kill the driver's duty service [7]. This is a claim about drivers' phones and needs device evidence (DOC §6 L157). It is shared with the location design.
- R-b: **Off-duty latency for drivers.** WorkManager under Doze and standby can defer a sync by hours [4, 8]. If field latency for payment or deduction notices proves unacceptable, see proposal P-1.
- R-c: **Carrier NAT idle timeouts in Pakistan** and LTE/5G radio tail costs are unknown (learning gap). The heartbeat interval stays a tunable until measured.
- R-d: **Play policy.** The duty socket lives in the location foreground service; its declared type and Play review are the client ADR's and location design's. The dataSync type is avoided because of its 6 h/24 h cap [5].
- R-e: **FCM deprioritisation** if the employer disables notifications or a high-priority message shows none [3]; an APNs notice is lost if the employer disables notifications [2]. The outbox sync on open covers the loss, not the latency.
- R-f: **Operating dependencies.** FCM needs a Firebase project; APNs needs an Apple developer account and a .p8 key on our server. These are third-party dependencies under A7, decided in D3 and D4. The orchestrator may wish to put them to the user.
- R-g: **Ledger difference** (P11 R-2): D3 uses Google push on the employer's Android app, against the ledger's "do not port". To be relayed to P01.
- R-h: **Learning gaps** (record, Gaps): Doze window intervals, LTE/5G tails, Kafka retry reordering (not needed: ordering is by outbox sequence), Apple BGTaskScheduler class pages, SMS latency and Pakistan SMS rules (SMS is not used).
- R-i: **Design papers not read** in this step (window). Requirement ids from the appendices A are traced by the successor. A conflict found there goes in its closing message, not into a changed decision.
- R-j: **One-server capacity** for concurrent duty sockets is an assumption [7] until measured.

## Proposals (X3)

- P-1: If device evidence shows off-duty driver notices arrive too late, allow an optional FCM wake for drivers too, through the same `WakeChannel` (NTF-7). This changes the application of A7 for drivers, so it is the user's decision.
- P-2: A weekly owner report ("your car this week": trips, driving trend, fuel, payments) as a Digest variant. It is cheap, owner-first (UR-21) and found in few apps.
- P-3: "Driver is X min from you" proximity notices after a drop-off, built on the D8 relay (UR-25). Owner convenience at no extra infrastructure cost.

## Journal (decisions / ruled out / corrections)

- Window: well past the 205 K line by the measured shortfall of learners' own estimates (product-timeline §6.5.8), so the decision-record form was used instead of §6.5.4's standard ADR form. The read gate forced one full re-read of ORCHESTRATION.md (357 lines) before step 2.
- Ruled out: MQTT broker, SSE, SMS, Local Push Connectivity, background-push-only iOS, FCM for drivers, a 24-hour driver socket, an ML ranker in R1.
- Review steps named in the brief are dropped (UR-12, §1 decision 10).

## Alignment with P29, P30, P32 (orchestrator's message, decided under UR-11; their state files not read, window)

- P29 proposes data-only push for the employer app only, with the driver app staying Google-free. **This agrees with D2 and D3.** Precision for the write-up:
  - On **Android** the employer push is an FCM *data* message carrying the display line and sequence number. The app syncs and posts its own local notification. High priority is used only when that notification is shown at once [3].
  - On **iPhone** a data-only (background, content-available) push is throttled to about 2-3 an hour and dropped after a force-quit [3, 15], so it cannot carry "Now" watchdog alerts. **D4 stands: iPhone uses APNs alert pushes** (priority 10 for Now, 5 for Soon), and the app syncs the outbox on open. If P29's text says data-only on iOS too, this decision overrides it for iOS, and the successor notes the difference in its closing message.
- P30 left "whether push is used" to ADR-005. Answer: D1-D4. The outbox is transient delivery state on the server, not a second copy of the records, which live on the phones per P30. Pruned after ack (NTF-14).
- P32's find-my-driver WebSocket latest-value channel **is D8**: latest value wins, with no queue and no outbox row for positions.
- P32's server-side watchdog "on each fact plus a sweep, ranked, deduplicated and rate-limited per owner" **is D5's router**. I adopt the sweep explicitly. A periodic sweep raises the absence-type notices that no incoming fact triggers, such as "no check-in by duty start", "driver's phone silent during duty" and "payment not confirmed after N days". It is added as NTF-8a. P32 owns the router's runtime; ADR-005 owns the classes, ranking, coalescing, caps and channels.

## Next step

A successor writes `docs\architecture\adr\ADR-005-notifications.md` from this file in the form of P33-step2.md §4. It traces NTF- ids to the design papers' appendix A ids and changes no decision.

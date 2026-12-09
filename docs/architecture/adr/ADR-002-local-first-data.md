# ADR-002: Local-first data (device store, records, sync, telemetry, images, retention, backup)

## Status

Proposed by P30 (session `analyse: P30 learn-local-first-data`, decisions D1-D9 in `archive\.harness\P30-STATE.md`). Written up by a successor build session that changed no decision. Two rulings of the orchestrator on P30's proposals are recorded under "Proposals". Marks used below: verified-web (read by P30 on the public web), inferred (reasoned by P30, not run), verified-in-doc (read in this repository by the writer of this ADR). Numbers in square brackets are resource numbers of `docs\learning\P30-learning-record.md` (table rows 1-18, L17-L33). Nothing here was run or measured (ORCHESTRATION §1 decision 1).

The state file has no "Requirements in outline" lines (it holds decisions, risks and proposals only), so the requirement tracing in "Requirements served" is done by decision, not by state-file line.

## Context

The problem (`archive\docs\plan\briefs\P30-step2.md:28`): decide where and how data lives. Records on the phones in compact form, fetched when needed, the smallest possible server role; sync between the employer's and the driver's phones; location trails 90 days and records 2 years (long-term goal 2-3 years); 10,000 to 30,000 users.

Inputs that bind this decision:

- A3: the driver's own phone only (`docs\plan\product-timeline.md:79`). A5: the app holds and pays money (`:81`). A7: data lives on the phones, no big servers, no third-party cloud APIs (`:83`). A10: trails 90 days, records 2 years, long-term 2-3 years on the server, data-engineering methods so records take little space locally (`:86`). A2: driver app Android, employer app Android and iPhone (`:78`). A11: the core is Rust (`:87`). X1-X3 (`:91-93`): machinery only; efficiency first; improvements go in as proposals.
- UR-4: face-check photos deleted 30 days after the flag closes. UR-8: location kept long term on our own cheap-storage server. This **overrides A10's "locally on the phones" for location only**. UR-9: no privacy limits, so nothing is withheld from the employer by design. UR-10: every flag goes to the employer and pay is cut only on the employer's confirmation. UR-18: no payment gateway in R1; the employer sends the receipt into the app, the app records it and notifies the driver, the driver confirms (handshake); cash is entered by the employer and acknowledged by the driver. UR-19: advances and loans ledger, loans in employer-set instalments, final pay calculated automatically. UR-20: onboarding asks photos, NIC, licence, selfie. UR-22: driving performance from phone sensors. UR-23: owner notifications as a watchdog. (Source of UR-1 to UR-27: `.harness\ORCHESTRATOR-STATE.md:17-38`, read as data; UR-18 to UR-27 words are in `archive\docs\product\work\P37\amendment.md`.)
- Downstream: ADR-005 (push; P33), P38 (sensor method), P36 (module architecture), P26 (payment design) are assumed, not written (see Dependencies).

## Options considered

Each option is scored against X2 (efficient, fast, smooth, low operating cost). Evidence is P30's learning record by number.

**Axis 1: the device store**

| Option | Evidence | X2 cost | Result |
|---|---|---|---|
| 1a. SQLite through the Rust core, two files (`records.db`, `telemetry.db`) | WAL mechanics, synchronous FULL vs NORMAL, checkpoint starvation, WAL-reset bug fixed in 3.51.3 [1]; query planner and secondary indexes [2]; page and overflow rules [3]; pragmas, incremental vacuum, quick_check, user_version, application_id [4]; VACUUM INTO and backup API [5]; atomic multi-file commit [6]. verified-web | Smallest files of the stores compared; an index and a query planner exist; one extra file costs one more WAL | **Chosen (D1)** |
| 1b. redb (pure-Rust key-value store) | Compacted file 0.65 vs SQLite 0.56 GiB; uncompacted 4.00 vs 1.10 GiB [7]; no query planner or secondary indexes [2]; no VACUUM INTO or backup API [5]. web + inferred | Larger files, hand-built indexes | Ruled out |
| 1c. Plain files | No atomic multi-record commit [6]. inferred | Cheap per write, but a crash can leave half a fact | Ruled out |

**Axis 2: the record model and conflict handling**

| Option | Evidence | X2 cost | Result |
|---|---|---|---|
| 2a. Append-only events, state as a projection updated in the same transaction; money single-writer per field | Event sourcing: log as record, replay, compensating events, snapshots [11]; intent-carrying events, upcasting, idempotent consumers [12]; CRDT merge is set union and commutes, LWW plus multi-value for the rest [13]; version vectors [10]. inferred for the combination | Append is cheap; projections cost a second write in one transaction; replay is bounded by snapshots (D7) | **Chosen (D2, D3)** |
| 2b. Mutable rows with last-write-wins | LWW silently drops a concurrent write [8][13] | Cheapest, but money could lose a write | Rejected |

**Axis 3: where authority lives and how phones exchange data**

| Option | Evidence | X2 cost | Result |
|---|---|---|---|
| 3a. Relay plus durable archive, one append-only log per household, idempotent upload by (device_id, seq), pull from a cursor | Offsets that never change [18]; PowerSync buckets with an append-only op history [9]; lazy writes, hybrid pull and push, WorkManager backoff [8]; version vectors for missing events [10] | No per-user compute beyond relay and archive; cost is dominated by object storage (D9). inferred | **Chosen (D4)** |
| 3b. Server as source of truth with an upload queue that blocks newer data | One rejected mutation stalls sync [9] | Needs server-side decision logic per user | Rejected |
| 3c. Peer-to-peer only | Needs both phones online together [8]. inferred | Zero server cost, but data cannot sync when phones are not together and there is no archive for A10's long-term goal or UR-8 | Ruled out |

**Axis 4: telemetry and images**

| Option | Evidence | X2 cost | Result |
|---|---|---|---|
| 4a. Sealed compact chunks (about 5 min or 300 samples as one BLOB row; delta-of-delta time, E6 integer lat/lon with delta and ZigZag varint, small-int deltas, RLE flags, a whole-chunk checksum) | Per-row overhead and batching [16]; delta, ZigZag, varint [14]; RLE and delta encodings [15]; BLOBs kept off overflow chains [3] | About 36 KB per driver per day (D5, inferred, not measured) | **Chosen (D5)** |
| 4b. One SQLite row per sample | Per-row overhead [16]. inferred from D5's stated reason | Larger file, more index and page cost | Not chosen |
| 4c. Images as SQLite BLOB rows | Large BLOBs spill into overflow pages [3]. inferred | Slower reads, larger vacuum | Not chosen; images are content-addressed files (D6) |

## Decision

All of D1-D9 are P30's. Nothing here is new.

**D1. Device store: SQLite through the Rust core, two database files**, both set at creation to WAL mode, page_size 4096, auto_vacuum=INCREMENTAL, with application_id and user_version carrying the schema version [1][3][4].
- `records.db`: events, projections, money. synchronous=FULL (ACID in WAL mode) [4].
- `telemetry.db`: location and sensor chunks. synchronous=NORMAL: it may lose the last commits on power loss but stays consistent [1][4].
- A checkpoint runs at idle with no long read open, to avoid WAL starvation [1].
- SQLite must be 3.51.3 or later because of the WAL-reset bug [1]. verified-web.
- Ruled out: redb [7][2][5] (web + inferred); plain files [6] (inferred).

**D2. Records are an append-only event log; state is a projection.**
- Every fact is an immutable, intent-carrying event: id = (device_id, per-device seq), plus a Lamport counter, the wall time and a schema version [11][12].
- Corrections are compensating events, never edits [12]. Schema changes use version tags and upcasters on read [12].
- Projection tables (pay, ledger, flags, attendance) are updated in the same SQLite transaction as the event append, so they cannot drift [6][12]. inferred.

**D3. Money is two-sided and single-writer per field (UR-18, UR-19), so offline edits on both phones always agree.**
- Each event type has exactly one authoring role. Employer: PaymentRecorded (with receipt blob hash), CashPaid, DeductionConfirmed (UR-10), AdvanceGiven, LoanGranted, InstalmentPlanSet / Amended. Driver: PaymentAcknowledged, CashAcknowledged.
- No shared mutable field exists, so no write-write conflict exists by construction. Merging is set union, which commutes [13]. inferred, from the CRDT property in [13].
- Final pay is a deterministic pure function of the merged event set, computed identically on both phones and on the server: salary - confirmed deductions - instalments due - advances (UR-19). Events are ordered by (pay period, Lamport, device_id).
- **[Orchestrator's ruling, 2026-12-05, on the user's delegation; not in P30's state file; Conflict 8]** The final-pay calculation applies the employer's deduction floor (UR-2), and any amount the floor holds back carries forward to the next period (PAY-010). No-overdraft is enforced in the same calculation; a breach becomes a flag to the employer (UR-10) (Conflict 1).
- Handshake state (recorded then acknowledged) is derived, never stored as a flag.
- Concurrent amendments of one loan plan from two employer devices: the highest (Lamport, device_id) wins, and the losing value stays visible in history (Automerge-style LWW plus multi-value) [13].
- Rejected: LWW on mutable rows [8][13]; server-authoritative reconciliation with a blocking upload queue [9].

**D4. The server is a relay plus a durable archive; it does not decide content.**
- One append-only log per household, offsets never change [18] (like PowerSync buckets [9]).
- Uploads are idempotent by (device_id, seq) [9][12]. Each event is signed by its device key; the server checks authorship and role only.
- Pull from a cursor. Missing events are computed with a household version vector, device to max seq [10].
- Sync runs on app open, after each local write (lazy write [8]), and as periodic background work with exponential backoff [8].
- Push wake-up is ADR-005's decision (P33); assumed optional.
- Ruled out: peer-to-peer only [8] (inferred); server as source of truth (contradicts A7).

**D5. Location and sensor telemetry go in compact sealed chunks (A10, UR-8, UR-22).**
- One BLOB row per chunk of about 5 min or 300 samples, to cut per-row overhead [16] and keep chunks off overflow chains [3].
- Inside a chunk: time by delta-of-delta [16]; lat/lon as E6 integers, delta plus ZigZag varint (polyline-like) [14][16]; speed, accuracy and heading as small-int deltas; flags by RLE [15][16]; a checksum on the whole chunk.
- Raw high-rate IMU data stays only in a short on-phone ring buffer. Derived events (harsh braking, cornering, speeding) are stored as D2 events. The detection method is P38's (UR-22).
- Sealed chunks upload to cheap object storage on our server (UR-8). The phone deletes them after the server acknowledges them and a local window has passed (assumed 14 days), then runs incremental_vacuum [4].
- Estimate: 1 sample per 5 s for 10 h is about 7,200 samples per day, at about 5 bytes each about 36 KB per driver per day. For 15 k drivers that is about 0.55 GB a day. inferred, not measured.

**D6. Images are files, not SQLite rows (UR-20, UR-4, UR-18).**
- NIC, licence, selfie, receipts and face-check photos are content-addressed files (hash name). The event holds the hash.
- They upload to object storage.
- Face-check photos are deleted 30 days after their flag closes, by a retention event (UR-4).
- Large BLOBs would spill into overflow pages [3]. inferred.

**D7. Retention.**
- Records: 2 years on the phones and on the server; long-term goal 2-3 years on the server (A10).
- Location: 90 days on the phone side of A10; long-term on the server (UR-8).
- The money event log is never compacted (audit).
- Projections are snapshotted periodically, keyed by version vector, so a new device loads snapshot plus tail [13][17].

**D8. Backup and recovery.**
- The server archive is the backup. A new or reset phone restores from snapshot plus the contiguous event tail [17].
- The DB directory is excluded from Android Auto Backup (25 MB cap; a live WAL copy is unsafe) [5][17].
- quick_check runs on open after an unclean exit; integrity_check runs weekly [4].

**D9. Scale (A7, X2).** At 10-30 k users the server cost is dominated by D5 chunks in object storage plus small event logs. There is no per-user compute beyond relay and archive. inferred.

## Consequences

- One Rust core owns both database files, the projection rules and the pure pay function; the server runs the same pay function, so a phone and the server cannot disagree (D3).
- Because money has no shared mutable field, the merge needs no conflict resolution beyond the loan-plan rule; the cost is that every money event type must be assigned one authoring role up front (D3), and any later feature that wants a field written by both roles needs a new decision.
- The server is no longer a "no server" design: it holds a durable per-household log, a blob store and, for location, long-term telemetry. This follows UR-8 and A10's long-term goal; it departs from A7's "data lives on the phones" only for location (UR-8) and for the archive/backup role (D8).
- Arithmetic from D5's own estimate (inferred, not a decision): 0.55 GB a day is about 200 GB a year for 15 k drivers, so about 400-600 GB over the 2-3 years of A10's long-term goal. D7 sets no length for location on the server ("long-term"), so the size is open (see Open risks).
- On the phone, 90 days of D5 chunks is about 3 MB per driver (36 KB x 90, inferred), small against the 25 MB Auto Backup cap, but the directory is excluded from backup regardless (D8).
- Backup depends on the server archive: a driver whose phone never synced loses what was never uploaded (see P-b, now R1, and Open risks).
- iOS (employer app) is not covered by the backup decision (D8 names Android only).

## Requirements served

Traced by the writer of this ADR to the appendix A ids of the design papers (rows read in `docs\product\design\`: LOCATION-PRESENCE.md:186-235 all MOV rows; PAY-LEDGER.md:155-190 all PAY rows; WORKFLOW.md:106-148 all WF rows; REWARDS.md:165-192 all RWD rows; PRIVACY.md:250-286 all PRV rows; FUEL-MILEAGE.md:281-308 FUEL-001-024, and FUEL-028-037 by search; FACE-CHECKS.md:222-245 all FACE rows; INTEGRITY.md:181-213 all INT rows by search). "Serves" means the decision supplies the storage, sync or retention the row needs. Where a row differs from a decision, it is under "Conflicts found", not here. The decisions come from P30 and are unchanged. A row that depends on P30 by name in its own "Depends on" column is marked (P30).

| Decision | Requirement ids served |
|---|---|
| D1 device store | WF-24 (wizard resumes after process death), WF-25 (photo bytes in the local store), WF-30 (close a day offline; P30), FUEL-029 (offline fuel entry pending until sync), MOV-014 (one trip-state authority, offline), MOV-037 (captured_at and received_at), FACE-11 (local check record, 2 years) |
| D2 event log | WF-01 (P30), WF-02, WF-04, WF-22, WF-39, MOV-030, MOV-043, INT-06, INT-29, PAY-003, PAY-005, PAY-006, PAY-013, PRV-005, PRV-029, FUEL-016, FUEL-012 |
| D3 money events | PAY-009 to PAY-015, PAY-020, PAY-021, WF-33, WF-35, MOV-045, FUEL-013, FUEL-014, PRV-011, RWD-06, RWD-08, RWD-20, RWD-21 (one model for deductions, advances, instalments, rewards and the handshake of UR-18; PAY-001 to PAY-004 are served by the pay projection, see Conflicts found 1 and 2) |
| D4 relay and archive | PAY-006, PAY-020, WF-21 (P30), RWD-09, MOV-035, INT-01, INT-05, INT-07, INT-13, FUEL-016, PRV-023 (the relay's hosting place is open, see Open risks) |
| D5 telemetry chunks | MOV-006, MOV-007, MOV-012, MOV-013, MOV-036, MOV-037, MOV-043, FUEL-005, FUEL-017 (raw traces), FUEL-023, FUEL-024, INT-08, INT-10, INT-11, PRV-007 |
| D6 images | WF-25, WF-26, WF-32, FUEL-001, FUEL-012, FUEL-028, FUEL-034 (later), FACE-12, FACE-20, PRV-020 |
| D7 retention | PRV-015, FACE-11, FUEL-017, RWD-18, PAY-021, MOV-036, INT-17, WF-32 |
| D8 backup | INT-16 (new chain after reset), FACE-07 (the face template never reaches a backup or the server), PAY-021 (closed periods fetched on demand), PRV-017, PRV-018 (exports read from the local store) |
| D9 scale | A7, X2 (no per-user server compute) |

Requirements the decisions do not reach and that are outside this ADR: face matching (FACE-04 to FACE-06), sensor detection (P38), push (ADR-005). `later` rows served by room left, not built: PAY-025, PRV-027 (see Conflicts found 3), RWD-17.

## Dependencies on other ADRs

All are assumptions; none is written when this ADR is.

- ADR-005 (push, P33): D4 assumes push wake-up is optional. Assumes a push-less relay works; if not: sync waits for app open or periodic background work, and the driver sees a deduction (UR-10, A8) later (PAY-LEDGER.md:219 says "delivered at the driver's next sync").
- P38 (driving telematics, UR-22): D5 assumes P38 supplies the detection method and the events it stores. Assumes derived events are small; if not: D5's chunk budget and ring buffer size change.
- P36 (module architecture): assumes one Rust core owns both database files and the projection and pay rules, shared with the server.
- P26 (payment design, PAY-LEDGER): D3 assumes the money events of UR-18/UR-19 replace or contain P26's posting-device model. See Conflicts found 1.
- P31 (map data and speed limits) and P22 (integrity: device keys, signed records, time anchors): D4's signature check assumes device keys exist as INT-01 and INT-05 describe.

## Open risks

Named learning gaps (archive\.harness\P30-STATE.md:90-93):
- Textbook replication, partitioning and consistency, and course-level CRDT theory (record Gaps).
- Rust bindings for SQLite (rusqlite / libsql) not studied.
- iOS backup not studied: the employer app is on iPhone (A2).

Device claims, for the build and field test, not conclusions (DOC §6 L157; archive\.harness\P30-STATE.md:94): Android background-sync limits; flash storage that lies about fsync [5]; phone clock skew (Lamport counters order events; wall time is shown only); the size of telemetry per day (D5 is an estimate); the cost of SQLite and vacuum on low-end phones.

Other (from P30 and from the tracing):
- Two devices for one role (a household with two employer phones): D3's highest-(Lamport, device_id) wins plus visible history is assumed sufficient.
- A new or reset phone has a new device_id. D2's id is (device_id, seq), so restoring from the archive (D8) and INT-16's "new chain linked to the old chain" (INTEGRITY.md:196) both need a rule for the restored phone's id. Assumes a restored phone takes a new device_id and starts a new chain; if not: the event id scheme changes.
- Encryption: PRV-001 (PRIVACY.md:256) asks each household for its own encryption keys. No decision here says whether the relay and object storage hold plaintext or sealed data. UR-9 removes privacy limits, not security. Assumes the P28 and P36 work decides at-rest and in-transit protection; if not: D4 and D5 need a key-management addition.
- Hosting: PRV-023 (PRIVACY.md:278) wants any relay or server in Pakistan; D4 and D5 name no hosting place. Assumes the hosting place is decided outside this ADR; if not: D9's cost estimate changes.
- Location on the server has no retention length ("long-term", D7, UR-8); object storage grows about 200 GB a year at D5's estimate for 15 k drivers (inferred).
- A driver's phone that never syncs holds the only copy of what it has not uploaded; the 14-day local window in D5 is an assumption (D5), not a measured value. Per the orchestrator's ruling on Conflict 9, the window applies only to raw telemetry chunks waiting for upload; if D5 means something else, this is an open risk for P09.
- Legal: the long-term server archive of location and the 2-3 year records goal carry privacy-law risk (PRIVACY.md:282, PRV-027 depends on the user confirming the goal; UR-8 and A10 confirm it). Certainty of the legal point: not assessed here (P28's domain).
- All listed dependencies (ADR-005, P38, P36, P26) are assumptions.

## Conflicts found

Each conflict is listed with the orchestrator's ruling under it. Only ruling 8 changed the body (D3); the rest leave D1-D9 as P30 wrote them.

1. **Pay ledger posting device vs single-writer money events (D3).** `docs\product\design\PAY-LEDGER.md:167` (PAY-007): "One designated posting device per household enforces no-overdraft, resolve-once and the period close; other devices only propose." And `:182` (PAY-022): "No wallet goes below zero counting pending items, and a payout never exceeds the available balance." D3 (`archive\.harness\P30-STATE.md:36-42`): "There is no shared mutable field, so no write-write conflict exists by construction" and the employer's events are authored by the employer role, with no single posting device, and the final pay is a pure function of the merged event set. Two offline employer phones cannot enforce a no-overdraft rule at write time; under D3 it can only be checked at merge or at pay run. Also `PAY-LEDGER.md:161` (PAY-001): "Each household has a double-entry pay book whose accounts are typed ... and whose transactions are atomic and sum to zero" is compatible only if the ledger is one of D2's projections.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): D3 stands: only the employer writes money events. The ledger is a projection over events, so PAY-001 fits. No-overdraft and the deduction floor are enforced in the final-pay calculation; a breach becomes a flag to the employer (UR-10).
2. **Transaction ids and the hash chain (D2, D4).** `PAY-LEDGER.md:165` (PAY-005): "Transactions carry client-made 128-bit time-based ids". `:186` (PAY-026): "... a gapless per-household sequence and a version tag", the hash chained per household. D2 (`archive\.harness\P30-STATE.md:31`): "id = (device_id, per-device seq), plus a Lamport counter". A gapless per-household sequence needs one writer or an assigned order; D2 gives per-device sequences with a Lamport order. (INT-06, `INTEGRITY.md:186`, chains per device record, which fits D2.)

   Ruling (orchestrator, 2026-12-05, on the user's delegation): D2 stands. Event ids are 128-bit. PAY-026's gapless per-household order is the server's household log order on acceptance (D4, and P35's signed log).
3. **Server archive marked "later".** `PAY-LEDGER.md:185` (PAY-025): "A server copy of pay records is kept for 2-3 years (A10 long-term goal)." Release: later. `PRIVACY.md:282` (PRV-027): "A server-side archive of 2-3 years exists, if the user confirms the long-term goal." Release: later. D4, D7 and D8 (`archive\.harness\P30-STATE.md:47-49, 76, 82`) make the server archive part of the design now and the backup for a restored phone. The user's A10 and UR-8 support the archive.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-7, UR-8 and UR-9 are later than those design-paper lines and supersede them.
4. **90-day deletion vs long-term location on the server.** `PRIVACY.md:270` (PRV-015): "Deletion is automatic and tested: trails at 90 days, records at 2 years ...". `LOCATION-PRESENCE.md:225` (MOV-036): "The location trail is stored compactly on the driver's phone for 90 days and fetched by the employer on demand." D5 and D7 (`archive\.harness\P30-STATE.md:66, 77`) keep sealed location chunks on the server long term (UR-8). UR-8 outranks the design papers (`ORCHESTRATOR-STATE.md:18`), so D5 and D7 follow UR-8.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-7, UR-8 and UR-9 are later than those design-paper lines and supersede them.
5. **Fuel photos kept on the employer's phone vs uploaded to object storage.** `FUEL-MILEAGE.md:301` (FUEL-017): "photos are downscaled, kept on the employer phone and dropped from the driver phone after sync." D6 (`archive\.harness\P30-STATE.md:70-71`): "They upload to object storage."

   Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-7, UR-8 and UR-9 are later than those design-paper lines and supersede them.
6. **Trail compaction.** `PRIVACY.md:271` (PRV-016): "At shift close the trail is compacted, and full resolution is kept only around open flags." D5 (`archive\.harness\P30-STATE.md:58-64`) keeps all samples of a sealed chunk, compressed losslessly (delta and varint) and does not reduce resolution.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): the ADR stands. UR-7, UR-8 and UR-9 are later than those design-paper lines and supersede them.
7. **Relay signs time anchors (D4 role).** `INTEGRITY.md:189` (INT-09): "The relay signs time anchors over the chain-head hash as nonce with server time and radius ...". `INTEGRITY.md:187` (INT-07): "a witness accepts it only with a valid consistency proof". D4 (`archive\.harness\P30-STATE.md:47`): "The server is a relay plus a durable archive; it does not decide content." The anchor and witness roles are an extension of D4 (the server does not decide records, it signs time and checks proofs); not a contradiction of a rule, but D4 does not list them.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): accepted as an extension. The relay signs time anchors, consistent with P35's server-signed log.
8. **Final-pay formula omits the deduction floor.** D3 (`archive\.harness\P30-STATE.md:40`): "salary - confirmed deductions - instalments due - advances (UR-19)". `PAY-LEDGER.md:170` (PAY-010): "applies a configurable deduction floor to advance recovery and A8 deductions, carries the excess forward". UR-2 (`ORCHESTRATOR-STATE.md:18`): "the employer sets any deduction floor". The formula as stated has no floor or carry-forward step.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): fix. D3's final pay applies the employer's deduction floor (UR-2), and any amount the floor holds back carries forward to the next period (PAY-010). D3 is edited accordingly (marked in D3).
9. **Local window for telemetry: 14 days vs 90 days (inside the state file).** D5 (`archive\.harness\P30-STATE.md:66`): the phone deletes sealed chunks "after the server acknowledges them and a local window has passed (assumed 14 days)". D7 (`archive\.harness\P30-STATE.md:77`): "Location: 90 days on the phone side of A10". `FUEL-MILEAGE.md:301` and `PRIVACY.md:270` also say 90 days on the phone side.

   Ruling (orchestrator, 2026-12-05, on the user's delegation): records and photos stay 90 days on the phone (D7, FUEL-017, PRV-015). D5's 14-day window applies only to raw telemetry chunks waiting for upload, which are deleted once the server confirms receipt. If D5 means something else, it is an open risk for P09 (listed under Open risks).

## Proposals

**P-a** (P30): the pay handshake by QR code between the two phones when both are together and offline; the driver's acknowledgement is captured locally and synced later. **Ruling of the orchestrator: confirming a payment by QR code between two offline phones is a later-release item with room kept, not R1.** Room kept in the design: PaymentAcknowledged is a driver-authored event (D3), so an offline local acknowledgement already fits D2 and D3 without a change; only the QR exchange screen and signing format are deferred.

**P-b** (P30): show the owner "data last synced" per driver, so missing uploads are visible early. **Ruling of the orchestrator: ACCEPTED for R1; the owner sees when each driver's phone last synced (part of UR-23).** What this asks of this ADR: the server must expose, per driver device, the time of the last accepted upload, and the employer app must be able to read it. D4's cursor and household version vector (`archive\.harness\P30-STATE.md:50`) already track per-device progress; the last-accepted-upload time is a derived value, which is inferred, not specified by P30. The screen is not designed (X1).

## Journal (decisions / ruled out / corrections)

- D1-D9 taken verbatim from `archive\.harness\P30-STATE.md` (P30, tight form; window hook 233-239 K). None changed.
- Ruled out by P30: redb, plain files, LWW rows, server-authoritative queue, P2P-only (reasons above).
- UR-8 applied over A10 for location (P30).
- Orchestrator rulings recorded here: P-a later-release with room kept; P-b accepted for R1; rulings on Conflicts 1-9 applied (D3 edited for Conflict 8 only).
- Writer's corrections: the state file has no requirement lines, so tracing is by decision. The learning-record resource numbers [1]-[18] were checked against its table (L17-L33). Nine conflicts listed; no decision changed.
- Not read by the writer: the P12 design review, the domain maps, the EMS sources; the read helper of step 2 §7 was not started (no helper by the brief).

DONE 2026-12-05 20:15 +0500

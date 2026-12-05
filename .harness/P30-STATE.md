# P30-STATE: decision record for ADR-002 local-first data (tight form, product-timeline §6.5.8)

Session: analyse: P30 learn-local-first-data, kind analyse, Opus, high.

Why this form: the window-ceiling hook reported 239 K against a 272 K hard line, so the standard ADR pass does not fit.

What a successor Opus session does: it writes `docs\architecture\adr\ADR-002-local-first-data.md` from this file, `docs\learning\P30-learning-record.md` (the [n] marks below are its resource numbers) and the sources. **It changes no decision.**

Read for step 2: P30-step2.md L1-70, and product-timeline §3.0 (L67-93).

Not done here:
- The read helper of step2 §7 was not started, so the design papers' appendix-A ids are **not traced**. The successor traces them. Where an appendix row contradicts a decision below, it records the conflict as an open risk; it does not change the decision.
- No review (UR-12).

Binding inputs used: A3, A5, A7, A10, A11, X1-X3, UR-3, UR-8, UR-9, UR-18 to UR-20, UR-22.

UR-8 (location kept long term on our own cheap-storage server) **overrides A10's "locally on the phones" for location only**. UR-9 removes privacy limits, so no data is withheld from the employer by design.

## Decisions

**D1. Device store: SQLite through the Rust core, two database files.** Both are set at creation: WAL mode, page_size 4096, auto_vacuum=INCREMENTAL, application_id and user_version for the schema version [1][3][4].
- `records.db`: events, projections, money. synchronous=FULL, which is ACID in WAL mode [4].
- `telemetry.db`: location and sensor chunks. synchronous=NORMAL, so it may lose the last commits on power loss but stays consistent [1][4].
- A checkpoint runs at idle with no long read open, to avoid WAL starvation [1].
- SQLite must be 3.51.3 or later because of the WAL-reset bug [1]. verified-web.
- Ruled out:
  - **redb**: its compacted files are larger than SQLite's (0.65 vs 0.56 GiB), and uncompacted 4.00 vs 1.10 GiB [7]. It has no query planner or secondary indexes [2], and no VACUUM INTO / backup API [5]. web + inferred.
  - **Plain files**: no atomic multi-record commit [6]. inferred.

**D2. Records are an append-only event log, and state is a projection.**
- Every fact is an immutable, intent-carrying event: id = (device_id, per-device seq), plus a Lamport counter, the wall time and a schema version [11][12].
- Corrections are compensating events, never edits [12]. Schema change uses version tags and upcasters on read [12].
- Projection tables (pay, ledger, flags, attendance) are updated in the **same SQLite transaction** as the event append, so they cannot drift [6][12]. inferred.

**D3. Money is two-sided and single-writer per field (UR-18, UR-19), so offline edits on both phones always agree.**
- Each event type has exactly one authoring role:
  - Employer: PaymentRecorded (with receipt blob hash), CashPaid, DeductionConfirmed (UR-10), AdvanceGiven, LoanGranted, InstalmentPlanSet / Amended.
  - Driver: PaymentAcknowledged, CashAcknowledged.
- There is no shared mutable field, so no write-write conflict exists by construction. Merging is set union, which commutes [13]. inferred, from the CRDT property in [13].
- Final pay is a deterministic pure function of the merged event set, computed identically on both phones and on the server: salary − confirmed deductions − instalments due − advances (UR-19). Events are ordered by (pay period, Lamport, device_id).
- Handshake state is derived (recorded → acknowledged); it is never stored as a flag.
- Concurrent amendments of one loan plan from two employer devices: the highest (Lamport, device_id) wins, and the losing value stays visible in history (Automerge-style LWW plus multi-value) [13].
- **Rejected**:
  - LWW on mutable rows, because it silently drops a concurrent write [8][13].
  - Server-authoritative reconciliation with an upload queue that blocks newer data, because one rejected mutation stalls sync [9].

**D4. The server is a relay plus a durable archive; it does not decide content.**
- It keeps one append-only log per household, with offsets that never change [18] (like PowerSync buckets [9]).
- Uploads are idempotent by (device_id, seq) [9][12]. Each event is signed by its device key; the server checks authorship and role only.
- Pull from a cursor. Missing events are computed with a household version vector, device → max seq [10].
- Sync runs on app open, after each local write (lazy write [8]), and as periodic background work with exponential backoff [8].
- Push wake-up is ADR-005's decision (P33); assumed optional.
- Ruled out:
  - **Peer-to-peer only**: it needs both phones online together [8]. inferred.
  - **Server as source of truth**: it contradicts A7 "data lives on the phones" (A7).

**D5. Location and sensor telemetry go in compact sealed chunks (A10, UR-8, UR-22).**
- One BLOB row per chunk of about 5 min or 300 samples, to cut per-row overhead [16] and keep chunks off overflow chains [3].
- Encoding inside a chunk:
  - time: delta-of-delta [16]
  - lat/lon: E6 integers, delta + ZigZag varint (polyline-like) [14][16]
  - speed, accuracy and heading: small-int deltas
  - flags: RLE [15][16]
  - a checksum on the whole chunk
- Raw high-rate IMU data stays only in a short on-phone ring buffer. Derived events (harsh braking, cornering, speeding) are stored as D2 events. The detection method is P38's (UR-22).
- Sealed chunks upload to cheap object storage on our server (UR-8). The phone deletes them after the server acknowledges them and a local window has passed (assumed 14 days), then runs incremental_vacuum [4].
- Estimate: 1 sample per 5 s for 10 h is about 7,200 samples per day, at about 5 bytes each about 36 KB per driver per day. For 15 k drivers that is about 0.55 GB a day. inferred, not measured.

**D6. Images are files, not SQLite rows (UR-20, UR-3, UR-18).**
- NIC, licence, selfie, receipts and face-check photos are content-addressed files (hash name). The event holds the hash.
- They upload to object storage.
- Face-check photos are deleted 30 days after their flag closes, by a retention event (UR-3).
- Large BLOBs would spill into overflow pages [3]. inferred.

**D7. Retention.**
- Records: 2 years on the phones and on the server; long-term goal 2-3 years on the server (A10).
- Location: 90 days on the phone side of A10; long-term on the server (UR-8).
- The money event log is never compacted (audit).
- Projections are snapshotted periodically, keyed by version vector, so a new device loads snapshot + tail [13][17].

**D8. Backup and recovery.**
- The server archive is the backup. A new or reset phone restores from snapshot + the contiguous event tail [17].
- The DB directory is excluded from Android Auto Backup: 25 MB cap, and a live WAL copy is unsafe [5][17].
- quick_check runs on open after an unclean exit; integrity_check runs weekly [4].

**D9. Scale (A7, X2).** At 10-30 k users the server cost is dominated by D5 chunks in object storage plus small event logs. There is no per-user compute beyond relay and archive. inferred.

## Open risks

- **Learning gaps (by name):**
  - Textbook replication, partitioning and consistency, and course-level CRDT theory (record Gaps).
  - Rust bindings for SQLite (rusqlite / libsql) not studied.
  - iOS backup not studied: the employer app is on iPhone (A2).
- **Device claims (DOC §6 L157), for the field test:** Android background-sync limits; flash storage that lies about fsync [5]; phone clock skew (Lamport counters order events; wall time is shown only); the size of telemetry per day; the cost of SQLite and vacuum on low-end phones.
- **Two devices for one role** (a household with two employer phones): D3's LWW plus visible history is assumed sufficient.
- **Dependencies:** ADR-005 (push), P38 (sensor method), P36 (module architecture), the payment design (P26). All are assumptions.

## Proposals (X3)

- **P-a.** Pay handshake by QR code between the two phones when both are together and offline: the driver's acknowledgement is captured locally and synced later.
- **P-b.** Show the owner "data last synced" per driver, so missing uploads are visible early (UR-23 watchdog).

## Journal (decisions / ruled out / corrections)

- Tight form chosen: the hook reported 233-239 K.
- UR-8 applied over A10 for location.
- redb, plain files, LWW rows, server-authoritative queue and P2P-only were ruled out (reasons above).
- The read helper was skipped: the call budget for the window.

DECISIONS DONE (tight form; successor writes ADR-002)

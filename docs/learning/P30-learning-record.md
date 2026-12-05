# P30 learning record: local-first data

- Domain: Local-first data: on-device storage, replication and compact records.
- Session kind `analyse`, Opus, effort high. Brief: `docs\plan\briefs\P30-learn-local-first-data.md`.
- Start time (copied from the clock): 2026-12-05 13:52:23 +05:00
- Web tools: WebSearch loaded through ToolSearch but not needed, because the canonical documentation URLs were known. WebFetch is not loaded in this session, so every page was read through the `web-fetch` helper type (description `collect: <page>`, model Sonnet), as brief §3 allows: 19 helpers.
  - The helpers worked for every HTML page.
  - Three long pages were cut at about 40 K characters. The helpers re-fetched them with offsets where they could, and marked the parts they had only in summary (see Gaps).
  - The Cambridge lecture-notes PDF failed: WebFetch returned only compressed PDF streams. A local Read of the saved PDF also failed because `pdftoppm` is not installed. Installing it would break decision 1, so it was not installed.
- A usage-limit stop happened between the last helper report and this write-up. The orchestrator then said to continue; no fetch was lost.
- What I read is the helpers' detailed digests, which kept the pages' own wording, numbers and quotes. It is not the raw pages; this is the route brief §3 names when WebFetch is missing.

## Resources

| # | Resource (title, author or publisher) | Where (URL, or ISBN with chapters) | Kind | What it covered | Scope against this brief's scope |
|---|---|---|---|---|---|
| 1 | Write-Ahead Logging, SQLite project | https://www.sqlite.org/wal.html | official docs | WAL mechanics, checkpoint modes, 1000-page auto-checkpoint, reader end marks, checkpoint starvation and unbounded WAL growth, synchronous NORMAL vs FULL, -wal/-shm files, SQLITE_BUSY cases, WAL-reset bug (fixed 3.51.3) | equal for WAL; wider (concurrency, bug history) |
| 2 | Query Planning, SQLite project | https://www.sqlite.org/queryplanner.html | official docs | rowid B-tree lookup; an index is a sorted (cols, rowid) copy; (K+1)logN cost; multi-column left-most rule; covering indexes; OR-by-union; sort via index; block sorting; ANALYZE | equal for indexing |
| 3 | Database File Format, SQLite project | https://www.sqlite.org/fileformat2.html | official docs / specification | page size 512-65536; header fields (change counter, freelist, user_version, application_id, vacuum fields); freelist trunk/leaf pages; B-tree page layout; cell and overflow spill rules; varint. Record format, journal and WAL frame/salt/checksum formats only in outline (fetch truncated) | equal for page size and file growth; record and WAL sections narrower (summary only) |
| 4 | PRAGMA statements, SQLite project | https://www.sqlite.org/pragma.html | official docs | auto_vacuum NONE/FULL/INCREMENTAL; incremental_vacuum; page_size default 4096; journal modes and their risks; journal_size_limit; synchronous matrix; wal_checkpoint modes; cache/mmap; integrity_check vs quick_check; user_version; application_id; optimize; secure_delete; locking_mode | equal (tuning, retention on the device) |
| 5 | VACUUM; Online Backup API; How To Corrupt An SQLite Database File, SQLite project | https://www.sqlite.org/lang_vacuum.html , https://www.sqlite.org/backup.html , https://www.sqlite.org/howtocorrupt.html | official docs | VACUUM (up to 2x free space, rowid changes); VACUUM INTO as a consistent snapshot backup; backup API step and restart semantics; sqlite3_rsync; every listed corruption cause (copy taken mid-transaction, -wal/-journal separated from the database, POSIX locks lost to close(), flash that lies about sync, synchronous=OFF, fork) | equal for backup and recovery of a device database; wider on failure modes |
| 6 | Atomic Commit In SQLite, SQLite project | https://www.sqlite.org/atomiccommit.html | official docs | hardware assumptions; rollback-journal commit step by step; hot-journal rollback; super-journal for multi-file commit; journal checksums under NORMAL; cache spill; persistent and truncate journals; what goes wrong | wider (the crash-consistency theory behind the scope) |
| 7 | redb design.md and README, C. Berner (redb project) | https://github.com/cberner/redb/blob/master/docs/design.md ; https://github.com/cberner/redb | official docs (project design document) | pure-Rust embedded key-value store: copy-on-write B+tree; god byte and double commit slots; 1PC+checksum (XXH3 Merkle tree) vs 2PC; non-durable commits; repair; MVCC readers; savepoints; epoch reclamation of freed pages; multi-process modes; benchmark table against lmdb/rocksdb/fjall/sqlite, including compacted sizes | equal for Rust-native stores (one store in depth); the tail of design.md in summary only |
| 8 | Build an offline-first app, Android Developers | https://developer.android.com/topic/architecture/data-layer/offline-first | official docs (guide) | local source as the canonical source of truth; observable reads; online-only, queued and lazy writes; pull vs push vs hybrid sync; last-write-wins with timestamps; WorkManager unique sync work with exponential backoff and network constraint | equal for offline-first patterns |
| 9 | PowerSync architecture docs (overview, client architecture, consistency, service, update conflicts), PowerSync | https://docs.powersync.com/architecture/architecture-overview and the four linked pages | official docs | server-to-SQLite sync engine: buckets as partitions with append-only op history and compaction; ps_oplog / ps_crud upload queue (blocking FIFO); checkpoints with causal+ consistency; the client does not advance while its queue is non-empty; server-authoritative reconciliation; per-field LWW; deletes win; idempotent ops deduplicated by a per-client op id; a stuck mutation holds back newer data | equal for device-server sync; wider (a production design) |
| 10 | Riak KV docs: Causal Context, Eventual Consistency, Data Types, Basho/Riak | https://docs.riak.com/riak/kv/latest/learn/concepts/causal-context/index.html , .../eventual-consistency/index.html , .../crdts/index.html | official docs | vector clocks vs dotted version vectors; siblings and sibling explosion; allow_mult vs timestamp resolution; read repair; sloppy quorum and R/W/PR/PW; Riak CRDTs (counter, set, map, register, flag, HLL) with their convergence rules | equal for version vectors and conflict handling; CRDTs at practitioner level, not textbook |
| 11 | Event Sourcing, Martin Fowler | https://martinfowler.com/eaaDev/EventSourcing.html | guide (practitioner, long form) | event log as record; complete rebuild; temporal query; event replay; snapshots; reversal of events (difference events); gateways during replay; remembered external query results; code changes and temporal rules | equal for append-only event records |
| 12 | Event Sourcing pattern, Microsoft Azure Architecture Center | https://learn.microsoft.com/en-us/azure/architecture/patterns/event-sourcing | official docs (pattern guide) | per-entity event streams; rehydration; projections; optimistic concurrency on append; intent-carrying events; compensating events; tolerant deserialization, versioning and upcasting; ordering by sequence number; snapshots; idempotent consumers; crypto-shredding vs immutability; when not to use | equal; wider on schema evolution and personal data |
| 13 | Automerge documentation (hello, concepts, conflicts, merge rules, storage, networking, glossary), Automerge project | https://automerge.org/docs/hello/ and the pages listed in the header note | official docs | CRDT document as JSON plus history; changes form a DAG; op id = counter@actor; map/list/text/counter merge rules; update beats delete; LWW by op id plus multi-value conflicts; storage as incremental chunks compacted into snapshots keyed by heads; compaction drops history | equal for CRDTs at practitioner level; sync-message mechanics not covered |
| 14 | Encoded Polyline Algorithm Format, Google; Encoding, Protocol Buffers | https://developers.google.com/maps/documentation/utilities/polylinealgorithm ; https://protobuf.dev/programming-guides/encoding/ | official docs / specification | polyline: 1e5 rounding, delta from the previous point, zigzag-like sign fold, 5-bit chunks with 0x20 continuation, +63 to ASCII. Protobuf: base-128 varints, ZigZag sint, 10-byte negative int64, wire types, tags, LEN, packed repeated, last-one-wins merging, 2 GiB limit, non-deterministic byte order | equal for delta and polyline encodings and compact binary records |
| 15 | Parquet file format and Encodings, Apache Parquet | https://parquet.apache.org/docs/file-format/ ; https://parquet.apache.org/docs/file-format/data-pages/encodings/ | official docs / specification | PAR1 layout: row groups, column chunks, footer written last; PLAIN; dictionary with fallback; RLE/bit-packing hybrid; DELTA_BINARY_PACKED (blocks, miniblocks, min delta, per-miniblock bit width); DELTA_LENGTH_BYTE_ARRAY; DELTA_BYTE_ARRAY; BYTE_STREAM_SPLIT | equal for columnar formats |
| 16 | Time-series compression algorithms, explained, J. Lockerman and A. Kulkarni (Timescale / Tiger Data) | https://www.tigerdata.com/blog/time-series-compression-algorithms-explained | guide (practitioner, long form) | delta; delta-of-delta for regular timestamps; Simple-8b; RLE; XOR float compression (Gorilla: 1.37 bytes/point); dictionary; choice by data type; batching about 1000 rows into one to drop per-row overhead | equal for time-series compression |
| 17 | How it works, Litestream; Auto Backup for Apps, Android Developers | https://litestream.io/how-it-works/ ; https://developer.android.com/identity/data/autobackup | official docs | Litestream: holds a read transaction to own checkpointing; LTX files by TXID; L0-L3 compaction; daily snapshots; restore = snapshot plus contiguous LTX; restore points coarsen with retention. Android: 25 MB per app, the database domain backed up by default, only the latest backup kept, about daily (idle, Wi-Fi, 24 h), E2E encrypted from Android 9, include/exclude rules, D2D vs cloud | equal for backup and recovery of device-held data (Android); iOS not covered |
| 18 | Kafka Design: Log Compaction, Apache Kafka 3.9 | https://kafka.apache.org/39/design/design/ (Log Compaction section) | official docs | time/size retention vs key-based compaction; head vs tail; offsets never change; tombstones and delete.retention.ms; min/max compaction lag; how the cleaner works (24 bytes/key, one extra segment); use cases (change subscription, event sourcing, HA journaling) | equal for retention and compaction of logs |
| — | Concurrent and Distributed Systems lecture notes, M. Kleppmann, University of Cambridge (attempted) | https://www.cl.cam.ac.uk/teaching/2122/ConcDisSys/dist-sys-notes.pdf (2223 copy also tried; 2324 is 404) | course | not read: the PDF text could not be extracted (see Gaps) | — |

## What I now hold

1. **SQLite write path.** A rollback journal copies the original pages out, writes the database and commits when the journal is deleted, truncated or zeroed. WAL appends frames and commits with a commit frame, so readers keep a snapshot (end mark) and do not block the single writer [1, 6].
2. **Durability in SQLite.**
   - WAL with synchronous=NORMAL is always consistent but may lose the last commits on power loss; it syncs only at checkpoint.
   - FULL is ACID in WAL. OFF can corrupt on an OS crash or power loss.
   - A transaction survives an *application* crash under every setting [1, 4].
3. **Checkpoints and WAL growth.**
   - The default auto-checkpoint runs at 1000 pages (about 4 MB with 4 KiB pages) and is PASSIVE.
   - A checkpoint cannot pass any active reader's end mark. Readers that always overlap, or a long read transaction, starve it and the WAL grows without bound.
   - RESTART and TRUNCATE checkpoints force completion but block readers. journal_size_limit truncates the file that is kept.
   - Read cost grows with the size of the WAL [1, 4].
4. **The -wal and -shm files are part of the database.**
   - Copying the database without its -wal or hot journal, renaming one of them, or deleting one corrupts the database or loses commits.
   - A plain file copy is safe only while no transaction is in progress. Live copies use the backup API, VACUUM INTO or sqlite3_rsync [1, 5, 6].
5. **Corruption causes.** Lying flash and USB storage, NFS and broken locks, a stray close() dropping POSIX locks, two SQLite copies linked into one process, using a connection across fork(), journal_mode=OFF/MEMORY, and memory corruption (worse with mmap) [5, 6]. WAL tolerates out-of-order writes better: only a checkpoint can corrupt on a failed sync [5].
6. **Pages and file growth.**
   - Page size is a power of two from 512 to 65536 (default 4096 since 3.12.0). It is fixed once WAL is on; changing it needs rollback mode plus VACUUM.
   - Deleted data goes to the freelist and the file does not shrink.
   - auto_vacuum=FULL truncates at every commit. INCREMENTAL needs incremental_vacuum(N). Both need pointer-map pages, so they must be set before the first table (or applied by a VACUUM), and both can worsen fragmentation.
   - VACUUM rebuilds and defragments, needs up to 2x free space, and may change implicit rowids [3, 4, 5].
7. **Record encoding inside SQLite.** Varints are 1-9 bytes. Payload spills to overflow pages above U-35 bytes on table leaves. An index entry is (columns, rowid) [3].
8. **Indexing.**
   - A rowid lookup costs logN. Through an index it is two binary searches; for K rows, (K+1)logN.
   - A multi-column index serves equality on its left-most columns and then gives order on the next column for free.
   - A covering index halves the lookups. Never keep an index that is a prefix of another.
   - ANALYZE / PRAGMA optimize gives the planner the statistics to choose an index [2, 4].
9. **Health checks.** integrity_check is O(NlogN) and checks everything except foreign keys. quick_check is O(N) and skips UNIQUE and the index-vs-table match. user_version and application_id are free header slots for schema versioning and identifying the file [4].
10. **Rust-native store (redb).**
    - A copy-on-write B+tree whose child checksums form an XXH3 Merkle tree.
    - Commits go to two slots chosen by one atomic "god byte". The default 1PC+checksum uses one fsync and rolls back a torn commit by its checksum and transaction id. 2PC uses two fsyncs and guards against crafted hostile data.
    - Freed pages are reused only after every reader that could see them has finished (epoch reclamation). Savepoints are read snapshots plus a copy of the allocator state.
    - Its benchmark shows far larger uncompacted files than rocksdb or sqlite: 4.00 GiB vs 0.56 / 1.10 GiB, and 0.65 GiB after compaction [7].
11. **Offline-first design.**
    - The local store is the only source the UI reads, and every write lands locally first.
    - There are three write strategies: online-only, queued (fire and forget) and lazy (write locally, then a queue). Lazy writes bring conflicts.
    - Pull sync is simple but wastes data and copes badly with long outages. Push sync keeps a replica and needs versioning and server support [8].
12. **Sync-engine pattern (PowerSync).**
    - The server keeps per-partition, append-only operation histories ("buckets") and compacts them.
    - The client keeps an oplog plus a FIFO upload queue. It applies server state only at whole checkpoints, and not while its own queue is non-empty, so it never resolves conflicts locally.
    - The backend is the authority. Uploads must be idempotent and carry a per-client op id. One rejected mutation left in the queue blocks newer data [9].
13. **Conflict policies.**
    - Last-write-wins needs only timestamps but silently drops concurrent writes, and relies on clocks.
    - Siblings or multi-value registers keep every concurrent value for the application to merge.
    - "Deletes win" and "update beats delete" are both used by real systems [8, 9, 10, 13].
14. **Causality tracking.**
    - A vector clock records (actor, count) pairs and tells "descends from" apart from "concurrent".
    - Dotted version vectors also tie each value to the event that wrote it. That bounds siblings by the number of concurrent writes, where vector clocks could duplicate them without bound ("sibling explosion": huge objects, out-of-memory errors).
    - Always write back inside a read-modify-write cycle with the context you read [10].
15. **Quorums and repair.** With N replicas, R/W choose read and write quorums. Read repair fixes stale replicas after a read. A sloppy quorum sends a down node's work to a fallback node and can answer "not found" at R=1. PR/PW insist on primary nodes and fail more often [10].
16. **CRDTs (practitioner level).**
    - Merge rules: counter = sum of every actor's increments and decrements (PN-counter); set = add wins; map = add/update wins over remove; flag = enable wins; register = LWW.
    - Automerge LWW is ordered by (counter, actorId), not the wall clock, and keeps the losing values as conflicts.
    - List and text inserts are ordered by element ids, so runs stay together.
    - Every change is commutative, so applying the same set of changes gives the same state [10, 13].
17. **CRDT storage.** Incremental change chunks are compacted into snapshots keyed by the document heads. Compacting without history drops the ability to sync with a copy that has no common ancestor [13].
18. **Event sourcing.**
    - The append-only log is the record. State is rebuilt by replay or from snapshot + replay, and read models are projections that are only eventually consistent.
    - Events must carry intent and are never edited. Corrections are compensating events.
    - Schema change uses tolerant readers, version tags and upcasters; rewriting history in place is a last resort.
    - Order is kept by a per-stream sequence number with optimistic concurrency on append. Consumers must be idempotent (track the last sequence number they processed).
    - Replay must not re-fire external effects: gateways are switched off during replay, and external query answers are logged.
    - Erasure conflicts with immutability; the remedies are keeping personal data outside the log or crypto-shredding [11, 12].
19. **Retention and compaction of logs.**
    - Time/size retention suits self-standing events. Key compaction keeps at least the last value per key, never reorders and never changes offsets.
    - A tombstone (null value) deletes a key and is itself removed after delete.retention.ms, so a reader that lags past that window misses deletes.
    - Compaction gives the final state, not history [18].
20. **Compact encodings.**
    - Varint: 7 bits per byte. ZigZag maps signed to unsigned so small negatives stay short (a plain negative int64 takes 10 bytes). Packed repeated fields pay one tag per field.
    - Protobuf byte order is not deterministic, so never hash the serialized bytes [14].
21. **Polyline.** Round to 1e5 (about 1.1 m), take the delta from the previous point, fold the sign (shift left; invert if negative), split into 5-bit chunks with a 0x20 continuation bit and add 63. It is lossy at the rounding and text-safe [14].
22. **Time-series compression.** Delta for slowly changing values, delta-of-delta for regular timestamps (about 1 bit each), Simple-8b packs into 64-bit words by the largest value, RLE for runs, XOR of successive floats (Gorilla: about 1.37 bytes per point), dictionary for low-cardinality values. Batching about 1000 rows into one removes per-row overhead [16].
23. **Columnar format (Parquet).**
    - The file holds row groups of column chunks, with the footer written last (single-pass writing).
    - Dictionary encoding falls back to PLAIN when the dictionary grows too big.
    - DELTA_BINARY_PACKED keeps a frame of reference and a bit width per miniblock, so constant deltas shrink to zero bits.
    - BYTE_STREAM_SPLIT does not shrink data but makes floats compress better afterwards [15].
24. **Device backup.**
    - Android Auto Backup: 25 MB per app, the database directory included by default, only the latest copy kept, roughly nightly and only when idle on Wi-Fi, E2E encrypted from Android 9 when a lock screen is set, device-to-device transfer separate from cloud backup.
    - It gives no guidance on copying SQLite safely, so a live WAL database needs a snapshot (VACUUM INTO / backup API) placed where backup picks it up [5, 17].
25. **Continuous SQLite replication (Litestream).**
    - It takes over checkpointing by holding a read transaction and ships WAL pages as TXID-numbered LTX files, compacted L0 to L3, with a snapshot every 24 h.
    - Restore = snapshot + contiguous LTX files; a gap would mean corruption, so gaps are detected.
    - Replication is asynchronous, so the last unshipped writes are lost on failure, and restore points coarsen as retention compacts [17].
26. **Cross-cutting failure modes.**
    - A long reader stalls WAL checkpoints (and Litestream relies on exactly that).
    - Unreconciled siblings grow without bound; tombstones expire before a slow replica sees them; LWW loses data under clock skew.
    - A queued mutation the server rejects stalls sync.
    - Non-idempotent replay double-fires effects; history kept forever grows storage without bound unless compacted.

## Gaps

- **Textbook treatment of data-intensive systems** (replication, partitioning, consistency) is not covered.
  - The one open course resource tried, Kleppmann's Cambridge notes, is a PDF whose text WebFetch could not extract. A local Read of the saved copy needs `pdftoppm`, and installing it is ruled out by decision 1.
  - *Designing Data-Intensive Applications* has no open copy.
  - So **partitioning** is not covered at all. **Consistency models** (linearizability, causal, strong eventual consistency as formal models) are covered only through vendor docs [9, 10]. **Leader-based replication and consensus** are not covered.
- **CRDTs at course or textbook level** (state-based vs operation-based, the join-semilattice conditions, formal OR-set and RGA) are not covered: the course notes were unreadable, and papers are excluded by the brief. Practitioner coverage is from [10] and [13] only.
- **Rust-native stores other than redb** are not read: sled, fjall, the rusqlite/libsql bindings, and LMDB-style stores. Cause: time and window. The redb benchmark only names the others.
- **Parts read only in summary:**
  - SQLite file-format sections after pointer-map pages (record serial types, journal and WAL headers, wal-index layout) came through as a summary, because the page was cut at 40 K characters.
  - The tail of redb's design.md (multi-process detail, format v3 changes) was also summary only, and conflicts with the main text on the freed tree.
  - The exact synchronous / wal_autocheckpoint wording in the pragma page came through the summary part.
- **Not found on the pages read:**
  - Automerge sync-protocol mechanics (heads exchange, Bloom filter) and the binary columnar format are not on the pages read.
  - The Parquet "why columnar compresses" rationale and page-level (v1/v2) detail are not on the two pages read.
- **Backup on iOS** (iCloud device backup, file protection classes, excluding files from backup) is not covered. Cause: time and window.
- **Gorilla XOR bit layout** is known only through the guide [16], because the primary source is a research paper.
- **Polyline variants** (1e6 precision, levels) are not on the page read.

## Window

- Context at the end: about 175-185 K tokens. This is my own estimate, about 1 K tokens per 750 words of digest read plus the hook notices; no tool reports it.
- Studying stopped before the 190 K stop line in brief §8.3.
- Tool calls in this session: 29 including this fix (19 web-fetch helpers, 3 Read of which 1 failed on the PDF, 2 PowerShell clock reads, 1 ToolSearch, 2 Write, 2 Edit).
- The orchestrator reports about 2.2 M tokens used of the 6.0 M limit, as of the restart message.

LEARNING DONE 2026-12-05 15:03:29 +05:00

---
name: rust-async-concurrency
description: Rust threads and async/tokio - Send/Sync errors, Mutex/RwLock/atomics/channels, deadlocks, blocking in async, task patterns (select, JoinSet, CancellationToken, backpressure). Use when writing or debugging concurrent or async code.
disable-model-invocation: true
---

> **Provenance:** https://github.com/actionbook/rust-skills, commit 5c40d3ad785193231b7d0dbfb8e1eb447e5edd94, original path `skills/m07-concurrency/SKILL.md` (body below), license MIT (declared in README.md, metadata.json and plugin.json; the repo ships no LICENSE file). Also in this folder: `references/async-patterns.md` (m07-concurrency/patterns/async-patterns.md) and `references/common-errors.md` (m07-concurrency/patterns/common-errors.md).
>
> **Scout notes (added by the importer, not upstream):**
> - Process and routing text was removed (agent workflow is defined elsewhere in this project): the "Layer N" tag line, the whole "Trace Up (MANDATORY)" section (it told the reader to load domain skills) and the "Related Skills" section.
> - In "Async-Specific Patterns" below, the "Bad" example uses `tokio::sync::Mutex` (`.lock().await`). Holding a tokio mutex guard across `.await` is allowed. The real hazard is a `std::sync::MutexGuard` held across `.await` (the future becomes `!Send` and can deadlock); see `references/common-errors.md`, "Mutex Guard Across Await".
> - `references/common-errors.md`, last section: `catch_unwind` around a plain closure inside an `async fn` does not catch panics from awaited futures. Detect a panicked spawned task with the `JoinHandle` result (`Err(e) if e.is_panic()`) as in `references/async-patterns.md`. The `try_recv()` + `continue` loop in the channel section is a busy spin; use blocking `recv()` or iterate the receiver.
> - Not covered upstream: cancellation safety. A future dropped by `select!` or a timeout (including one re-created each loop iteration, like `do_work()` in the CancellationToken example) loses its partial progress. See section 8 of the `rust-security-audit` skill.
> - `async-std` is named as an alternative runtime; it was discontinued in 2025 in favour of `smol`. Use tokio unless the project says otherwise.

# Concurrency

## Core Question

**Is this CPU-bound or I/O-bound, and what's the sharing model?**

Before choosing concurrency primitives:
- What's the workload type?
- What data needs to be shared?
- What's the thread safety requirement?

---

## Error → Design Question

| Error | Don't Just Say | Ask Instead |
|-------|----------------|-------------|
| E0277 Send | "Add Send bound" | Should this type cross threads? |
| E0277 Sync | "Wrap in Mutex" | Is shared access really needed? |
| Future not Send | "Use spawn_local" | Is async the right choice? |
| Deadlock | "Reorder locks" | Is the locking design correct? |

---

## Thinking Prompt

Before adding concurrency:

1. **What's the workload?**
   - CPU-bound → threads (std::thread, rayon)
   - I/O-bound → async (tokio, async-std)
   - Mixed → hybrid approach

2. **What's the sharing model?**
   - No sharing → message passing (channels)
   - Immutable sharing → Arc<T>
   - Mutable sharing → Arc<Mutex<T>> or Arc<RwLock<T>>

3. **What are the Send/Sync requirements?**
   - Cross-thread ownership → Send
   - Cross-thread references → Sync
   - Single-thread async → spawn_local

---

## Trace Down ↓

From design to implementation:

```
"Need parallelism for CPU work"
    ↓ Use: std::thread or rayon

"Need concurrency for I/O"
    ↓ Use: async/await with tokio

"Need to share immutable data across threads"
    ↓ Use: Arc<T>

"Need to share mutable data across threads"
    ↓ Use: Arc<Mutex<T>> or Arc<RwLock<T>>
    ↓ Or: channels for message passing

"Need simple atomic operations"
    ↓ Use: AtomicBool, AtomicUsize, etc.
```

---

## Send/Sync Markers

| Marker | Meaning | Example |
|--------|---------|---------|
| `Send` | Can transfer ownership between threads | Most types |
| `Sync` | Can share references between threads | `Arc<T>` |
| `!Send` | Must stay on one thread | `Rc<T>` |
| `!Sync` | No shared refs across threads | `RefCell<T>` |

## Quick Reference

| Pattern | Thread-Safe | Blocking | Use When |
|---------|-------------|----------|----------|
| `std::thread` | Yes | Yes | CPU-bound parallelism |
| `async/await` | Yes | No | I/O-bound concurrency |
| `Mutex<T>` | Yes | Yes | Shared mutable state |
| `RwLock<T>` | Yes | Yes | Read-heavy shared state |
| `mpsc::channel` | Yes | Optional | Message passing |
| `Arc<Mutex<T>>` | Yes | Yes | Shared mutable across threads |

## Decision Flowchart

```
What type of work?
├─ CPU-bound → std::thread or rayon
├─ I/O-bound → async/await
└─ Mixed → hybrid (spawn_blocking)

Need to share data?
├─ No → message passing (channels)
├─ Immutable → Arc<T>
└─ Mutable →
   ├─ Read-heavy → Arc<RwLock<T>>
   └─ Write-heavy → Arc<Mutex<T>>
   └─ Simple counter → AtomicUsize

Async context?
├─ Type is Send → tokio::spawn
├─ Type is !Send → spawn_local
└─ Blocking code → spawn_blocking
```

---

## Common Errors

| Error | Cause | Fix |
|-------|-------|-----|
| E0277 `Send` not satisfied | Non-Send in async | Use Arc or spawn_local |
| E0277 `Sync` not satisfied | Non-Sync shared | Wrap with Mutex |
| Deadlock | Lock ordering | Consistent lock order |
| `future is not Send` | Non-Send across await | Drop before await |
| `MutexGuard` across await | Guard held during suspend | Scope guard properly |

---

## Anti-Patterns

| Anti-Pattern | Why Bad | Better |
|--------------|---------|--------|
| Arc<Mutex<T>> everywhere | Contention, complexity | Message passing |
| thread::sleep in async | Blocks executor | tokio::time::sleep |
| Holding locks across await | Blocks other tasks | Scope locks tightly |
| Ignoring deadlock risk | Hard to debug | Lock ordering, try_lock |

---

## Async-Specific Patterns

### Avoid MutexGuard Across Await

```rust
// Bad: guard held across await
let guard = mutex.lock().await;
do_async().await;  // guard still held!

// Good: scope the lock
{
    let guard = mutex.lock().await;
    // use guard
}  // guard dropped
do_async().await;
```

### Non-Send Types in Async

```rust
// Rc is !Send, can't cross await in spawned task
// Option 1: use Arc instead
// Option 2: use spawn_local (single-thread runtime)
// Option 3: ensure Rc is dropped before .await
```


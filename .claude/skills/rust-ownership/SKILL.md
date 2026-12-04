---
name: rust-ownership
description: Rust ownership, borrowing, lifetimes, smart pointers (Box/Rc/Arc/Weak) and interior mutability (Cell/RefCell). Use for E0382, E0499, E0502, E0506, E0507, E0515, E0597, E0716, E0106 or when choosing a pointer type.
disable-model-invocation: true
---

> **Provenance:** https://github.com/actionbook/rust-skills, commit 5c40d3ad785193231b7d0dbfb8e1eb447e5edd94, original path `skills/m01-ownership/SKILL.md` (body below), license MIT (declared in README.md, metadata.json and plugin.json; the repo ships no LICENSE file). Also from the same repo and commit, in this folder: `references/smart-pointers.md` (m02-resource/SKILL.md), `references/mutability.md` (m03-mutability/SKILL.md), `references/common-errors.md` (m01-ownership/patterns/common-errors.md), `references/lifetime-patterns.md` (m01-ownership/patterns/lifetime-patterns.md).
>
> **Scout notes (added by the importer, not upstream):**
> - Process and routing text was removed (agent workflow is defined elsewhere in this project): the "Layer N" tag line, the "Trace Up" and "Related Skills" sections (they route to other upstream skills), and in "Thinking Prompt" item 3, a "Strike 3 -> escalate" rule. Same removals in `references/smart-pointers.md` and `references/mutability.md`.
> - `references/common-errors.md`, E0716 "Option 2" (`Box::leak`) is a last resort that leaks memory; do not use it as a fix.
> - `references/lifetime-patterns.md`: `struct Wrapper<'a, T: 'a>` shows a `T: 'a` bound that has been inferred automatically since Rust 2018; it is not needed.
> - "Clone it" appears as a fix option throughout; prefer borrowing or changing who owns the data, and clone only when a copy is really needed.

# Ownership & Lifetimes

## Core Question

**Who should own this data, and for how long?**

Before fixing ownership errors, understand the data's role:
- Is it shared or exclusive?
- Is it short-lived or long-lived?
- Is it transformed or just read?

---

## Error → Design Question

| Error | Don't Just Say | Ask Instead |
|-------|----------------|-------------|
| E0382 | "Clone it" | Who should own this data? |
| E0597 | "Extend lifetime" | Is the scope boundary correct? |
| E0506 | "End borrow first" | Should mutation happen elsewhere? |
| E0507 | "Clone before move" | Why are we moving from a reference? |
| E0515 | "Return owned" | Should caller own the data? |
| E0716 | "Bind to variable" | Why is this temporary? |
| E0106 | "Add 'a" | What is the actual lifetime relationship? |

---

## Thinking Prompt

Before fixing an ownership error, ask:

1. **What is this data's domain role?**
   - Entity (unique identity) → owned
   - Value Object (interchangeable) → clone/copy OK
   - Temporary (computation result) → maybe restructure

2. **Is the ownership design intentional?**
   - By design → work within constraints
   - Accidental → consider redesign

---

## Trace Down ↓

From design decisions to implementation:

```
"Data needs to be shared immutably"
    ↓ Use: Arc<T> (multi-thread) or Rc<T> (single-thread)

"Data needs exclusive ownership"
    ↓ Use: move semantics, take ownership

"Data is read-only view"
    ↓ Use: &T (immutable borrow)
```

---

## Quick Reference

| Pattern | Ownership | Cost | Use When |
|---------|-----------|------|----------|
| Move | Transfer | Zero | Caller doesn't need data |
| `&T` | Borrow | Zero | Read-only access |
| `&mut T` | Exclusive borrow | Zero | Need to modify |
| `clone()` | Duplicate | Alloc + copy | Actually need a copy |
| `Rc<T>` | Shared (single) | Ref count | Single-thread sharing |
| `Arc<T>` | Shared (multi) | Atomic ref count | Multi-thread sharing |
| `Cow<T>` | Clone-on-write | Alloc if mutated | Might modify |

## Error Code Reference

| Error | Cause | Quick Fix |
|-------|-------|-----------|
| E0382 | Value moved | Clone, reference, or redesign ownership |
| E0597 | Reference outlives owner | Extend owner scope or restructure |
| E0506 | Assign while borrowed | End borrow before mutation |
| E0507 | Move out of borrowed | Clone or use reference |
| E0515 | Return local reference | Return owned value |
| E0716 | Temporary dropped | Bind to variable |
| E0106 | Missing lifetime | Add `'a` annotation |

---

## Anti-Patterns

| Anti-Pattern | Why Bad | Better |
|--------------|---------|--------|
| `.clone()` everywhere | Hides design issues | Design ownership properly |
| Fight borrow checker | Increases complexity | Work with the compiler |
| `'static` for everything | Restricts flexibility | Use appropriate lifetimes |
| Leak with `Box::leak` | Memory leak | Proper lifetime design |


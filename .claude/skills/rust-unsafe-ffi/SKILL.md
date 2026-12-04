---
name: rust-unsafe-ffi
description: Checklists for writing and reviewing unsafe Rust and FFI - SAFETY comments, raw pointers, transmute, MaybeUninit, repr(C), CString, manual Send/Sync, common UB pitfalls. Use only when a change touches unsafe or extern code.
disable-model-invocation: true
---

> **Provenance:** https://github.com/actionbook/rust-skills, commit 5c40d3ad785193231b7d0dbfb8e1eb447e5edd94, original path `skills/unsafe-checker/SKILL.md` (body below), license MIT (declared in README.md, metadata.json and plugin.json; the repo ships no LICENSE file). Also in this folder: `references/before-unsafe.md`, `references/review-unsafe.md`, `references/common-pitfalls.md` (unsafe-checker/checklists/*.md).
>
> **Scout notes (added by the importer, not upstream):**
> - Removed from the upstream body: an instruction to print an ASCII-art banner ("Unsafe Rust Checker Loaded") and the closing line "Claude knows unsafe Rust. Focus on SAFETY comments and soundness." Frontmatter fields `globs` (not a Claude Code field) and `allowed-tools` were dropped. In `references/review-unsafe.md` the sections "9. Verification Questions" (a script for questioning the author) and "Review Severity Guide" (reviewer counts and sign-off) were removed as review-process rules; the remaining headings keep their upstream numbers.
> - The upstream 47 numbered rules (`rules/`) and the `examples/` folder were not imported; the checklists below do not depend on them. For a deeper, more current unsafe/FFI review use the `rust-security-audit` skill, sections 2 and 7.
> - `references/common-pitfalls.md`, Pitfall 8: since Rust 1.81 a panic that unwinds out of an `extern "C"` function aborts the process rather than being undefined behaviour. Still catch panics at the boundary or return an error code, or use `extern "C-unwind"` deliberately.
> - Edition 2024: `#[no_mangle]` must be written `#[unsafe(no_mangle)]` and `extern "C" { }` blocks as `unsafe extern "C" { }`. Pitfall 4: `&p.b` on a `repr(packed)` field is a compile error (E0793), not just UB.

# Unsafe Rust Checker

## When Unsafe is Valid

| Use Case | Example |
|----------|---------|
| FFI | Calling C functions |
| Low-level abstractions | Implementing `Vec`, `Arc` |
| Performance | Measured bottleneck with safe alternative too slow |

**NOT valid:** Escaping borrow checker without understanding why.

## Required Documentation

```rust
// SAFETY: <why this is safe>
unsafe { ... }

/// # Safety
/// <caller requirements>
pub unsafe fn dangerous() { ... }
```

## Quick Reference

| Operation | Safety Requirements |
|-----------|---------------------|
| `*ptr` deref | Valid, aligned, initialized |
| `&*ptr` | + No aliasing violations |
| `transmute` | Same size, valid bit pattern |
| `extern "C"` | Correct signature, ABI |
| `static mut` | Synchronization guaranteed |
| `impl Send/Sync` | Actually thread-safe |

## Common Errors

| Error | Fix |
|-------|-----|
| Null pointer deref | Check for null before deref |
| Use after free | Ensure lifetime validity |
| Data race | Add proper synchronization |
| Alignment violation | Use `#[repr(C)]`, check alignment |
| Invalid bit pattern | Use `MaybeUninit` |
| Missing SAFETY comment | Add `// SAFETY:` |

## Deprecated → Better

| Deprecated | Use Instead |
|------------|-------------|
| `mem::uninitialized()` | `MaybeUninit<T>` |
| `mem::zeroed()` for refs | `MaybeUninit<T>` |
| Raw pointer arithmetic | `NonNull<T>`, `ptr::add` |
| `CString::new().unwrap().as_ptr()` | Store `CString` first |
| `static mut` | `AtomicT` or `Mutex` |
| Manual extern | `bindgen` |

## FFI Crates

| Direction | Crate |
|-----------|-------|
| C → Rust | bindgen |
| Rust → C | cbindgen |
| Python | PyO3 |
| Node.js | napi-rs |

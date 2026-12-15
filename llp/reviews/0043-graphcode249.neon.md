# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode249.txt, SHA-256 9eafd45f68291975480f21e2243170085974bdf139e92e278414e3ee2b74ba39

**Findings (016–018)**

1. **High — Silent C ABI mismatch (017, `crates/laser-emit-c/src/ffi.rs`):** `shared_guard` only keys on `origin`, `guard`, and `r.fields.len()`, omitting field names and types. If two headers under one C prefix disagree on same-size types (e.g., stale `u32` vs. `i32`/`f32`, or `u8` vs. `bool`), both `shared_guard` and `assert_row_layout` (`sizeof`/`_Alignof`/`offsetof`) pass silently. Fix: encode the full field schema (names, scalar/nominal types, offsets) into `key`.

2. **Medium — Valid multi-header include rejected (017, `crates/laser-emit-c/src/ffi.rs`):** `shared_guard` and `#ifndef {ty_guard}` are skipped when `nested.contains(&r.id)`. A shared numeric record nested in a `Slice` row view and included from multiple same-prefix headers triggers a C `typedef` redefinition error. Guard shared records even when nested.

3. **Low — Redundant compile-time work (`crates/laser-ir/src/k_program.rs`):** `exclusion` recomputes `shared_records::admitted(module)` inside the `shared` closure for every parameter and return type. Hoist it once per call.

**Rust comparison & K speed:**
The `#[repr(C)]` Rust tests validate one host ABI, not a portable guarantee. K can surpass Rust’s `repr(C)` overhead while preserving guarantees by keeping fixed-width layout only at FFI boundaries, optimizing internal record layouts (reordering/eliding padding), and hoisting/caching `admitted` sets.

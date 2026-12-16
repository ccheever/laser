# LLP 0036 and 0036.006, scheduled graphemes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/schedule.txt, SHA-256 b6079b5e49c0cf564208b4406bcaac3ca41301cca07f3301702cfbdb72527e66

**Assessment: Defer both; reject 0036.006’s heuristic.**

**Correctness & Ownership**
- **Capacity-hint panic:** Shipping `boundary_steps` treats `scalars` as a `Vec::with_capacity` hint; K’s `adapter.rs` caps `end` at `capacity + 1`, turning an underestimated `scalars` into a hard panic (`assert!(batch.ok)`).
- **Fragile EOF protocol:** Using a `4 * quota + 1` lookahead window to avoid false terminal offsets is an implicit, error-prone cross-ABI contract. Passing an explicit `eof: bool` is simpler and safer.
- **Silent error masking:** `step_scalar` resets to `initial()` on invalid scalars instead of signaling failure.
- **Ownership regression:** `boundary_steps` abandons 0036.003’s checked-append, zero-filling up to 257 `u64`s via `out.resize(end, 0)` and truncating on every batch.

**Ergonomics & Syntax**
- Shipping Rust’s scheduled non-ASCII loop is 6 lines; K’s host adapter needs ~50 lines of `before_wrap`/`prepaid` math, window slicing, resize/truncate, and post-call assertions. The ABI boundary leaks scheduling mechanics into fragile host glue without simplifying K.

**LLP 0036.006 (Blocker)**
- Hardcoding "3–4 distinct exported roots, ≥2 loop sites, ≤1 non-loop site" overfits `kernel.lsrk` and turns `--inline-records` into a non-local performance cliff: adding one caller silently de-optimizes unrelated hot functions.
- **Simpler move:** Replace global caller-count caps with a per-helper IR size/cost gate, investigate why Clang rejects `static inline` on `advance` (likely check/record-return bloat), or revisit private `@inline` when predictability matters.

**Rust Comparison & How K Can Win Safely**
- Against shipping Rust, K is 19.5× slower on scheduled ASCII (no fast path) and shows no statistically resolved `job` win. Against tuned, validating Rust, K loses 39–75% on non-ASCII `steps` despite identical UTF-8 decoding.
- K can close the gap without weakening guarantees by: (1) adding an ASCII path and checked-append to `resume`; (2) discharging the 21 remaining hot-loop bounds/table checks in Lean/IR; (3) carrying a safe validated-UTF-8 view across the ABI so `&str` isn’t re-validated; and (4) fixing helper inlining structurally rather than via brittle caller-count rules.

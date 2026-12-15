# LLP 0038, Paint positions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paint position port, its draft and measurements. LLP 0038 records subsequent changes.
**Input:** Laser-Projection.cHcodH/panel/paint.txt, SHA-256 bc0a3306a872a70436d7eb1e67c037b3693fd6eb340b738880fc5746fbd032a1

1. **Split ownership and weak proofs create shadow-state hazards.** `paint.rs.in` maintains `place`/`mark` `Option<usize>` while K tracks parallel bits (`PENDING_PLACE`, `MARKED`), bridged by runtime `.expect()` panics. `restore_gap`'s `ensures result<=6` still admits `0`, which panics in `placement`. None of the 44 Lean sites verify flag/offset coherence or placement correctness. Flat `css_words!` constants also collide across untyped `u32` domains (`1`, `8`, `16`; `NEWLINE` is borrowed across blocks), inviting silent bit-domain mixups.

2. **Authoring ergonomics regressed relative to Rust.** Extracting ~50 lines of bitmask transitions left the Rust adapter longer and harder to audit than `css.rs`, trading Rust's `Option`/enum safety for manual bit-packing, positional FFI arguments, and duplicated cell classification.

3. **Controls isolate two slowdowns, and `research.md` under-reports relink losses.** Parity against `abi` (~0% across workloads, including `hidden`) proves K's codegen matches out-of-line Rust. The 4–44% `map` regressions vs `prior` split into: (a) per-cell C-ABI call overhead (`direct` vs K: +5–10% on non-label text, +34–40% on `hidden`), and (b) adapter fact-packing (`prior` vs `direct`: ~15–23 percentage points on `sparse`/`spaces`), because `paint.rs.in` unconditionally indexes `styles[flow.style(i)]` on every blank cell and packs `follow_text` facts on every visible cell instead of Rust's short-circuiting control flow. `research.md` quotes only the friendlier original layout (+25.6% sparse, +35.8% hidden), omitting worse relink medians (+30.2%, +43.5%). Heap allocations match `prior`, though `lines` futures remain +88 B over shipping (1,640 vs 1,552 B) and K text grew +424 B.

4. **K can run much faster with `no_alloc`/`no_trap` intact.** Every certified `no_trap` export still pays a fallible status + `out: *mut u32` ABI and Rust `.expect()` on every cell. Direct scalar returns for `no_trap` exports, cross-language LTO/inlining, or batching cell/gap runs in K—paired with lazy style lookups—attack both bottlenecks without weakening guarantees.

**Verdict:** **Keep and revise** as an experiment (95,232 matrix cases, 256 schedules / 4,554 cancellations, and 6/6 fault catches establish solid baseline correctness); **no language sub-RFC yet**—do local repairs now and a later optimization pass.
- **Required fixes:** Tighten `restore_gap` to `1<=result<=6`; separate or type `css_words!` per domain; report both link layouts in `research.md`.
- **Later experiments:** Direct-return ABI for `no_trap` exports, batched K transitions, and lazy adapter fact-gathering; justify a language sub-RFC only if coarsened units still hit ergonomic or parity limits.

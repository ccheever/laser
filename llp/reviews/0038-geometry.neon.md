# LLP 0038, Line geometry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of line geometry in K, its Rust controls and the initial evidence. LLP 0038 records the revisions.
**Input:** Laser-Geometry.wEzm6w/panel/geometry.txt, SHA-256 062f7f66f13bc92f7fa84ccc7c14b05c98d00fcd1075bc2c16865a7f0d3083c1

**Verdict: Revise** (keep experimental; do not withdraw or promote).

**Correctness & Ownership**
Behavior is well-tested (156 release tests in normal and forced modes, 19,346 Unicode cases, and 65,536 bit-tuple checks matching `LayoutUnit` rounding, saturation, and NaN rules). Ownership is clean: Rust retains all memory and shaping; K takes scalars, returns value records, and allocates nothing in replay (the +8 B `full` peak over `ship` is inherited from `prior`). However, the 184/184 safety approvals prove only `no_alloc`/`no_trap`, not floating-point equivalence.

**Syntax & Ergonomics**
K’s lack of saturating float-to-int conversion and named rounding forces manual clamping, `f64_to_js_i32`, residual checks, subtraction-spelled negative literals, and wrapping arithmetic (`+%1`/`-%1`) to satisfy Lean—though the strict guard `n > -2147483648` already restores ordinary arithmetic across all 187 sites. Six adjacent `f64` parameters in `paint_geometry` and raw `u32` alignment codes invite argument-order bugs; output records are clean.

**Performance & Comparison Critique**
K loses all 12 `section` replays by +42% to +69% against `ship`, `prior`, and `aligned`, yet is open on 10/12 against `call` (`#[inline(never)]` Rust). Thus, non-inlining and ABI overhead drive most of the penalty, with ~7–10% residual arithmetic cost on `single` and `ordinary`. Two caveats weaken the apparent wins: (1) `section` reconstructs `ship` and `prior` using `matched.rs`, not shipping code; (2) K’s `walk` (-15.5% to -29.9%) and corpus wins over `ship` are inherited from `prior`. This port actually regresses `walk` vs `prior` by +7–8% on `ordinary`, `center`, and `end` (by dropping cached converted vertical metrics), regresses `layout` (3/12 vs `ship` and `aligned`, 4/12 vs `prior`) and `one` (6/12 vs `ship`, 2/12 vs `aligned`, up to +17.1%) around aligned fast-path calls, and leaves `full` mostly open because preparation masks geometry cost.

**How K Can Beat Both**
While retaining `no_gc`/`no_alloc`/`no_trap` and exact NaN semantics: (1) restore cached converted `(height, baseline)` for uniform paragraphs in `walk.rs`; (2) fuse `place` and `paint` on the fast path when `used` is precomputed; (3) batch geometry across lines or move the walk loop into K to amortize ABI calls; (4) enable cross-language LTO inlining and native Arm64 `frint*`/`fcvtzs` lowering.

**Blockers**
*Continued experimentation:* land the strict-guard and literal cleanup, restore uniform-metric caching, and relabel reconstructed `section` baselines.
*Replacing Rust:* clear regressions in `section`, `layout`, `one`, and `walk`; inconclusive "open" cells failing affirmative parity; unproved FP postconditions; and +1,296 B code growth.

**RFC vs. Port Improvements**
Prioritize **port improvements** (coarser boundary, fusion, caching). Evidence does not yet warrant a language RFC: ABI granularity dominates, and ordinary arithmetic already certifies. Revisit a saturating-conversion RFC only if codegen still lags after batching and inlining.

# LLP 0038, Publishing inline rectangles — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed publication port and preliminary measurements. LLP 0038 records subsequent changes, tests and decisions.
**Input:** Laser-Rectangles.7g4x0W/panel/rectangles.txt, SHA-256 174fbd34ce92fffd9796bb8ff0cd35a77ba24b81b1dd98243403f75557d02481

**Disposition:** Hold as an experiment; do not adopt. Shipping Rust stays.

**Adoption Blockers:**
1. **Incomplete, noisy data:** Only preview timings competing with builds are attached; `direct`, `mapped`, `aligned`, `call`, `abi`, `forced`, `walk`/`one`/`full`, and relink runs are missing.
2. **Performance regressions:** Preliminary `layout` timings show K is 3.0%–17.9% slower than `ship` on 11/12 inputs and 0.7%–4.8% slower than `prior` on 10/12, despite `section` taking <2% of layout time.
3. **Coverage and telemetry defects:** `coverage.csv` reports zero `publish_rect` calls in `capture` and 8/12 `boxes` inputs, zero `empty`/`missing`/`skip`/`nonmatching` in measured layouts, and identical call counts for `walk` and `layout`—indicating broken instrumentation since `walk_line_ranges` should not publish pieces.
4. **Unverified integrated edge case:** Distinct parent/child ordinals (`position != part`) are untested end-to-end.

**Correctness, Ownership & Scheduling:**
- **Correctness:** `raw_trunc` and `i32_to_f64(end) - i32_to_f64(x)` exactly match `LayoutUnit` truncation and saturating subtraction (`f64` represents all `i32` differences exactly). Rejecting NaN `left`/`right` on `RECT_ATOMIC` matches `prior.rs`, which eagerly evaluates `text()`. However, `RECT_EMPTY` with `removed != 0` and `final_position != 0` returns `bad` (panicking in `next()`) whereas `prior.rs` skips it; prove or assert `fragments.is_empty()` for culled boxes.
- **Ownership:** `Leaf::Box(usize, usize)` repurposes `box_index` as a line-local member key without a newtype (`MemberKey`), risking silent wrong-index bugs if a `Leaf` ever escapes its unpublished line.
- **Scheduling:** Replacing recursion with `loop` in `next()` prevents stack overflow on consecutive removed empty boxes, but still performs unbounded, unbudgeted O(N) work in one `EmitPieces` step.

**K Authoring, Rust Comparisons & Beating Rust:**
- **Cost & Comparisons:** Packing a 104-byte `RectSource` and returning a 48-byte `InlineRect` across a 1-row `SlabView` ABI per rectangle adds marshalling overhead exceeding the arithmetic. Inside K, `raw_trunc` branches before `f64_to_js_i32`, and `width` round-trips `i32 -> f64 -> i32`, whereas `matched.rs` compiles `as i32` and `saturating_sub` to ARM64 `fcvtzs`/`sqsub`.
- **Beating Optimized Rust:** Hoist the K boundary above the per-rectangle loop: publish an entire piece or line in one batched SoA `SlabView` call, amortizing FFI and enabling auto-vectorized truncation/subtraction while preserving `no_alloc, no_trap` certification. Keep dense keys (`direct` will isolate their gain).
- **Justified Language Changes:** Add certified saturating `f64 -> i32` and saturating `i32` subtraction intrinsics to emit `fcvtzs`/`sqsub` directly without branches or FP round-trips. Defer record-by-value ABI or enum syntax changes until `direct`/`aligned`/`abi` controls justify them.

**Concrete Tests:**
1. **Integrated ordinal divergence:** Culled parent with leading text and a bidi-split non-culled child (`fragments.len() >= 1`), asserting `position != part` and identical output/credits vs `prior.rs`.
2. **Integrated missing/removed/NaN paths:** End-to-end `EmitPieces` tests for `RECT_EMPTY` (removed and retained), `RECT_MISSING` (mismatched generation), and `RECT_ATOMIC` with NaN run coordinates.
3. **Invariant & telemetry checks:** Assert `walk` records zero `publish_rect` calls; fuzz `publish_rect` vs `prior.rs` across `±2^25`, `±inf`, subnormals, and `i32::MIN`/`MAX` differences.

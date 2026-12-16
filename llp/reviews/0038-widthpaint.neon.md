# LLP 0038, Width-only painting — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial integration experiment and timing results. The proposed change to the tuning guidance was summarized in the packet. See LLP 0038 for revisions and retests.
**Input:** Laser-WidthPaint.SOLp9f/panel/widthpaint.txt, SHA-256 e02f84c60624d609adce07c297c14da058fa8492024939881da078313aa638db

**Substantive issues (most serious first):**

1. **Parity deficit vs. equivalent Rust (Performance):** While cutting `miss_captures` by 19.7% and allocations by 56% vs. `initial`, this is a Rust-only host patch. Given the same patch, `matched` Rust beats K by 4.6%–9.8% across miss/width workloads (`width_captures` +8.9%), while end-to-end `captures` is `open` (-1.9%). Zero-miss controls `width_rtl` (+13.6% vs. ship) and `width_spaced` (+32.8% vs. ship, +17.6% vs. matched) expose substantial K overhead unrelated to painting.
2. **Malformed `Line` invariant (Correctness/Ergonomics):** Adding a `width_only` flag to `PaintJob` returns a `Line` with empty visuals, relying purely on caller discipline in `width_after_miss` → `minimum_line_width`. Any future read of visual fields will silently misbehave.
3. **Unnecessary work retained (Performance):** `width_only` still allocates `Vec<Slot>`, computes `text_item`, vertical extents, alignment, and `start_visual`'s `keep_spaces`, `prefix_spaces`, and `justification_edges` before stopping, then constructs a `Line` in `finish`. Leaving `try_paint_simple_ltr` active also retains visual work when that fast path triggers.
4. **Coupled arena ownership (Ownership):** Gating on `job.releases.is_none()` entangles width measurement with `PaintJob::drop` arena-retirement semantics rather than cleanly separating measurement from visual buffer ownership.
5. **Unverified host shortcut (Verification):** Lean's 951 proofs cover K only; this Rust host patch is unverified. Equivalence to full painting (e.g., soft-hyphen displacement, rounding) rests only on two unit tests and replay digests.

**Decision:** **Revise** (keep experimentally; do **not** replace shipping Rust—parity fails on primary width workloads). Replace `width_only` and the partial `Line` with a typed width-only return or a dedicated slot-free width accumulator.

**Helping K beat Rust (keeping guarantees):** `forced` vs. regular K is `open` everywhere, so check elision is not the bottleneck. Diagnose the zero-miss regressions (`width_rtl`, `width_spaced`), enable LTO/inlining across small `@export_abi` calls (`place_line`, `paint_geometry`, `intrinsic_run`), and move contiguous width accumulation into K over reusable scratch buffers (`no_alloc`, `no_trap`) to eliminate `Vec<Slot>` and FFI churn.

**General language change justified?** **No.** The gaps stem from host/K boundary cost and wasted host state-machine work, not missing K syntax or semantics.

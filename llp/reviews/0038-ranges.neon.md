# LLP 0038, Cached source ranges — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached source ranges port, research and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Ranges.8Acny9/panel/ranges.txt, SHA-256 4a3ad15aba35953977cea8d6f8c7906b27844b12d0f5643b8408d9780a0e3f44

**Recommendation: Revise** this experimental section (retain only behind experimental isolation after blocking fixes; **do not adopt**). Unifying LTR/RTL cluster mapping in K simplifies `fast.rs` and recovers 4.4–5.6% over `prior` on `layout`, but it fails performance parity against both `aligned` and `ship` and leaves an unsafe ABI gap.

**Blocking corrections & counterexamples:**
1. **Unvalidated `GlyphCursor` provenance:** All eight fields are public across the ABI, and `glyph_positions` only checks `offset <= cursor.stop <= rows.len`. Concrete counterexample: calling `glyph_positions` on ≥2 rows with `GlyphCursor { next: 0, stop: 2, valid: 1, ..Default::default() }` passes every entry guard, skips `ix == stop` for the first two glyphs, bypasses cluster ordering and `mapped_range`, and silently emits `span = 0` with `valid = 1`.
2. **Performance parity failure:** K is 23–46% slower than `aligned` and 10–39% slower than `call` on 8/12 `section` inputs; 4–29% slower than `ship` on 6/12 `layout` inputs, 9–31% on 7/12 `one` inputs, and +6.3% on narrow corpus `96 layout` (plus +2.0–2.8% behind `aligned` across all corpus `layout` widths).

**Source semantics & ownership:**
Cluster-to-next-greater-key semantics match shipping Rust, and Rust cleanly retains `Vec` ownership with no loan across yields. However, the `hi - lo == sources.len` fast path assumes `sources.len` equals the exact UTF-8 scalar count of `text[lo..hi]`; any mismatch on multibyte text silently misindexes `sources` by byte offset. Cluster lookahead (`while stop < rows.len`) and `advance_cells` also leave runtime unbounded despite 64-glyph output windows. Lean certifies only 223 portable no-alloc/no-trap sites (128 omitted/forced natively), with no proofs of termination, source semantics, or float equivalence.

**Syntax & ergonomics:**
The 9-argument positional ABI, manual `u64` span bit-packing, and 48-byte mutable cursor are brittle. `if first > key: return bad` in `mapped_range` is a Lean-driven artifact obscuring the true invariant (`first <= key - lo`).

**Tests & benchmarking:**
The 256-subset oracle and NaN/Inf stress tests are strong, but miss forged cursors, mismatched `sources.len`, and non-uniform source shifts in full `layout`. In benchmarks, `walk` and corpus `full` (prepare+walk) never exercise `glyph_positions`, while `section` substitutes `matched.rs` for `ship` and excludes scratch zeroing and `Vec` construction—hiding the exact per-run overhead penalizing short lines.

**How to beat both safely:**
1. **Eliminate windowing and double-copy:** Add typed write-only record output (`edit out: Slice[PlacedGlyph]` or a compact output record) targeting `Vec::spare_capacity_mut`, removing the 768-byte per-run stack zeroing, the second Rust unpack/push loop, and `GlyphCursor` itself (closing the provenance hole).
2. **Optimize K codegen:** Hoist `sources.len == 0` and `rtl` out of the glyph loop, drop the redundant inner `ix >= rows.len` check, and use SWAR leading-byte counting in `advance_cells`.

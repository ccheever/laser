# LLP 0038, Paired glyph searches — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paired implementation and preliminary replay results. See LLP 0038 for revisions and retests.
**Input:** Laser-GlyphPlans.sIZJg4/panel/glyphpair.txt, SHA-256 84991435ffda0764e02e7b8b2049f78ddec2b4fcd931c88bac4e04b616eda41c

**Verdict: Withdraw** the paired implementation from the experimental overlay. **No production adoption** on this evidence.

**Performance & Rust Comparisons:** Pairing fails on its own premise. Even in Rust, `matched` (paired search) is *slower* than shipping Rust (`ship`) on 5 of 6 replay jobs (`whole_captures`: 77.6 vs 65.17 µs; `all_captures`: 115.41 vs 100.03 µs; `all_ascii`: 20.15 vs 15.92 µs), likely because checked indexing (`gs[a]`, `gs[b]`) loses `slice::partition_point`’s bounds-free probing. Paired K fails to clear the repeat noise band against `initial` K on *all* 6 jobs in `queries.txt`, while trailing `ship` by 46–74% and `matched` by 33–64%. Removing `tiny.lsrk.in` was right—it failed to separate from `pair`.

**Ergonomics, Syntax & Ownership:**
- `line_source` calls `laser_line::cache_plan(...).unwrap()`, introducing a panic path on ABI/fuel failure.
- `&self.glyphs` is loaned across the boundary as `SlabView[Glyph]` even when `!plan.reuse` never reads `rows` (`other_captures` trails `ship` by 74%).
- `CachePlan` flattens mutually exclusive `Cached`/`Shape` states into 7 fields with dead zeroes instead of a sum type.
- K’s `fuel`/`no_trap` requirements force a 33-iteration loop, explicit `+%` wrapping, `as_u64` casts, and redundant guards (`half>n`, `a<left`).

**Semantics on Arbitrary Inputs:** `cache_glyphs` matches `glyph_range` on unordered/RTL inputs when guards pass, but any guard failure silently returns `0..0` (`empty`) instead of signaling an error. Unlike `cache_rank`, `cache_glyphs` omits a `u32::MAX` overflow check on `a+1`, relying implicitly on `a < rows.len <= u32::MAX`.

**Verification Limits:** `CacheSearch.lean` proves `pairedRanks` over abstract `Nat` predicates returning `Option`; it does not verify K source, `u32` wrapping, `rtl` predicate inversion/swap, `cache_policy`/`cache_plan`, silent `0..0` fallback, Rust `partition_point`, or FFI/codegen.

**Specific Test Gaps:** Integrated benchmarks, release tests, and unordered regressions are incomplete. Add tests for:
1. Unordered arrays with `n > 8` (current tests for `n >= 9` are monotone).
2. Inverted ranges (`lo > hi`) and `u32::MAX` clusters in `paired_matches_both_rust_probes`.
3. Non-reuse (`!reuse`) `line_source` cases with empty/unordered glyphs and a `wide` fallback seam.

**Outperforming Rust:** Single-run `line_source` calls (mostly ≤2 glyphs) cannot amortize FFI/loan/bounds-check overhead against inlined Rust. Realistic upside requires coarser-grained batching (resolving a whole line/flow per K call) or cross-boundary inlining with bounds-check elimination.

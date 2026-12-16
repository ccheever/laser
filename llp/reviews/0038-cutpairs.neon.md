# LLP 0038, Paired cut checks and LLP 0038.008 — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the guarded experiment, its first timing run and Draft LLP 0038.008 before the direct comparison revision. See LLP 0038 for the retest and dispositions.
**Input:** Laser-CutPairs.Es3NC7/panel/cutpairs.txt, SHA-256 257856a55e8a018b698649b13926fcf365a9c76fbf05b609a009c70a555a2fbb

**Exact3 Paired Cut Checks — Verdict: Revise (keep experimental; do not adopt)**
Integrated parity is unresolved, and direct cuts trail shipping and matched Rust (`cuts_captures` +55.7%/+43.0%, `cuts_spaced` +53.1%/+71.6%, `cuts_ascii` +30.7% vs matched). Worse, `cuts_rtl` regressed +151% vs ship and +167% vs initial despite zero key calls—likely `#[inline]` code bloat on `cut_safety` from the FFI path.

- **Correctness:** The test compares `cache_cuts` (last-equal index) against `slice::binary_search_by_key`, whose index on duplicates is unspecified; they only agreed by mask coincidence on `[4, 4, 5, 5, 5]`. Also `range.start as u32` truncates without bounds checks (unlike `glyphs.len()`). Lean proves model equivalence, not native code or `std` search agreement.
- **Ownership & Ergonomics:** Rust retains capabilities, endpoint rules, and `SafeBits` dispatch (matching `AllUnsafe` twice), lending views per segment. Reusing `cache_glyphs` forces `u64` widening, `rtl: false` dead branches, and `valid` sentinel plumbing.
- **Beating Rust with guarantees intact:** Per-segment checked FFI cannot beat a 15-instruction inlined Rust loop. Move the segment/line-cut loop (or batched cut queries) into K to amortize crossings, specialize a `u32` `<=` search (no `u64` widening or `rtl` branch), and leverage K's `no_alloc`/`no_trap` proofs to elide per-iteration checks in codegen—extending the allocation-driven wins already seen in `width_ascii` (-16%) and `width_mixed` (-24%).
- **Changes/Tests:**
  1. Add duplicate-key tests with distinct bits per equal index (e.g., `[4,4,5,5,5]`, mask `1<<2`) and specify last-equal semantics rather than `binary_search_by_key`.
  2. Outline the FFI call out of `#[inline] cut_safety` and re-benchmark `cuts_rtl`.
  3. Prototype batched K cut checks and a specialized `u32` `<=` search.

**RFC LLP 0038.008 — Verdict: Revise (hold; withdraw if `u32 <=` removes the need)**
- **Soundness & Cost:** Requiring `exprValueFitsTy` on prior `hyps` with `src ≠ dst` avoids the untrusted-tag trap, but mirroring exact hypothesis order between Lean and the Rust witness producer is brittle, and extra `hyps` add solver/replay cost for a narrow `u32 -> u64` rule motivated only by `cache_cuts`'s awkward `lo+1` reuse.
- **Changes/Tests:** Defer until `cache_cuts` is refactored. If kept, generalize to all unsigned widenings under one proved lemma, verify `dropVar` runs before appending the bound, add a Lean/Rust witness-order differential test alongside the RFC's four negative tests, and cap verification-time regression.

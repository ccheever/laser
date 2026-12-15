# LLP 0038, Revised paired cut checks and LLP 0038.008 — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the revised experiment, timing results and proposed withdrawal of the widening rule for this port. See LLP 0038 for the completed suites and subsequent adapter control.
**Input:** Laser-CutPairs.Es3NC7/panel/recheckcuts.txt, SHA-256 f0975ece5684d21fc3d3318afb298d7e7bdf716f32a4e261165629fe797809c5

**Recommendation:** **Keep** the experiment (non-adopted; finish full suites); **withdraw** LLP 0038.008.

**Correctness/ownership:** Borrowing is sound (transient slices, length-checked wrapper, zero allocations). Lean proves parity with two modeled probes, but both K and `matched` Rust now hard-code `rustc`'s unguaranteed duplicate-key `binary_search` schedule, creating toolchain-upgrade fragility.

**Ergonomics/syntax:** Direct `u32` comparisons cleanly eliminate the widening workaround and RFC need. However, K still requires a `0..<33` fuel loop, four explicit `return invalid` branches per iteration, and `valid`-bit fallback plumbing purely for verification.

**Timing vs. Rust controls:** Direct K beats previous/guarded K, but still trails `ship` and `matched` on primary cut microbenchmarks (`cuts_captures` +33%/+33%; `cuts_spaced` +26%/+39%) and `width_spaced` (+19%/+8%). `cuts_rtl` regresses +58% vs `ship` despite zero K calls, implicating `cut_safety` `#[inline(always)]` bloat/branching. Comparing `rustabi` splits the gap: ~22–25% is FFI/ABI crossing (`rustabi` vs `matched`), while K's loop adds up to 14% (`cuts_spaced` vs `rustabi`).

**Beating Rust safely:**
1. Amortize FFI: batch consecutive cut checks per immutable run (or move the segment-selection loop into K), preserving borrow lifetimes and zero-allocation proofs.
2. Eliminate per-iteration `invalid` branches via loop invariants and exit at `n == 1` outside the loop.

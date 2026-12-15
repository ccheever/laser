# LLP 0036.003 initialized output, revised trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/guard.txt, SHA-256 c39e61559ba6c67d08a06d9701629fdb30fe37e910ad9b4cd56f1cf6b588b639

**Blockers**
- **Index narrowing**: Compare the unnarrowed index against `written` (with `written < cap` before incrementing) so out-of-range indices cannot truncate to match `written`.
- **Rust commit safety**: Check `vec.len().checked_add(n)` and `n <= limit` before `set_len`; ensure `limit == 0` never dereferences spare pointers.
- **Emitter trust gap**: The separate Lean proof does not verify the C emitter; any missed `Return`, `FixedArray` store, or alias compromises Rust memory safety.
- **Zero-return ambiguity**: Returning `0` conflates failure with empty output, limiting general producers.

**Restrictions & Ergonomics**
- Fixed `(Slice[u8], edit Slice[u64]) -> u32` signature, no helper forwarding, and no wrapper reservation push capacity sizing onto callers.
- Mandatory per-store `idx == written && written < cap` checks on Lean-approved sites may block Clang from vectorizing the 8-wide ASCII fill.

**Test Recommendations**
- Synthetic IR tests for holes, overwrites, overclaims, underclaims (`0 < ret < written`), and partial writes returning `0`—all must trap or publish nothing even when Lean-approved.
- Dirty spare memory on traps/errors under ASan/UBSan/Miri, `limit == 0`, `limit == u32::MAX`, `vec.len()` overflow, and stale-namespace link failure.

**Rust Comparison**
- Comparing `append` K against initialized K with identical sizing isolates zeroing, not parity with a `Vec::with_capacity` + `push` Rust control.
- The K adapter pays `text.chars().count()` (~324 ns) upfront, whereas fused Rust uses `text.is_ascii()` (63 ns) and `match_indices('\r')`. Guarding sizing with `is_ascii()` (exact `len + 1`, 1 ns short-circuit on non-ASCII) removes that self-inflicted penalty.

**K Speedups (Same Guarantees)**
- **Drop `all_ascii` pre-pass**: Grapheme breaks are causal; stream ASCII 8-byte blocks directly, then on the first non-ASCII byte seed `History` from the prior ASCII byte and resume the general loop.
- **Emit `restrict`** on the hidden C output pointer to aid Clang optimization/vectorization.
- **Fast-path `< 128`** in the general loop to skip `TABLE` lookups.

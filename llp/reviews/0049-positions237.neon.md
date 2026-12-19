# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/positions237.txt, SHA-256 eb4dcbb16346c9dcb7db581e595f4577e83a683208d3e4d6d96aa18b6952588b

**Draft Assessment (No Ratification)**

**Blockers:** None. The rejection-sampled cyclic Latin square shuffle fixes the low-bit bias, and `results.py` verifies exact slot balance across placements 0 and 1. Revised prose matches the reported medians/quartiles, and the keep/revise/withdraw decisions are well-supported for same-author transfer without shipping claims.

**Rust Comparison Challenge:** Comparing K’s mandatory out-of-line scalar calls against `fast`/`ordered` Rust conflates specification overhead with codegen quality. Meanwhile, these Rust controls (`#[inline(always)]`, `target-cpu=native`, raw-pointer-to-slice exclusivity) are idealized microbenchmarks, not shipping Rust, which often pays for cross-crate boundaries, bounds checks, and conservative aliasing.

**Advice — How K Could Beat Rust with Identical Guarantees:**
1. **Pure-value helper contracts:** Prove leaf equivalence once, then allow verified inlining and store-to-load forwarding without altering observable behavior.
2. **Verified SIMD and predication:** Extend the concrete leaf/loop refinement to NEON vectorization (for `lift`) and branchless `csel`/unrolling (for `repair`).
3. **Exploit static proofs:** Leverage K’s proven view disjointness, exact lengths, and minimal 16-byte frames to eliminate runtime alias/bounds checks where Rust/LLVM remain conservative.

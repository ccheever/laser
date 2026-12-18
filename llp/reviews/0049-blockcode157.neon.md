# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode157.txt, SHA-256 147876de0f21dbdf658ffb7832a8cc17e9ed6153b0bae3f83b6b95514aa9a333

**Correctness & Trust Gaps**
- **Unverified dataflow (`dispatch.lean`):** `Index.decode`, `Step.decode`, and `Route.decode` read arbitrary `atPc ws p` without proving dominance, reachability, non-clobbering, or route completeness. `Index.count` assumes `lo ≤ hi` as an unproved premise; `Jump.ok` trusts `labels` and `routes` from Rust.
- **Unlinked models (`refine.lean`):** `refinement` proves equivalence only between two hand-written Lean interpreters (`walk` vs. `portable`), not the linked binary or ARM64 ISA.
- **Axiom audit gap (`entry.rs`):** `#print axioms covered` checks the generic lemma, not the instantiated `destinations{pc}` theorems.

**Likely False Acceptances**
- **`walk` register-31 bug (`refine.lean`):** `put` prepends `(d, cell)` without checking `d < 18` or `d != 31`. Writes to `XZR` (`d = 31`) are stored and later read back by `get s 31` instead of zero.
- **Unallocated 32-bit `MOVZ` (`decode.rs`, `dispatch.lean`):** Masking `0x7f800000 == 0x52800000` ignores `hw` bit 22; `hw ≥ 2` is architecturally unallocated yet decoded as `0`.
- **Weak `scalar()` gating (`source.rs`):** Unlike `program()`, `scalar()` omits single-function, facet, and check-site checks, relying implicitly on `State::initial`.

**Challenging the Rust Comparison**
Comparing an unproved, fixed-ABI, unsafe NEON `hit` body (lacking its sorted-input precondition) against safe Rust is skewed. Fair baselines require inlined, `target-cpu=native`, slice-split/SIMD Rust across varied `used` lengths, where LLVM inlining can beat an ABI call boundary.

**Speed Without Weakening Guarantees**
1. **Precompile `.olean` modules:** Stop re-elaborating `dispatch.lean`/`model.lean`/`refine.lean` via `include_str!` every query.
2. **Interval+stride proofs (`dispatch.lean`):** Replace Cartesian `sums` enumeration with O(steps) congruence/interval bounds.
3. **Share continuations (`refine.lean`):** Memoize post-`csel`/join states instead of duplicating subtrees and brute-forcing `2^n` inputs in-kernel.

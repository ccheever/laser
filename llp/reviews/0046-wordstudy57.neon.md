# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wordstudy57.txt, SHA-256 dd36fef1dbfe5aa7d20efe04e755acd49e44d677ab777c4a093d73ef6a40b139

**Challenging the Rust Comparisons**
Both Rust comparisons are skewed. Against shipping Rust, `RegSet::len` is synthetic: `compute_liveness` runs 4-word `union`, `difference`, and equality, never `len`. The zero-copy win (0.56×) relies on an uncontracted, pinned-layout view of `RegSet`, while the safe `words()` copy loses (1.29–1.40×). Against optimized Rust NEON, K loses by 9–12% (120 vs 84 linked bytes) not necessarily from `ldr`×2 vs `ldp` alone, but from `umov` vs `fmov` and per-iteration `tail(i)` bounds checks in K’s wrapper. To beat Rust with equal guarantees, K needs a contracted zero-copy word boundary, direct register-pair ingress for both `Q` and `X` files, and hoisted loop guards so the verified kernel matches Rust’s loop density.

**Ranked Next Steps**
1. **Arm64 non-writeback `LDP` (`Q` and `X` pairs) — Strongest next step.**
   Algorithm-agnostic register control: `ldp q` matches Rust NEON; `ldp x` unlocks scalar 4-word `compute_liveness` ops without SIMD-to-GPR stalls.
   *Challenge:* Arm64 forbids `Rt == Rt2` (UNPREDICTABLE), and overwriting the base (`Rt/Rt2 == Rn`) invalidates later loads. Validator and Lean decoder must reject both, model `imm7` scaling (16-byte `Q`, 8-byte `X`), and reuse 16-byte chunk tracking cleanly.
2. **`Slice[u64]` fixed and inline implementations.**
   Preserves 64-bit word alignment/type fidelity and replaces `read_u64_le` matching with native word indexing.
   *Challenge:* Duplicates view plumbing across IR validation, C codegen (`len < 4u`, `const uint64_t *`), and Lean proofs without fixing Ibex3’s `RegSet` layout contract. Unify byte/word footprint models to prevent proof and disk bloat.
3. **Alternatives:** Add `fmov` and hoist loop-invariant slice guards in `total` before widening to 64-byte batches; otherwise wrapper overhead masks load-pair gains.

**Evidence Requirements**
- Diff full linked `total` loops (not just the kernel) to isolate `ldp`, `fmov`, and guard costs.
- Add negative Lean/LLVM tests for `ldp` aliasing (`Rt == Rt2`, base clobber), bad offsets, and word-length traps (`len == 3`).
- Benchmark real `compute_liveness` ops over a contracted `#[repr(transparent)]` view, reporting proof latency and artifact disk delta separately.

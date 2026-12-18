# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodcode149.txt, SHA-256 41aebb9c2b0b6dc4f7010ddecd55719aebe0e9f25fca9aa38320cce5f15a42d8

**Verdict:** Sound core extension (`umull/2`, `umlal/2`, `Slice[u32]` prefixes, 7-bit byte cursor) with clean Lean proofs and verbatim client/consumer reuse, but three concrete implementation/test gaps and an overstated Rust comparison need attention.

### Soundness & Correctness
- **ISA & Lean model (`machine.rs`, `MachineResult.lean`, `MachineLemmas.lean`):** Encodings (`2ea0c000`, `6ea0c000`, `2ea08000`, `6ea08000`), `Q`/bit-14 dispatch, volatile-register checks, and pre-write operand sampling for tied registers match Arm64 semantics. `Lanes.product`, `pack_product`, `lower32`, and `upper32` prove exact 32×32→64 widening without extra axioms.
- **Prefix & marshaling (`support.lean`, `MachineResult.lean`):** The 7-bit per-view byte counter checked before increment (`offset + stride ≤ size ≤ 64`) prevents cross-view carry even on dual 64-byte `Slice[u32]` views. Little-endian `pack32` matches `portable`'s `band 0xffffffff` / `>>> 32` extraction.
- **Composition (`proof.py`, `Traversal.lean.in`, `Worker.lean.in`):** Client byte-identity is enforced; both workers discharge `Actual fuel x y = some (dot x y)` under the original `x.length < fuel` bound.

### Findings & Minimal Deciding Tests
1. **Untested `Slice[u32]` runtime bounds guard (trust boundary):** `reads`, `proof.rs` (`guarded_bytes`), and `render` are updated, but both workers' K loops guard `a.len - i >= 4` / `16` before calling `acc`, so no test exercises the C-emitted guard when `bytes/8 ≤ len < bytes/4`.
   *Deciding test:* Linked call to 16-element `acc` with `len = 15` (and 4-element `acc` with `len = 3`), asserting guard rejection.
2. **Counted-loop `Cast` omission (`portable.rs` `Body::counted`):** `visit` recurses only on `Local` and `Binary`, ignoring `PureExpr::Cast`. A counted loop referencing `as_u64(u32_local)` fails to capture the local and errors with `"uninitialized u32 read"`.
   *Deciding test:* `Slice[u32]` leaf with `for _ in 0..4` accumulating `as_u64(a[0])`.
3. **Linked & semantic test gaps:** `direct.rs` only checks `--proof-input` JSON; `linked_trial.py` only runs `laser check` on `umlal.lsrk`. Missing: linked high-bit (`0xffffffff * 0xffffffff`), 64-bit wrap, aliased `acc(a, a)`, mixed `Slice[u32]`+`Slice[u64]`/`u64` views, and Lean `Equivalent` checks (not just syntax parsing) for tied-register `umlal`/`umull2`.

### Benchmarks & Speedups
- **Challenge comparisons:** `sable_score` tracks scalar `ochre` (~68 ns at 341; ~1,087 ns at 4,096), indicating unvectorized Rust; `coral_score`, `sable_tuned`, and `coral_tuned` are the real baselines. `fused` (4-elem `Four`) is ~2× slower than scalar K because 8 GPR↔SIMD moves per 4 multiplies dominate. `short` (16-elem `wide`) hits 1.75× over `ochre` and 1.01× of `coral_score` at 4,096, but at 341 its CI (`0.775–0.806`) dips below 1.3×, at 17 triples it regresses 1.25×, and at 32,768 all vectorized arms are memory-bound (~1.00×).
- **Guarantee-preserving speedups:** (1) Unroll `wide`'s K loop 2× to halve `tail`/branch overhead; (2) interleave the `#32` `ldp`s with the first four `umull`s; (3) add a 4- or 8-element scalar-returning tail block to fix the 17-triple regression; (4) closing the ~12% gap to `coral_tuned` at 4,096 requires keeping vector accumulators live across iterations without per-16-element `umov` reductions.

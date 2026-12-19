# LLP 0049.017.010.003, Operand order in public entries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/commfinal222.txt, SHA-256 f0b5a737ddb02e70cb3b5224e4d21277a9252b82a95657d05dffccb1a113587e

**Verification Review (No Ratification)**

No concrete soundness blockers or material regressions appear in the revised Lean model, linkage checks, or tests, though the **pending full test rerun** remains a verification gate before sign-off.

- **Soundness & Normalization:** `MathOp.commutative` explicitly excludes `.minus`. `E.arrange_eval` and `Trace.arrange_run` prove semantic preservation for any `Cmp` by induction using direct `BitVec` commutativity lemmas, independent of `E.order`'s `ctorIdx` comparator. Exact-first checking via `Decidable` `Or` preserves the fast path.
- **Offsets, Guards & Effects:** `Trace.arrange` only rewrites `E` expressions; it never reorders `.read`/`.write`/`.zero` nodes, alters offsets, or swaps branch arms. `checked` independently verifies `Trace.guarded []` on both `spec` and `actual.map Trace.erase`, preserving `bounded` and `statusZero`.
- **Linkage & Controls:** `run` pins both ARM64 `add` encodings (`0x0b090100` vs `0x0b080120` at `words[5]`) and verifies exact linked bytes for `rust_mix`/`small_mix` via `--require-linked-entries`. `tests.rs` covers malformed controls (reordered loads, wrong stores/operands, swapped subtraction, flipped `cbnz`/`cbz`, mismatched linked word 0) and the 128-path budget.

**Challenging the Rust Comparison & Path to Beat Rust**

`matched.rs` is an `unsafe` raw-ABI control, not shipping idiomatic Rust (which carries slice bounds/panic paths or wrapper overhead). Matching LLVM's 12-word leaf via hand-authored `.lsrm` demonstrates parity, not a compiler advantage.

To beat shipping Rust with the same guarantees, K should leverage its proven ABI invariants (disjoint views, `no_alloc`, `Trace.guarded` non-emptiness) directly in codegen—automatically eliding bounds/alias checks, hoisting loads, and laying out hot/cold continuations across larger, multi-block kernels where safe Rust cannot prove disjointness or non-emptiness without `unsafe`.

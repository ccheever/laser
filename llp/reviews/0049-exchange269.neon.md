# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchange269.txt, SHA-256 a8486c9faca9c53238cad99dbeff7189f4f0ebc9020fc261ee4b7b8ecff76f90

### Blockers & Semantic/Control Gaps
1. **Brittle, non-general proof architecture:** `Exchange.lean` hardcodes literal PCs (`70, 76, 30, 2, 80`), registers (`2, 11–16`), and constants (`128, 512`), and relies on `rfl` over concrete image words. Even `reordered` only handles one hand-rolled swap (`71 ↔ 72`). This cannot scale to whole-packet or compiler-pass verification.
2. **Disconnected state projection:** `project s heap` quantifies over an arbitrary `heap` disconnected from `d.log.mem`, drops `d.q` (vector bank), and discards flags. While sound for these 10 scalar/control words, it provides zero memory or SIMD refinement.
3. **Missing controls in `run.py` & truncated packet:** `--ultra` is optional, leaving the transfer unexercised in default runs. `Pause.sound` is truncated in the packet, so its termination/step-budget proof cannot be independently verified here. Also, `run.py` pins `Isa.lean` by git commit, but does not verify `Exchange.lean` has zero `sorry`/axioms independently of `UltraTrial.lean` (though `#print axioms` transitively covers used theorems).

### More General Solution
Replace per-block `rfl` lemmas with a generic symbolic-execution / relational-refinement tactic parameterized by a `StateRefines` relation (linking `d.log.mem` to `Arm.S.m`, GPRs, and eventually SIMD). Prove instruction-level equivalence between K's `Route`/`Mixed` semantics and `Arm.Isa.step` once, then compose basic blocks automatically via `Together.thenDo`.

### Concrete Tests
1. **Wraparound/underflow:** Test `s.r 12 = 2^32 - 1` (32-bit wrap) and `s.r 14 = 0` (64-bit underflow on `-128`) in both interpreters.
2. **Dependent-swap negative control:** Guard that `turn a 76 77` (reordering `r 16` shift/add) breaks equivalence.
3. **Runner tamper test:** Verify `run.py --ultra` rejects an injected axiom in `Exchange.lean`.

### Challenging the Rust Comparison
Comparing a 10-word, scalar-only, interpreter-to-interpreter equivalence against optimized shipping Rust is premature: Rust delivers whole-program memory safety, LLVM optimization, SIMD, and hardware execution, none of which are validated here.

**How K could beat Rust with the same guarantees:** Use Lean-verified aliasing and bounds invariants to emit proof-carrying A64 with bounds checks eliminated, custom loop fusion, and verified SIMD scheduling—achieving native speed while providing an end-to-end machine-code refinement guarantee that Rust/LLVM cannot.

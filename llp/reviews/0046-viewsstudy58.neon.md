# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsstudy58.txt, SHA-256 2480f4b99f0980fc34a41811c7c9cb84f73a09897f4c0879fa7692371af344e7

**Challenging the Rust comparison**
Shipping Rust (`-O3`, fat LTO) inlines `RegSet([u64; 4])` with static bounds, zero call overhead, and likely LLVM NEON `bic`/`orr`. A per-instruction Rust→K call doing ~16 scalar ops will likely lose to ABI marshaling (4 slice headers, 8-word return) and 4 repeated prefix checks. To beat Rust with equal guarantees, K must shift the boundary: (1) move the backward loop—or fused successor unions, transfer, and change-test—into K to hoist bounds checks; (2) add NEON `bic.16b` so 256-bit ops take 2 vector instructions instead of 4 scalar ones; (3) use `inline` blocks with explicit registers to avoid LLVM spills across 16 live words.

**Design: mixed views, guards, BIC, 8 results**
Replace `Program`/`File`'s single `base`/`bytes`/`loads` with per-parameter descriptors (`Scalar | View(bytes, elemBytes)`), tracking active `bases` and per-view load masks. Map each scalar and view word to disjoint indices in `w : Nat → Word`; universal quantification over `w` proves arbitrary immutable overlap without layout assumptions. Emit independent element-count guards for all views before any load, preserving the untouched-output short-input contract. Add scalar `bic` (preferring `bic.16b` where vectorized) and raise `arity` to 8 (`x0..x15`, `Nodup`), keeping `leaf` within ABI limits.

**Evidence & alternative boundaries**
Measure real operand/edge frequencies (`exc_targets`, `succs`, high registers) on M and D. Benchmark unchanged Rust, hand-tuned NEON Rust, portable K, per-instruction K, and loop-owning K in-process and end-to-end. Verify identical live sets, generated C, and synthetic exception/high-register cases.

**Failure modes, compiler & disk costs**
Risks: clobbering a base before all its chunks load; omitting a view's guard; `x0..x15` exhaustion (4 bases + 8 outputs + temps); and mistaking kernel equivalence for whole-binary soundness. Costs: larger symbolic state (more input words, 8 outputs) slows Lean proofs and counterexample search, while `inline` duplication and richer certificates grow compile time and disk footprint.

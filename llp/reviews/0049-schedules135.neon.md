# LLP 0049.014.002, Schedule proofs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedules135.txt, SHA-256 020e372b73f59e90d2dbf3a15f7aa1779739322c2fa9a2ff0422ae23f5d4ed9f

**Assessment of LLP 0049.014.002 (Do not ratify)**

The RFC targets a real bottleneck in `SlideProof.lean` and `ScanArm.lean`: hand-stepping `tick` and naming states (`s1..s19`) couples proofs to register allocation and instruction order. A reusable fragment stepper over `Arm.step` is sound and preserves the trust boundary.

**Feasibility & Risks**
- **Oversold reuse:** Stepping removes boilerplate, but reusing an unchanged application proof across independent schedules is brittle. Changing unroll factors, loop state (e.g., keeping vs. rematerializing `zeros`), countdown placement, or load/store interleaving breaks loop invariants and aliasing (`shared`/`fresh`) proofs.
- **Reduction blowup:** Symbolically reducing 20+ vector ops (`Q`, `combine`, `modular`, `save`) over symbolic `Heap`/`Views` will stall on bounds guards and yield fragile terms that miss lemmas like `combinePrev` under reassociation.
- **Metric & scope risks:** Per-schedule hints are still manual proof edits. Optimizing proof ergonomics on a `test_only` link also risks deferring real blockers: `construct` (looping/slicing callers) and production link selection.

**Simpler Sound Approach**
Skip multi-exit fragment evaluators and untrusted hint plumbing. Build a small verified basic-block stepper (stopping at branches/returns) that computes register/memory deltas and discharges bounds via `simp`/`omega`, paired with a lanewise `BitVec` normalizer (`ac_rfl`). Use an explicit ~15-line schedule adapter to map concrete PCs and live registers onto the shared spec (`Prefix.readResult`).

**Frozen Rust Comparison**
The frozen benchmark is a decisive loss: K matches natural Rust at HD (~1.00×) but trails tuned Rust and libyuv by 1.56–2.08×. This RFC does not narrow that gap, which comes from dependency depth (four serial `v3` adds vs. narrow prefix trees or `tbl`), not missing NEON instructions.

**Making K Faster Without Weakening Guarantees**
1. Gate production selection of verified `.lsrm` schedules (like `jade/tree.lsrm`'s `uaddl`/`uaddw` tree and `ldp`/`stp` pairing) on `ConnectedTo`.
2. Extend the caller model to sliced loops (`construct`) to hoist per-row checks and cut call overhead.
3. Trim ABI/spill overhead (`x19`/`x20`) and expose low-depth vector idioms in the compiler so authors choose fast schedules without compiler edits or `unsafe` escapes.

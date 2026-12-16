# LLP 0047, Compiler alternatives — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/directions70.txt, SHA-256 c4cf0e854f1859c93adb7e0280f1d55cd74537f4a7baaea4f26c73a65b3d5ff9

**Framing & Rust Critique**

LLP 0047’s three-axis split (discoverer, fact source, checker) still assumes a C-FFI leaf boundary where K re-validates flat slices and races LLVM on micro-scheduling. The measurements falsify that premise: on the solver loop (`rows_whole`), hand Arm64 barely ties safe scheduled Rust (0.3–4%, two intervals crossing 1), proving LLVM already schedules flat loops well. Meanwhile, beating shipping Rust (`live_kwhole`, 25%) merely shows flat layout beats rebuilding; against prepared (`live_internal`, 4.4–5.2% slower) and compact (`live_tuned`, 2.0–3.6% slower) Rust, hand Arm64 *loses* end-to-end. The real tax sits outside the leaf: conversion, five stack arguments, repeated validation, and the `clean` scratch scan.

To beat optimized Rust with *equal guarantees*, K must exploit what Rust’s borrow checker cannot safely express: cross-slice value invariants (`graph[i] < n`, aligned offsets, zeroed scratch) carried across module boundaries as Lean-checked proof tokens. Safe Rust must either pay runtime checks/re-scans or drop to `unsafe`.

**Seven Materially Different Approaches**

1. **Proof-Carrying Representation Capsules** *(breaks schedule-vs-proof)*
   - *Bet:* Deleting boundary validation and conversion beats micro-scheduling. Constructors mint linear/loan tokens carrying Lean witnesses (`ValidGraph`, `ZeroScratch`) that erase downstream checks.
   - *Experiment:* Fuse `valid`+`clean` into construction on Ibex3 liveness and `swaps`/`chain`; benchmark end-to-end vs `live_internal` Rust.
   - *Kill:* Fails to beat prepared Rust by >3% or requires workload-specific compiler rules.

2. **Lean-Verified C/NEON Intrinsic Synthesis** *(breaks schedule-vs-proof)*
   - *Bet:* Let agents synthesize C/NEON intrinsics for near-instruction control, discharging memory safety and functional equivalence in Lean over a tiny C subset while Clang handles regalloc and scheduling.
   - *Experiment:* Synthesize NEON-C for `solve` and the 3-word counterexample; verify Lean obligations and compare vs `rows_whole` and scheduled Rust.
   - *Kill:* Clang trails hand Arm64 by >2% or C-subset semantics exceed the Arm64 graph’s TCB.

3. **Proof-by-Reflection Schedule Rewrites in Lean**
   - *Bet:* Agents emit algebraic/layout rewrite scripts checked by Lean reflection from portable K to vector ops, avoiding arbitrary machine-graph verification.
   - *Experiment:* Express the 3-word decrement move and `solve` fast-path fusion as reflected rewrites; confirm the flag-clobbering edit fails.
   - *Kill:* Checking exceeds 2× ordinary build time or cannot express `swaps`/`cycle` cursor hoisting.

4. **Checkpoint Bisimulation over the Arm64 Graph**
   - *Bet:* Prove coarse relational simulation only at pass/row boundaries (`v0/v1`, edited slices) in Lean, leaving intra-block schedules unconstrained.
   - *Experiment:* Prove row-boundary bisimulation for `solver.lsrm` and the three holdouts, testing legal vs illegal 3-word edits.
   - *Kill:* Effort exceeds one agent-hour per 100 words or breaks under register renumbering.

5. **Symbolic Certificate Replay in Pilot** *(breaks schedule-vs-proof)*
   - *Bet:* Replace brittle static span rules (failing at byte 588) with a bounded Rust symbolic executor emitting small bitvector/arithmetic proof terms checked by a <500-LOC Lean kernel.
   - *Experiment:* Close the 17 solver and 10 holdout open spans plus the 3-word counterexample.
   - *Kill:* Generation exceeds 100 ms/routine or fails at `chain` loop-header merges.

6. **Spec-Level Algorithmic Specialization** *(breaks schedule-vs-proof)*
   - *Bet:* Biggest wins come from agent-discovered algorithmic upgrades (pass-1 zero-scratch elision, active-row worklists) proven equivalent to portable K in Lean, without touching asm.
   - *Experiment:* Prove a first-pass-fused sparse solver equivalent to `carry.lsrk` in Lean; run via existing K/Clang vs `live_internal` Rust.
   - *Kill:* Equal-algorithm Rust ties within noise on both apps.

7. **Invariant-Staged Partial Evaluation** *(breaks schedule-vs-proof)*
   - *Bet:* Eliminate two-program drift by staging portable K against validated invariants (aligned strides, fixed lane widths) into straight-line C/Arm64 with residual Lean obligations.
   - *Experiment:* Stage `carry.lsrk` and `swaps.lsrk` with `valid` specialized away; compare code size and speed vs `rows_whole_k` and scheduled Rust.
   - *Kill:* Code bloats >2× or recovers <15% of the 22% gap to `rows_whole`.

**Top Two & Composition**

Select **#1 (Proof-Carrying Capsules)** and **#2 (Lean-Verified C/NEON Synthesis)**, keeping portable K as fallback and Rust in production. Together they attack both measured losses: #1 is the only path that beats *prepared* safe Rust on equal guarantees by erasing cross-boundary checks and scans, while #2 delivers near-instruction control without a new backend or brittle asm verifiers.

*Combine:* Layer **#1 + #6 + #2** (verified boundary tokens → proven algorithmic upgrade → verified C/NEON leaf), optionally using **#5** to automate #2’s local bounds proofs.
*Do not combine:* **#2 with #4 or #3** (duplicates TCBs across C and Arm64 graphs), or **#4 with #5** before measuring how many checks #1 simply deletes.

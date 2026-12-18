# LLP 0049.016.006, Upper vector registers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bankcode145.txt, SHA-256 d891807ea3c31e8b1c2b3dd99141548e3e2e06bb8456b1a4d3c8663dc632bca0

**Correctness & Proof Boundary**
Lean and Rust bank checks are mostly sound: `MachineResult.lean` replaces the blanket `d < 16` guard with `File.put` (`d < 16`), `File.putV`/reads/`storeMask` (`volatileV`), and `locationOK` on inputs/outputs; `proof.rs` validates clobbers before `1u32 << n`. Two gaps remain:
1. `machine.rs` checks `admissible()` on `ModularLanes` *before* `add.remap(&self.registers.v)` but not after, missing the RFC's post-binding check.
2. `vector_bank.rs` omits `0x3dc00000` (`LDR Q`), `0x6e30a800` (`UMAXV`), `0x0e043c00` (`UMOV.S`), and non-zero lanes of `0x0e013c00` (`UMOV.B`). The `ibex` test fails only in the frontend parser (leaving `v31.` unmutated) and never inspects emitted registers.

**Code vs. Decision Test**
Incomplete. The lane transform proves `live`/`windows` (0 copies, 8 distinct registers, 4 deferred `stp`s), but shows **no** bitmap-scan linked verification, backedge copy audit, baseline `low` byte-preservation hash, second-Clang build, or paired timing results. Retention criteria are unmet.

**Rust Comparison & Faster K**
`matched_apply` is a weak baseline: `step::<8>` forces 8 `vld1q_u32`+ALU ops before 8 `vst1q_u32` stores rather than letting LLVM interleave or emit `ldp`/`stp`, and assumes unverified non-aliasing in `from_raw_parts_mut`.
For faster proved K:
- In bitmap `pair`, use 4 independent accumulators (`v0`–`v3`, merged post-loop) to break the two-deep `uadalp` dependency on `v0`/`v1`.
- In the lane loop, overlap next-chunk `ldp`s with current `stp`s using spare high vectors to hide load latency while preserving packet proofs.

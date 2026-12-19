# LLP 0049.017.012.000, Several source steps per visit — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/groupcode230.txt, SHA-256 75ac247c380ea2d64d2e96aff7b181fc3bd4b2b57ffd5f0788519225748a7297

**Compatibility blocker.** `Sums.reduce` collects additions before `E.arrange` removes bitwise identities. Consider `total = i +% (total +% cells[i])` versus machine arithmetic `(i ^ 0) +% (total +% sample)`. The old normalizer removes XOR-zero and matches. The new collector sorts the opaque XOR after the sample, then simplifies to `total +% (i +% sample)` versus `i +% (total +% sample)`. Structural equality fails. Normalize children before collecting sums and add this regression test.

**Additional acceptance regression.** `Group.sums` represents even a singleton carry as `arg + 0`. Seven successive self-doublings expand that frame to 511 nodes versus 255 from a bare argument. `Frame.ready` rejects it. Unchanged machine ceilings do not imply unchanged proof coverage. Eliminate singleton padding and replay the previous corpus.

**Soundness.** No false acceptance identified in the supplied model. Natural remainder equality, strict progress, sample stability, ordered memory events and arbitrary physical decompositions are convincing. The theorem establishes sufficient conditions for modeled equivalence. Completeness is unsupported. Rust’s `Fresh` also admits register comparisons and zero immediates that Lean subsequently rejects. Align diagnostics and update the stale NZCV comment in `model.lean`.

**Controls.** Mutate LO/HS polarity, overwrite the compared register after CMP, reuse consumed flags, substitute an earlier sample after a store, omit one accumulator at an odd exit, and test zero-event bodies with and without progress. Include positive controls for valid saved comparisons and wrapping carries.

**Performance.** Compare paired, randomized placements against equally unrolled, independently accumulated optimized Rust with identical access ordering and ABI. Report unrestricted vectorized and fused Rust separately. No shipping analogue is established. Try scheduling independent index calculations and ordered loads ahead of dependent arithmetic where the trace permits, then sweep accumulator count and tail layout. Measure integrated handoff, uncertainty, code size and memory separately from proof cost.

Packet-only review. No ratification.

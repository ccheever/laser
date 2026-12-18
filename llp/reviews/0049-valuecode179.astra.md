# LLP 0049.017.010.003, Following values across register choices — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuecode179.txt, SHA-256 4713fb6d2b5263b50e6201959a4a8745cfb8f5d0b77dacca06c53f33547797e0

**Material findings**

- `both` checks decoded permission roots for reads only. Writes, paired stores and publication compare effective addresses. Existing address-based write permissions may suffice, but the stronger root-preservation claim is unproved. Require matching roots or explicit permission transport.
- Willow’s stride counterexample proves two different successor addresses, yet never tests rejection by the new checker. Prove the 96-byte variant violates the proposed back-edge invariant and exhibit the differing second-tile write trace.
- `independent` defaults to true for new actions. Replace the wildcard with an exhaustive whitelist. Environment independence alone cannot establish absence of observable actions.
- Willow’s `summarize()` defaults to `tile`, and its reported order statistics are dispersion bounds. Select `values` explicitly, validate complete paired rounds, and report paired uncertainty for both isolated and integrated measurements.

**Proof assessment**

Source-step induction, bounded target prefixes and universal cut validation look sound for terminating executions. Preserve that qualification. The changed Willow frame is correctly checked separately. Require actual caller authorization for x9/v4. Keep runtime placement and separation obligations explicit. Publication remains justified through `Wide.End` and `Edit.Agrees`.

**Performance**

Recovered K versus u32 Rust remains unresolved at 0.990–1.024. Saved K consistently loses to flags. Willow timing is pending. Verify balanced Rust loop placements, compare native-CPU optimized Rust alongside the existing controls, and record integrated memory costs.

Try `subs left,left,#1; ccmp pc,len,#2,ne; b.lo loop`, followed by an explicit completion check. This removes one hot conditional branch while retaining capacity, bounds and publication semantics. Prove both exit paths before timing.

**Recommendation:** retain the experimental library and existing production selection.

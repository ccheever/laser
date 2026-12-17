# LLP 0049.000, five starts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory design review before results. Each seat received the identical prompt and draft through the measurement plan, common brief, directions and sealed first transfer. Builders never received the reviews.
**Input:** SHA-256 721fbc303ae5ba8f535c89a7bfc2125c5566bdd7442c1dbdca4447127655d735

**Direction — Test the cost of moving an abstraction boundary. High confidence in the falsifier, moderate confidence in the optimization.**

1. **One additional falsifier.** After freeze, have the evaluator implement `unfold` by calling the existing `unfold` twice on runtime-sized slices that overlap by one word. The last decoded word of the first slice becomes the seed of the second. Stop on first failure. Include a decoded zero at the boundary and a bad input immediately beyond it. Compare against the original on every observable result. Account for handwritten proofs, repeated checks, register transitions, trusted assumptions and refusals. This exposes where the architecture puts the work of recovering and lending overlapping storage over time.

2. **Round two.** Advance an idea when it demonstrates a concrete advantage and the evaluator can name a plausible general repair for its most consequential failure. Record the predicted improvement, costs and a result that would refute the explanation before revision. Preserve first failures. Reserve a structurally different holdout that exercises the same obligation, with a fresh author and no further tuning. A repaired example alone earns no generality credit.

3. **Challenge the baselines.** Give optimized Rust and expert assembly the same algorithmic opportunities, alias facts and validation duties. Report unrestricted and x9-constrained results separately. Assembly establishes an achieved time, not a ceiling. K could exploit checked disjointness to retain validated graph bounds across every solver pass, then accumulate SIMD change masks for both columns and reduce once per pass. Verify that the linked loop eliminates redundant checks and preserves self-edge read order. Give Rust the same strategy before attributing a win to K.

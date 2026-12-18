# LLP 0049.019, Incremental line fitting — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev152.txt, SHA-256 95cfc34ccc560492912b9e81c4ee020abfe3b5af10d21dec67053b36a3988e4c

**Try the revision in development.** Reusing the existing call cutpoint is a smaller, more defensible intervention than introducing a synthetic branch.

Two issues could invalidate it.

- **Destination overlap.** Both implementations suppress postconditions when the destination occurs in an argument. Inspect the lowered `n=step(n,offer)` first. If it writes directly to `n`, the required premise never exists. Use a fresh result temporary followed by the ordinary checked assignment.
- **Certificate indexing.** Lean filters certified postconditions and failed substitutions. The builder translates the entire hint or none. Establish that their ordered premise lists coincide before emitting positional certificates. Lean also computes `cutOk` independently of `reqOk`. Verify that a failed precondition prevents downstream deletion.

**Minimum fix.** Snapshot the original premises, generate existing certificates unchanged, then append derived goals and their explicit two-index certificates separately. Never call `prove_goals` with the augmented list as both hypotheses and targets.

**Tests.** Require both original probes to reach 4/4 with unchanged controls. Exercise direct and temporary destinations, missing and reordered postconditions, failed entry proofs, corrupted indices, sibling dependencies, reverse orientation, arithmetic overflow and cap boundaries. Check whole-function acceptance and emitted instructions.

**Rust comparison.** Rust may already eliminate the redundant argument and midpoint fallback. Inspect optimized assembly before attributing any gain to proof transfer. K’s next opportunity is proving midpoint bounds and halving directly, eliminating fallback branches while preserving safety and logarithmic progress. Measure the complete operation against equally optimized Rust.

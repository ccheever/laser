# LLP 0049.017.010.003, Following values across register choices — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuefinal179.txt, SHA-256 47b6d98c2d08086851cd1758473bbfcf94092407448fba3c75ad0120b8a50f1e

**No remaining material errors identified in the supplied changes.**

- **Proof.** The explicit action whitelist, physical read-root requirement and address/value-based write permissions are consistent with the stated semantics. Resetting progress after target-only steps is conservative. The simulation remains qualified to terminating source executions.
- **Willow.** The specific scratch frame satisfies the stated volatile-register bounds. The stride counterexample now establishes both rejection under the proposed invariant and fuel, and a concrete second-tile write divergence despite identical success publication.
- **Replay.** Fresh build directories and before/after dependency checks address the reported stale-import scenario within the stated scope. They establish no cross-build reuse guarantee.
- **Rust fairness.** Separate native objects and the supplied linked-address tables demonstrate all four pairwise loop-placement combinations against each recovered Rust control. The paired bootstrap intervals describe within-image uncertainty, without establishing variability across independent builds or sessions.

The supplied excerpts support these conclusions by inspection. I did not independently replay Lean or the benchmark harness.

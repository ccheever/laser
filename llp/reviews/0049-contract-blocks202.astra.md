# LLP 0049.017.011, four-input writers, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the four-input trial.
**Input:** Laser-Ibex3.M7rKdG/panel/blocks202.txt, SHA-256 09b89982ba7206f1cb56d6baa1055b3b3ebe1e58ec1bf6648f3bab75e57da6e0

**1. The mixed regression is decision-relevant.** At 4,096 inputs, every placement’s mixed interval lies above 1 against both previous K and Tuned, for isolated and integrated execution. At 17 inputs, integrated cancelling pairs also cost 13.6–15.7% more than Four. Include these short-input losses alongside the large-input table.

**2. Arm order is confounded with alignment.** In `paired.c`, `113 ≡ 1 (mod 8)`, so the source offset is exactly `(5 + turn + task) % 8`, while arm rotation is `(turn + task) % 8`. Every launch repeats this coupling. Block resampling cannot quantify its effect. Independently randomize balanced arm orders across blocks while preserving matched inputs, offsets and crossover pairs. The reported intervals describe repeated execution of this fixed corpus.

**3. Strengthen the optimized Rust challenge.** The supplied Four and Ordered writer disassemblies have identical hot-loop instructions. Their timing differences provide little evidence about volatility costs. Gale’s weaker history guarantee cannot explain its append advantage where double cancellation never occurs. Benchmark Gale with both cancellation writes retained and inspect generated code. Shipping Rust remains unassessed.

**4. Proof and controls.** I found no contradiction in the supplied cache invariant, replay composition, capacity window or decreasing rank. Both mutations distinguish the intended failures. Add a control for incorrectly accepting double cancellation when the third word hits the old top. With capacity eight, `1,2,3,4,7,7,4,4` preserves the final live prefix under that mistake but changes the vacated cell and ordered history.

**K optimization to test.** When the first pair appends and `second == third`, consume three inputs immediately. Keep the paired store, advance the destination by one word and cache `first`. Extend the existing pair prefix with the no-write pop proof. This avoids restarting and reloading the third input while preserving every ordered edit. Measure mixed workloads first, then rerun both execution modes.

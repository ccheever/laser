# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/induction78.txt, SHA-256 2e9943435e3101e2720294abcdabc1c863f9c7b03a1730ca8ac6f52df5eeb26f

**Recommendation — keep `Visit` unchanged.** Treat induction and repeated traversal as refinements of its monotonically decreasing counters. The proposed immediate-parent-debit restriction is too narrow for the unchanged handler.

### Minimal rules

- Represent ascending induction by `(limit − index) / stride`. Establish exact division, unsigned ordering and width at entry. Require positive remainder before ADD. A comparison grants positivity only on its unequal edge, with both operands and the flag or XOR result intact on every incoming path. Disable ordinary nonzero-index grants for ascending clocks.
- Separate the resettable local remainder from a persistent aggregate counter. Prove local remainder never exceeds aggregate fuel. Debit both on each step. Only aggregate fuel enters `Visit`. Carry a single-use reset entitlement through intervening instructions and joins, rejecting any path that can duplicate it or bypass payment.
- Generalize child initialization to a validated interval `[lo, hi)`. The solver already checks contiguous, even edge boundaries covering the edge view. Descending rows consume these intervals in reverse order. Prove the unvisited prefix plus current remainder fits the pass quota. This yields `passes × edges/2` handler iterations, avoiding a potentially prohibitive rows-times-edges bound. Preserve immutable edge length independently of reused `x8`.

Check widened products and total weighted cost before execution. Keep cursor displacement, access width, alignment and view provenance independent of fuel. Test bypasses into XOR consumers, repeated resets, stale limits and nonzero interval starts.

### Evidence and performance

Resource verification establishes bounded work and permitted accesses. It does not establish convergence, correct carry reuse, exception masking or unchanged scratch on rejection. Differentially check status and both output arrays against the portable solver, including exhaustion and invalid inputs.

The existing 2.2–2.4% deficit warrants inspecting generated code and separating adapter, validation and solver costs. This adapter has no timing evidence.

For a subsequent optimization, specialize the first pass using validated zero `after` and exclusive scratch ownership. Each row writes once, so omit its old `after` loads and XORs, accumulating new values directly into the existing uses-seeded reduction. Give Rust the identical specialization. Measure paired integrated timings, uncertainty, code size and memory across short and long solves against specialized and shipping Rust. Retain Rust pending demonstrated parity.

# LLP 0049.019, Incremental line fitting — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linecode152.txt, SHA-256 929e9434b2c44e993a09ee6f628f915a405746663c02306b7d847a21c5ea3f32

**Verdict:** No blocking soundness defect found in the supplied change. Two issues deserve correction before landing.

1. **The self-reference test is inconclusive.** Replacing index 18 with 19 produces `invariant + conclusion`, which generally fails even if the checker incorrectly exposes the conclusion. Replace the entire certificate with `(fcg ((19 1)) 1)`. Also test a second projected goal that could be proved from its sibling alone.

2. **Deduplication is order-dependent.** Given `x≤limit`, followed by `r≤x` and `r<x`, both projected bounds survive. Four progressively stronger bounds can exhaust the budget and suppress another useful invariant. Keep the strongest candidate per coefficient pair before applying the four-fact cap. Test both premise orders.

**Index alignment:** `i` comes from the surviving prefix and `j` from the enumerated full hypothesis list. Both refer to the original context, matching Lean’s `afterCall` structure when certified postconditions and substitutions agree. The prefix-length guard correctly handles `filter_map` omissions. Rust verification alone cannot establish that Lean retained identical premises.

**Missing evidence:** Require an actual Lean-enabled test run. The corruption test silently skips without the executable. Add coverage for multiple postconditions, rejected substitutions, nested loops, and existing workload mask regressions. Measure witness growth and verification time, including repeated calls near the context cap.

**Performance:** Proof transfer establishes no speed advantage. Compare parameter-free and explicit K against equivalent optimized Rust and shipping Rust using paired timings, uncertainty, memory, and generated code. Safe opportunities include eliminating certified redundant bounds checks and unnecessary argument passing where optimization survives lowering. Keep Rust until workload-level parity is established.

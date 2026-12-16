# LLP 0038, Dense run widths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same dense run draft, code, proof model and first timings. See LLP 0038 for revisions, additional tests and final results.
**Input:** Laser-RunLoans.vM67tq/panel/runloans.txt, SHA-256 4317ba990636cdd6cfede3a7d76d97ced3132ae52402d68e714882a901ccedc6

**Verdict — retain experimentally, keep shipping Rust, and proceed to the next section.** The dense algorithm looks sound under its stated preconditions. Adoption remains blocked.

### Blockers

- **Verification gap.** The supplied `dense_run_survives_reentrant_paint_without_sharing_a_cursor` lacks `#[test]`. Confirm registration and demonstrate execution in ordinary and forced K. Instrument the test to establish that the outer cursor reaches `Ready` before paint, retains validation afterward, and nested queries validate independently. Matching outputs alone cannot establish reuse.
- **Correctness contract.** `intrinsic_dense` trusts a separately established invariant. Verify that every eligible `Joining` variant satisfies the reference policy, since `step` never examines `s.joining`. Add differential cases for dense runs with empty cells, partial fit, leftover ink and malformed extents. Lean establishes conditional rank and mask equivalence, leaving the validator-to-call connection and floating-point computation outside that proof.
- **Performance.** Neither primary exercises density. Captures segments lose 8.45% to shipping Rust, spaced loses 6.89% to matched Rust, and both integrated comparisons remain unresolved. ASCII’s −62.64% versus previous K coexists with +19.57% versus matched Rust and +10.71% versus local Rust. These findings preclude adoption.

### Follow-ups

- **Ownership.** The retained `&CachedRun`, immutable backing storage, synchronous native calls and fresh nested cursor form a credible lifetime argument. Preserve those constraints. Document that `rewind` clears search position while retaining validation.
- **Delay.** The proof bounds aggregate validation work, without establishing profitability or worst-request latency. Delayed K loses 41.93% to eager on `many64`, yet wins 13.97% on `few`. Sweep thresholds against query density, rejection, eviction and tail latency. Benchmark optimized Rust with identical policies.
- **Beating Rust.** Isolate wrapper inlining, inspect generated instructions, and test vectorized full validation plus specialization for all-safe, unspaced dense runs. Preserve exact accumulation order and refusal semantics. Compare each optimization against equally optimized local Rust, then remeasure integrated costs.
- **Syntax and ergonomics.** Named shorthand helps, but repeated positional ABI arguments and Boolean result combinations invite mistakes. Try a typed borrowed request and explicit outcome variants with verified zero overhead. **No language RFC yet.** Establish a recurring limitation that library or generator changes cannot resolve.

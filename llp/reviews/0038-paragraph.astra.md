# LLP 0038, Paragraph widths and trimming — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of paragraph preparation, Rust controls, verification limits, tests and measured costs. LLP 0038 records the outcomes.
**Input:** Laser-Paragraph.HZ1Fhf/panel/paragraph.txt, SHA-256 c84fccfa5b2b7f7201e44dbe08e2e8c7695d06dd078a30b26a2d111ee7974a2c

**Verdict — Keep and revise the experimental path.** Continue porting, retain shipping Rust, and record the performance gaps in LLP 0038. No language change should block the next section.

1. **The optimized Rust comparison needs strengthening.** `aligned` inherits K’s staging, batching and output initialization costs. It is a useful matched control, but an independently optimized Rust implementation could fuse classification with accumulation and avoid `resize_with` initialization. Benchmark that implementation alongside `aligned` and shipping Rust. K wins zero isolated comparisons against `aligned`, loses churn by 15.1% and 13.3% across layouts, and establishes no integrated direction. Also report the promised direct `solo` versus `ship` comparison. The supplied tables report K versus `solo` instead.

2. **Fix batching before optimizing arithmetic.** Churn costs roughly three times prior Rust preparation in isolation. Its styles differ in `lang` while sharing whitespace and spacing. Batch by measurement-relevant properties, retaining actual style identity in `SAME_LEVEL_TEXT`. Add a workload alternating genuinely different spacing and whitespace to expose residual overhead. Specialize undecorated batches to avoid staging two 64-element edge arrays. Measure batch-length distributions and inspect generated code for redundant initialization and surviving guards. Preserve floating-point operation order.

3. **Exercise the callback boundary explicitly.** The 556 differential schedules use synthetic advances and omit `isolated_steps`. Add a yielding hyphen shaper that consumes varying credit, with cancellation immediately before, during and after shaping. Compare callback order, remaining credit, release state and exact outputs. Test merged equivalent styles across a `BreakSpaces` boundary with differing style IDs. The 147 safety proofs do not establish these semantics.

4. **Improve the interface without expanding syntax yet.** The 15 positional arguments and interchangeable numeric slices invite mistakes. Introduce a named checked wrapper grouping inputs, prefixes and trim outputs. Preserve disjoint synchronous loans. Investigate a sub-RFC for propagating validated slice-length relationships through guarded branches, using the eleven previously unproved checks as a concrete compiler regression case.

5. **Correct memory reporting.** Reconcile the stated 17 inputs with the benchmark’s 19. Record total stack high-water use alongside the 1,280-byte scratch, 128-byte future growth and 112-byte scheduled heap increase.

**Progression gate:** Existing evidence supports continued experimentation. Block on demonstrated correctness or ownership failures. Reserve performance optimization for the integrated pass and require affirmative per-workload parity against optimized and shipping Rust before adoption.

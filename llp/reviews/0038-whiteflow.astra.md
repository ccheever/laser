# LLP 0038, Whitespace and text cells — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Whitespace.7y5Hni/panel/whiteflow.txt, SHA-256 b4280cea9a459cdc5698f9e4953b2b058f41c811b7103872bf1917cc8d09a9b4

**Recommendation — revise and retain experimentally.** This is a meaningful port of the real paragraph job. Keep shipping Rust and continue experimentation once the ownership and correctness gaps are closed.

### Correctness and ownership

The 32-byte row is defensible. Wide source endpoints and style indices preserve deferred conversion failures, and the byte-length admission guard bounds raw row indices. Sparse atomic references avoid transferring ownership into K. Assert the ABI layout, scalar masks, tag assignments and one-to-one atomic correspondence explicitly.

CRLF handling appears faithful, including consuming an invalid-style LF without consulting its style when CR starts a decision. Within an existing run, CR and LF remain separately charged probes. The distinction between previous visible character, last emitted space and adjacency correctly handles transparent boundaries and source-bearing empty boxes. Deferring interior edges until the decision commits also looks sound.

The principal gaps are failure and suspension evidence.

- Test invalid styles after committed output, during failed probes, inside leaf-box checks and across checkpoints. `apply` panics before accounting for the completed prefix on fault. Compare failure ordering and observable work state against Rust.
- Exercise empty and oversized output buffers, malformed resume states, exact capacity boundaries, nonidentity sources exceeding `u32`, and atomic-heavy paragraphs.
- The supplied `Work` lacks `uninterrupted()`. Verify the actual implementation and compare checkpoint traces, beyond total polls and residual credit.
- Drop owning `Preparation` at every reachable suspension, checking payload destruction, arena retirement and retained allocations. Synchronous K loans look appropriately scoped.

Uncharged lookahead and leaf scans permit long individual polls. Stress million-row transparent stretches. Public `BidiControl(char)` also admits whitespace scalars, potentially producing repeated quadratic lookahead. Test that case and consider caching the next visible index.

### Future size and performance

The inline wide await is a credible contributor to growth from 792 to 1,456 bytes. Confirm with narrow-only, inline-wide and cold `Box::pin(wide_collapse(...))` builds. Box exclusively on the exceptional branch. Measure enclosing preparation size, stack high-water, allocation and cancellation, using a reduced test threshold to exercise fallback. The synchronous 1,024-byte decision buffer should be measured separately.

The provisional gains largely track representation and batching. Paid brackets beats prior Rust by 19%, yet loses 7.7% to fused Rust. Full brackets loses 18.6% to shipping while essentially matching prior. Neither establishes a K advantage. Complete both link orders, retain duplicate controls and report uncertainty per workload. Measure clean and incremental builds, verification, linking and binary size against equivalent Rust.

### Ergonomics and optimization

Explicit loans work well. Repeated named arguments, integer flags, manual packing and duplicated ABI constants obscure invariants. Prefer generated typed decisions and a verified initialized-prefix writer. Profile compact hot columns, vectorized admission, redundant row loads and fused publication with checked ownership. The 829 safety sites provide useful evidence, but establish no output-equivalence theorem. Retest every optimization against independent shipping outputs and optimized Rust controls.

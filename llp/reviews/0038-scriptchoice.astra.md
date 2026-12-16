# LLP 0038, Ordered script selection — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Scripts.Cts1nv/panel/scriptchoice.txt, SHA-256 79974cd28a7ed2cb59448aac8e7116095e34a0b5cdeb7246e04c1a32980e35a8

**Recommendation: Keep the experiment, revise LLP 0038, and defer adoption.** The implementation looks faithful to Exact3. The preliminary measurements show substantial performance gaps against optimized safe Rust.

### Correctness and ownership

The intersection preserves the older list’s order. In-place compaction is safe because the write position never overtakes the read position. Saving `first` before the transition preserves the previous winner when the intersection empties. Output pairs overwrite only consumed rows, including the maximum case of 128 closures. The 23-choice bound has strong inventory evidence.

Distinguish Unicode `Script::Inherited` from bracket inheritance explicitly in the LLP. `specific` excludes Inherited, Common and Unknown, while their specific extensions can still constrain choices. A closer inherits only from an opener in a completed run. Its own primary script determines commitment. The implementation preserves these distinctions.

Rust retains ownership of output, stack and persistent state. Both mutable K borrows end before suspension. The transition helper makes the loops readable and the proof manageable. Packing three representations into words remains the principal ergonomic cost. Named masks and shifts would help. No language change is warranted.

### Refusal and scheduling

Document `SCR_BAD` as invalidating both mutable buffers for subsequent use. Numeric validation permits duplicate IDs, arbitrary list order and fabricated commitment flags. That is reasonable for an internal producer with documented invariants. The safety proof establishes neither table provenance nor semantic equivalence.

Stopping before subsequent closers preserves the dependency on completed output. Charging the first cell separately, limiting the window and charging the remaining cells together appears sound, provided `uninterrupted()` excludes the next yielding charge. Its definition is absent from the supplied material.

The highest-value additional tests are:

- Exercise a 23-element list at offset 233 and reject the same list at 234.
- Assert exact scripts and committed bytes for `a(א)` and a specific-primary non-ASCII closer, with each closer crossing a window or checkpoint boundary.
- Compare poll-by-poll progress against prior across all starting balances, including pool exhaustion and mismatched nested brackets. The displayed balance test checks eventual results and cancellation, without asserting identical poll counts.

### Performance

Aligned Rust isolates the packed kernel. Fused Rust is the stronger adoption comparator. Preliminary section medians put K **78.6% slower on marks, 69.6% slower on overflow and 46.3% slower on early** against fused. Both Rust alternatives match K’s allocation savings. Earlier ports also confound integrated comparisons against shipping Rust.

To beat fused Rust, investigate precomputed ordered extension lists with membership bitsets, coalesce repeated projected inputs while retaining original indices and charges, and eliminate redundant scratch initialization where proven safe. Profile tiny windows around closers first.

Complete the paired two-link measurements, include native stack costs, and require affirmative parity evidence on every primary workload before adoption. Keep Rust shipping wherever results remain unresolved.

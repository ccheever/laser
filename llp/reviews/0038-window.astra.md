# LLP 0038 and 0038.000, Exact3 line breaking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/window.txt, SHA-256 958b9eb292bc66ade12b07f4740b9d835c24b009f33998e518ad3d6c316f4015

1. **Checkpoint correctness needs stronger evidence.** `opportunities_from_saved_states` checks only the first resumed opportunity and its post-state. Compare the entire resumed suffix, including forced breaks and both histories, against full recomputation. Test actual edits that change earlier decisions, such as replacing `x` with `2` in `$(.x`, and edits that alter a preceding token’s absorbed marks or ZWJ. Specify checkpoint invalidation accordingly.

2. **Make the window contract explicit.** The synchronous exclusive loan looks appropriate. However, `Decisions::at` trusts cursor progression, token identity and incoming history, while `decide` guarantees only an upper bound. Specify the exact returned count, preservation of lookahead slots and correspondence between each output and its input history. Add debug assertions and boundary tests for repeated peeks, EOF and refill. Measure worst-case cancellation latency alongside budget residues.

3. **Revise 0038.000’s acceptance criteria.** The cache-key repair appears sound for the shown native paths. The regression omits WebAssembly, malformed arguments, certificate failures and empty directories. The patch shows no empty-directory rejection. Require coverage or explicitly defer that separate loader defect. Verify that forced emission preserves proof results and certificate enforcement on warm builds.

4. **Simplify representation before extending syntax.** Reusing bit 10 for `DOTTED` and `ALLOW`, positional class generation and repeated masks make mistakes difficult to detect. Generate shared named accessors and distinct input/history/output representations with identical storage costs. Defer pattern syntax pending evidence that these changes leave substantial friction.

5. **Keep Rust in production.** Preliminary mixed rules and CSS regressions are substantial. Mixed integrated execution is also 4.6% slower against the same-grapheme Rust control, with an interval of +0.9% to +15.8%. Benchmark the supplied packed Rust control under equivalent optimization and linkage. Try context-sensitive property lookup, compact tables and reuse of packed lookahead in both implementations. Include stack, suspended-future and executable costs. Continue experiments after correctness, ownership and baseline checks. Require demonstrated parity independently for every primary section and integrated workload before adoption.

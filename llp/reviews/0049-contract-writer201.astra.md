# LLP 0049.017.011, paired writers, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/writer201.txt, SHA-256 f19e135587a872ce70772c474e683850fd0a7a7526d24383bb738bfb15a9c069

## Independent review — Draft 0049.017.011

**No material defect found in the writer proof within the stated model.** The window invariant covers both loads and possible writes. The pop path consumes one input, and the scalar continuation handles full-buffer removals. `Prefix.extend` preserves the exact replayed memory and ordered edit list. The negative control demonstrates a meaningful distinction between final contents and edit history.

### Findings

1. **Isolated Rust validation is narrower than the integrated validation.** `compare.c` exercises `matched_settle` across 4,608 visits. `matched_feed` receives the timing harness’s packet checks and final-buffer comparison against linked K. Add it directly to `exercise()` with independent reference packets, guarded storage and per-visit cell comparisons. Run both timing modes under the instrumented driver too.

2. **The fresh-buffer check has a blind spot.** `prepare()` initializes `d[i]` and append input `p[i]` to the same seed. Missing append stores can therefore escape that comparison. Initialize destination cells independently and check after each visit. Repeated timed runs also reuse already-written storage. Report these as warm, repeated-input measurements and add rotating initialized buffers as a sensitivity test.

3. **Register and placement effects remain confounded.** The x6 and x7 images use different procedure orders. At 257 mixed inputs, isolated K/matched Rust flips from 0.941–0.964 on x6 to 1.023–1.027 on x7 despite similar K times. Avoid attributing that reversal to register choice. Pin comparator locations and cross register choice with procedure order independently.

### Rust comparison

The matched implementation is credible optimized Rust. Its disassembly retains cancellation stores, uses separate word loads/stores and has a 16-byte frame. Gale’s four-input cancellation skips an edit. Keep both comparisons, explicitly distinguishing their guarantees. Neither establishes shipping Rust performance.

At 4,096 inputs, integrated K remains approximately 31% slower than Gale on append and capacity, 20% slower on pairs, and unresolved on mixed. The same-address K improvement is substantial.

### Next experiments

- Cache the live top across successful appends and cancellations.
- Try zero-offset post-index cancellation stores to eliminate pointer restoration, if admitted.
- Guard four adjacent appends and use two paired stores. Specialize two consecutive cancellations while retaining both ordered writes.
- Give Rust identical algorithmic opportunities and rerun isolated and integrated comparisons.

No ratification.

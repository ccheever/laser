# LLP 0035 fragment observation — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable, Anthropic subscription, high effort, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory review of the whole graph link results and a private completion experiment in LLP 0035 and 0035.002. The completion trial follows the review.
**Input:** Laser-Calls.OaERLs/panel/hint.txt, SHA-256 7ffefdac023a8f3f0c1ed0761e2695fa69479f6ceb1c82519497a8b5cc86c02f

**Scope:** private optimization experiment. Nothing here supports changing shipping code or the production Rust choice. I read only the excerpts and ran nothing.

1. **Estimate the ceiling before building.**
   - Observed: the hint replaces at most 11.3% / 10.1% / 6.9% of calls, each a head peek. Exposing all of K to the optimizer moved the three layouts +0.13 [−0.88, +0.93] against opaque.
   - Inferred: boundary cost on layouts is already below resolution. At the dense section's ≈6 ns per pair, large's 51,290 peeks cost about 0.3 ms. With 51 rounds, "no primary regressions" could pass vacuously.
   - Action: proceed only if that exceeds roughly 1% of elapsed time. Pre-state a minimum effect and use at least 101 rounds.

2. **Safety: the hint moves the peek earlier.**
   - Observed: today the peek runs after `release_one` returns, after payload rotation and the drop of the removed `Fragment`. The hint is read before both.
   - Inferred: it is safe only if nothing in that tail, especially `Fragment`'s drop, can reach `schedule`, `push` or `start_chunk`.
   - Action: return the hint from the Fragment arm into a `drain` local, never a `Store` field. Decode it through `take`'s existing match so the tag-8 `limit>=2` branch sees the current budget. Run the replay comparison across the full release and fault suites, and assert status 5 carries no hint.

3. **Rust comparisons are not yet like for like.**
   - Observed: pass counts differ (279 / 273 / 262). Matched Rust is about 27% faster than original on burst. Ordinary builds give Rust host-to-graph ThinLTO while K stays opaque.
   - Inferred: the hint removes a call Rust probably already inlines, so a narrower gap would measure boundary cost, not K. Original-Rust contrasts mix design with language. The aggregate +2.45 also exceeds the component geometric mean of about +1.73.
   - Action: test ordinary and thin-bitcode K, explain the suite differences, recheck the aggregate, and treat matched Rust as the only language comparison.

4. **Faster K lies inside the owner.**
   - Observed: dense pairs take 6.21 µs against 2.81 µs, unchanged by linking (−1.18% [−3.62, +1.11]). Insertion and burst trail matched Rust by 8.72% and 12.50%. The owner keeps 156 runtime checks.
   - Inferred: the gap is owner code generation, and the hint targets the smallest gap.
   - Action: profile `locate` and the hold path against Rust's output. Discharge checks by proof, for example enqueues after `need` is reserved in `complete`, and keep every check the verifier does not approve.

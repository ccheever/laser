# LLP 0038, Certifying every cut — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the second placement of the check, before moving the decision into construction. See LLP 0038 for the revisions and retest.
**Input:** Laser-CacheQueries.GuVRzq/panel/densecuts.txt, SHA-256 b8f411497a80203c50d12bb1a3d1a858415c03030a232c9740a357ca7a6a2fc0

**Verdict: revise.** The shortcut is sound and worth keeping as an experiment, but the write-up overstates its evidence. No language change is justified.

**Correctness and ownership**
- The argument holds: an absent table implies LTR and strict order, the size and endpoint checks force identity, and `flow.byte()` never exceeds `text.len()`.
- `inspect_cuts` also gains `!flow.cells.is_empty()`. If new, that is a second, unargued skip; confirm it pre-exists or drop it.
- The harness shown sets `every_cut = shortcut && ENABLE` and never calls `covers_every_cut`. That code would grant sparse, RTL and repeat-key cuts and trip `dump`'s assert, yet those rows show fallback timings. Reconcile the listing with what ran.
- Freshness is only a comment, and the fields are public. Compute the certificate inside `build`, or return a witness from it.

**Evidence**
- Every job row against `initial` is open; duplicate thresholds of 4–21% cannot resolve the effect. ASCII shows −12% and −13% but misses link 1's threshold. Rerun ASCII alone on a quiet machine.
- `grant` times an empty loop (0.34 ns per cut). Report it as call removal, not a 96–98% speedup.
- `change` disagrees in sign with `a_ns/b_ns` on some rows (marks and wide against `initial`, link 1). Define the estimator.
- Label the heap table: it has no header and four blocks for five arms.
- The deterministic shaper marks everything safe. Real fonts flag kerning and ligature cuts, so the hit rate is unknown; the path is effectively single-run ASCII.

**Rust comparison**
- `matched` equals `k` on every grant and job row, so the gain is algorithmic, not K's.
- `ship` rows show the pre-existing overlay gap, not this change. K lookups run about 2× slower than Rust's on every fallback row.

**Faster, same guarantees**
- Whole-run glyph ranges dominate layout: add an O(1) endpoint check on strict runs.
- For the remaining 2,289 queries, try a monotone cursor over ascending breaks, or one batched K call.

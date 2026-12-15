# LLP 0038, Constructing directional runs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Runs.wb963i/panel/grouping.txt, SHA-256 3f155a6f7501f9dc69c3db4b3e01d663d09c7b4fd68a130d7e7199dd614c9cb0

**Disposition: revise.** Keep it as an experiment record and keep shipping Rust; the per-workload parity gate is not met. This is a read-only review of the supplied material; nothing was run.

**Correctness**
- Run and edge decisions (start/end directions, restart flag, sequence order) match the reference on reading.
- The cursor invariant holds: the root is always `at-1` and every continuation has `id > run`, so `run < at` identifies the first run across any budget split.
- I found no valid upstream state that trips a guard. The nearest is overflow isolates split by an interior B, where two openers target one PDI run; K ends with base, as the reference does. It has no directed test.
- Credit totals match shipping item for item.
- Unverifiable here: `EMB_RESTART` must sit outside bits 8–20 (`embedding_words.rs.in` not supplied).

**Scheduling, ownership, limits**
- Visiting all runs first leaves one credit per run in the emit phase. The `scope` 2,048 worst poll is 1.375 vs 0.875 µs (+55–60%, all four intervals positive); the cause is my inference.
- `build` borrows `&mut [u64]` although stamping is destructive, and reuse is safe only because restamping is idempotent. Take the Vec by value.
- `order_runs` range-checks a PDI ordinal but cannot detect a stale one. Checking `active[ends[id-1]] <= pos <= active[ends[id]-1]` would.
- The wide fallback is unreachable under test, and the test oracle is a pasted copy, not the pipeline branch.

**Comparisons**
- The section win over ship (−18 to −62%) is a layout win. Aligned Rust on the same layout is never slower than K: 0 faster, 8 open, 4 slower, up to +15.6%.
- ABI matches aligned and forced is open, so the gap is neither call boundary nor checks. It scales with scalar count (about 0.15–0.26 ns per scalar), pointing at the two scan loops.
- Aligned is a transliteration of K (slab state, sentinel returns, zero-filled buffers). No arm shows idiomatic Rust on this layout.
- Against ship, public is slower on 6 workloads (+15 to +37%), scheduled on 3, prepare on 3. Against prior nothing is slower, but public is open on 7 and prepare/full on all 12.
- Full versus ship is confounded: deep is −40% where prepare is −0.1%, and allocation deltas reach −137 versus −15, so layout differs between trees.
- Timed inputs stay near 2,000 scalars, so every synchronous kernel finishes in one call.

**Speed-up**
- Fuse `active_indices` and `level_runs` into one pass over `words` (unmeasured).
- This drops the `active[at]`→`words[i]` reload and its guard.
- Write `ends` only at a level change and on return, not per scalar.
- Keep one credit per tick with a two-state step, as `order_runs` does, so totals, poll counts and `no_trap` are preserved.

**Syntax and ergonomics**
- Shifts, masks and flag values (16, 31, 8, 255, 1/2/4/8/16) are bare literals repeated across K, `matched.rs` and the host; use named constants as `EMB_*` does.
- The all-zero failure record looks like a valid cursor (`order_bad` returns `next: 0`). Add a status field.
- The one-element `SlabView` state adds a guard that a by-value record would not.
- `base, budget: u32` are adjacent and swappable.
- The checker's inability to bound `1 + (x & 1)` calls for a mask-bound lemma, not syntax.

**Missing tests**
- Directed edge cases across all 256 residues; today each paragraph gets one.
- A budget-1 transcript sweep.
- Cancel mid-build, then rebuild on the same words.
- A forced-wide seam through the real fallback.
- A large paragraph under the noise rule.

**Text fixes**
- `residuals.json` shows the three residuals the text says were removed; label it pre-fix.
- `level_runs`, not the index pass, stamps PDIs.

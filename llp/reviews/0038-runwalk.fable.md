# LLP 0038, Walking a borrowed run — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the immutable run experiment and the first timing run. See LLP 0038 for test extensions, controls and dispositions.
**Input:** Laser-RunWalk.7G7SYz/panel/runwalk.txt, SHA-256 d992e6e781680760003dcb0800b7954c2eef7755955f05a884aa49c5595440cb

**Verdict: keep the experiment, revise the section, shipping stays Rust.** No tools were run; this is from the pasted material only.

**Correctness and ownership**
- **Sound:** `ptr::eq` against a live `&'a CachedRun` cannot match a replaced run. K's safety never depends on order; only the answer does.
- **Redundant clear:** if `Prepared` has no interior mutability, `&'a self` already freezes the run across `width_after_miss` (not shown). Marks shows the cost: 116 walks, 116 order checks, 0 hints.
- **Test gap:** the walk test passes empty cells, so `intrinsic_sum` returns before using `first`/`stop`. The 49,920 checks never sum over walked bounds; only eight cursor cases and the `cfg(test)` asserts do.
- **Lean:** `seekPair` and `bothUses` newly depend on `Classical.choice`; say so. The sum and u32 arithmetic are unmodelled.

**Draft revisions**
- Replace the 10,666/11,992 estimate with the measured counters: 11,618 walks, 7,634 hinted, 3,984 order checks.
- ASCII and RTL take zero walks, so the rescan sentence is moot and neither is a walk control.
- `change` is not the ratio of the printed means (integrated mixed vs initial: means −0.64%, reported +0.18). Name the estimator.

**Rust comparison**
- Forced checks are open in every row, so proof-removed checks are not the lever.
- The deficit to matched Rust is about 2–4 ns per call (spaced 3.26 µs over 925 calls, captures 115.85 µs over 29,365).
- My inference is boundary cost: thirteen arguments likely spilling past AArch64 registers, a `Result` wrapper, no inlining, and a separate `cache_order` call. Matched Rust inlines the same walk.

**Next improvement**
- Make one K entry per contiguous run group that does the order check, walks and sums. Spaced has 727 walks in 134 groups; captures 11,618 in 3,984.
- This also moves the order precondition inside K, closing the unlinked host check.
- Carrying the pen across multi-run segments is the open design question.
- Dropping the redundant clear is cheap but bounded: the reset arm caps it near 7% on captures and zero on spaced.

**How K can win**
- It already allocates less: 10,781 calls vs 17,696 for matched Rust on captured widths.
- Fuse order check, walk and sum into one proven pass.

**RFC**
None justified. The declaration-order issue was solved by an existing diagnostic, and the arguments fit existing records. Consider an ordered-view witness type only if a second entry needs the precondition after batching.

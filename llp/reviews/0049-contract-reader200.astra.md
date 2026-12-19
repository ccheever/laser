# LLP 0049.017.011, SIMD reader, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/reader200.txt, SHA-256 7676b89a8331c3b998a766dd1fc73e4cdd6fb8b36c253d4af0475adba9974979

**No blocking flaw found in the scoped provider substitution, modeled proof, or placement check.** The timing evidence supports descriptive comparisons, with one important attribution limit.

**1. Placement materially affects integrated timings.** At x7, 4,096 pairs, SIMD/previous is 1.083 [1.082, 1.085] in front and 0.923 [0.920, 0.924] in back. Neither visit executes SIMD. The live counts are one and zero. Matching physical positions across images gives 2088.87 versus 2087.24 ns and 1927.41 versus 1928.71 ns. The apparent regression and improvement follow placement almost exactly.

`positions.py` correctly checks the crossover, including unchanged non-reader words. `report.py` only computes within-image ratios, which compare different positions. Report both orientations together and add position-matched comparisons across interleaved image runs with uncertainty covering those runs. Avoid attributing either orientation’s interval solely to the reader.

**2. Timing replay is incomplete.** `vector/replay.sh` builds and checks all four images but never invokes `joint reader`, `joint paired`, or the reporter. Add those steps with recorded execution order and image digests. The supplied summaries permit review of reported estimates but do not permit independent recomputation.

**3. Proof scope looks sound.** The vector invariant accounts for the deferred unit contribution, bounds each complete load against the readable prefix, and returns to the shared scalar invariant. The changed thresholds, mask and reduction have concrete modeled counterexamples. The label-relative scalar proof retains a fetched-edge check.

**4. Rust comparison and next experiment.** Tuned Rust’s two-pair shortcut omits an ordered store. Scalar Rust retains the source strategy but lacks demonstrated machine-level trace equivalence. Trail has no shipping Rust counterpart. Add optimized Rust with audited ordered stores and equivalent SIMD, retaining tuned Rust as a separate final-state control.

Prioritize K’s writer. Guard four-element append runs against adjacent equality, top collision and capacity, then issue ordered stores. For two cancelling pairs, retain both writes to the vacated slot in order. Prove trace equality and benchmark isolated writers and integrated calls. The near-Rust long-reader timings leave greater leverage in those writer paths.

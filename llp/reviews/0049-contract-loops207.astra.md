# LLP 0049.017.011, installing loop proofs, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the first loop installation trial. Timing was still running.
**Input:** Laser-Ibex3.M7rKdG/panel/loops207.txt, SHA-256 ea3a6cae3738014f152eb4dc46966b9fc36ca08e73e05b9b00d824e45c25c5c6

**Revise and retain the experimental library.** The proof boundary looks sound within the supplied model. Integrated cost remains unresolved.

### Soundness and controls

- `Fragment.found` establishes the crucial property that every successful fragment fetch survives installation. The non-decoding hole prevents execution of omitted instructions. `runs` preserves ordered edits and `install` preserves exit classification, including the instruction at the cut. The linked theorem’s type checks the portable continuation and entry state.
- The changed-schedule, missing-cut, early-return and dropped-store controls are persuasive. Add a post-cut mutation that preserves `fits` but breaks publication or carrier delivery, and a changed portable loop with identical machine words that must fail installation.
- Qualify carrier coverage. The supplied assembly and build script vary the refill carrier. Feed remains on x6. Both schedules occur in both image configurations, but independent x7 delivery for feed is un demonstrated.

### Practical value and duplication

This materially improves maximum-control experimentation when varying callers, placement and epilogues around fixed instruction schedules. Internal instruction changes still require fresh proofs.

`loops.py` assembles two copies of the portable semantics, scalar tail, relation and induction machinery. Linked modules also rebuild `FeedSource` and `FeedRelation`. Factor schedule-independent portable lemmas behind an explicit source/cursor interface. Preserve concrete branch proofs and per-image ownership, frame and publication checks. Remove the fragment’s incidental dependency on `badPC` if unnecessary.

### Measurements

The six complete module pairs total 90.37 seconds previous versus 1.89 installed. Including the 47.95-second library gives 49.84 seconds of summed elapsed observations. The first two images already suggest amortization. Parallel placements, overlapping tests and incomplete measurements prevent an integrated wall-time conclusion.

Report repeated fresh paired replays at one, two and four images, uncertainty, CPU time, concurrent peak memory and artifact size. The library’s 1.56 GB maximum RSS deserves separate reporting.

### Rust and execution

Identical linked code supplies no new execution advantage. Existing full-capacity results leave K behind optimized two-step Rust. Trail lacks shipping Rust, and typed Ibex3 performs different work.

Test reopening the batch window after cancellations recover capacity, using `i + min(len-i, cap-n)`. Require progress before reentry and preserve exact writes, consumed count, bounds and ownership. Give optimized Rust the same opportunity and compare isolated and integrated workloads, especially cancellation-heavy and short inputs.

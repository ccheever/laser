# LLP 0049.017.011, installing loop proofs, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the revised loop installation trial. Binding measurements were in progress.
**Input:** Laser-Ibex3.M7rKdG/panel/again208.txt, SHA-256 9dd66603965f23aeb8b40df2b87d81a4056eeb8b0cc96ed8e628655f0b6bebc4

**Disposition — Retain the experimental proof library. Revise the remaining controls and measurement record. No ratification or selection change.**

### Soundness

The revised boundary looks sound within the supplied model. `Fragment.install` preserves successful fetches, ordered edits and exit classification. `matchesLoop` establishes full portable source equality by definitional equality. The linked theorem still checks entry state, cut position, loans, frame and publication.

The earlier objections are substantially resolved. Prelink excludes `badPC`, linked modules reuse the portable proofs and relation, and altered cancellation fails `matchesBody` despite identical words. Carrier coverage is correctly scoped to refill x6/x7 and feed x6.

**One residual control weakness.** `Boundaries.delivery` inserts an instruction without adjusting the earlier branches to `invalid`. In the supplied x7 disassembly, those branches would consequently land on the shifted successful `ret`. The successful-path witness remains persuasive, but the mutation also changes rejection behavior. Retarget both branches and verify unchanged rejection alongside failed delivery.

### Practical value and cost

Reuse is meaningful across placements and epilogues within one fresh replay. Schedule-specific proofs remain necessary. `loops.py` still duplicates portable reasoning across ElmLoop and FirLoop. Extract shared lemmas parameterized by the source cursor where worthwhile.

The revised step library took 50.07 seconds with approximately 1.57 GB maximum RSS under contention. The earlier 0.3-second module observations exclude the revised entry proof. Await repeated paired full binds against `5f90374a5`, including library construction, elapsed time, CPU, concurrent peak memory and uncertainty.

### Rust comparison and opportunity

Unchanged machine words establish no execution improvement. Full-capacity K remains 0.8–1.6% slower than inlined two-step Rust. Trail has no shipping Rust comparator. Typed Ibex3 performs different work.

Experiment with consuming all four inputs on `short` when the third and fourth cancel. Preserve the third scratch write, retain the second as cached top and advance consumption by four. Give optimized Rust the same opportunity. Compare isolated and integrated costs, especially cancellation-heavy inputs, with exact logs, ownership and bounds preserved.

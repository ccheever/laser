# LLP 0049.017.011, transferring loop proofs, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to the loop transfer and its controls.
**Input:** Laser-Ibex3.M7rKdG/panel/branch209.txt, SHA-256 b295da1b7d066918c8cc5eb00b862bef50521c7859408f2733f5192ba2f425fe

### Findings

**Medium — The publication control is incomplete.** `Branches.premature` demonstrates that a return hidden by `endAt` fails `Exit.checked`. A NOP at publication would pass both `route` and `Exit.checked`. The concrete `.output64 6 5 (.plus 0)` witness in `Redirect.runWriter` closes this gap. Add a negative control demonstrating exactly that distinction, including rejection by the linked epilogue.

**Medium — The reordered fixture lacks equivalent negative coverage.** `Branches.edits` operates on `FirLoop` positions and `changedRefill`. `OtherLoop.moved` establishes different entry and publication PCs, but the supplied fixture has no corresponding mutation tests at its own positions. Test an incorrect reordered predicate, omitted store and stale flag dependency. Include `RouteTests` in the audited replay and exercise a newly admitted `quiet` operation between divergent comparisons and a subsequent flag consumer.

**Low — The author-facing interface exposes misleading PCs.** `Redirect.lean` exports Elm’s entire `process`, including its original header, exits and goal. Only `.live` is needed. Export a named entry invariant instead. Document the stopped source cut, unique marked target return, flag-insensitive postcondition and search limits. A diagnostic identifying the first unmatched instruction pair would substantially ease adoption.

### Soundness and scope

The transfer argument appears sound within the supplied model. It preserves ordered edits, reconstructs finite target execution and explicitly requires postcondition invariance under `Bank`. The expanded `quiet` classification remains constrained by `commute`. Retaining explicit batch induction is appropriate. The revised linked replay and cold cost comparison remain outstanding.

### Rust comparison

The previous 21% elapsed reduction measures proof construction. It establishes no runtime improvement or incremental benefit from this trial. Trail has no shipping Rust baseline. The optimized Rust source is absent, preventing verification of equivalent edit observability and workload specialization.

To beat Rust, test bypassing cache initialization when fewer than four inputs fit the initial window, and a cancellation-oriented fall-through layout. Preserve every intermediate store, ownership checks and rejection behavior. Measure writer and integrated `settle` costs separately with paired uncertainty and memory measurements.

**Draft review only. No ratification.**

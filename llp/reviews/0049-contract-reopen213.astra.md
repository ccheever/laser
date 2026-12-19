# LLP 0049.017.011, restoring room after a pop, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to Rust, timing order and paired-path checks. One placement and register convention completed.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen213.txt, SHA-256 7c7d8653ab5b44c85df8f0fc754302ec799dbc479157146c698245e3156d332b

## Independent review — Draft LLP 0049.017.011

**Verdict:** No apparent soundness blocker to the scoped proof-transfer experiment. Runtime conclusions remain premature.

### Findings

- **Medium — Rust comparator precondition.** `renew.rs` exposes a safe `pub fn feed` whose unchecked accesses depend on `n ≤ trail.len()`. Its current wrapper enforces this, but the function itself does not. Enforce the precondition or make the unchecked interface explicitly unsafe with documented obligations. Confirm that the optimized comparison remains equivalent after correction.
- **Medium — Timing order.** In `vector/paired.py`, reversing routes while choosing mode order from `(block+i)%2` cancels the intended alternation. x6 always runs modes forward and x7 backward. The placement sequence for each mode also repeats across blocks. Williams balancing still helps within launches. Independently counterbalance mode and placement order to reduce systematic drift.
- **Low — Recovery coverage.** `Recovery.lean` convincingly distinguishes a real restart from a result-equivalent scalar execution on one linked example. `fastPath` characterizes eligibility, while `groupStep` permits scalar fallback in its postcondition without requiring ineligibility. Avoid claiming a general theorem that every eligible restart executes the pair path. Strengthen that postcondition if intended.

### Soundness and authorship

The exact window invariant, decreasing remaining-input rank, scalar continuation and ordered `Prefix` composition look coherent. `Region.transfer` preserves the execution state and edit sequence across the refill schedule. The inherited library audit and replacement boundaries support the stated experiment.

Credit the author for adapting supplied two-input machinery, constructing the restart induction and choosing transfer boundaries. Packaging, linked controls and evaluation remain integration work. The supplied x6 evidence supports that limited claim.

### Performance and blockers

Renew is a useful policy-matched optimized Rust control. Gale tests a stronger optimization opportunity. Retained Gale’s volatile stores introduce additional compiler constraints, so it cannot isolate the cost of ordered edits. Gold supplies an independent assembly comparison. There is no shipping Rust baseline.

K could avoid rebuilding the window after every restart. A pop or cancelling pair increases the exact absolute limit to `min(len, limit+2)`. A scalar push preserves it. Prove those identities, then test a saturated-window path and cached live top while retaining every required store.

Complete all four linked replays, paired intervals and runtime memory accounting before drawing performance conclusions. Keep recovery workloads separate from primary workloads. No qualification or selection recommendation.

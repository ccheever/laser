# LLP 0049.017.011, moving data across branches, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after the split replay and revised labels, controls and diagnostics. Before the reachable reader test.
**Input:** Laser-Ibex3.M7rKdG/panel/motion212.txt, SHA-256 545110e9fe7d547fe3df1ab5056ce49ec484fd09616effc6cd9a2b1b0df7acd7

## Independent re-review — Draft LLP 0049.017.011

**Soundness.** I found no remaining logical blocker in the scoped transfer theorem. Duplicate-source rejection, asymmetric exhaustion, finite-run induction, replay and universal continuations preserve the required state and ordered edits. The linked publication, return and frame obligations remain essential. The supplied replay evidence addresses the previous build blocker.

### Remaining findings

1. **Reader counterexamples have narrower scope than described.** `ReaderTests.s` sets capacity, output register and mask to zero, while `e.read` rejects every address. These are valid counterexamples to universally quantified local refinement. They do not demonstrate reachable states following valid exact-length loads. Add realistic capacity, output, mask and readable-prefix fixtures, ideally proving reachability from entry. The successor-only observation appropriately isolates the branch error.

2. **Withdraw the runtime change.** Fresh same-address 257-element ratios are 1.008–1.013 across all four placements, with every reported interval above unity. Integrated results provide no consistent compensating gain.

3. **Rust comparison remains appropriately limited.** The supplied optimized `matched_settle` retains the first store before comparing the pair. Its source permits combining stores. Tuned Rust explicitly collapses cancelling writes and inlines the reader. Neither comparator establishes identical edit obligations. Trail has no shipping Rust baseline. Keep the historical and fresh experiments clearly separated.

### Next performance experiment

Try a guarded four-input append path using two ordered `pairStoreW` operations, retaining the fourth value as the live top. For two cancelling pairs, issue both required stores to the vacated cell. Reopen the capacity window after recovered slack, ranking progress by remaining input. Benchmark isolated and integrated costs against both optimized Rust variants, including memory costs and paired uncertainty.

**Disposition:** No remaining blocker for the narrow library experiment. Runtime adoption and cold-cost benefits remain unresolved. No ratification.

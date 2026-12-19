# LLP 0049.017.011, moving data across branches, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to the labels, controls and diagnostic report. Split replay pending.
**Input:** Laser-Ibex3.M7rKdG/panel/motion211.txt, SHA-256 d07e995a9c9c1f4e3d4801975cc7591236cf3d402cfdf56709ce953136e54e71

## Independent review — Draft LLP 0049.017.011

**Soundness.** I found no logical blocker in the scoped transfer theorem. Asymmetric exhaustion, induction on the original finite run, replay after edits and universal continuations preserve the required state and ordered writes. The separate publication and return obligations remain essential. The x7 change occurs outside the transferred fragment.

### Findings

1. **Add a negative test inside the rescheduled reader regions.** Existing reader mutations affect words 7, 11, 19 and 49. None exercises the arithmetic regions beginning at 24 and 41 that actually require semantic comparison. Change the advanced bound comparison to use `cursor` instead of the next threshold. Prove `¬ subgraph` with an exact-length input of 16 or 4 and no readable suffix. Also test a flag-clobbering operation between comparison and branch. This directly exercises the new rule’s principal failure modes.

2. **Correct the duplicate-port contract.** `Region.source` uses first-match lookup, while `target` and `pending` inspect every pair. A shadowed source entry can introduce an additional target stopping point and change proof acceptance. Reject duplicate source PCs or normalize once before constructing either map. Add a regression demonstrating consistent behavior. This affects author predictability, with no apparent unsound transfer.

3. **Give K authors control over proof boundaries.** `ReaderSchedule.matchAt` embeds offsets `+3` and `+2`, and the scripts require exact numeric diagnostic strings. Prefer named K labels at arithmetic boundaries and derive expected diagnostic PCs from those labels. Keep the hardcoded positions in frozen regression fixtures.

4. **Keep timing claims narrow.** The 257-element reader regresses approximately 1.0–1.1% across all four matched placements. Withdrawal is justified. Tuned Rust explicitly collapses two cancelling writes into one. The supplied packet omits `matched.rs`, preventing independent verification of that comparator’s edit guarantees. Inspect optimized output and compare ordered traces before claiming equivalent-work parity. Trail has no shipping Rust comparator.

### Next performance experiment

Reopen the paired writer’s capacity window after cancellations recover sufficient space. The current fixed limit can force a long scalar suffix despite renewed slack. Rank progress by remaining input, guard against reopening without consumption, and preserve every edit. Benchmark isolated writers and integrated capacity, cancellation and mixed workloads against optimized Rust.

The revised optional build and cold-cost results remain unverified in this packet.

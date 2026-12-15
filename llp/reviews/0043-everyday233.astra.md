# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday233.txt, SHA-256 2a2c88e5c7c30cfb68a49ebed367bae99a75c4544d288389ee5125d413c3fb85

**Independent review. No ratification.** Both revisions suffice to define falsifiable experiments. Neither establishes that the proposed extension earns its cost.

| Proposal | Remaining blocker or implementation gate |
|---|---|
| .015.000 | Verify lazy extraction, symbol precedence and absence of recursive lowering across supported linker combinations. Compare against Rust’s actual linked helper, including code size and build cost. |
| .015.001 | The narrower search suffices. Demonstrate that the missing length bound alone repairs the original failure. Require independent replay of zero-trip, continue, break and nested-loop obligations. Bound candidate and certificate growth. |
| .015.002 | Prove cast correspondence against the current binding and evaluation semantics. Reject stale bounds after reassignment. Separate certification gains from executable speedups. |
| .015.003 | Demonstrate that the actual assignment reaches the stride rule. Require the mixed-edge overwrite to revoke certification and preserve the checked trap. |
| .015.004 | Specify visibility of partial edits after traps and verify poisoning and restart behavior. Establish zero-copy dispatch and reject escaping or overlapping loans. |
| .015.005 | The complete-file removal test suffices as a utility gate. Run it before extending layout support. Remaining dependent declarations may make the restricted grammar insufficient. Require transitive warm-cache invalidation. |
| .014 | Revised ordering and provenance resolve the main semantic questions. Verify identical effect and trap traces across backends, including replacement during indexing, child writeback and proof reuse after field changes. |

**Performance comparison.** Match optimized Rust’s overflow behavior, observable effects, layout, borrowing, inlining and dispatch. Measure equivalent and shipping Rust separately. K could win through certified bounds elimination, specialized limb multiplication, direct projected stores and copy elimination where value independence is proved. Measure integrated workloads, paired uncertainty and peak memory.

**Stop** each trial on a soundness failure or failed utility gate. Advance experiments after correctness, ownership and baseline measurements. Retain Rust until every primary workload demonstrates parity or better.

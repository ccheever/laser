# LLP 0049.017.010.003, Operand order in public entries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/commcode222.txt, SHA-256 c91c9ce19681a01d49c1c2621b6ed5781cf0e9cacd7a7e2a97cb91f626844a5c

**Recommendation — Revise the evidence, keep the proof design in Draft.** No incremental soundness blocker found in this packet.

### Agreement and guarantees

- `E.arrange_eval` establishes preservation independently of comparator correctness. Structural normalization permits only recursive commutative swaps for the four current operations. Subtraction, expression grouping, sample identities, read/write order and branch positions remain constrained. Prefer an explicit commutative-operation whitelist to prevent future operations inheriting eligibility.
- `equivalent` retains authored replay, original source identity, bounds, full-register zero status and execution equality. The explicit `actual = some live` witness recovers the former universally quantified status obligation by uniqueness. Both guards are independently checked before normalization.
- Mixed widths remain justified by `projection`, `narrow` and `refines`, including arbitrary incoming upper bits. ABI assumptions remain unchanged. The theorem still depends on external pointer validity, disjointness and correct ABI binding.
- Linked comparison remains word-exact and alignment-sensitive. The alternate valid implementation failing at word zero is a useful distinction between semantic agreement and binary identity.

### Performance and missing evidence

Exact-first disjunction avoids requiring canonical equality computation on exact successes. It still incurs additional guard checking and proof elaboration. Median paired wall-time increases were approximately 110 ms for mix, 84 ms for deep128, 75 ms for double and 95 ms for join. Mismatch increased 265 ms. Five noisy pairs establish neither stable overhead nor a cap regression.

Before advancing, demonstrate both Rust operand choices against one unchanged portable K specification, unchanged control words/object/archive digests, and successful linked checks. Add a near-limit branching case with swapped, duplicated expressions and a late mismatch. Confirm exact-path selection explicitly. The two passing tests alone leave these requirements open.

### Rust challenge

The twelve-word Rust variants establish code-shape comparability only. Compare equivalent optimized Rust at both optimization levels and shipping Rust separately, with matched ABI, alignment, input distributions and paired runtime/memory measurements.

Try scheduling the guarded destination load before XOR to overlap load latency, and placing the populated path directly into the shared return with an out-of-line empty-destination branch back. Both preserve ordered effects and fit the existing proof model. Measure the branch-distribution tradeoff. No speedup established.

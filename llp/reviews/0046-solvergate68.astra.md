# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/solvergate68.txt, SHA-256 e7bb2f797d90cf4054344a2ca52fd299a7d065568c558cd3b6d6ea5cd8caceca

### Blind holdout — transactional swaps

Public arguments are an editable slice \(A\) of u64 and a disjoint immutable slice \(P\) of u32. Return a u32 success flag.

For \( |P|=2m \), define \(A_0=A\). For each \(0\le j<m\), \(A_{j+1}\) exchanges positions \(P_{2j}\) and \(P_{2j+1}\) in \(A_j\), preserving all other positions. Success returns 1 and leaves \(A_m\).

Odd length or any index outside \(A\) returns 0 without writing anything.

Test empty slices, empty operations, singleton self-swaps, repeated swaps cancelling, overlapping swaps forming a three-cycle, first and last positions, index exactly equal to length, maximum u32, and a final invalid pair following valid swaps. Distinguish sequential effects using initially distinct values.

### Recommendation — revise

Keep the experiment. The reported 475/475 prefixes and 46/46 oracle cases strengthen behavioral evidence. All 17 open spans still separate expressibility from checked execution. Publish each obligation with its producing facts and a mutation that invalidates them. Test fuel exhaustion immediately before and between row stores.

The common author makes the hand comparator susceptible to shared mistakes. Account individually for Darwin’s three extra instructions and independently compare the linked routine’s observable behavior against the portable specification.

### Rust controls and performance

The new traversal improves schedule matching. It may still handicap optimized Rust by prescribing a full dirty scan and uniform carry. Retain independently optimized safe Rust with freedom to choose traversal, validation and layout. Preregister the comparison against the fastest eligible control using separate tuning data.

For shipping Rust, include graph construction, representation conversion, scratch initialization, reuse frequency and peak live storage. Separate prepared-call savings from end-to-end savings.

K could shorten the scratch reduction dependency chain with independent accumulators and exploit validated zero scratch to omit first-pass old-after loads. Offer both transformations to Rust. Preserve validation order, exhaustion snapshots and ownership guarantees. Hardware results remain pending. No ratification.

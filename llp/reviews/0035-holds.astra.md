# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Holds.JrEYz4/panel/holds.txt, SHA-256 f5d9456e474107a9cd69c56cf446fd1dd38e05421930b955338333a8e6d86728
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation — continue the experiment with a tighter transaction boundary. Keep shipping Rust.** The attached implementations predate the proposed fragment owner, so these are design findings.

### High-priority issues

1. **A matching head does not establish freshness. High confidence.** Consecutive inline jobs can have identical IDs, slots and origins. Replaying the first completion could consume the second. Keep peek and finish under one exclusive host borrow with no intervening mutation, or validate a unique head generation. Restrict raw `append` so it cannot manufacture deferred releases. Preserve `fragment_refs` exactly, including the full u32 range.
   **Decisive test:** Queue identical children, replay a completion, recycle the slot, and retry stale requests. Exercise defer → acquire → release → drain and direct finish against the sole reserved hold. Compare every transition with an independent holder-and-ticket model.

2. **Chunk processing changes both ordering and capacity. High confidence.** Shipping Rust queues the next chunk cursor *before* releasing its current child, all in one step. A final child can therefore require nine successors, including that continuation. The existing `advance` consumes host markers prematurely for this transaction. Credit exactly one still-linked parent, never a direct release. Revalidate ring growth beyond its documented zero-or-one-vacancy assumption.
   **Decisive test:** Sweep wrapped heads and zero through nine vacancies, inject every growth refusal, then retry. Verify unchanged cursor, payload, holds, FIFO and budget on refusal. Compare one-step traces including a callback ahead of the successors.

3. **Cache publication remains a separate failure window. High confidence.** `evict.patch` protects epoch eviction. `insert_slot` still replaces an entry before releasing its victim. Moving counts into K also invalidates `store_finished`’s local prospective-count technique. Stage replacement and jointly check the retain, frame release and victim release before publication.
   **Decisive test:** Leave exactly enough room for frame edges, force victim enqueue failure, then retry. Inject interruption between native commit and Rust publication. Verify retryable refusals preserve ownership, terminal failures invalidate aliases, and recursive drain and iterator destruction observe complete publication.

4. **The comparisons cannot yet attribute a speedup. High confidence.** Shipping Rust lacks the stronger reservation checks. Matched Rust uses contiguous storage and inlining. Add equivalent checked Rust with the same allocator and an out-of-line ABI control. Test fused nonfinal completion without constructing successors, specialized finish paths and one validated slot lookup. Give Rust each optimization.
   **Decisive test:** Freeze variants and compare isolated transitions and all six integrated workloads with paired uncertainty, crossings, peak and idle bytes, movement and tail latency.

Use distinct checked action tags first. Test stale decoders before expanding the owner ABI. Require correctness and demonstrated per-workload parity before adoption.

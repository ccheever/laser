# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Blocks.qIlPzO/panel/blocks.txt, SHA-256 24affba09360583ea8254875dff30c1add95b207d438fd43677aeeb2c8541cb6
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation — Pursue bounded, reclaimable storage experimentally. Defer the private compiler backend until a simpler implementation demonstrates why it is necessary. Keep shipping Rust.** The movement and retention failures justify another experiment independently of throughput.

1. **The radix directory may solve a stronger problem than Exact3 requires. High confidence.** Shipping Rust bounds movement of release records. The existing paged provider already avoids relocating mature leaves, although its directory copies pointers. Compare that provider, a linked FIFO of packed runs, and the proposed radix tree. Packed runs can amortize links and index checks without reviving the previous separate payload representation. Selecting every `Arena[Cell]` by a build flag also couples unrelated storage decisions to record identity.
   **Decisive test —** Replay identical spikes and sustained churn. Measure maximum bytes copied per operation, including metadata, allocation count, idle bytes and tail latency. Require evidence that directory growth warrants radix complexity before extending the emitter. This blocks the backend decision, not the storage experiment.

2. **Dense removal changes the reservation protocol. High confidence. Experiment blocker.** The current `advance` uses `cells.len - queue.count` to decide whether another step can proceed after prior progress. With a dense prefix this is normally zero even when the current leaf has room. Two-child parents could therefore collapse batching to single steps. A failed second push can also leave an initialized spare outside the proposed dense prefix. Specify how reservation, parent reuse, publication and physical shrink interact.
   **Decisive test —** At lengths 63–65 and 319–321, exercise consecutive two-child parents, direct releases and every allocation refusal. Verify exact prefix lengths, unchanged holds and FIFO on refusal, retry once, and zero allocation attempts after prior progress.

3. **Swap removal expands the ownership verification burden. High confidence. Experiment blocker.** The last physical row can be the logical head, tail or a neighbor of the removed row. Copy-edit-store updates can overwrite a preceding link repair. A trap during repair must leave storage destructible independently of logical links.
   **Decisive test —** Exhaust small reachable queue permutations against an independent deque. Check both link directions, dense membership, marker/payload correspondence and recursive callback observations after each step. Inject traps between repairs and require poison across aliases, exactly-once payload destruction and zero residual backing. Verify the Rust payload queue’s movement bound separately.

4. **The performance controls need an optimized alternative. High confidence. Adoption blocker.** Matched Rust inherited the linked-cell design. Shipping Rust has different ownership and refusal costs. Include both plus an idiomatic, fallibly reserved segmented Rust FIFO. K’s best opportunity is compact contiguous runs of tagged words, amortized checked leaf access and cold growth paths. Give Rust the same optimizations.
   **Decisive test —** Freeze crossing counts and compare direct and integrated workloads in randomized pairs with simultaneous intervals, allocator accounting and boundary oscillation. Require parity on every primary workload before adoption. Unresolved timing permits continued experiments after correctness and ownership checks pass.

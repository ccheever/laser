# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Counts.rPuGc8/panel/counts.txt, SHA-256 4a793d71a7116759d5490b27313dedebbe5ec06381240146f806cd3d2e9a586a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Keep page-local counts and the narrow compiler change experimentally. Revise the host failure paths.** High confidence in the storage direction, moderate confidence in ownership correctness under unwinding. This assessment uses only the supplied packet.

1. **Iterator requeue can still double-panic.** The normal completion path looks sound under exclusive access. Staging combines repeated targets, and writes precede structural removal. However, `ReleaseQueue::drain` reacquires the mutable borrow before rescheduling an iterator returning `true`. Its callback can refill the queue. If growth then refuses, `Storage::schedule` panics and drops the iterator under that borrow during unwind. A reentrant destructor can trigger a second panic. Extend `later`’s refusal discipline to requeue. Test a callback that fills the queue, returns `true`, and has a destructor that accesses the arena.

2. **Terminal failure can leave two notions of liveness.** Direct `release_fragment` publishes without a transfer guard. If the native session traps during scheduling, `unwrap()` can unwind without setting the shared failure flag. Subsequent page-local retains consult that flag and can succeed without touching the poisoned session. This is an inferred failure path worth injecting immediately after enqueue. Propagate terminal native errors to the shared flag while preserving retryable capacity refusals.

3. **Keep paired guards without expanding syntax.** The relation `tickets < count ≤ u32::MAX` naturally justifies incrementing tickets. Five approvals, weakened-guard failures and identical reported instructions support removing the six proof-only locals. The transformation affects executable IR across programs. Add a near-capacity regression where a newly eligible right-hand field itself has a checked use. Sorting checked groups before peers may still displace a previously verified group. Retain the short-circuit restriction and explicit-local fallback. The nine positional completion arguments remain the larger authoring hazard.

4. **Placement wins convincingly.** Both languages saved 393,248 idle bytes, with isolated improvements of 21.8% and 23.9%. The shared checked Rust adapter makes this a fair implementation comparison. K still lost 30.2% on burst against matched Rust and 38.9% against shipping. The crossover implicates the graph broadly. It cannot isolate foreign-call overhead. Integrated timings used explicit locals.

**Decisive next experiment:** Cross fused versus separate space retention and ID issuance in both languages using page storage. Prevalidate exhaustion and both edges, preserve insertion guards, and compare paired burst and integrated timings, dynamic crossings and memory. The approximately 24% graph penalty makes this more promising than further arithmetic tuning.

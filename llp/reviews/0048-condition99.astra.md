# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/condition99.txt, SHA-256 2613700b0c46842dbdfaf2094983ab826588f3504da5b3a42f6c2ce69a9de887

**Main issue.** Adjacency currently supplies both flag provenance and protection against alternate entry. Searching backward for SUBS loses the latter. A jump into the gap can bypass the debit while reaching a perfectly preserved Z. Register identity alone also permits clock reuse across lifetimes.

**Recommendation.** Independently reconstruct basic blocks from decoded control flow in Pilot and Lean. Within each block, track one optional pending debit containing its PC and clock identity. Set it only on an exact, live, stride-checked countdown SUBS. Clear it on any flag write, overlapping W/X write, writeback, lifetime boundary or control transfer. Consume it at EQ/NE before clearing, granting only the nonzero edge. Preserve adjacent comparison rules and all existing credit, termination, dependency, ownership, bounds and word checks. Reject unknown effects. Test alternate entry directly at the consumer and at every gap position.

**Performance.** The packet establishes no advantage over optimized or shipping Rust. Pair equivalent checked and leaf paths against inlined, unrolled and identically scheduled Rust NEON, then measure actual shipping integration separately. Try two independent LD3 groups with staggered ST4 stores to hide latency, retaining exact footprints and bounded tails. Report linked instructions, uncertainty and memory costs.

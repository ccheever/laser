# LLP 0049.017.012.000, Four word registers at the cut — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadcode232.txt, SHA-256 1a8eee4f633d398fd5dcddaee25dbe99a64e14acb79b37756513a3fdda2931f3

**Request revision.** I found one proof-budget gap and two areas where the packet leaves guarantees unverified.

1. **Expression budget.** `preflight` checks `c.header` before `specialize` expands kept register references into index expressions. A header containing repeated references can exceed the 256-node budget after substitution. Check `Group.bounded (specialize cut.facts c.header)` before comparison. Add a boundary test using repeated doubling of an index-relative kept word.

2. **Memory proof boundary.** `addressSpan` and `block_run` are standalone lemmas. `equivalent` establishes agreement with expanded abstract events. The packet shows no composition establishing physical address safety and snapshot stability across both LDP halves. Prove an eight-word expansion lemma and connect it to the execution refinement. Test remaining counts 7/8, maximum-length endpoints, and indices derived from earlier samples.

3. **Frame integration.** Whole-register write masks and scalar upper-lane clearing look correct. Helper-frame enforcement across aliases remains unverified here. Reject undeclared second LDP destinations, overlapping helper arguments through S/Q/V, preserved registers, incomplete inserts, and stale scalar-tail facts.

The cut induction correctly establishes actual physical facts before specialization and reestablishes them on backedges. I found no circular invariant argument.

**Performance remains open.** Compare all three schedules against unrestricted optimized Rust, matched intrinsics, and shipping Rust with identical writer and ABI costs. Inspect emitted instructions and measure paired uncertainty, code size, memory, tails and streaming inputs. Try independent mask temporaries to overlap both vector chains and a peeled scalar tail to eliminate invariant maintenance after the final vector group. Preserve ordered reads and prove the new exit path.

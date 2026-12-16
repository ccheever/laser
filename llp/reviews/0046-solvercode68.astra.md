# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/solvercode68.txt, SHA-256 8285337b65aaa803285ff2d338dcff6177b3f3ff83525bccb23e8c456c7a89f1

**Recommend revise.** Keep the experiment and Rust in production. The packet supports a plausible schedule, but establishes neither equivalence nor performance parity.

**Graph and ABI.** I found no obvious solver arithmetic defect. The adjacent carry survives joins, self-edges read old storage, exception masks preserve registers ≥256, and handler reads precede both stores. Ordered even ranges ensure termination. The Darwin adapter’s five full-width stack loads and caller-saved register usage look correct. The handwritten body appears consistent with the graph. Shared authorship makes that agreement weak independent semantic evidence.

**Comparison blockers**

- The 475 interpreted cases come from prepared application graphs. Visiting all 17 memory sites does not establish invalid exits, dirty scratch, every lane branch, or adverse joins. The native malformed and snapshot checks do not establish interpreted coverage. Run the independent bitwise snapshot corpus through both paths, including zero limits, empty graphs, self-handlers, duplicate successors, and registers 63/64/127/128/191/192/255/256/MAX.
- The vector scratch scan continues after the portable body would reject dirty input. Establish failure and fuel correspondence explicitly. Test budget exhaustion before validation completes and between the two stores.
- `tbz`/`tbnz` mask displacement to 14 bits. Demonstrate signed range rejection before encoding, independently of the span-analysis capacity. Add boundary, undefined-lane, conflicting-origin join and operand-mutation tests.
- The digest, assembly and linked-word gates establish fixture identity. A direct-call match somewhere in the executable does not establish that the timed integrated path invokes it. Verify each measured caller and fallback path.

**Rust challenge.** Benchmark checked safe Rust with the same unconditional adjacent carry, vectorizable full scratch reduction and independent change accumulators. Inspect optimized output and charge identical preparation, validation, adapter and allocation costs. Measure shipping Rust end to end, including its actual graph representation. Final-state agreement alone cannot establish equivalent work.

**K opportunity.** Use immutable descriptor witnesses to eliminate repeated bounds checks while retaining exclusive edits. Test reverse pointer traversal and independent SIMD reductions. Separately offer both languages a first pass that skips old-after loads and XORs, justified by validated zero scratch. Require paired results across both applications and layouts before claiming a lead.

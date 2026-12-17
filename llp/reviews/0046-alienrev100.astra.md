# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienrev100.txt, SHA-256 a3c659c85e755bfe1fe8296be1a7a4c1093528c25f6f98fcc783de17b5ffb167

**Decision — GO for bounded investigation only. No ratification, promotion, or new optimization authority.**

1. **GO — Loan facts.** Packed `solve` uses row indices, while four-word `solve` uses word offsets. Check both conversions independently. Chain has unit stride and cannot corroborate four-word alignment. Require independently reconstructed coverage, including unreachable links.

2. **GO — Replay.** Observe actual callee bindings before first use, independently of the lowerer's argument map. Inject the second-visit fault into execution itself. Rust validates outcomes and write prefixes but cannot establish K storage identity. Require missing, duplicate and truncated event controls.

3. **GO — Placement.** The supplied reader discards formal modes and obtains encoded words from inspection JSON. Independently parse modes, resolve nested operands, assemble and extract linked bytes. Demonstrate rejection despite coordinated producer corruption. Two disassemblers sharing a decoder weaken independence.

4. **GO — Cost study only.** Stereo duplicates two exchange instructions. Even two direct calls and one return exceed the two words saved before link preservation. Compare common branching and inlined Rust. **NO-GO** for a return convention without substantial real reuse.

5. **GO — Source comparison only.** Preserve ordered failures, recoverable sentinels and separate doubled-length overflow checks. Include simultaneous violations. Token reductions alone cannot establish readability. Relevant complete source examples are missing.

6. **GO — Inventory only.** Supplied swaps moves only `u64`. Packed and four-word solvers have different payload semantics. Neither establishes two algorithms needing both widths. **NO-GO** for generics pending genuine clients and bounded instantiation costs.

7. **GO — Inspection only.** The build script forces all checks for `plain`, confounding comparison with `copied`. Add ordinary checked separate compilation. Trace actual field stores and failure paths through linked consumers. Preserve decoding after duplicates. Existing row reuse could beat repeated decoding.

8. **GO — Checked cells only.** Count nonadjacent left, present right and exception loads separately. Adjacent left already reuses registers. Try checked inlining with four scalar results retained in registers. Preserve successor reads before edits, exhaustion, fuel and failure order. Two cells cannot estimate guard effects.

**Material blockers.** The packet lacks complete decoder inspection, linked artifacts, independent oracle implementations, workload frequencies and paired solver measurements. Transfer timings cannot establish solver parity. Compare equivalent optimized safe Rust with unrestricted inlining, independently tuned Rust and actual shipping Ibex3 separately. Record section and integrated timings, uncertainty, link order, memory and ownership results. Retain shipping Rust throughout.

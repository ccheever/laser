# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/architecture69.txt, SHA-256 1c8f88118d3470f8e5fcdd1f3332e55acb780261372405f351fe1d2b3619034f

## Decision

I would rebuild the optimization architecture around **one executable K meaning and an independently checkable schedule**. Keep ordinary K readable. Give agents control over every physical decision through a separate artifact that can be discarded and regenerated.

The important choice is where semantic correspondence originates.

### A. Derive the schedule from K — preferred

Elaborate K once into a typed graph with explicit control, ownership, storage versions, failure and fuel. Give operations stable identities. Let agents transform this graph through checked rewrites, then specify representation, placement, ABI, instruction selection, scheduling and physical registers down to individual bits.

Each transformation supplies a local refinement certificate. Preserve correspondence through fusion, duplication and elimination. Independently decode linked bytes and check the final realization, including callers and relocations. Reject unmet exact constraints with a witness.

Cache proofs by semantic dependencies. Ordinary builds skip optimization search. Unrelated edits should require neither rediscovery nor whole-program replay.

### B. Accept arbitrary machine implementations

Let agents submit bytes and relational proofs directly against K. This offers the greatest freedom, especially when a better algorithm destroys recognizable source structure. It also avoids committing the compiler to a transformation vocabulary.

Its hardest problem is reconstructing correspondence across independently designed loops, mutable memory and early exits. Proof maintenance could become more expensive than maintaining two implementations.

I would retain this as an escape hatch using the same refinement checker. **The schedule is a proof-construction aid, never a prerequisite for expressing an optimization.**

### Trust and limitation

Trust checked K elaboration and ownership, formal K and ISA semantics, the proof kernel and artifact binding under explicit platform assumptions. Keep agents, inference, optimization, assembly and linking outside that boundary.

The 28 conditional spans are encouraging. Replay and the prefix theorem still leave graph semantics open. The hardest obligation is preserving observable behavior when changing work itself, including exhaustion, self-reads and failure before writes.

### Decisive Ibex3 experiment

Build both architectures through integrated liveness. Have construction establish immutable graph validity. For private fresh scratch, represent untouched rows as logical zeros during the first reverse pass, materializing each row on commit. Preserve the public dirty-scratch contract separately. Prove zero-limit behavior and exception reads.

Give optimized Rust identical opportunities, including an independently justified unchecked control. Retain shipping Rust and identical-byte callers. The hand solver’s 24–25% integrated gain over original Rust coexists with a 2–5% loss against stronger alternatives.

Measure paired execution across independently varied placements, memory, proof size and incremental rebuilds.

**Falsifier:** If direct proofs accommodate this transformation with comparable replay and maintenance costs while derived schedules require solver-specific machinery, abandon the schedule-first architecture.

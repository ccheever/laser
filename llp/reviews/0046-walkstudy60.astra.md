# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkstudy60.txt, SHA-256 58510c97e899e046c849701a94479d9a3e48d9900c4a3f0fc8b29709a0a91eaa

**Favor one K traversal, with a smaller transfer contract.** Defer raising the eight-field limit, half blocks, branch syntax and calling-convention changes.

### 1. The proposed block exports redundant information

Once instruction `i` has been visited, `live_in[i] = uses[i] | live_after[i]`. With immutable uses, an unchanged `after` guarantees an unchanged `live_in`. Conversely, any changed `after` already requires another pass.

Exploit this invariant. Start from empty sets and handle the first sweep separately, accounting for uses even when `after` is empty. On subsequent sweeps, return four `after` words and two lanes containing the OR of the two vector XORs against old `after`. Compute and publish `live_in` only when needed.

Implement vector EOR with Lean lane semantics and exact encoding checks. Six named fields suffice. Benchmark against ordinary K and an eight-field block with compiler-generated comparisons. Half blocks introduce extra boundaries and risk duplicated guards. Ten fields expand the parser, bridge, witness and snapshot machinery without establishing a performance need.

### 2. Representation and traversal need independent guarantees

Retain compact fixed successor slots and use contiguous exception edges with offsets constructed directly by the engine. Measure padding, offset width and construction costs. Specialize fallthrough so the preceding reverse iteration’s new `live_in` can remain in registers.

Prioritize compiler support for checked fixed-width subviews and reusable bounds evidence. Validate extents without overflow, preserve overlapping reads, and finish successor reads before writes on self-edges. Specify malformed-input mutation semantics explicitly.

Prove the sweep invariant and termination separately from machine arithmetic. Test every intermediate state, including self-loops, duplicate edges, exception registers above 255, overlapping definitions and isolated bit 255.

### 3. The comparison risks crediting K for algorithmic improvements

Give optimized Rust the identical invariant, layout, fallthrough specialization and vector opportunities. Retain shipping Rust and the unchanged rebuild as separate controls. The thin-call loss implicates the boundary but does not quantify its contribution.

Run randomized paired measurements across link orders, with self-pairs, uncertainty and larger representative graphs. Inspect linked hot loops for spills, guards, reloads and stores. Record peak memory, graph bytes, clean and incremental build time, proof time, executable size and temporary disk usage.

**The strongest opportunity is eliminating redundant memory traffic while retaining independently checkable instruction selection.** Keep shipping Rust pending integrated evidence.

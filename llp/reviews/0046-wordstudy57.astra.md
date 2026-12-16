# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wordstudy57.txt, SHA-256 dd36fef1dbfe5aa7d20efe04e755acd49e44d677ab777c4a093d73ef6a40b139

**Recommendation — separate borrowing, placement and instruction selection into independently testable changes.**

1. **Immutable `Slice[u64]` in fixed and inline implementations.** Highest priority. Preserve element units through IR, witnesses, displaced checks, ABI guards and tail indexing. Normalize to byte footprints only at the machine boundary. Guard four elements for 32 bytes without multiplying an untrusted length. Require initialized, aligned, live storage and explicit endianness. A documented Rust borrowing interface is essential. `words()` alone supplies no such guarantee.

2. **General non-writeback `ldp` for Q and X pairs.** Implement both through one checked footprint model. Q pairs cover two adjacent 16-byte chunks, X pairs one. Initially retain existing prefix and alignment restrictions. Decode signed scaled offsets and both destinations independently from bits. Reject duplicate destinations, overlapping reads, out-of-range accesses and unsupported addressing modes. Initially forbid X destinations aliasing the base. Track both writes and preserve register order. Prove equivalence to corresponding independent loads.

3. **Expose register placement across useful operations.** Prioritize inline X-pair extraction into copy records, then investigate multiple immutable inputs and vector `orr`/`bic`. The strongest opportunity is keeping liveness intermediates resident across difference, union and comparison. Preserve exception ordering and conditional stores. The current single-view restriction limits this experiment.

**Challenge the comparison.** The 9–12% deficit against Rust NEON cannot be assigned to loading. Independently vary pairing, extraction, scheduling, guard placement and unrolling. Compare equally optimized Rust intrinsics, compiler-generated Rust and shipping `compute_liveness`. Give Rust identical borrowing and fusion opportunities. Inspect linked loops, spills and surviving checks. Measure dependency latency alongside throughput. Two independently scheduled loads may win.

**Evidence.** Require independent LLVM encodings, decoder mutations, asymmetric word patterns, mixed Q/X footprints, short slices, base invalidation, ownership checks and untouched outputs on failure. Measure paired application runs across placements, confidence intervals, peak memory, conversion, compile and proof latency. Include exception-heavy and upper-register workloads. Preserve compact raw measurements and reproducible manifests, discard temporary builds and bound proof caches.

Keep shipping Rust pending demonstrated parity on each primary integrated workload. Continue experiments while recording unresolved gaps. No ratification.

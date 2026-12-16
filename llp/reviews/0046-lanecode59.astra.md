# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanecode59.txt, SHA-256 5867c00b08183298c53466f13b60a11736a19571e081896d8c46f81d629572da

## Independent review — 45995ed6a → working tree

**Hold adoption pending correctness and performance evidence.** The packet supports the proposed result mappings, with several gaps remaining.

### Correctness and proof

- **Potential out-of-bounds publication.** `State::store` bounds writes against 64 bytes. The shown `validate` checks record dimensions and resolves each declared field, but I cannot establish that it rejects additional covered slots. Require `leaf.output_registers().len() == row.fields.len()` before emission. Append `str x15, [x8, #24]` to `repeated` and require rejection in direct, checked and proved builds. Lean’s arity check alone cannot protect direct execution.
- **Base preservation needs independent negative tests.** Existing packet mutations change the reported base while leaving encoded addresses unchanged. Retarget both stores to input x0 and update the packet consistently. Separately insert `umov x8, v0.d[0]` before the suffix and update `xWrites`. Both must fail for the intended reason.
- The signed pair-offset rejection and destination coverage arithmetic look sound. Repeated sources correctly remain legal only with independent destination coverage. Test mixed X/Q suffixes, maximal eight-word layouts, and paired Q stores at addresses eight modulo sixteen.
- Vector deduplication, separate X/V temporaries and full-state projection look appropriate. Add a reduction followed by a full reload that must succeed, plus a byte-wise addition returned directly through a lane that must fail proof. Exercise optimized and unoptimized Clang under register pressure.
- Lean establishes symbolic field agreement. Exclusive ownership, actual pointer validity, bridge constraints and publication remain outside that theorem. Demonstrate rejection of overlapping live inputs and destinations at the ownership boundary.

### Experiment design

`rustsimd` retains the original successor policy while `klanes` and `kstores` borrow successors. Add borrowed, always-inlined Rust SIMD and pair both K variants directly against it, `rustthin`, and unchanged shipping Rust. Separate checked-slice ABI cost from statically known extent. Verify every source replacement occurred exactly once.

`inspect` requires two Q pairs for Rust while accepting arbitrary offsets for those pairs. Record alternative valid Rust lowering and verify actual destination coverage independently. Avoid conditioning benchmark eligibility on preferred instruction selection.

Report randomized paired timings, confidence intervals by workload and link order, peak RSS, allocations, clean/incremental compiler and Lean time, proof bytes, temporary disk peak and linked size.

### How K could win

Specialize an internal four-word view path using proven extents, inline through the consumer, and fuse live-set comparison with register-resident results. Preserve public guards, exception semantics and exclusive publication. Benchmark alternative load/computation schedules and both store orders against equally optimized Rust.

No ratification. Packet-only review, without execution.

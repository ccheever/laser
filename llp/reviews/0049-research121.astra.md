# LLP 0049.011, Nearly free extraction — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/research121.txt, SHA-256 a2cfc04d7713a1e03377f67912e327fa339cf72a8ba576c7b5c2ec8f9d9115b0

## Independent review

**The borrowing experiment is warranted.** Neither timing isolates borrowing. Matching standalone assembly also leaves the strongest Rust comparison open because Rust can inline, combine iterations and eliminate intermediate results.

### Requirements

- Give `RegSet` transparent representation in the experimental build. Encapsulate the conversion to `&[[u64; 4]]` in Rust and flatten safely. Preserve allocation boundaries, alignment, initialization, shared lifetime and nonescape. Check word counts before narrowing to K’s `u32`. Specify empty inputs, oversized vectors and failure propagation.
- Separate proof obligations. Five Lean approvals support the portable consumer’s bounds reasoning. They establish neither host validity nor assembly equivalence. Check register clobbers, memory accesses, arithmetic and short-input behavior independently.
- Preserve the pinned shipping build, unchanged rebuild and changed-layout Rust control. Compare against idiomatic inlined Rust and optimized Rust with equivalent SIMD, batching and target features. Inspect integrated machine code. Give Rust every optimization offered to K.
- Measure paired, randomized runs across real fragmentation and size distributions. Report uncertainty, allocations, peak memory, scan time and analysis-plus-consumption time. Include boundary overhead and verify observable results. The synthetic aggregate cannot establish an emitter speedup.

### Experiments worth trying

1. **Fixed-width shared chunk loans** with an explicit remainder and reusable length evidence across imports. Stop if ordinary `blocks` plus `tail/take` provides equivalent proof reuse and code quality.
2. **General widening vector reductions** with independent accumulators and deferred horizontal reduction. K could beat the current loop by eliminating per-set scalar transfers. Prove flush bounds and wrapping semantics. Sixteen all-ones sets already overflow the current combined byte lanes if accumulated without widening. Test emptiness separately.
3. **Optional machine-cycle assertions.** Require a unique reachable unsplit sequence with a path from its end back to its start and onward to a return. Reject preheader-only, dead, split and ambiguous matches. This establishes structural presence only.

**Stop tests** include ownership failures, differential mismatches, proof regressions and unsupported control flow. Retain Rust for regressions or unresolved parity. The simplest baseline needs no K change. Use the explicit Rust view and existing `batch` and `empties`.

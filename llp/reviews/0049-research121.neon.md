# LLP 0049.011, Nearly free extraction — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/research121.txt, SHA-256 a2cfc04d7713a1e03377f67912e327fa339cf72a8ba576c7b5c2ec8f9d9115b0

**Independent Review**

*Rust comparisons:* Comparing K’s prepacked NEON loop against shipping scalar `RegSet::len` is misleading. `_base_batch` pays a horizontal reduction and GPR move (`uaddlv`, `umov`, `add`) on *every* 4-word set. Optimized Rust (`#[repr(transparent)]`, `as_flattened()`, `-C target-cpu=native`) can accumulate vector counts across many sets before reducing once, likely beating `_base_batch` with full safety. Worse, shipping Ibex3 queries individual sets across fragmented `live_in`/`live_after` `Vec`s; amortizing over one flat buffer ignores FFI overhead on short or empty vectors.

*Host contract, proof, and measurement:* `#[repr(transparent)]` permits a sound borrowed `&[u64]` view per `Vec`, but `LaserSliceU64` uses a `u32` length—the host boundary must reject `len > u32::MAX` and define trailing-element behavior (`blocks` silently drops `<4` words). The Lean proofs only cover the K fallback, leaving `unsafe asm` unverified; meanwhile, `check` matches exact raw opcodes without verifying cycle placement, so register reassignment or code motion breaks it. Measurements must include fragmented, empty, and non-constant inputs against an *accumulating* SIMD Rust baseline, not just scalar shipping code.

**Requirements vs. Experiments & No-Change Option**
- *Requirements:* Sound `#[repr(transparent)]` + `u32`-checked FFI contract; apples-to-apples optimized Rust baseline; realistic fragmented workloads.
- *Experiments:* First-class chunk loans; cycle-aware object verification; multi-set accumulating kernels.
- *No-change option:* Keep existing `blocks` + `tail`/`take` with an explicit Rust transparent view; add no K syntax unless proofs or codegen demonstrably improve.

**Ideas to Beat Optimized Rust (Same Guarantees)**
1. *Fixed-width chunk loans (`Slice[u64; 4]`):* Eliminate `take(4)` proof ceremony and expose static alignment and length to the backend.
2. *Verified vector-reduction folds:* Replace opaque per-element `unsafe asm` with structured SIMD accumulators whose associative reduction is provable against the scalar spec, hoisting `uaddlv` out of the loop.
3. *Batch FFI views:* Pass slice-of-slices to amortize boundary overhead across fragmented `Vec`s.

**Stop Tests**
- Halt language changes if ordinary K plus a transparent view matches new syntax.
- Halt kernel work if fragmented FFI overhead or Rust’s cross-set SIMD reduction keeps K slower.
- Halt literal opcode checks if register allocation breaks matching across callers.

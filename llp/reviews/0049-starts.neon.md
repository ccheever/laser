# LLP 0049.000, five starts — Google Gemini 4 Neon

**Family:** Google Gemini 4 Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory design review before results. Each seat received the identical prompt and draft through the measurement plan, common brief, directions and sealed first transfer. Builders never received the reviews.
**Input:** SHA-256 721fbc303ae5ba8f535c89a7bfc2125c5566bdd7442c1dbdca4447127655d735

**Direction:** Keep round one untouched; gate round two on proof depth and transfer rather than benchmark wins, tighten baseline contracts, and accelerate K via verified NEON register separation.

**Confidence:** High on evaluation design; medium on K’s speedup without seeing its backend.

1. **Falsifier and round-two gate.** Post-freeze, run one extra evaluator falsifier: split one editable buffer at runtime index `k` into two disjoint mutable slices passed to a non-inlined callee, plus an overlapping negative (`0..k+1`, `k..n`). Because `compose` only slices a read buffer and `bad.src` repeats one variable, symbol-only alias checks pass while hiding range-disjointness and cross-ABI proof work. Advance designs with honest TCBs, semantic (not byte-identity) checking, and clean `accumulate` transfer whose gaps are local—not fastest builds. Guard against overfitting by sealing a second unseen task for round two, freezing the harness pre-review, and diff-auditing round-two changes to reject task-specific heuristics.

2. **Challenge the Rust/assembly comparison.** Comparing verified compilers against "optimized Rust" and "available assembly" conflates safety contracts, tuning effort, and ABI noise. Assembly has no machine-checked proof; Rust speed swings with manual bounds elision and LLVM autovectorization; and per-call validation plus scratch resets at 64 rows or 1,024 words amplify prologue and alignment effects. Lock baselines to identical algorithms, required checks, and SIMD rules, and report TCB and verification costs beside latency.

3. **Faster K preserving guarantees.** Keep `solve`’s 256-bit rows and `carry`’s 4-lane state in Arm64 NEON registers (`ldp`/`stp` of `q` pairs, vector `bic`/`orr`), freeing GPRs for the six buffer pointers and counters, and hoist geometry/target proofs before the fixed-point loop. This removes K’s scalar-loop and register-spill bottlenecks while keeping verification local.

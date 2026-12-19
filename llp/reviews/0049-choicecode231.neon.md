# LLP 0049.017.012.000, Pure conditional values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choicecode231.txt, SHA-256 593d996a3e2b0e85b7d97c84795c6db8042bad2a47106ef0ebaf0a003283bfa1

**Disposition:** Hold (do not ratify). Core soundness proofs (`E.narrow`, `Group.joined`, `Group.compact_fold`, `equivalent`) are valid, and `check_paths`, `Decision.apply`, and `Group.join` correctly enforce real-edge budgets, unsigned-guard invalidation, and read/store effect ordering. Two concrete defects remain:

1. **Medium — Double kernel evaluation (proof-budget/perf):**
   - *Evidence:* `crates/laser-cli/src/prove_asm/entry/loopcheck.lean.in` (`byValue`, `validate`). When `allowSplit = true` and `authored` contains `.select`, `byValue` evaluates `source`, `actualFor true`, `lengthSlot`, and `choices p c l`; if `true`, `validate` recomputes all four inside `decide +kernel`, doubling proof-check cost.
   - *Fix:* Avoid recomputing `choices` across `byValue` and `validate` (e.g., define `valResult` once or branch on a single computed `Option Cycle`/`Bool` so `actualFor true` and `choices` run once).

2. **Low — Missing required test coverage:**
   - *Evidence:* `examples/crossing/entry/loops/group_tests.rs`. No test exercises nested conditionals (recursive `Group.compress` + `Group.join`), despite the replay constraint requiring nested-conditional coverage.
   - *Fix:* Add a nested-conditional `.lsrk`/`.lsrm` test in `group_tests.rs` asserting `byValue = true` and rejecting a mutated inner arm.

**Rust Comparison Challenge & How K Can Beat Rust:**
- Benchmarking scalar ARM64 (`batch`/`lanes`) against `rustc -O -C target-cpu=native` is skewed: LLVM auto-vectorizes `score` to NEON (4× `u32`/lane), while K's model is scalar-only. Claiming "no shipping Rust equivalent" also sidesteps standard `-O` Rust (or `core::arch::aarch64`), which is directly comparable on loop-carried `filters`/`hold`.
- **Beating Rust with equal guarantees:** Extend `Code`/`Trip` with verified 128-bit NEON ops (`ld1`, `cmeq`, `eor`, `bsl`, `add`) proved lane-wise under `AccessOK`. K already eliminates bounds checks and proves exact aliasing; verified SIMD + multi-accumulator unrolling can beat `rustc -O -C target-cpu=native` without `unsafe` or vectorizer heuristics.

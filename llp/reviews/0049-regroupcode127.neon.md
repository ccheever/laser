# LLP 0049.012.006, Equivalent reductions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regroupcode127.txt, SHA-256 b7c138bd6feed3f2dd958ade627bf550ce03d379e5346f7644d42299603fe843

### Code Review

**Checked-equality composition**
- **`simp` race with `eq_unfold` (`compare.rs`, `reductions.rs`):** `reduction{n}` proves `@L@ k = @R@ k`, yet `src.function.eq_unfold` stays in `@DEFS@` (and roots `@L@`/`@R@` precede `@DEFS@`). If `simp` unfolds `src.function` first—especially when a leaf is itself a `--require-model-eq` root—`reduction{n}` is bypassed. Exclude rewritten leaves from `defs` or apply `rw` before unfolding.
- **Silent 64-lemma cap (`reductions.rs:82`):** Exceeding 64 reductions silently skips emitting theorems, causing opaque caller-proof failures.
- **Hardcoded wrapper arity (`reduction.lean.in`):** `funext f@ARGS@` assumes every packet wrapper takes fuel `f`; fuel-free wrappers will break.

**Machine retry reliability & scope**
- **`SOLVE` drops `STANDARD` lemmas (`regroup.rs:5,73`):** Replacing `STANDARD` with bare `ac_rfl` breaks packets needing both bitmask/distributivity lemmas (`complement`, `highMask`, `and_or_distrib`) and AC regrouping.
- **Brittle scraping & silent no-op (`regroup.rs:41,73`, `proof.rs`):** Hardcoding `:12: error: ` and exact Lean strings disables retry on minor formatting or toolchain changes. If `strengthen()` matches nothing, `proof.rs` re-runs the identical failing script.
- **Narrow eligibility (`portable.rs:502,531`):** `term()` rejects unary ops/shifts/masks and caps DAG visits at 128, excluding masked scans and unrolled reductions.

### Challenging Rust Comparisons

Comparing a fixed 32-byte Arm64 `ldp`/`orr` block against shipping Rust conflates narrower preconditions with compiler advantage; tuned Rust using `std::arch::aarch64` over `chunks_exact(4)` emits the same instructions and lets LLVM inline and unroll.

To beat tuned Rust with equal guarantees, K should:
1. **Prove cross-iteration AC accumulation** across 2–4 NEON vector registers, folding once at the epilogue to hide `orr`/`umov` latency.
2. **Inline proved blocks into loops**, removing per-chunk ABI overhead.
3. **Propagate proved length invariants** to elide loop bounds checks—matching `unsafe` Rust speed without `unsafe` trust.

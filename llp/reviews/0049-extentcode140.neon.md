# LLP 0049.015.001, Reusing extents — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcode140.txt, SHA-256 4af1eaf94da270b2133b48e570d28b3a64424b0c521d01162d204fc5ee7a3298

**Merge verdict:** Approve. **Must-fix defects:** None.

**Semantics & joins.** Adding the reverse inequality `-dst + d*src <= 0` in `strideHyps` / `stride_bounds` is sound on normal completion of checked `u32` `Mul` (`src != dst`, `1 < d <= u32::MAX`, `exprValueFitsTy` on `src`). Lean proves `strideHyps_sound` unconditionally while keeping the overflow check intact. Loop joins remain sound: cutpoints require both incoming edges to prove any surviving row, so mutating `stride` drops the exact product fact (confirmed by the negative `pyramid` tests). Part 3 (`substitution.rs`) is an untrusted Farkas proposer emitting standard `FarkasCG { mults, div: 1 }` over original premise indices, rechecked by `pf.verify` and Lean; all arithmetic is checked (`checked_sub`, `checked_mul`, `u64::try_from`) and `cancelled` rows are rejected.

**Trusted contract translation & failure modes.** `extent_operand` and `clause_goals` remain inside the trusted boundary (unverified by Lean), but are tightly scoped to `requires_goals` (`entry = true`), leaving `ensures`, guards, and assignments unchanged. Only `u32` `Int` (`0..=u32::MAX`), `Local`, `SliceLen`, and single literal-scaled checked `Mul` are accepted; wrapping `*%`, non-`u32`, and compound subexpressions fail closed (`None`), retaining source-order runtime checks. Crucially, every product emits explicit `[0, u32::MAX]` range goals—even inside tautologies (`n*3 == 3*n`) or `not (A or B)`—preventing unsound elimination of trapping contracts. Failure modes are conservative: any mismatch between callee and substituted caller `requires_goals` fails closed in Lean. (Minor non-blocking note: `ContainerLen` is excluded, and `0*n` produces a harmless zero-coefficient term.)

**Production compatibility & cost.** No production Rust changes; mixed old/new compiler-checker pairs reject `pyramid` conservatively at cutpoints. Compile-time cost is negligible and strictly bounded (`PREMISES = 256`, `ATTEMPTS = 64`/fn). Certification rises from 22/32 to 25/32 only when all three parts combine (0→1→2/2 on the record chain), justifying keeping part 3.

**Performance & Rust inference.** The presenter has earned **no** speed or Rust-superiority claim—and rightly makes none. Linked `make`/`read` binaries are byte-identical across placements, `fern/prior` stays ~1.000 (0.993–1.005, mostly CIs spanning 1.0), and `fern` trails `tuned` Rust by 1.55–1.85× and `expert` by 1.32–1.62×. Beating `natural` Rust (~3.0–4.7×) reflects scalar SWAR versus naive code, not verification.

**Faster K with guarantees.** To close the gap to `tuned`/`expert` while keeping Lean-checked safety: (1) widen `row` from 2-pixel scalar SWAR to 4- or 8-pixel fixed-chunk slice windows (`top[i..+8]`, `next[x..+4]`) with a single induction counter so LLVM auto-vectorizes to SIMD halving; (2) certify the 7 remaining checks in `make` (shift/cut bounds) to eliminate residual guards around `shrink` calls.

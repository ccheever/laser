# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday231.txt, SHA-256 a81f8a5f78d20e03cedc5ecd0ff28b0d3730eeddb18980273fb3931326e611e6

**Review & Rust Comparison Challenge**
The revised research rightly splits target repairs, proof replay, and data boundaries, and avoids counting 13,593 vendor files as independent demand. However, the grid owner comparison (+8.4% append, +17.1% resize) is confounded by a mixed solver, differing boundaries, and Rust’s unchecked release overflow. Benchmark matched blocks against both shipping Rust and overflow-checked Rust, profiling *executed* checks rather than static counts (446 emitted checks ≠ hot path). K can outperform safe Rust while preserving guarantees by: (1) eliminating bounds/overflow checks via Lean-replayed contracts hoisted across loops and owner calls; (2) keeping inline `FixedArray` storage (`0043.014`) contiguous to cut heap indirection without unsound alias guesses; and (3) compiling non-escaping lexical slices to direct pointers.

**Execution Plan (Ranked by Exact3 Benefit)**

*Compiler Fixes (No Language Change)*
1. **Wasm32 Runtime Fallback:** Fix Clang 22.1.8’s missing `__multi3` deterministically—link a hidden-visibility freestanding shim archive (using `noinline` partial products to prevent self-folding) only when absent, never via blind link retries. Verify low/high words and carry boundaries against Rust `u128`.
2. **Checker & Proof Replay:** Separate fixing the literal-prefix cutpoint loss in `ce_fields_message` from adding two Lean-proved rules: lossless unsigned widening (`as_u64(u32)` range facts in `linearizeExact`/`exprValueFitsTy`) and positive-constant remainder bounds (`0 ≤ i % d < d` alongside `strideHyps`). Delete checks only upon independent replay.

*Bounded Language Trials (One Client, Separate Review)*
3. **Typed Loans:** Enable `Slice[i64]` on native owner boundaries (`Depth.load`) first; defer `Arena[i64]` loans until a second independent Exact3 consumer appears, retaining 1-byte failure / 8-byte success controls.
4. **Private Record Storage (`0043.014`):** Trial ≤4096 B numeric records with `FixedAsSlice` field-ordinal projection, whole-root conflict checks, and Pilot writeback provenance.
5. **Nested Nominal Imports:** Trial `gp_P` inside `DashPiece` across two modules to measure actual removed source joins, rejecting same-shape unrelated types.
6. **Remaining Syntax:** Defer named field reordering; low Exact3 leverage.

**Avoid**
Link-retry loops, toolchain-leaking syntax, unproved check deletions, spelling-based alias inference, field-splitting borrows, byte-to-typed arena casts, premature public ABIs, and general generics.

**Stopping / Withdrawal Criteria**
Withdraw on any soundness counterexample (missed trap, carry mismatch, loan alias), unbounded compile/Lean/stack cost, zero removed Exact3 workarounds, or redundancy after compiler fixes. Block production Rust replacement while matched time-ratio upper uncertainty exceeds 1.0 or guarantees regress. Draft unratified.

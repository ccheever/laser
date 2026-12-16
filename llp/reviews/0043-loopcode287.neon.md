# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode287.txt, SHA-256 a17cb1ccbb7011d26dee23ba712964b66be57edcfca4ba4f6ce1ef8b0fb6257b

**Correctness blockers & fixes**
1. **Method-call gap (`elaborate_calls.rs`)**: `call_operand` runs inside `lower_call_expr` without checking `skip.is_none()`, risking method-argument acceptance against LLP 0043.025.011. Fix: disable `FixedAsSlice` lowering when `skip.is_some()`.
2. **Partial label-order check**: `call_operand` only enforces `arg.label == Some(label)` for `as_mut_slice`; enforce positional label matching across all K call arguments before lowering.
3. **Unbounded recursion (`eval_pure.rs`)**: `default_val_for_ty` recurses unconditionally and serves `ParamMode::Out` (`lib.rs:223`), bypassing `row_loans` depth caps. Fix: add a depth bound or iterate.
4. **Missing decision tests**: `WRITE_LOCAL` writes `1.0`, not `-0.0` (untested signed-zero loop reentry); nested invalid paths, failed-translation traps, and stale-descriptor/missing-writeback controls are untested.

**Rust comparison & K speedups**
Benchmarking K's per-entry zeroed `FixedArray` against Rust is skewed: LLVM drops dead zero-init and hoists bounds checks, while K keeps eager zeroing and explicit checks. K can close or beat that gap while preserving guarantees via: (1) dead-store elimination for overwritten zero-init leaves, (2) stack-slot reuse across disjoint branches, (3) static-length bounds-check elimination on `FixedAsSlice`, and (4) removing Pilot's `make_owned()`+`clone()` double-copy (`lib.rs:578`).

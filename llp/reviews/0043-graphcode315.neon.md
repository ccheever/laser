# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode315.txt, SHA-256 d6ea72d5ad7a2f9d75a57621362b10c6d4fa63398e3ee67b9dc7b621833158fd

### Concrete Regressions (LLP 0043.028)
1. **Shadowing bypass in operation forwarding (`operations.rs`):** The `if let Some(op) = &mut self.operation` branch checks `target != &op.name` but omits `self.binding(target).is_none()` (present in the ordinary-caller `else` branch). A local variable shadowing `op.name` inside a template body will silently forward the operation parameter instead of being rejected as shadowed.
2. **Sequencing gap for pure-trapping operands (`elaborate_calls.rs`, `sequence_before`):** `sequence_before` returns early when `boundary == out.len()`. If both `args[0]` (`xv`) and `args[1]` (`shv`) lower to pure trapping expressions (e.g., `8 / x` and `1 / y`) without emitting `IrStmt`s, `xv` is not hoisted before `shv`; if `shr_arith` lowering or codegen evaluates `shv` first, trap order can invert. Similarly, `must_sequence` recurses through `PureExpr::Cast` without treating trapping casts themselves as requiring sequencing.
3. **Mask application and JSON counts (`lean_mask.rs`, `verify_cmd.rs`):** No concrete regressions observed in the changed paths—counted and sized replay enforce exact `0..n` ID order, the detached unsized API preserves arbitrary order via `apply_by_id`, and `CageLoad`/`CageStoreBarrier` reject approvals without mutating flags on failure.

### Challenging the Rust Comparisons
- **Weak Rust baseline:** K beats the hand-ported Rust baseline (`K/rs` 0.79–0.97), but that baseline (~322 µs on `true`, ~121 µs on `false`) is 5x slower than `Rust sort` (~60–65 µs) on `true` and ~1.7x slower (~72 µs) on `false`. Meanwhile `Kpack/sort` is 4.17–4.80x slower on `true` and 1.71–1.80x slower on `false`, indicating the `K/rs` advantage reflects a slow port rather than beating idiomatic Rust.
- **Non-zero specialization cost:** On `false`, `named` lags duplicated `copy` (`K/duplicate` median 1.085, Q3 1.258), showing monomorphized operation dispatch still carries overhead.

### Ways K Could Be Faster While Preserving Guarantees
- **Inline specialized `__kfn_*` targets and SROA `Copy` records:** Eliminate call and stack-copy overhead in monomorphized templates to close the `named` vs. `copy` gap.
- **Eliminate residual checks in hot loops:** Use `lean_functions` residual counts to ensure Lean certifies all slice/arithmetic sites inside specialized sort/pack loops so `unchecked` lowering removes runtime traps safely.
- **Adaptive, branchless sorting:** The 4–5x `true` gap points to data-distribution and branch-misprediction costs; adopt run/duplicate detection, small-range insertion sort, and cmov-friendly compare-swap while keeping bounds Lean-verifiable.

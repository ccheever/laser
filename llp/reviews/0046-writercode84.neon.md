# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writercode84.txt, SHA-256 78dd5ac8ba1174f359cdd67ea7373e1ac013b72da79eec182225da34d3f6a1ee

### Correctness, ABI & Generator Issues
1. **Unchecked `f.contracts` (invalid-data acceptance):** `writer::emit` never inspects `validator.contracts`. If `valid` has a `requires` precondition, `CheckedView::new` enforces it in C, whereas `CheckedWriter::finish` bypasses the C validator and can publish a `CheckedView` violating that contract.
2. **Compiler panics & ABI mismatch (`writer.rs:emit`):** `Plan::emit` uses `unreachable!()` on non-slice parameters and slice element types outside `{u8, u32, u64}`, panicking instead of returning `Err`. It also ignores `Ty::Slice { writable, .. }`: a writable validator slice emits `&'a mut [T]` in `CheckedView` (`borrowed.rs`) but `self.c{j}.as_flattened()` (`&[T]`) in `CheckedWriter::finish`, failing compilation.
3. **Zero-column syntax error:** If `validator.params` is empty, `pub struct CheckedWriter<'a> {}` fails Rust compilation (`E0392`, unused `'a`).
4. **Unsupported constructs & misleading diagnostics:** `Plan::parse` matches only `Stmt::While { guard_len: 0, decreases: None, .. }`; a valid loop with `decreases` falls through to `rejection(s)` and reports `"expected if condition: return false"`. Unary `!` (`Expr::Unary`) is also unsupported.
5. **CLI message (`main.rs`):** Using `--checked-writer` outside `build` prints `"--borrowed-view is a build option"`.

### Minimal Fixes
- In `Plan::parse`, reject non-empty `f.contracts`, `f.params.is_empty()`, writable slices, and non-`{u8,u32,u64}` elements with explicit `Err` (removing `unreachable!()`).
- Match `Stmt::While` generally and emit specific errors for `guard_len != 0` or `decreases.is_some()`.
- Support `Expr::Unary(Not)` on `bool` in `Context::expr`.
- Name the offending flag in `main.rs`.

### Required Test Coverage
- **Differential oracle:** Fuzz interleaved `push_*` + `finish` against `CheckedView::new` on valid/malformed data and single-operator mutations (`<` vs `<=`).
- **Negative compiler tests:** Verify clean `Err` (no panics, no writer emitted) for `requires` contracts, `decreases`, writable/non-slice/signed params, cross-column state, bad strides (`0`, `65`), and wrong loop order.
- **Runtime boundaries:** State rollback when a transition mutates state before rejecting (`runs.lsrk`), `u32::MAX` overflow in `new`/`reserve`/`push`, capacity exhaustion, mismatched `records_*` at `finish`, and empty columns.

### Performance Challenge & Beating Rust
Comparing `CheckedWriter` to a safe Rust producer plus `Graph::valid()` is a weak baseline: shipping Rust enforces validity by construction behind a private module with zero rescan. Meanwhile, `walk_graph.rs` already computes checked offsets in `prepare()`, so feeding it into `CheckedWriter` double-checks every record and adds per-push capacity/limit branches. `prepare()`'s `BTreeMap` and $O(|\text{insts}|\cdot|\text{handlers}|)$ loop also dilute the 14% prepared-row scan savings.

To beat safe Rust with the same guarantees, K should (1) **derive** structural fields (`start`/`end`) inside the writer rather than re-validating caller copies, (2) include `defs`/`uses` lengths in the view, and (3) use Lean proofs of `valid` to elide data-dependent bounds checks inside `solve`'s hot fixed-point loop—where safe Rust still pays runtime checks.

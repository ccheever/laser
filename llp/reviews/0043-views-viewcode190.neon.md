# LLP 0043.043.000, Returning one borrowed window — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewcode190.txt, SHA-256 15f24174a2f6f1ea3ed2256c33e42273fcd5ddd82ed403678f1448b81f66ab6f

### Blockers
None. No concrete soundness, lifetime, or proof-replay blocker found in the staged diff.

### Correctness & Proof Review
- **Caller lifetime, temporary cleanup, aliasing**: `Projections::attach` installs the surviving `(root, view)` shared lock *before* `release_temp_arg_view_locks` runs. Because `release_chain` stops whenever `locks` contains an entry with `l.root == id`, the projected argument chain stays live while non-projected temporary arguments (e.g. `a: y.as_slice()`) are freed immediately. `loan_ends::Groups::schedule` reuses `Projections::edge`, keeping last-use shortening and aliasing consistent across `let` chains and `pass(alias).tail(1)`.
- **Changed callee & alternate paths**: `Projections::check_returns` clones `known` per control-flow branch, invalidates any multi-definition local via `visit_bindings`, and enforces `block_always_terminates`. On the proof side, `complete_result` requires every `ensures` clause to have non-empty proof goals before `result_hint` is exported, so adding an unproved return path or dropping `ensures result.len==2` reliably breaks caller verification.
- **Trace alignment & Lean length routing**: `ProofTraceSchedule::length_calls` keeps `witness_ctrl.rs` and `eval_builtins.rs` in lockstep: known `returns_window` calls with a tracked `len_var` write the length slot directly with no opaque trace read, while opaque/untracked calls fall back to havoc + trace read. `PureExpr::constant_slice_len` aligns `RomRef`/`ByteStr` arguments across `record_args.rs`, `witness_ctrl.rs`, and `eval_builtins.rs`.

### Remaining Risks
1. **`WithLock` temporary roots**: In `with y = pick(a: x, b: x.tail(1))`, `check_stmts` on `init_call` truncates its own lock before `WithLock` pushes a lexical lock on the temp root, leaving the temp's lock on `x` lexical rather than shortened. Sound, but stricter than `let`.
2. **Loop-carried bounds**: `call_bounds::project` in `witness_ctrl.rs` only triggers when `dst` has `Ty::Scalar(ScalarTy::U32)`, so `returns_window` length facts are not projected into loop-carried invariants.
3. **Pass ordering assumption**: `IrFunction::returns_window()` assumes `Projections::check` / Law 1a already rejected invalid `project` signatures; any future pipeline invoking verification without `laws::check_grouped` could misroute a non-private or mismatched `project` function.

### Challenge on Rust Comparison & Speed
- The 29 vs 27 check delta between the inline control and `borrowed` is only 2 checks (`row.read_u16_le(0)` and `row[0]`), and the inline control's extra checks reflect missing local `.tail().take()` length propagation rather than a structural advantage of `from`.
- Being 7–10% behind flat matched Rust for count and PCs despite `bounds_eliminated` indicates the remaining gap is dominated by helper-call/inlining or slice-return ABI overhead, not bounds checks. Comparing a factored helper against flat Rust conflates call-boundary cost with check elimination; an inlined or flat K baseline is needed to isolate the actual cost of `from`.

### Disposition
**Approve** for the scoped private, read-only, single-root K `from` and Beam `project` slice returns.

# LLP 0043.043.000, Returning one borrowed window — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewcodefix190.txt, SHA-256 e55b8d7008a98dc55b1890ab4ded3c0deabe01b31250d69048010dcb49ee4ccb

**Recommendation: Revise** (one backend gap to close before landing).

### What’s Now Sound
The prior blockers are properly resolved:
- **Arity/label checks & `with` root**: `elaborate_stmt.rs` validates named args and rejects expression-`with` (`out_dst.is_some()`), while `Projections::check_with` enforces a local slice root.
- **Loan release**: `laws.rs` releases temporary argument locks after `WithLock` using the enclosing `lock_base`, and `loan_ends.rs` routes projected calls through `Projections::edge`.
- **Return & length proofs**: `Projections::check` tracks single-definition derivation across control flow; `witness.rs`, `witness_ctrl.rs`, and `eval_builtins.rs` keep `result.len` witness generation and Pilot trace replay aligned.

### Concrete Remaining Blockers
1. **Wasm backend likely still skips `WithLock::init_call`**: You fixed `laser-emit-c` and `laser-pilot`, but `laser-emit-wasm` is untouched in this diff. The wasm32 test in `returned_views.rs` only exercises K `let v = pick(...)`, not Beam `with y = pick(...)`. Verify whether the Wasm emitter executes `init_call` on `WithLock` (and add a wasm32 regression test for Beam `with`), or explicitly reject it on `wasm32`.
2. **Minor conservatism**: `Projections::check_returns` recurses into `WithLock::body` without processing `init_call`, so `with y = id(a: x) { return y }` inside a slice-returning function will be rejected. Not unsound, just a sharp edge to be aware of.

### Performance Assumptions Challenged
- **Byte-identical 5752-byte archives** only show Clang inlined a one-line private helper over a module-level `const TABLE` in one TU. That does not generalize to non-inlined helpers, multi-call-site register pressure, or Wasm ABI returns.
- **7–10% behind Rust** on count/PC is orthogonal to `borrowed` vs `local`: identical archives only prove the `from` helper didn't regress K further, not that K's slice-window lowering matches Rust's codegen.

Close the Wasm `WithLock::init_call` gap and this is ready to land.

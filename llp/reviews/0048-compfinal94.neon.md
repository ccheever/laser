# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/compfinal94.txt, SHA-256 64175778857701d0d1bdbda86372bb8734b70b3ec8bc5f4ebbdac130d176f4c5

**Code review (concrete blockers):**
No soundness, trace-replay, or preservation blockers remain in the changed Rust for static record returns (`operations.rs`, `compact/expressions.rs`), precondition/result projection (`record_args.rs`, `witness*.rs`, `trace_sched.rs`, `eval_builtins.rs`, `pilot/lib.rs`), or `preserve` (`preserve.rs`). Per-exit coverage (`record_exits == ens_certs.len()`), pre-pack argument matching (`accepts_args`), loop invalidation (`call_var` in `collect_modified_vars`), and `preserve` alias-reset/kill logic all hold.

**Minor hardening (non-blocker):**
- `crates/laser-verify/src/domain_ops.rs::expr_as_var`: guard `PureExpr::ResultVal(Ty::Scalar(_), _) => vmap.result_var` so a whole-record `ResultVal` can never alias `result.ordinal`; add a unit test.

**Challenging Rust comparisons & beating shipping Rust with equal guarantees:**
Non-inlined or weaker safe-Rust controls do not establish parity: shipping Rust relies on cross-function inlining, LLVM range propagation, and `unsafe` behind audited module APIs. To beat shipping Rust *without* `unsafe`, K should:
1. Carry refined record/loan facts across module boundaries so callers avoid redundant checks LLVM cannot eliminate across ABI/crate boundaries.
2. Link validation proofs to immutable slice epochs to eliminate data-dependent table bounds checks safely.
3. Pair `preserve`-checked Arm64 schedules with proven portable refinement to beat LLVM's register allocation and spilling in handler-heavy loops.

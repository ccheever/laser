# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode320.txt, SHA-256 e58e288deddef2923643f58b0cdb94a232773b6db5d7f1adcc77c9b39be1db64

**Independent Code Review — LLP 0043.029 (no ratification)**

**Correctness Blocker**
1. **Over-broad `LEAN_INDETERMINATE` in `crates/laser-verify/src/lean_diag.rs`:** `reconcile_lean_residuals` sets `ambiguous = module.closed_calls && !any(cutpoints_ok)` and checks `ambiguous` (not `has_dependencies`) in the site-level fallback (`else if ambiguous || callers.contains(&fn_id)`) and for the function-level `detail` string.
   - *Repro:* Any single-function K module with direct recursion or a loop cutpoint failure (no explicit cross-function calls, so `has_dependencies == false`). Unannotated sites (e.g., `x - 1`) get `LEAN_INDETERMINATE` instead of `LEAN_DIRECT_RECURSION` or `LEAN_CUTPOINT_FAIL`, making the `is_rec && module.closed_calls` branch unreachable whenever all functions fail.
   - *Revision:* Gate both the site-level `Indeterminate` branch and the ambiguous function-level message on `has_dependencies`.

**Audit Item**
- `domain_ops.rs` removes `callee.0 < f.id.0` from `VarMap::pack`; verify no other `VarMap::pack` caller supplies a `has_result` closure without enforcing proof-order availability.

**Verified Properties**
- **Graph/identity:** Iterative Kosaraju (`proof_order.rs`) orders callees before callers, preserves intra-SCC IR order, and keeps dependency-ordered modules byte-identical. `apply_sites` validates exact wire order (including zero-site rows) atomically before mutating flags.
- **Cutpoints, guards & traces:** Mutual cut edges remain opaque (`(chk ... false)` + havocs), preserving runtime guards; `Sunfish` refuses to cache failed builds as certified; trace schedules match `VarMap::pack` and index by `f.id`.

**Challenging Rust Comparisons & K Speedup Paths**
- Seven measured joins lost zero sites with identical spatial and dash object bytes, so this change supports no runtime performance claim. Rust comparisons often conflate proof coverage with backend inlining and LLVM optimization.
- To outpace Rust while preserving Lean guarantees: leverage dependency-ordered `ensures` summaries to elide interprocedural bounds/overflow checks, inline small certified callees *after* verification so removed guards unlock vectorization and register allocation, and expand linear-fragment coverage for slice/stride arithmetic.

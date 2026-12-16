# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode378.txt, SHA-256 0ec06a123fce8c3885e64d53bd1c780b92dc0d05cb251fb5f6cf206856460c16

**Review (no ratification)**

Prior Astra/Neon blockers are mostly fixed: `WithLock` runs `init_call` and invalidates `binding`; `Match` forgets `len_var` (and havocs it in witnesses); `visit_operand_writes` covers `ArenaSet`, `PoolUpdate`, `CageStoreBarrier`; `Facts::bind` tracks transitive reads; `Flow::join` keeps the strongest RHS per coefficient vector; `WhenIs` uses distinct `LocalId` binders.

**Remaining issues**
1. **`WithLock` `out_dst` (`verify_t1.rs:1184`):** `fresh_binding(out_dst)` runs before `body`, while `Give` never invalidates `out_dst` and `WithLock` skips post-statement invalidation. If `body` constrains `out_dst` before `Give` overwrites it, stale facts survive. Invalidate `out_dst` after `body`.
2. **Nested loops (`verify_t1.rs:381`):** `back_edge` still clones `body` and reruns inner widening, preservation, and `decreases` per outer pass, scaling exponentially with depth.

**Performance & safe optimization**
Exclude defective `--tier1-only` timings; no post-fix parity data is provided. Compare only independently verified (`--lean`) K builds against idiomatic Rust (slices, iterators), confirming identical traps and failure writes. Speed K safely by skipping inner preservation/`decreases` during outer widening and propagating `facts.bounds` through untracked temporaries for check-free loops.

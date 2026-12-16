# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode377.txt, SHA-256 b2ca9827bee5c259206ae3a1c47bea19a83ff8e9a02c1b8e398937cf85ccde17

**Review of 0043.012.002 repair (no ratification):**

**Blockers**
1. **`WithLock` write bypass (`verify_t1.rs:1176-1179, 1258-1264`):** `WithLock` is exempted from post-statement `forget_writes` and never invalidates `init_call` writes or `out_dst` (cf. `loop_writes.rs:114-125`). Stale `linear`, `bounds`, and `defs` facts survive into `body` and past the lock.
2. **Constructor invalidation gaps (`flow.rs:25-46`, `loop_writes.rs:20-43`):** `Facts::bind` records only direct `reads`, not transitive dependencies. In `let r = Rec{x: a}; let s = Sum::Ok(r); let t = Sum::Wrap(s); r.x = 999;`, `r` and `s` are dropped but `t` remains in `defs`. `visit_operand_writes` also omits `ArenaSet`/`PoolUpdate`.
3. **Join bloat (`flow.rs:97-115`):** When `left.linear != right.linear`, both `inv` and `inv + 1` are tested and kept if entailed. Across an `N`-arm `SwitchInt` or `N` `continue`s, redundant `+1..+N` copies accumulate, driving quadratic `prove_farkas` LP calls.
4. **Nested-loop cost (`verify_t1.rs:374-391`):** `back_edge` clones `body.to_vec()` and re-runs inner widening/preservation/`decreases` on every outer speculative pass, scaling exponentially with loop depth.
5. **Untracked/induction (`verify_t1.rs:882-903`):** Missing-slot `ForCounted` is conservative, but `let y = x` drops `facts.bounds` whenever `y` is untracked, retaining avoidable checks.

**Rust comparison & K speedups**
Exclude defective `--tier1-only` timings from all Rust comparisons; benchmark only independently verified K builds against idiomatic Rust (slices/iterators). K can gain verification and runtime speed while keeping guarantees by subsumption-pruning `Facts::linear` at joins, caching inner-loop summaries instead of re-cloning IR, and exploiting verified check-free codegen.

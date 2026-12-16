# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode377.txt, SHA-256 b2ca9827bee5c259206ae3a1c47bea19a83ff8e9a02c1b8e398937cf85ccde17

**Blockers**

- `verify_t1.rs:1178` — `WithLock` executes only `body`, then skips generic invalidation. `init_call` edits and `out_dst` writes can retain stale octagonal, linear and constructor facts. Test `x=a+b`, initializer edits `x=9`, then `fit(x,a,b)` with `(2,3)`.
- `verify_t1.rs:1191` — fresh match bindings forget scalar octagon slots but omit `len_var`. Revisit an arm with slices of lengths 8 then 0. A previous lower bound must never discharge the second access.
- `loop_writes.rs:visit` ignores `ArenaSet`, `PoolUpdate` and `CageStoreBarrier` even with `contents=true`. Establish that constructor expressions cannot depend on these contents or invalidate their owners.
- `contracts.rs:249–281` — name-based substitution can recurse indefinitely. Return `Some(x)` against `when result is Some(x) => x>=0`. The environment can map the original local to itself. Use distinct binder identities.

**Verification cost**

`Flow::join` repeatedly generates weaker bounds. Joining `h<=0` with `h<=1` retains both `1` and `2`, then subsequent joins can accumulate redundant relaxations. Keep the strongest proved RHS per coefficient vector. Nested `back_edge` passes recursively clone and reverify bodies. Measure depth scaling and test nested decreases with unchanged outer measures and inner continues.

**Rust comparison**

No parity evidence supplied. Compare equivalent checked optimized Rust and shipping Rust, including failure writes. K could accelerate hot loops through independently replayed invariant-based check elimination.

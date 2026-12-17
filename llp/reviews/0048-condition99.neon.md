# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/condition99.txt, SHA-256 2613700b0c46842dbdfaf2094983ab826588f3504da5b3a42f6c2ce69a9de887

**LLP 0048.007 Review (No Ratification)**

**Fundamental issues:**
1. **Side-entry gap:** `RegionBlocks.lean` only forbids non-fallthrough jumps directly to `b.cc`, not into interior instructions between `subs` and `b.ne`. Jumping to `st4` reaches `b.ne` with stale flags, forging a credit.
2. **Incomplete flag check:** `flags(w)` lists only three opcodes; newly admitted flag-setting words could silently clobber `Z`. Interior steps also risk `c.dest` writes, extra debits, control transfers, or `c.live` violations.
3. **Over-generalization risk:** Full flag dataflow unnecessarily complicates proofs.

**Simplest reliable mechanism:**
Run an identical backward straight-line scan in Pilot and Lean from `b.eq`/`b.ne` (`pc`) to a preceding `SUBS` debit (`d<pc`) for the same live clock `c`. Require every `k` in `(d,pc)` to have sole edge `k+1`, `c.live(k)`, no debit, `!writes(c.dest)`, and verified `!flags(w)` closed over all admitted words. Extend Lean's edge check to reject any non-fallthrough jump into `(d,pc]`.

**Rust challenge:**
Isolated loops understate shipping Rust's inlining and unsafe intrinsics, while safe Rust depends on fragile LLVM autovectorization. K can beat Rust with equal guarantees via proof-erased bounds, exact latency-hiding `ld3`/`st4` schedules, and caller-side contract propagation eliminating wrapper checks.

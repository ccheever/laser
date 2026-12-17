# LLP 0049.012.008, Logical iterations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepscode129.txt, SHA-256 b5b351b999fbb10a9186e637ac445cd1838a8fba1992996f5f1ea04440b2a851

**Code Review (LLP 0049.012.008 — No Ratification)**

The split-accumulator C emitter preserves first-failure order (early `return _st_4` before combining `_partials`) and passes 4-row splitting, but several RFC and soundness gaps remain:

1. **Native shape (`cycles.rs`) — High:**
   - `linear()` requires a conditional back edge on cleanup, violating the RFC by rejecting valid acyclic tails (e.g., width 2) and omitting tail-shape reporting.
   - Requiring interior edges to be `Edge::Next` rejects bodies with reachable failure branches (`_st != LASER_OK`), passing only when inlining eliminates traps.
   - `starts[..width]` and `exit > tail[0]/4` assume cleanup sits at higher addresses; valid LLVM block reordering will false-fail.

2. **Proof binding & trace (`caller/schedule.rs`, `body.rs`) — High:**
   - `schedule_guard` (`Schedule.fits`) is disconnected; `scheduled` still runs the guarded `step`, leaving C’s elided per-lane guard unbound.
   - `schedule_eq` uses `result` (collapsing `failed` and `exhausted` to `none`); `project_groups`/`trace` under arbitrary `Watch` is not instantiated for `target_turn0`, leaving trace equivalence unexported.
   - Hardcoded Lean names (`scheduled`, `additive`, `split_turn`) collide if multiple roots are scheduled.

3. **C emission (`emit/schedule.rs`) — Medium:**
   - Pasting one `sequence` `width+1` times undercounts `value_calls` sites.
   - `resolve` checks `S::Assign` in `before`, but should also reject `S::Call`/`S::Let` writing other outer locals that break `State := Word × Nat`.

**Prioritized Fixes:**
1. Update `cycles.rs` to accept acyclic tails, record tail shape, locate main/cleanup cycles by CFG rather than address order, and allow early-return failure branches.
2. Instantiate `Watch`-parametric trace equivalence for `target_turn0`, namespace Lean theorems per root, and bind `Schedule.fits` to an unguarded group step.
3. Reject non-`cursor`/`acc` outer-local writes in `resolve`.

**Challenging & Beating Rust:**
Matching 4 scalar accumulators against shipping/optimized Rust remains handicapped: `_proof_value_tally` pays 4 `x0` address ops and 4 SIMD→GPR crossings (`uaddlv`+`umov`+`cmp`+`cinc`) per 128B. With identical `prove-asm` guarantees, K can beat Rust by certifying a 4-row NEON block with `[x9, #imm]` loads, `orr`+`cmeq` masks, and vector accumulation—crossing SIMD→GPR once per group or loop.

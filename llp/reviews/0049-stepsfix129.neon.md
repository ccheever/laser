# LLP 0049.012.008, Logical iterations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepsfix129.txt, SHA-256 d66223023e8a2aa8ed032a504e8ed84fe18ef1550ca21a76f822ff4e71cf5318

**Follow-Up Code Review — LLP 0049.012.008 (No Ratification)**

The revision resolves prior high-severity gaps: per-copy guards align C with Lean, `schedule_trace` exports `Watch`-parametric equivalence, `body.rs` binds the demanded provider to the loop body, and `cycles.rs` handles width-2 acyclic tails and reversed placement. Remaining risks:

1. **Lost checks & C emission (`emit/schedule.rs`, `emit_stmt.rs`) — High:** `resolve` permits non-empty `invariants` (only checking they exclude `acc`), yet `scheduled` returns early, bypassing `While` invariant checks that Lean `body.rs` enforces. Pasting one `sequence` `width+1` times also undercounts `value_calls` sites and risks duplicate labels.
2. **Proof binding & first-failure (`caller/schedule.rs`, `body.rs`, `partials.lean`) — Medium:** `Option` still erases failing status/site (C's early `return _st_4` and `probe.c` mitigate this, but width-1/2/8 and non-split failure paths remain untested). `schedule_guard` (`Schedule.fits`) is an unused lemma, and Lean theorem names (`additive`, `schedule_eq`, `schedule_trace`) are unscoped.
3. **Native shape (`cycles.rs`, `native.rs`) — Medium:** Width-2 acyclic `cleanup` records only `tail..tail+n` (the packet), bypassing `--require-loop-words` bounds on surrounding tail instructions. `cycles::inspect` also assumes cleanup is reachable from `latch + 1`, risking false rejects if LLVM exits via an earlier branch.

**Prioritized Fixes:**
1. Reject non-empty `invariants` in `resolve` (or emit them in `scheduled`), and emit fresh copies rather than string-pasting `sequence` so `value_calls` counts match.
2. Measure the full acyclic tail block in `cycles.rs` and check reachability from any main-loop exit.
3. Namespace Lean schedule theorems per root and expand failure-injection tests across widths/modes.

**Rust Comparison & Beating Rust:**
`_partial_value_tally` executes 35 main-loop instructions: 4 `x0` setup ops, 4 SIMD→GPR crossings (`umov`+`cmp`+`cinc`), and 7 loop-control instructions (including redundant `cmp w10, w1`). Matching Rust on a standalone scan proves nothing about emitter speed; keep Rust in production. To beat optimized/shipping Rust with identical `--prove-asm` guarantees, certify a 4-row NEON block with `[base, #imm]` addressing and vector-lane accumulation, crossing SIMD→GPR once per group (or post-loop) with a single `subs`/`b.hs` latch.

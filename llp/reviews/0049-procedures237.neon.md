# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/procedures237.txt, SHA-256 1e8b5413794c36c5ca20422efeab58ff48722eee174b33abd603a3f512b503f2

**Blockers**
1. **Unmodeled register-register unsigned guard**: `lift.lsrm` guards unequal extents with `cmp w3,w1; b.lo done`, but `Decision.apply`/`explore` only models immediate `CMP` for `b.lo`/`b.hs`. Specify and prove two-register unsigned comparison tying `right.len ≥ left.len` to both views' bounds.
2. **Example misses stated requirement**: `lift.lsrk` reads `left[i]`/`right[i]` before writing them, never exercising read-after-write of an updated cell.
3. **Frame/SP soundness**: Require proving balanced `sp`/`x29`/`x30` save/restore on *every* exit (including `b.lo done`), rejecting mid-body `sp` edits or `x30` reads.

**Advice**
- Clarify whether `bl` unconditionally invalidates `nzcv` or requires explicit `clobber nzcv` on `proc`.
- Separate call-overhead from loop-body costs in timing reports.

**Discriminating Tests**
- Write `left[i]`, call a helper, then read `left[i]` (must observe updated value).
- Swap `cmp w1,w3; b.lo done` (must reject).
- Early-exit path omitting `ldp x29,x30` or modifying `sp` (must reject).
- Helper clobbering an undeclared live register or `bl` to helper interior (must reject).

**Rust Comparison & Beating Rust**
Comparing three `bl`/`ret` calls per element for 1-instruction helpers against *inlined* Rust measures call overhead, not verification cost; out-of-line Rust (`#[inline(never)]`) is penalized by AAPCS64. With the same guarantees, K can beat Rust by exploiting **custom zero-spill `proc` register conventions** (no leaf prologue/moves) and **proven non-aliasing + single-entry extent guards** to emit NEON/unrolled schedules where Rust stalls on ABI boundaries or alias/bounds checks.

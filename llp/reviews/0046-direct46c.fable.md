# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46c.txt, SHA-256 ac42294deb84861557a56a581ed42a5a5260e8c572f039d13d7c23cad00760ac

**Remaining blockers in .010 (not ratified)**

1. **Confounded evidence.** The 0.98× run changed both the attribute and the C compile (`clang -O3`, relink). Rerun with one variable changed and digests recorded, reported as the nine-process median with its interval. Parity does not meet .004's ≤1.0 upper bound.
2. **Trust class.** State what `--lean` does to the check mask. If it drops any dynamic check, the checked build is the primary result, because lean K against safe Rust supports no claim.
3. **Rust controls.** The 1.45× may be an out-of-line 40-byte out-parameter call measured against inlined Rust. Time matched Rust with `#[inline(always)]` and `#[inline(never)]`, plus the shipping decoder under its shipping profile (LTO, codegen units, panic mode, target CPU, LLVM version).
4. **Emitter mismatch.** The shown `emit_fn_sig` hints only `!f.export_abi`, so exported `decode_inst` gets nothing. If `LASER_ALWAYS_INLINE` expands to `inline`, a non-static definition loses its external symbol under C99. Emit a static always-inline body plus a thin exported wrapper.
5. **Admission rules.** Say whether `certify no_alloc` counts as a "user contract", and what combining with `--inline-records` does.

**Actionable changes**

- Check that the call edge is absent in the linked, timed binary (.009 style), with an unhinted negative control.
- Key caches on the hint instead of bypassing them.
- Bound duplication, since the test callers inline too.

**Beating Rust with the same guarantees**

Inlining only reaches parity. Decide status (table lookup, truncation, capacity) before any store, then construct directly in `rows[count]`, which preserves .001's untouched suffix. Discharge the `bytes[k]` bounds with an exhaustive 256-entry table proof.

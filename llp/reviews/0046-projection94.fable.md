# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/projection94.txt, SHA-256 7c7ed410973678e5c5391a54647f33ed86c8426ba9ffdde6cef5850c89b179a3

**Not ratified.** The direction is sound, but the experiment as written may not test it.

**Rust comparisons**
- The 2.07× ratio pits two-pass K against one-pass Rust; discard it. Like-for-like gaps are both ≈1.14, so the residual isn't records.
- Suspect the boundary: K is timed through public exports, Rust through safe calls that may inline into the harness. Put Rust behind `extern "C"` + `#[inline(never)]`, same flags, and regress time on rows to split intercept from slope.

**Gap**
`gathered` passes `row(...)`'s *result* to `fetch`. Parameter-only projection leaves it opaque, and `a>>2<values.len` doesn't follow linearly from `a<n`. Range can reach 3/3 while the Ibex3 gather keeps its check.

**Designs**
- **Argument schedule (recommended):** one plan `(fn, param, declared field index) → var`. Keep the dummy at the original index and append projected formals, so `params.length == args.length`, `lenParams` indices and `listNoDup` hold untouched. Unmapped actuals emit N opaques, `linearizeExact` fails, the check stays.
- **Whole-IR projection:** covers locals and results, but rewrites every serialization and trace point. Too much unverified translation first.
- **Private ABI specialization:** aligns execution with the proof, but disturbs codegen, drops and trap order. Defer.

**Risks**
- Appending moves literal-field sites after later arguments. Lean's `argSites` is order-insensitive; Pilot's trace isn't.
- Projected `FieldGet` must stop calling `record_int`, and a `RecordLit` actual becomes N expressions, not one opaque. Drive `PilotTraceFnSpec` from the same plan.
- Field-to-slot mapping is trusted: have Pilot assert at callee entry that each projected var equals the real field.
- Also check named literals out of declaration order, sub-word field ranges, and syntactic immutability.

**Beating Rust, same guarantees**
Safe Rust cannot drop the data-dependent `values[a>>2]` check without `unsafe`. K can, by certificate, if the guard is stated in storage units: `let r=a>>2; if (a&3)!=0 or r>=values.len: return ALL`, with `fetch` declaring `requires at.ordinal<values.len`.

**Trials**
1. Range reproducer plus mutants (equal-typed swap, other slice, overflow, reordered literal, desynchronized plan): each retains its check, and the forced-checks differential is unchanged.
2. Row-unit `gathered` against current, forced, flat and same-boundary Rust: keep only if `fetch`'s emitted check disappears and per-row slope beats Rust.

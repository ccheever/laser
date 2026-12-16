# LLP 0038, Direct tokens and paid gaps — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the token and gap experiments, tests, proof limits and performance comparison. LLP 0038 records the outcomes.
**Input:** Laser-Restore.B7CNoo/panel/restore.txt, SHA-256 b57148070456c362a5f00e30b50217fab33883cf4c28612af3238f0f9e2809c4

**Verdict: keep both ports as experiments, revise before any parity claim, and defer replacement and new syntax.** Correctness is good enough to move on, but strong parity is not shown and the evidence currently leans against it.

1. **The proofs do not reach the shipped code.**
   - Tracing `gap_window` against `gap_cell` by hand, the three representatives suffice and mark selection is right. The missing-charge control shows the cancellation fixture bites.
   - `GapWindow.agrees` is a detached model on native `bv_decide` axioms, and `DirectTokens.mask` only proves a constant folds.
   - Neither new export has an `ensures`, and the report says 26/29 functions verified without naming the three.
   - Tests ran in release, so `visit_window`'s `debug_assert_eq!` never executed. `assert!(!work.due_chunk(n - 1))` hides charging inside an assertion.
   - Next compiler step: make certified pure callees transparent in CheckIr, so "identity for every predecessor/context" and "window = fold of `gap_cell`" become `ensures` clauses.

2. **Matched Rust is a transliteration, not optimized Rust.**
   - Aligned is itself about 13% slower than shipping on long tokens and about 21% on gap tokens.
   - K is 22–26% slower than shipping on long, churn and gap tokens. The gap-tokens row is missing from the summary table, as are the visible and projection stages, despite "report all rows".
   - Replacement should be judged against the best Rust per workload: the faster of shipping and aligned, plus a freely written Rust using the same ideas (const mask, no window buffer).

3. **Parity is not demonstrated.**
   - K versus matched Rust is positive in nearly every tokens, restore and lines row (+2–10%), with several clear "slower" bands. "Open" is not parity.
   - Plugin LTO reaches about 0% on three of six lines inputs, but long and spaces stay at +2–3% and churn at +5%. It was not run on tokens or restore, where the clear deficits are.
   - Job parity is mostly dilution by the shaper, and restore includes a vector copy. Link-order shifts of 3–9% rival the effects.
   - Require a pre-stated equivalence margin against best Rust, LTO across all ops, and held-out real text.

4. **The boundary carries the ownership and ergonomics cost.**
   - Class order lives in K constants, Rust `raw + 1` and Lean literal bits.
   - The packed `state | mark << 4` result is decoded by hand.
   - A `no_trap` constant returns `Result`, needs `expect` on every tokenize call and adds 8 bytes to the future.
   - `1u64 << code` silently assumes at most 63 classes.
   - Decisions: exported compile-time constants, infallible ABI for `certify no_trap`, generated struct returns and one generated class enum. I agree with dropping the style tables and adding no syntax or search yet.

5. **K can go faster with the same guarantees.**
   - Charge direct runs with `uninterrupted()`/`due_chunk`, as gaps do, instead of `due()` per scalar. Suspension points stay identical.
   - Export an alias table and an attach-predecessor mask, checkable over the same 4,900 cases. Only CM/ZWJ attachment stays slow, which removes most Thai calls. This adds Rust decoding, so the alternative is K owning the loop under a paid budget.
   - Export and prove an absorbing-state predicate for `gap_cell`. Once reached, remaining cells need only bulk charging, so the 17 window calls collapse to one or two.
   - Ship bitcode/LTO by default and investigate the churn fixed cost.

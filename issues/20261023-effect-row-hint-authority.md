# Effect-row hint substitutes the expected authority and can misreport a uses mismatch

**Status:** Open
**Systems:** Compiler
**Author:** Claude (Fable 5.1), LLP 0008 rung 1
**Date:** 2026-10-23

`crates/laser-sema/src/check/mod.rs`, `effect_row_mismatch`: to decide whether two function types differ only in their effect rows, the probe copies the expected `uses` authority onto the found type before `can_unify`, because a closure's authority is not yet resolved at that point. When the found authority is resolved and differs from the expected one, the mismatch is erased from the probe and the diagnostic still speaks only of effects ("differ only in their effect rows", with an effect-row suggestion). The ordinary `E_TYPE_MISMATCH` still fires, so this is a wording defect, not a soundness one. Reported by the Grok reviewer of the LLP 0008 rung 1 `lane-cli` diff; an attempt to compare resolved authorities directly broke the hint for the plain case (the closure's `uses` is `Some([])` where the expected is `None`, or the reverse), so the authority representation needs a deliberate equivalence before the probe can compare it. Fix: define when two `uses` sets are equivalent for a closure argument, compare them in the probe, and return no hint on a real authority mismatch; add a regression with a parameter type carrying a non-empty `uses` and a closure that cannot satisfy it.

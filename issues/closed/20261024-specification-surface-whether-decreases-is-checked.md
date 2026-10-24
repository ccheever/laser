# Specification surface: whether decreases is checked on loop entry and on jumps, and whether a condition that moves a clause operand should be rejected (design question)

**Status:** Closed
**Resolution:** LLP 0007 P63 (2026-10-24, inferred, pending ratification) chooses Dafny-style checks only for iterations that run and retains conservative E_USE_AFTER_MOVE for condition consumption; zero-trip n = -1 and consuming-condition fixtures pin the policies.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[inferred] LLP 0007 P63 under “Specification follow-up — 2026-10-24” remains
pending ratification: evaluate loop measures only for iterations that run,
following Dafny's rule, and retain conservative condition-move rejection.
[observed] `tests/conformance/specification/decreases_zero_trip.lsr` pins
`n = -1` as passing, along with final-negative, continue, break, and unevaluated
measure cases. `condition_operand_move.lsr` pins the consuming-condition
program as `E_USE_AFTER_MOVE` even with a helper returning false; its note
explains that clauses may run after any condition evaluation admitting another
iteration. Pilot, C, and Rust agree on these verdicts.

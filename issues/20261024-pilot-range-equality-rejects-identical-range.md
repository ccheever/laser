# Pilot range equality rejects identical range values

**Status:** Open
**Systems:** Compiler, Pilot
**Author:** Codex (lane-semantics-5)
**Date:** 2026-10-24

[observed] `laser verify semantics/corpus/range_equality.lsr` diverges on
`assert (0..3) == (0..3)`: Pilot fails and Lean passes. Pilot
`Value::partial_cmp` has no Range case, so equality rejects even identical
ranges. The exact structural model exposes this previously hidden defect.
See semantics/DIVERGENCES.md D3 for the specification reading and witness.

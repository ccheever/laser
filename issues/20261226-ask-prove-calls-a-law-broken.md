# ask --prove calls a law broken when the prover's case breaks nothing here

**Status:** Open
**Systems:** Laser S
**Author:** Charlie Cheever
**Date:** 2026-12-26

When the prover finds a case that breaks a law, `prove` in `r/bounded.py` plays it here first. If nothing breaks, it still says
`the prover says a check` and counts the law as broken. That happens where the prover knows only roughly what a sum or a product of
floats is, so the case may not exist.

    cd r && python3 -B laser.py ask tests/reals_laws.lsrr mean order sums --prove 4

On 2026-12-26 it was so for 27 laws of the test files, 13 of them in `fooled.lsrr` and `tricked.lsrr`, which are wrong on purpose.
`check` calls none of them broken. What to say instead: that the prover has a case, that playing it broke nothing, and what of it is only
known roughly. Whether it counts as broken is to be decided with that.


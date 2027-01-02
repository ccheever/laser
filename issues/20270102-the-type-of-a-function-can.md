# The type of a function can't say shared

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-02

`fn next(shared r: Ring, meanwhile: fn(shared Ring))` is refused: a function that is handed over takes only what it looks at, and with `edit` what it changes. A fresh author wanted it for a step that does nothing in the program and lets an interrupt run in a law ([LLP 0068.004.001](../llp/0068.004.001-a-device-comes-from-outside.rfc.md#what-a-drivers-author-runs-into)).

There is a way around it that reads better: the function takes any type, and the law brings one with the same steps, as in [`one/raw/between.lsr`](../one/raw/between.lsr). So this waits until somebody needs it without a law. What it takes: `type` in `r/syntax.py` reads `edit` there, and the modes of a function's type have to carry `shared` to where it is filled in, in `r/generic.py`.

    fn next(shared r: u32, go: fn(shared u32)): go(shared r)

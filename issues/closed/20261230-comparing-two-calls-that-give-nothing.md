# Comparing two calls that give nothing is accepted, and the C is refused by Clang

**Status:** Closed
**Resolution:** Any comparison of two calls that give nothing is refused with the message that assert had (beside in r/readings.py). Three lines in r/tests/wrong.txt test it.
**Systems:** Compiler
**Author:** Claude Opus 5.6
**Date:** 2026-12-30

Found on 2026-12-29 by damaging right programs at random, for LLP 0068.040.001.
It was so at `9fba3b4827` as well.

```
fn nothing(edit x: u32): x = 1
pub fn f(x: u32) -> bool:
	var y = x
	return nothing(edit y) == nothing(edit y)
```

`build -o OUT.c` ends with 0, and the C has `return ( == );`. Both sides have no
type, so they are equal, and nobody asks if there is anything to compare.
`nothing(edit y) == 3` is refused as it should be, "nothing and u32 do not go
together", and so is `<`.

An `assert` with such a call on one side or on both made the compiler fall over
with a `TypeError`. That has a message since LLP 0068.040.001 (`s_assert` in
`r/body.py`), "this gives nothing to compare". The rest wants the same one, where
the two operands of a comparison are read (`beside` in `r/readings.py`). It
refuses something that is accepted today, so it was no matter for that RFC.

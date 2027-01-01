# stops shows what no run gives of pick between floats

**Status:** Closed
**Resolution:** In a question, pick takes one element after the other and goes by way of a union (r/lanes.py). tests/lanes_proved.py runs each operation and asks the prover about the same numbers.
**Systems:** Compiler
**Author:** Claude Opus 5.6
**Date:** 2026-12-31

Found on 2026-12-31 by a fresh agent that ran each operation on vectors and asked
the prover about the same numbers. It is so at `9bd7c200e5`:

```
fn larger(x, y: f32x4) -> f32x4:
	gives not (x[0] == 1.5 and y[0] == 2.5) or result[0] != 2.5
	return x.gt(y).pick(x, y)
```

`stops` says that it fails no check. `ask` calls it once with 1.5 and 2.5, gets
2.5, and that refutes the `gives`. It is so for all seven types with floats, from
`f32x2` to `f64x8`. Words are fine.

`pick` casts its vectors of floats to vectors of words and takes the bits from
one or the other. C keeps the bits in such a cast. CBMC 6.11.0 takes it for one
of numbers, so 2.5 becomes the word 2. For `as` between vectors the compiler has
known this for long (`recast` in `r/lanes.py`), but `pick` had a cast of its own.

None of our programs uses `pick` between floats. The repair and the test that
would have found it are in
[LLP 0068.023](../../llp/0068.023-every-proof-confirmed.rfc.md#a-cast-that-cbmc-takes-for-one-of-numbers).

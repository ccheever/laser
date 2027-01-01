# A file that is given something can't give it on

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-01

`use ring as r with N = 4` gives a file something. If that file uses another one and wants to
give `N` on, it is refused, and since 2026-12-31 it hears what to write:

```
use last as l with A = N        // mid.lsr: this file was given N itself and can't give that on as it is.
const MINE: u32 = N             // Give it a name here, and then that
use last as l with A = MINE
```

What stays is that two copies of `mid`, for two different `N`, then give two different things to
`last` under one name, and that is refused too: "last is used in two places, and only one of them can
say what it is given". `use last as` another name can't help there, as both copies have the same text.
Nothing comes out wrong in either case. The workaround is to use `last` in the file that knows the numbers.

[inferred] What it takes: naming.py finds copies by the words behind `with`, before anything is parsed.
It would have to put in what the file itself was given (`A = 10` for `A = N`), call the copy by the front of the one that uses
it (`s1_l_`), and find the way of a `use` by that front too, in `ways` and in `copies`. The parser must not
replace the `N` in front of the `=` in `with N = N`, the most natural way to write this. Two copies may only
be one if the words that were put in mean the same everywhere.

Found on 2026-12-31 by a reviewer who was looking for wrong results.

# A shared word that may begin at an uneven address is called a missing element

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-02

What is `shared` has to begin at a multiple of its size. Where that isn't so,
the program stops, and it says `there is no such element`, also if there is no
list, no array and no index in it:

```
record Odd: a: u8, x: u32
fn add(shared x: u32): x.add(1)
fn both(edit o: Odd): add(shared o.x)
law l():
	var o: Odd
	both(edit o)
```

[observed] `check` says `l: there is no such element` for the line that lends
`o.x`, and so does a program that runs. `stops` says the same of a function
that lends a word as `shared` which it has itself as `edit`, because whoever
calls it may have such a record. Whoever reads that looks for an index.

[observed] `even_start` in `r/share.py` stops with `INDEX`. Another number
changes the C of each program that lends with `shared`, threads too, so this
is a change of its own. `UNEVEN` is there, for what C hands over.

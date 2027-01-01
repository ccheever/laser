# A function called note can't be handed to an inline function that calls it for what it changes

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-30

A function of the program may have the name of a word of the language. But if
one is called `note`, changes what it is lent, and goes to an `inline fn` that
calls it as a statement, the program is refused, with a line that is fine:

```
record Kept: last, n: u32
fn note(edit k: Kept, v: u32): k.last = v
inline fn each_of(edit k: Kept, xs: u32[], f: fn(edit Kept, u32)):
	for x in xs: f(edit k, x)
pub fn last_of(xs: u32[]) -> u32:
	var k: Kept
	each_of(edit k, xs, note)
	return k.last
```

`note.lsr:4: expected a value, found 'edit'`. With the name `noted` it is
built. [inferred] `f(…)` becomes `note(…)`, and as the first word of a line that
is the word that prints something while a program runs under `run`.

Found on 2026-12-30 while looking for wrong results in loops.

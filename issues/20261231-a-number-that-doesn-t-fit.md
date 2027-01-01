# A number that doesn't fit the word beside it is refused with a type nobody wrote

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-31

A number without a type takes that of the word beside it. If it doesn't fit there,
it becomes a `u32`, a `u64` or an `i64`, and so these are refused:

```
pub fn f(b: u8) -> i32: return b * -127                     // wanted i32, found i64
pub fn g(b: u8) -> i32: return b + 300                      // wanted i32, found u32
pub fn h(b: u8, w: i32, c: bool) -> i32: return b * (w if c else -127)
```

`(-127 if c else 5) * b` is built, so the order of a product decides. (Since 2026-12-31 a number in
a choice takes the type of the other side if it fits there, whatever is wanted around both.) Nothing comes
out wrong: it is only refused, and `i32(b) * -127` is built.

[inferred] Another rule isn't worth it. The type that is asked for is often no more
than a hint, that of the neighbour. If it decided here, `a +% 300` would give another
number in programs that are built today. What helps is a message that names the number
and says what to write, since no `i64` stands in that line: "-127 is no u8, so it is
an i64 here, and i32 is wanted. Write `i32(b)`".

Found on 2026-12-31 while looking for wrong results in loops.

# An outer function called f_both and an inner one called both have one name in C

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-30

`fn both` is called `f_both` in C, and the door of `pub fn f_both` has that very
symbol (`DOOR` and `CALLED` in `r/rt.h`). So this program is refused:

```
fn both(x: u32) -> u32: return 1 if x < 2 else both(x - 1) +% both(x - 2)
pub fn f_both(x: u32) -> u32: return both(x)
```

`build -o x.o` says "what S makes has a f_both of its own, so `pub fn f_both`
needs another name", which is clear. But it only says that if Clang keeps the
inner function. If `both` is so short that it goes away, `x.o` is built, and the C
of `build -o x.c` is an error with `-O0`: "symbol '_f_both' is already defined".
The names of `r/rt.h` do the same, like `pub fn to_u8_f64`.

Nothing wrong is built. A hunter found it on 2026-12-30.

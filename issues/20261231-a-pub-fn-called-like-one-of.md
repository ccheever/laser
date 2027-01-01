# A `pub fn` called like one of Laser's own C functions doesn't build with -O0

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-31

`rt.h` has a `static inline` function `sub_u32`, and a `pub fn` keeps its own name for
whoever links with it. If Clang doesn't put the first one into its callers, both have
the same name for the assembler: `error: symbol '_sub_u32' is already defined`
[observed, 2026-12-31]. With `-O3` and `-Os` it builds, with `-O0` it doesn't.

    pub fn sub_u32(xs: u32[], init: u32) -> u32:
    	var s: u32 = init
    	for x in xs: s -= x
    	return s

    python3 -B r/laser.py build x.lsr -o x.o --flags="-O0"

An `extern fn` with such a name is refused (`own_in_c` in `r/names.py`). For a `pub fn`
that would refuse programs that build today. Giving Laser's own functions a name for
the assembler that nobody can write would do it without.

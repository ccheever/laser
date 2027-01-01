# Clang breaks at a chain of 280 operations that wrap

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-12-30

A chain of 280 `^` or `+%` in one expression breaks Clang ("unable to execute
command: Illegal instruction: 4"), as `.o`, as `.dylib` and as `.c`, there also
with `-O0`. 270 are built, and so are 800 checked `+`.

`wrapped` in `r/body.py` puts each one into the next, with two casts and two pairs
of brackets. [inferred] Clang's stack runs out, as it warns just before that it is
nearly exhausted. Such a chain is what a program writes, like a table of bits that
was unrolled. A name of its own for every hundredth part would do.

A hunter found it on 2026-12-30.

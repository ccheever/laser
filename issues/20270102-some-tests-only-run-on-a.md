# Some tests only run on a Mac, or only with Apple's Clang

**Status:** Open
**Systems:** Compiler, Tests
**Author:** Charlie Cheever
**Date:** 2027-01-02

On 2027-01-01 the whole suite ran for the first time with LLVM's Clang 22 on a Mac,
and once on Linux (Arm, Clang 20). Both showed real mistakes, which are repaired:
each `fast` body was refused, `fmod` was not found in `run` and `ask`, and with a
full disk nothing was built. What is left is about the tests.

**With LLVM's Clang 22 on a Mac** 3 of 451 fail, as they know the numbers of Apple's:
- `show` and "arms and few turns" want vectors for a loop that adds up. Clang 22 gets
  none there, on purpose: see `SUMS` in `r/rt.h`.
- `ships.py` counts the instructions of a turn.

**On Linux** these ask for a `.dylib`, which is refused there ("for arm64-linux this
writes OUT.o and OUT.so"): "build doors", "build tree", "build kinds", "build crowd",
"what only a build shows", "what libraries need", "names of functions from outside",
`arms.py`, `built.py`, `disk.py`, `halves.py`, `library.py`, `names.py`, `parts.py`,
`texts.py` and `units.py`. One name for the ending, by the system, would do for most.

`machines.py` also builds for a Mac, and that takes the headers of a Mac. And the
machine had no CBMC, no Lean, no Node and no Rust, so nobody knows what the tests
that need those say on Linux.

# String append through an inout or parameter string copies the whole receiver (P53 StrAppend does not fire); T4 author measured quadratic concat

**Status:** Closed
**Resolution:** P61 delays whole-chain append until suffixes finish, then reuses mutable local, inout and field storage with geometric growth; lockstep and measured direct T4 variant.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

<what is wrong, where, and how to reproduce it>

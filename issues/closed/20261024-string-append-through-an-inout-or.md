# String append through an inout or parameter string copies the whole receiver (P53 StrAppend does not fire); T4 author measured quadratic concat

**Status:** Closed
**Resolution:** P61 delays whole-chain append until suffixes finish, then reuses mutable local, inout and field storage with geometric growth; lockstep and measured direct T4 variant.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`); the title states the construct and the diary line gives the workaround the author used. Fixed by Build 6 (LLP 0007 P61).

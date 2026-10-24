# Native does not lower list.clear

**Status:** Closed
**Resolution:** P61 lowers clear with element drops and retained capacity in C and Rust, preserving alias and iteration traps; native lockstep fixtures.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`); the title states the construct and the diary line gives the workaround the author used. Fixed by Build 6 (LLP 0007 P61).

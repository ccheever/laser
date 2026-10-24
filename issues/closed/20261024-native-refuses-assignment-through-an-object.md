# Native refuses assignment through an object handle whose right-hand side mentions the handle

**Status:** Closed
**Resolution:** P61 retains a cloned receiver handle before root-mentioned RHS evaluation, preserving bounds, original-cell stores and reservation rechecks; native lockstep fixtures include handle rebinding.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`); the title states the construct and the diary line gives the workaround the author used. Fixed by Build 6 (LLP 0007 P61).

# Native refuses const items used as values (T4 author turned 52 constants into functions)

**Status:** Closed
**Resolution:** P61 inlines immutable literal, tuple, record, variant and dependent constants in both emitters, with named refusal for cached object identity; native lockstep fixtures and main reachability.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`); the title states the construct and the diary line gives the workaround the author used. Fixed by Build 6 (LLP 0007 P61).

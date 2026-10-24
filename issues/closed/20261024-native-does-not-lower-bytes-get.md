# Native does not lower bytes.get (T4 author worked around with a List<u8> table)

**Status:** Closed
**Resolution:** P61 lowers bytes.get to Option<u8> in C and Rust, retaining operand snapshots and returning None outside bounds; native lockstep fixture.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`); the title states the construct and the diary line gives the workaround the author used. Fixed by Build 6 (LLP 0007 P61).

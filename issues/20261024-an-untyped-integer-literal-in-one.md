# An untyped integer literal in one branch of an if-expression defaults to i53 instead of taking the other branch's size type

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

Found by the fresh Laser author of the parser performance change task T4 (LLP 0008 Build 4; `ladder/04-parser/changes/laser-T4/DIARY.md`, tagged `language`): an untyped literal `0` as one branch of an if-expression whose other branch is `size` is rejected with E_IMPLICIT_CONVERSION because the literal defaults to i53 instead of taking the branch type. Reproduce: `fn f(c: bool, n: size) -> size { if c { n } else { 0 } }`. Build 6 left it open as a typing-rule question.

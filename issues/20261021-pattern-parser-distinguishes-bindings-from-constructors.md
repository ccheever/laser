# Pattern parser distinguishes bindings from constructors by initial capitalization

**Status:** Open
**Systems:** Compiler, Language
**Author:** Charlie Cheever
**Date:** 2026-10-21

<what is wrong, where, and how to reproduce it>

The v0 parser (lane 1) turns a bare identifier pattern into `PatternKind::Path`
(a constant or unit constructor) when its first letter is uppercase and into a
`Binding` otherwise. LLP 0001.002 §2 says no casing or naming convention is
enforced, so `let X = 1` currently means a constructor pattern. The fix is to
emit `Binding` for every bare identifier and have the checker treat a binding
whose name resolves to a unit variant or constant in scope as a constructor
pattern; both must change together. Reported by the GPT reviewer of lane 1 on
2026-10-21.

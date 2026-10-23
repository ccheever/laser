# Formatter hoists a comment out of an empty block

**Status:** Open
**Systems:** Compiler
**Author:** Claude (Fable 5.1), LLP 0008 rung 0
**Date:** 2026-10-23

`laser fmt` prints an empty block as `{}`, so a comment that was the block's only content has no insertion line inside it and the fallback hoists it before the enclosing statement, outside its block:

```laser
fn f() {
  if true {
    // keep inside this block
  }
}
```

formats to `// keep inside this block` above `if true {}`. The comment survives and formatting is idempotent, which is what LLP 0008 rung 0's descoped rule guarantees, but the placement leaves the block. Fix: record block anchors and print a commented empty block across lines. Reported by the Sol reviewer of the `lane-fmt` diff on 2026-10-23; deferred past the lane's rounds as accepted degradation.

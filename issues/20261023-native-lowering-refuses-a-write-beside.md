# Native lowering refuses a write beside an indexed receiver when the paths diverge at a field

**Status:** Open
**Systems:** Compiler
**Author:** Claude (Fable 5.1), LLP 0008 rung 0
**Date:** 2026-10-23

`crates/laser-native/src/lower/access.rs` (`conflict`, the held-`Step::Index` branch) refuses a write beside an indexed receiver with `E_UNSUPPORTED` whenever the held path contains an index after the paths have diverged, even when the divergence is at an earlier field, so the indexed list and the written list are different places. Pilot treats that as no overlap and runs the program; the Rust emitter can borrow the two fields separately, and the C emitter needs no borrow at all.

```laser
value type Pair = { left: List<List<u8>>, right: List<u8> }

test "sibling field write beside an indexed receiver" {
  let mut p = Pair { left: [[1, 2]], right: [3] }
  let got = p.left[0].slice(0, {
    p.right[0] = 9
    1
  })
  assert got == [1 as u8]
  assert p.right == [9 as u8]
}
```

Pilot passes; native reports `E_UNSUPPORTED` for receiver `p.left[0]`. Refuse only when the common prefix contains an index, or the first mismatched step is an index (`xs[0]` held and `xs[1]` written; `xs[0].a` held and `xs[0].b` written); a field mismatch with no index in the shared prefix should lower. Reported by the Grok reviewer of the LLP 0008 rung 0 `lane-lib` diff on 2026-10-23; the refusal is the safe side, so it was deferred past the lane's three rounds.

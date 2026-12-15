# Fixed arrays of plain records in flex replay

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

[observed] The [flex study](research.md#distribution-and-ownership)
uses four scalar arrays to carry a line across single-credit calls.
The compiler rejects FixedArray of a record with LSR0102. The borrowed
slice used by production already accepts FxTarget elements.

[inferred] Trial the existing syntax for fixed-size, local arrays of
plain integer records whose fields all admit zero. Require checked
layout size and alignment, definite initialization before read, and
the same index guards, lifetime and disjoint edit rules as for scalar
arrays. Reject owners, references, hidden invariants, overlapping
edits and frames over target limits. Do not add a new allocation path.

```text
var rows: FixedArray[FxTarget, 128]=fixed_new()
rows[0]=fx_target(base: 0, low: 0, high: 1, grow: 0, shrink: 0)
```

[inferred] Compare the current runner and a single mutable line with
the same vectors, split points, bad indices and overflow seeds. Exercise
native, sanitizer, Pilot and Wasm. Test rejected aliases, stale schema,
excess frame size, invalid zero and reading beyond the initialized
prefix. Compare emitted copies, build time, runtime and stack high
water with fixed Rust storage. The full array costs 5,120 bytes versus
2,560 bytes for four scalar arrays plus the borrowed vector. Keep the
current runner if simplification costs excessive stack or weakens checks.
This is a local proposal. No compiler change or speedup is claimed.

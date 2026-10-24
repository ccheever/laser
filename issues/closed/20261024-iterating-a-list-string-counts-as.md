# Iterating a List<string> counts as alloc in the effect row, so a print-only helper needs ! {alloc}

**Status:** Closed
**Resolution:** Reproduction isolates alloc to T4's empty-list reset, not string iteration: print-only and print-plus-clear helpers check with io alone; Pilot shares string payloads.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-24

[observed] Build 6 investigation, 2026-10-23: the isolated helper below checks
with only `io` in the effect row:

```laser
fn print_only(xs: List<string>, console: Console) ! {io} {
  for s in xs { console.print(s) }
}
```

Pilot `crates/laser-pilot/src/eval/expr.rs` reads elements individually and
`Value::Str(Arc<str>)` shares string payloads when cloned. Interpreter binding
cells are bookkeeping, as for scalar iteration; it does not allocate a new
string payload or materialize the whole collection per iteration.

The T4 helper also contains `e.chunks = []`. In
`crates/laser-sema/src/check/expr.rs`, a list expression contributes `alloc`.
A matching helper with `xs.clear()` after the loop checks with only `io`.
`tests/native/string_iteration_effects.lsr` pins both the print-only signature
and the no-allocation clear signature. The reported effect is attributable to
the reset expression, not iteration; no sema modification is warranted.

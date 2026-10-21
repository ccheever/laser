An assertion evaluated to false.

A broken invariant is a trap with a stable site. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { assert false }
```

Fixed program or invocation:

```laser
fn main() { assert true }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

The callee is not a function.

Only function values and declared constructors accept arguments. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn main() { let x = 1
 x() }
```

Fixed program or invocation:

```laser
fn main() { let x = |n: i53| n
 x(1) }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

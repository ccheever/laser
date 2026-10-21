An assignment targets an immutable place.

Mutation requires an explicit mutable binding or inout access. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn main() { let x = 1
 x = 2 }
```

Fixed program or invocation:

```laser
fn main() { let mut x = 1
 x = 2 }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

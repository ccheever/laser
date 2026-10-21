A record constructor omits a required field.

A value is initialized completely before use. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
type P = { x: i53 }
fn main() { P {} }
```

Fixed program or invocation:

```laser
type P = { x: i53 }
fn main() { P { x: 1 } }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

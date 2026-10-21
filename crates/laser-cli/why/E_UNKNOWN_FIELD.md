A record has no field with this name.

Field access follows the declared record shape. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
type P = { x: i53 }
fn f(p: P) { p.y }
```

Fixed program or invocation:

```laser
type P = { x: i53 }
fn f(p: P) { p.x }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

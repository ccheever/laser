A conversion must be explicit.

Targets must agree about numeric width and precision. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#6-numeric-semantics).

Failing program or invocation:

```laser
fn f(x: i53) -> i64 { x }
```

Fixed program or invocation:

```laser
fn f(x: i53) -> i64 { x as i64 }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

A match omits a possible case.

Every input must have defined control flow. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#5-expressions-and-statements).

Failing program or invocation:

```laser
fn f(x: bool) -> i53 { match x { true => 1 } }
```

Fixed program or invocation:

```laser
fn f(x: bool) -> i53 { match x { true => 1, false => 0 } }
```

Related: `E_TYPE_MISMATCH`, `E_MISSING_BOUND`.

An expression has a different type than required.

Typed interfaces must agree at each boundary. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn f() -> i53 { true }
```

Fixed program or invocation:

```laser
fn f() -> i53 { 1 }
```

Related: `E_NONEXHAUSTIVE_MATCH`, `E_MISSING_BOUND`.

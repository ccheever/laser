The ? operator has no matching error return family.

Propagation preserves Option or Result at the function boundary. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn f() -> i53 { Some(1)? }
```

Fixed program or invocation:

```laser
fn f() -> Option<i53> { Some(Some(1)?) }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

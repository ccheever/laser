A generic operation lacks its required bound.

Generic bodies can rely only on declared interfaces. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#46-generics-and-traits).

Failing program or invocation:

```laser
fn same<T>(a: T, b: T) -> bool { a == b }
```

Fixed program or invocation:

```laser
fn same<T: Eq>(a: T, b: T) -> bool { a == b }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

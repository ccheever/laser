The local context does not determine a type.

Inference is bounded rather than a global search. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn main() { let xs = List.empty() }
```

Fixed program or invocation:

```laser
fn main() { let xs: List<i53> = List.empty() }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

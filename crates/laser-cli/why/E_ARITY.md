A call supplies the wrong number of arguments.

Calls must satisfy their complete signature. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn f(x: i53) {}
fn main() { f() }
```

Fixed program or invocation:

```laser
fn f(x: i53) {}
fn main() { f(1) }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

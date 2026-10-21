A value is used after ownership moved.

A value-form allocation has one owner. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn take(own xs: List<i53>) {}
fn main() { let xs = [1]
 take(xs)
 take(xs) }
```

Fixed program or invocation:

```laser
fn take(own xs: List<i53>) {}
fn main() { let xs = [1]
 take(xs.clone())
 take(xs) }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

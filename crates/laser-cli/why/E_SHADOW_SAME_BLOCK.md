A block binds the same local name twice.

Same-block rebinding must be an explicit mutation. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#5-expressions-and-statements).

Failing program or invocation:

```laser
fn main() {
  let x = 1
  let x = 2
}
```

Fixed program or invocation:

```laser
fn main() {
  let mut x = 1
  x = 2
}
```

Related: `E_UNRESOLVED_NAME`, `E_PRIVATE_ITEM`.

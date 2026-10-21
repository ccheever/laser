A name has no visible declaration.

Resolution uses explicit package declarations and imports. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#3-modules-packages-and-visibility).

Failing program or invocation:

```laser
fn main() { missing() }
```

Fixed program or invocation:

```laser
fn missing() {}
fn main() { missing() }
```

Related: `E_PRIVATE_ITEM`, `E_DUPLICATE_DEFINITION`.

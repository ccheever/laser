The file ends before a construct is complete.

Delimiters must close before an item is usable. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() {
```

Fixed program or invocation:

```laser
fn main() { }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_CHARACTER`.

A string escape is unknown or malformed.

Only defined escapes have portable meanings. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() { "\q" }
```

Fixed program or invocation:

```laser
fn main() { "\\q" }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

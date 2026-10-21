A string has no closing quote.

String boundaries must be unambiguous. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() { "hello }
```

Fixed program or invocation:

```laser
fn main() { "hello" }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

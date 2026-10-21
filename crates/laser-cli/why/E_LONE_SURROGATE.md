A Unicode escape names a surrogate instead of a scalar.

Strings contain Unicode scalar values. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() { "\u{D800}" }
```

Fixed program or invocation:

```laser
fn main() { "\u{FFFD}" }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

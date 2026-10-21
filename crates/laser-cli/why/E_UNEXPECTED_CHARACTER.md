A character is not part of a Laser token.

A misspelling must not silently change tokenization. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() { $ }
```

Fixed program or invocation:

```laser
fn main() { () }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

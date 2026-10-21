A literal is malformed.

Invalid numeric text cannot be guessed. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main() { 0xGG }
```

Fixed program or invocation:

```laser
fn main() { 0xFF }
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

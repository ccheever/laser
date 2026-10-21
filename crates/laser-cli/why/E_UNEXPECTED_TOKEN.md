A token cannot appear here.

Grammar boundaries make recovery and subsequent diagnostics reliable. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#2-lexical-structure).

Failing program or invocation:

```laser
fn main( { }
```

Fixed program or invocation:

```laser
fn main() { }
```

Related: `E_UNEXPECTED_EOF`, `E_UNEXPECTED_CHARACTER`.

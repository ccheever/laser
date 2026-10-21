A break has no enclosing target loop.

Control transfer must have a lexical destination. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#5-expressions-and-statements).

Failing program or invocation:

```laser
fn main() { break }
```

Fixed program or invocation:

```laser
fn main() { loop { break } }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

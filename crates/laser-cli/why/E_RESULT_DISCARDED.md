A Result or Option must be handled explicitly.

Use a match, propagate a Result with `?`, or bind the value intentionally. Silent discards hide failure. This includes unused tails and suspension results.

See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#5-expressions-and-statements).

Failing program:

```laser
fn main() { string.from_utf8(b"hello") }
```

Fixed program:

```laser
fn main() { let text = string.from_utf8(b"hello").unwrap() }
```

Integer division or remainder uses zero.

Division by zero is a trap rather than target-dependent behavior. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { 1 / 0 }
```

Fixed program or invocation:

```laser
fn main() { 1.checked_div(0) }
```

Related: `E_OVERFLOW`, `E_INDEX_OUT_OF_RANGE`.

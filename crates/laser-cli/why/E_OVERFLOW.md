Checked integer arithmetic exceeds its range.

Integer results are identical across targets and build modes. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { 9007199254740991 + 1 }
```

Fixed program or invocation:

```laser
fn main() { 9007199254740991.checked_add(1) }
```

Related: `E_DIVIDE_BY_ZERO`, `E_INDEX_OUT_OF_RANGE`.

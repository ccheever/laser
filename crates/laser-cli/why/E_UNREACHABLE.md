Execution reached an unreachable assertion.

Unreachable is checked rather than undefined behavior. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { unreachable() }
```

Fixed program or invocation:

```laser
fn main() { () }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

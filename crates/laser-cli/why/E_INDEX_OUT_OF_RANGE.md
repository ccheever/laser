An index is outside its container.

Indexing must not access unrelated storage. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let xs = [1]
 xs[1] }
```

Fixed program or invocation:

```laser
fn main() { let xs = [1]
 xs.get(1) }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

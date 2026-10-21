A mutation invalidates a live iterator.

Iteration must not proceed through replaced storage. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let mut xs = [1]
 for x in xs { xs.push(x) } }
```

Fixed program or invocation:

```laser
fn main() { let mut xs = [1]
 let copy = xs.clone()
 for x in copy { xs.push(x) } }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

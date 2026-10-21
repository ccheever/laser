Execution exhausts the task stack.

Unbounded recursion cannot corrupt other state. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn recurse() { recurse() }
fn main() { recurse() }
```

Fixed program or invocation:

```laser
fn main() { let mut n = 0
 while n < 10 { n += 1 } }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

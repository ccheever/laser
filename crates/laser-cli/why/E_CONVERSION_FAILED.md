A checked conversion cannot represent its input.

Explicit conversion must still respect the destination range. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let x: f64 = 1e300
 x as i53 }
```

Fixed program or invocation:

```laser
fn main() { let x: i53 = 42
 x as i64 }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

Option.unwrap encountered None.

An absent value must not be invented. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let x: Option<i53> = None
 x.unwrap() }
```

Fixed program or invocation:

```laser
fn main() { let x: Option<i53> = None
 x.unwrap_or(0) }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

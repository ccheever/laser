A value fails its refinement predicate.

The refined type promises the predicate at construction. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
type Positive = i53 where self > 0
fn main() { Positive.try_from(-1).unwrap() }
```

Fixed program or invocation:

```laser
type Positive = i53 where self > 0
fn main() { Positive.try_from(1).unwrap() }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

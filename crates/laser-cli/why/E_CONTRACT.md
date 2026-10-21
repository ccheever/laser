A runtime requires or ensures clause failed.

Meet the declared precondition at the call, or repair the body to satisfy the postcondition. Contracts remain asserted dynamically in v0; passing is not proof.

See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#12-tests-contracts-and-examples).

Failing program:

```laser
fn positive(x: i53) -> i53 requires x > 0 { x }
fn main() { let result = positive(0) }
```

Fixed program:

```laser
fn positive(x: i53) -> i53 requires x > 0 { x }
fn main() { let result = positive(1) }
```

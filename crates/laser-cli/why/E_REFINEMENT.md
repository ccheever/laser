A value failed its refinement predicate at construction or ingress.

Validate the incoming value or use one satisfying the predicate. Construction checks the predicate at runtime and traps on failure.

See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#44-refinements).

Failing program:

```laser
type Positive = i53 where (self > 0)
fn main(caps: Caps) { let x = Positive.new(0) }
```

Fixed program:

```laser
type Positive = i53 where (self > 0)
fn main(caps: Caps) { let x = Positive.new(1) }
```

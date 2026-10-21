An owned value is moved out of a borrowed place.

Moving would leave someone else with an invalid container. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn first(xs: List<List<i53>>) -> List<i53> { xs[0] }
```

Fixed program or invocation:

```laser
fn first(xs: List<List<i53>>) -> List<i53> { xs[0].clone() }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

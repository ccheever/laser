An escaping closure captures a temporary view.

A task must own or safely share everything it retains. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn f(xs: []i53) -> fn() -> i53 { || xs[0] }
```

Fixed program or invocation:

```laser
fn f(own xs: List<i53>) -> fn() -> i53 { || xs[0] }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

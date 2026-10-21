A live view crosses a suspension.

Another task could invalidate its owner during suspension. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
async fn f(xs: []i53) { await yield_now()
 assert xs[0] == 1 }
```

Fixed program or invocation:

```laser
async fn f(own xs: List<i53>) { await yield_now()
 assert xs[0] == 1 }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

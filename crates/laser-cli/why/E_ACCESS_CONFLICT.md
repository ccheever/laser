An access conflicts with a live reservation.

Aliases and callbacks must fail before invalidating a view. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
object type Buffer = { xs: List<i53> }
fn conflict(b: Buffer) { let xs: []i53 = b.xs
 b.xs.push(2)
 assert xs[0] == 1 }
```

Fixed program or invocation:

```laser
object type Buffer = { xs: List<i53> }
fn safe(b: Buffer) { let first = b.xs[0]
 b.xs.push(2)
 assert first == 1 }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

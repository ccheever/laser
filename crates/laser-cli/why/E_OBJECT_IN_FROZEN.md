Deeply frozen data contains a mutable object.

Frozen payloads cannot conceal mutable handles. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
object type Cell = { n: i53 }
frozen type Bad = { cell: Cell }
```

Fixed program or invocation:

```laser
frozen type Cell = { n: i53 }
frozen type Good = { cell: Cell }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

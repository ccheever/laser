Local inference exhausted its deterministic work budget.

Annotate the binding or callback whose inference needs more context. The budget counts work units, so changing machine speed cannot change the result. The small example illustrates where to annotate; reaching the limit requires a larger inference task.

See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program:

```laser
fn make() { let rows = List.empty() }
```

Fixed program:

```laser
fn make() { let rows: List<i53> = List.empty() }
```

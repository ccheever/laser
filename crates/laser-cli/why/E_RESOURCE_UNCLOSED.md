A resource has no accountable close.

Logical shutdown cannot depend on memory collection. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn main() { let scope = Scope.new() }
```

Fixed program or invocation:

```laser
fn main() { using scope = Scope.new() }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

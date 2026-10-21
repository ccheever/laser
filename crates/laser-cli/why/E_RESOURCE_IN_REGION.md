A resource is placed in region storage.

Region reclamation does not run resource shutdown. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn main() { region r { let s = r.new(Scope.new()) } }
```

Fixed program or invocation:

```laser
fn main() { using s = Scope.new() }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_STORED`.

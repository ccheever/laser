A construct or compiler phase is outside the implemented v0 slice.

Unsupported analysis must never masquerade as checked safety. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#1-scope-conformance-and-profiles).

Failing program or invocation:

```laser
trait UserTrait { fn f(self) }
```

Fixed program or invocation:

```laser
fn f() {}
```

Related: `E_UNRESOLVED_NAME`, `E_PRIVATE_ITEM`.

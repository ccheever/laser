A user item declares an intrinsic implementation.

Only the trusted prelude may name host primitives. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#31-tool-owned-annotations).

Failing program or invocation:

```laser
#[intrinsic("console.print")] fn fake() {}
```

Fixed program or invocation:

```laser
fn ordinary() {}
```

Related: `E_UNRESOLVED_NAME`, `E_PRIVATE_ITEM`.

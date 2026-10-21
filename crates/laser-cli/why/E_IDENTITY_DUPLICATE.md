Two items have the same stable identity.

An identity must identify one item. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#32-stable-identities-and-layout).

Failing program or invocation:

```laser
#[id("same")] fn a() {}
#[id("same")] fn b() {}
```

Fixed program or invocation:

```laser
#[id("a")] fn a() {}
#[id("b")] fn b() {}
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

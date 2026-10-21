A scope contains duplicate declarations.

Every declared name resolves unambiguously. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#3-modules-packages-and-visibility).

Failing program or invocation:

```laser
fn f() {}
fn f() {}
```

Fixed program or invocation:

```laser
fn f() {}
fn g() {}
```

Related: `E_UNRESOLVED_NAME`, `E_PRIVATE_ITEM`.

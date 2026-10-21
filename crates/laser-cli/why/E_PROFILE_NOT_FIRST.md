The module profile appears after an item.

The profile determines defaults throughout the module. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#1-scope-conformance-and-profiles).

Failing program or invocation:

```laser
fn main() {}
#[profile(portable)]
```

Fixed program or invocation:

```laser
#[profile(portable)]
fn main() {}
```

Related: `E_UNEXPECTED_TOKEN`, `E_UNEXPECTED_EOF`.

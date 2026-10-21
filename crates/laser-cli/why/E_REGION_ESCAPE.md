A region value outlives its region.

Temporary storage cannot back retained state. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
fn f() { region scratch { return scratch.new([1]) } }
```

Fixed program or invocation:

```laser
fn f() { region scratch { return promote(scratch.new([1])) } }
```

Related: `E_VIEW_STORED`, `E_VIEW_ACROSS_AWAIT`.

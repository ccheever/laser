A second-class view is stored or returned.

Views exist only within a checked access scope. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#8-memory-model).

Failing program or invocation:

```laser
type Saved = { values: []i53 }
```

Fixed program or invocation:

```laser
value type Saved = { values: List<i53> }
```

Related: `E_REGION_ESCAPE`, `E_VIEW_ACROSS_AWAIT`.

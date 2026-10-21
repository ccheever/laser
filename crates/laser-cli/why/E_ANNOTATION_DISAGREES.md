An annotation contradicts checked behavior.

Tool-owned claims cannot override semantic facts. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
pub fn f() -> i53 ! {} { 1 + 2 }
```

Fixed program or invocation:

```laser
pub fn f() -> i53 ! {trap} { 1 + 2 }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

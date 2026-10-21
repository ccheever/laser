Direct map indexing names a missing key.

Absence must be handled explicitly when it is expected. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let m: Map<string, i53> = Map.empty()
 m["missing"] }
```

Fixed program or invocation:

```laser
fn main() { let m: Map<string, i53> = Map.empty()
 m.get("missing") }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

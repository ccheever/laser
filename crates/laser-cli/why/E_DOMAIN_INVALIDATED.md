Entry is refused after a trap damaged shared state.

Partially mutated retained state cannot be resumed safely. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
// In a session:
// eval a mutator that writes state then traps
// eval another operation in the same state generation
```

Fixed program or invocation:

```laser
// In a session:
// reset after the trap before evaluating again
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

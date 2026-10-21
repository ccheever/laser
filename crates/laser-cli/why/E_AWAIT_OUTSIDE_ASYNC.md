Await appears outside an async body or test.

Suspension must have an accountable task context. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation).

Failing program or invocation:

```laser
fn f() { await yield_now() }
```

Fixed program or invocation:

```laser
async fn f() { await yield_now() }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

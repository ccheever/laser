An item or test depends on an unimplemented body.

Incomplete execution never counts as a passing test. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#33-item-states-and-holes).

Failing program or invocation:

```laser
fn answer() -> i53 todo
test "answer" { assert answer() == 42 }
```

Fixed program or invocation:

```laser
fn answer() -> i53 { 42 }
test "answer" { assert answer() == 42 }
```

Related: `E_PROFILE_REQUIREMENT`, `E_UNSUPPORTED_TARGET`.

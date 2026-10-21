A contract is asserted dynamically, not proved.

An executed assertion must not be advertised as a proof. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#12-tests-contracts-and-examples).

Failing program or invocation:

```laser
fn inc(x: i53) -> i53 ensures result > x { x + 1 }
```

Fixed program or invocation:

```laser
// Keep the dynamic check and test its declared input cases.
fn inc(x: i53) -> i53 ensures result > x { x + 1 }
test "inc" { assert inc(1) == 2 }
```

Related: `E_PROFILE_REQUIREMENT`, `E_UNSUPPORTED_TARGET`.

A test uses nondeterminism without declaring it.

Default tests must replay identically under fakes. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#12-tests-contracts-and-examples).

Failing program or invocation:

```laser
test "clock" { let now = host_time() }
```

Fixed program or invocation:

```laser
test "clock" { let caps = Caps.fake()
 assert caps.clock.now() == 0 }
```

Related: `E_PROFILE_REQUIREMENT`, `E_UNSUPPORTED_TARGET`.

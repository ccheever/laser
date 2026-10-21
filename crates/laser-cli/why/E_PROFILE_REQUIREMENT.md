A construct requires a different profile.

Profiles state target and representation requirements. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#1-scope-conformance-and-profiles).

Failing program or invocation:

```laser
#[profile(systems, bounded)]
pub fn allocate() -> List<i53> ! {alloc} { [1] }
```

Fixed program or invocation:

```laser
#[profile(systems)]
pub fn allocate() -> List<i53> ! {alloc} { [1] }
```

Related: `E_UNSUPPORTED_TARGET`, `E_TEST_NONDET_UNDECLARED`.

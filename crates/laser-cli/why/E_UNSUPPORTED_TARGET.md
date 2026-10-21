The requested execution target is unavailable.

A target name cannot imply unimplemented execution support. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#1-scope-conformance-and-profiles).

Failing program or invocation:

```laser
// laser run main.lsr --target wasm
fn main() {}
```

Fixed program or invocation:

```laser
// laser run main.lsr --target pilot
fn main() {}
```

Related: `E_PROFILE_REQUIREMENT`, `E_TEST_NONDET_UNDECLARED`.

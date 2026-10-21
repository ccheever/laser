No method resolves on this receiver.

Method dispatch uses the receiver type and explicit interfaces. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#4-types).

Failing program or invocation:

```laser
fn main() { "x".unknown() }
```

Fixed program or invocation:

```laser
fn main() { "x".byte_len() }
```

Related: `E_TYPE_MISMATCH`, `E_NONEXHAUSTIVE_MATCH`.

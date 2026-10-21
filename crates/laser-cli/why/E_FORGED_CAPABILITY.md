Code attempts to construct ungranted authority.

Trusted roots and test-only fakes are the capability origins. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#9-effects-and-capabilities).

Failing program or invocation:

```laser
fn main() { Caps.fake() }
```

Fixed program or invocation:

```laser
test "fake" { let caps = Caps.fake() }
```

Related: `E_EFFECT_NOT_DECLARED`, `E_AMBIENT_AUTHORITY`.

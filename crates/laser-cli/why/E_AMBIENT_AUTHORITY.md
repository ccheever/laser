An operation tries to obtain ambient authority.

I/O flows through explicit capabilities. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#9-effects-and-capabilities).

Failing program or invocation:

```laser
fn main() { print("hello") }
```

Fixed program or invocation:

```laser
fn main(caps: Caps) { caps.console.print("hello") }
```

Related: `E_EFFECT_NOT_DECLARED`, `E_CAPABILITY_NOT_PROVIDED`.

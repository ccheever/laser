A uses requirement has no lexical provider.

Declaring an effect does not grant authority. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#9-effects-and-capabilities).

Failing program or invocation:

```laser
fn f() uses console { console.print("x") }
fn main() { f() }
```

Fixed program or invocation:

```laser
fn f() uses console { console.print("x") }
fn main(caps: Caps) { provide caps.console as console { f() } }
```

Related: `E_EFFECT_NOT_DECLARED`, `E_AMBIENT_AUTHORITY`.

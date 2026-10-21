A public function uses an undeclared effect.

Callers need a complete public effect contract. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#9-effects-and-capabilities).

Failing program or invocation:

```laser
pub fn f(c: Console) ! {} { c.print("x") }
```

Fixed program or invocation:

```laser
pub fn f(c: Console) ! {io} { c.print("x") }
```

Related: `E_AMBIENT_AUTHORITY`, `E_CAPABILITY_NOT_PROVIDED`.

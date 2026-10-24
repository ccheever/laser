Code attempts to construct ungranted authority.

Host authority originates at the trusted main root. `Caps.fake()` creates an isolated fake in tests or ordinary code; it grants no host authority. See [Build 9](../../../llp/0007-v0-implementation.plan.md#build-9-author-frictions--2026-10-24).

Failing program or invocation:

```laser
fn main(caps: Caps) { let forged = Caps {} }
```

Fixed program or invocation:

```laser
fn main(caps: Caps) { let fake = Caps.fake() }
```

Related: `E_EFFECT_NOT_DECLARED`, `E_AMBIENT_AUTHORITY`.

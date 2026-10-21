An item is private to another module.

Module boundaries control access. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#3-modules-packages-and-visibility).

Failing program or invocation:

```laser
// a/api.lsr
fn secret() {}
// main.lsr
import a.api.{secret}
```

Fixed program or invocation:

```laser
// a/api.lsr
pub fn secret() ! {} {}
// main.lsr
import a.api.{secret}
```

Related: `E_UNRESOLVED_NAME`, `E_DUPLICATE_DEFINITION`.

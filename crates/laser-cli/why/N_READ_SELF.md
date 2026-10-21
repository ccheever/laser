A public method can declare `read self` because its checked body only reads through the receiver.

This note proposes an explicit public contract; it does not apply the change. Private methods can infer the read mode. Review the proposed rewrite before changing a public declaration.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched).

Before:

```laser
object type Cell = { n: i53 }
impl Cell { pub fn get(self) -> i53 ! {} { self.n } }
```

With the explicit contract:

```laser
object type Cell = { n: i53 }
impl Cell { pub fn get(read self) -> i53 ! {} { self.n } }
```

Related: `E_READ_WRITE`, `E_READ_ESCAPE`, `W_READ_REDUNDANT`.

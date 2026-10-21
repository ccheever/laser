A write is attempted through a `read` binding.

Use `read` only for inspection. A caller authorizes mutation with the default object mode or with `inout` for a value.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched).

Failing program:

```laser
object type Cell = { n: i53 }
fn change(read cell: Cell) { cell.n = 2 }
```

Fixed program:

```laser
object type Cell = { n: i53 }
fn change(cell: Cell) { cell.n = 2 }
```

Related: `E_READ_ESCAPE`, `E_ACCESS_CONFLICT`.

A handle reached through `read` would escape its read scope.

Passing handle-bearing read data to a default-mode parameter, storing it, or retaining it in a closure could restore write authority. Keep inspection inside `read` parameters, or return handle-free data.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched).

Failing program:

```laser
object type Cell = { n: i53 }
fn inspect(cell: Cell) -> i53 { cell.n }
fn get(read cell: Cell) -> i53 { inspect(cell) }
```

Fixed program:

```laser
object type Cell = { n: i53 }
fn inspect(read cell: Cell) -> i53 { cell.n }
fn get(read cell: Cell) -> i53 { inspect(cell) }
```

Related: `E_READ_WRITE`, `E_CLOSURE_CAPTURES_VIEW`.

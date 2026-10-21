Execution reached a function whose body is todo.

A signature without a body provides no execution evidence. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#33-item-states-and-holes).

Failing program or invocation:

```laser
fn f() -> i53 todo
fn main() { f() }
```

Fixed program or invocation:

```laser
fn f() -> i53 { 1 }
fn main() { f() }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

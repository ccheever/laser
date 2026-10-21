Result.unwrap encountered Err.

A refusal remains explicit unless the caller asserts success. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#10-errors-assertions-and-traps).

Failing program or invocation:

```laser
fn main() { let x: Result<i53, string> = Err("no")
 x.unwrap() }
```

Fixed program or invocation:

```laser
fn main() { let x: Result<i53, string> = Err("no")
 match x { Ok(n) => n, Err(_) => 0 } }
```

Related: `E_OVERFLOW`, `E_DIVIDE_BY_ZERO`.

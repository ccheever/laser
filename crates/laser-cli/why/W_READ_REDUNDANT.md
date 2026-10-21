`read` on handle-free data is equivalent to the default parameter mode.

`laser fmt` applies the checker's mechanical rewrite to remove the redundant mode. A value containing mutable object handles still needs its declared access mode.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched).

Failing program:

```laser
fn count(read n: i53) -> i53 { n }
```

Fixed program:

```laser
fn count(n: i53) -> i53 { n }
```

Related: `E_READ_WRITE`, `E_READ_ESCAPE`.

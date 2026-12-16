# Inputs owned by other crates

The waiting path is relative to `contract/types/src`. The line count
measures the affected file once. No sibling record is redeclared here.

| Type or operation | Owner | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| Checked expansion and hygiene | contract-syntax | Run local action checking across the file before component checks, including unused children. Return ordered errors and caller spans. Finish lifted action owners, route expansion and remaining binder contexts. | lib.rs | 1497 |

## Available inputs at 2eb275736a

[Plan](vendor/plan/shared/stdlib.lsrk) supplies names, declared
parameters, results and arity including defaults. The joined provider
experiment uses them at runtime. [Route](vendor/route/shared/route_table.lsrk)
publishes a validated table. Keep it alive with Shapes. Neither owner
has an outstanding request here. No new shared type is requested
from exact-num or exact-stdlib.

The [current syntax modules](vendor/contract/syntax/2eb275736a)
supply `cs_expand_checked_tables` and `cs_expand_action_roots`.
[The K producer test](oracle/test_live.lsrk) uses them directly for
lifted child state, hygienic option bindings, surviving component
errors and a root action cycle. The earlier state lifting failure in
the [legacy regression](inputs/expansion.lsrk) no longer blocks the
current path. Keep the earlier provider with its own recorded vectors.

A sealed root omits unused children. The [two-file probe](BLOCKERS.md#file-wide-action-cycle-in-an-unused-child)
still misses the recursive action in one of those children. The
joined checker retains Rust for this work.

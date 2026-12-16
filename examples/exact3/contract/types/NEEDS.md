# Inputs owned by other crates

The waiting paths are relative to `contract/types/src`. The line
count measures the affected Rust file once per request. Requests
overlap. Existing spelling, number, roster, literal and route
helpers stay vendored. No sibling crate's record is declared here.

| Type or operation | Owner | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| Checked expansion and hygiene | contract-syntax | Expand local action calls for every component before checking its children. Support lifting, injected values, slot children, nested calls and hygiene across binders. Preserve source links and ordered diagnostics. | lib.rs | 1497 |

## Available inputs at 9103dc16d5

[Plan](vendor/plan/shared/stdlib.lsrk) supplies exact names, declared
parameter types, results and arity including defaults. The joined
provider experiment uses these at runtime. [Route](vendor/route/shared/route_table.lsrk)
publishes a table handle after validation. Keep that region alive
with Shapes for parameter fields and ID reads. Neither owner has an
outstanding request for this row.

The [syntax modules](vendor/contract/syntax/9103dc16d5) now
publish a surviving root with ordered errors for unknown and
recursive component uses. The [K caller](inputs/expansion.lsrk)
keeps the diagnostic arena with the view. The checker can read
IDs, messages and authored spans through the same lease.

For a stateful child, K still returns 4 with no published root.
Rust lifts the state and checks the remaining file. The action
service cs_expand_actions works on a sealed root. The checker
also needs the equivalent of expand_file before it checks each
component, followed by hygiene on the final expanded root.
See [the examples](BLOCKERS.md#checked-expansion-at-9103dc16d5).
The syntax owner's types_expansion row remains partial.

No new shared type is requested from exact-num or exact-stdlib.

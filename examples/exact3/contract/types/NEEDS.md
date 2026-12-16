# Inputs owned by other crates

The waiting paths are relative to `contract/types/src`. The line
count measures the affected Rust file once per request. Requests
overlap. Existing spelling, number, roster, literal and route
helpers stay vendored. No sibling crate's record is declared here.

| Type or operation | Owner | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| Checked expansion and hygiene | contract-syntax | Complete same-component calls, lifted declarations, substitutions, control and slot children. Keep ordered errors, the surviving root and the hygienic root with stable source links. | lib.rs | 1497 |

## Available inputs at aa4e82d684

[Plan](vendor/plan/shared/stdlib.lsrk) supplies exact names, declared
parameter types, results and arity including defaults. The joined
provider experiment uses these at runtime. [Route](vendor/route/shared/route_table.lsrk)
publishes a table handle after validation. Keep that region alive
with Shapes for parameter fields and ID reads. Neither owner has an
outstanding request for this row.

The new [syntax modules](vendor/contract/syntax/aa4e82d684) support
source parsing, normalization, ambiguous host calls and plain views.
The K [checker input](inputs/expansion.lsrk) uses these with full,
verification or selective expansion. An unsupported view returns
status 4 with no sealed result. That answer cannot replace a Rust
refusal. Rust can return diagnostics and keep checking the remaining
root. The shared surface transport still uses the earlier pinned
document API and needs no second syntax document.

No new shared type is requested from exact-num or exact-stdlib.

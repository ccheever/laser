# Inputs owned by other crates

The waiting paths are relative to `contract/types/src`. The line
count measures the affected Rust file once per request. Requests
overlap. Existing spelling, number, roster, literal and route
helpers stay vendored. No sibling crate's record is declared here.

| Type or operation | Owner | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| File, Component, Expr, TypeExpr, Span, IdCarrier, RouteParamKindAst | contract-syntax | Borrow an immutable document by node ID. Read variant tags, spans with source identity, spelling, operands, declaration ranges, module kind, route and carrier tags in source order. | lib.rs | 1497 |
| Expanded, ambiguous calls and hygiene | contract-syntax | Expand calls and select full, verification or selective expansion with caller and site capture. Return ordered refusals, unexpanded calls and the hygienic root with stable source links. | lib.rs | 1497 |
| Table | exact-route | Borrow a checked route table across shape construction and publication. Look up route and parameter IDs and enumerate declaration order. | lib.rs | 1497 |
| Stdlib and runner_owned_source | exact-plan | Borrow the standard library signatures by name and classify runner-owned sources from the same tables as Plan. | lib.rs | 1497 |

No new shared type is requested from exact-num or exact-stdlib for
this file. The surface transport uses only the caller's carrier tag
and four numeric span fields. It creates no second syntax document.

# Inputs owned by other crates

The waiting paths are relative to `contract/types/src`. The line
count measures the affected Rust file once per request. Requests
overlap. Existing spelling, number, roster, literal and route
helpers stay vendored. No sibling crate's record is declared here.

| Type or operation | Owner | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| Expanded, ambiguous calls and hygiene | contract-syntax | Expand calls and select full, verification or selective expansion with caller and site capture. Return ordered refusals, unexpanded calls and the hygienic root with stable source links. | lib.rs | 1497 |
| Table | exact-route | Borrow a checked route table across shape construction and publication. Look up route and parameter IDs and enumerate declaration order. | lib.rs | 1497 |
| Stdlib | exact-plan | Borrow the standard library signatures by name for checker resolution. | lib.rs | 1497 |

No new shared type is requested from exact-num or exact-stdlib for
this file. The surface transport uses only the caller's carrier tag
and four numeric span fields. It creates no second syntax document.

## Available inputs at 3dfd1fda9d

The syntax [document](vendor/contract/syntax/shared/document.lsrk)
and [occurrence](vendor/contract/syntax/shared/occurrences.lsrk)
modules now provide original sites, variant and carrier cells,
child edges, declaration order and committed body IDs. The document
is a view over the supplied syntax arenas. Full checker expansion,
call ambiguity and hygiene are still needed. Plan's
[runner predicate](vendor/plan/semantics/sources.lsrk) is already
in the joined graph through the placement checks. The vendored
route runner publishes an image, with an internal table handle.
The driver still needs stable declaration and parameter reads
without constructing a second route table.

# Environment

## For the lead

Keep the original types file and import the new pool and view from
shared/records.lsrk. See [exports](../EXPORTS.md).

## What callers can use

The K entry for a complete bare env() expression is ks_style_env_parse.
Use ks_env_named for already decoded CSS identifiers and slices of
indices. Pass the actual index count. Zero means no env expression.
1 through 5 are the five EnvRefusal ordinals plus one. Otherwise the
high byte is 5 for a safe inset, 6 for a region, 7 for a segment and
9 for a title-bar comparison. The next byte is Region, SegmentVar or
TitleBarVar. The last two bytes hold the edge and zero, or y and x.

ks_env_decode validates a wire kind and coordinates and returns a
segment ordinal or 0xffffffff. The link state is an explicit argument.
ks_env_resolve_wide returns the binary64 side. Add the pixel offset
and narrow once with ks_env_points. The two derived sides must keep
their extra precision until that step.

For cells, empty numeric inputs and a bare unit fail. The successful
result of ks_style_cells_parse is the binary32 pixel word. The sentinel
is 0xffffffff. ks_style_cells_of returns a tag in its high word, then
either the binary32 value or a text length. A caller retries with that
many bytes when the length exceeds capacity. A result tag of 0 means
no conversion, 1 a number, 2 a string, 3 no length, 4 pixels only
and 5 a nonnegative length. The K table carries the row permissions
for all 256 schema IDs. The Rust overlay projects the public constants and static
WrongKind borrows from units.lsrk. ks_cells_reason supplies the actual
bytes checked for each refusal.

## Remaining dependencies

The Rust carrier still owns environment snapshots, local inset
diagnostics and link publication. ks_cells_request uses a KsDimension and signals whether to
resolve through the enclosing style module or supply the projected
comparison. ks_cells_comparison stores the resolved tree once, using
two header words plus two words per node. Its stack needs one word
per node. It calls ks_calc_value on basis zero and, when needed,
10,000. The high word of its result is zero for point bits, one for
the original dimension and four for invalid workspace. Grid and comparison reads supply the remaining
font dependencies. Browser serialization needs the comparison CSS
and its decoded identifier stream. See coverage.csv.

The assignment counts 237 lines for cells.rs and 936 for env.rs
(wc -l). SEAMS.tsv uses 238 and 937. Recompute the waiting totals
for these paths and remove completed paths before the next parent
audit. Only the lead may modify that ledger.

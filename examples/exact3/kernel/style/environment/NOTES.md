# Environment

## For the lead

No change to the shared type declarations is needed.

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
for all 256 schema IDs. The current adapter returns static Rust
references for WrongKind and preserves the const declarations.

## Remaining dependencies

The Rust carrier still owns environment snapshots, local inset
diagnostics and link publication. It supplies comparison objects,
resolved dimensions and two basis values until the calc and rows
owners provide them. Grid and comparison reads supply the remaining
font dependencies. Browser serialization needs the comparison CSS
and its decoded identifier stream. See coverage.csv.

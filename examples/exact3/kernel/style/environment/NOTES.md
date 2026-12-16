# Environment

## For the lead

The six published callbacks now run in the group overlay. Remove
env.rs from the waiting lists for StyleProps::row_projection,
Env::Hooks, Env::region_substitution, Env::root_font_readers,
calc::substitution and calc::environment_lookup. The source row
still needs a const-capable ABI for Rect::new and Env::new.
The runtime hooks cannot be invoked in a Rust const fn. The
reproducer and E0015 diagnostic are in [BLOCKERS.md](BLOCKERS.md).
Keep env.rs partial at 936 lines and cells.rs complete at 237.
Please refresh the aggregate K paths from [coverage.csv](coverage.csv).

The combined adapter can use calc::bridge::flattened(n) directly.
The new environment::cell_tree adapter supplies those pairs and
the typed snapshot to ks_env_cell_tree. K builds the calculation
fields, requests any local diagnostic and samples through
ks_calc_environment_lookup. The old two-argument flattened call
and the root rewrite for this group are no longer needed.

At 2eb275736a the storage group ledger has only a header.
oracle/groups.py still expects all twelve rows in that file.
Read those rows from the crate coverage.csv when the storage
ledger is empty, as storage/NOTES.md requests. The environment
check supplies exactly those rows to the same join in scratch.
The aggregate also contains both environment paths. Count a
single group owner for each and keep the aggregate separate.

The published environment constructor, grid writer, index and
single reset now run on typed KsRect buffers. The writer deliberately
rejects incomplete grids. Rust Env::with_segments preserves such
input for segments_consistent and segment. ks_env_detach keeps the
raw rows separate, with no live index in the shared arena. Please
keep the current strict publisher. A future shared carrier for
unvalidated inputs would need a separate count and a detached
rectangle span.

KsGridTracks has no comparison accessors. The local scan borrows
a projection for each call. KsGridTrack.minimum and maximum index
the comparison words for the two possible calc bounds, or are
absent. A retained grid API would need to expose both breadth
comparisons and ordered repeat entries under the grid owner's
lifetime. No spelling or line-name lookup is needed here.

KsEnvTerm uses tag 0xffffffff for a parser miss or refusal at
this adapter boundary. Only successful terms enter calc. The
diagnostic state uses KsInsetDiagnostic.strict bits for initialized
and strict, and warned for the once flag.

No new shared types are required for these projections. The overlay needs the calc writer's
flattened projection. The group check uses the parent join for the
production library. In the parent run keep the environment example,
grammar fragment and accessors together. The SVG suite passes through
the combined crate but does not exercise environment code in isolation.
The additional exact-forma check in this directory covers construction.

## Shared callbacks

The group imports projection, insets and calculation from the
shared consumer module. ks_env_install preserves the other three
session bits through ks_env_hooks. ks_env_wire_segment returns a
typed Dimension including the refusal tag. The segment and region
CSS calls use the shared writers. A plain safe-area term goes to
ks_calc_substitution with empty comparison data and no percentage
basis. A region goes to ks_env_region_substitution with the actual
word offsets. An unrelated value returns unchanged.

ks_env_properties receives the authored mask, 256 KsRowValue
entries and length-prefixed comparison trees. The comparison offset
is a u64 and must be below 0xffffffff. The grid path alone permits
that sentinel to mean no comparison. ks_env_root_font_readers
consumes the resulting view. ks_style_props_row_projection selects
the typed values in the property scan. Only success publishes the
four mask words.

ks_env_cell_tree needs 36 words plus four per supplied rectangle
and one writable u64 per input tree word. Keep the two buffers
disjoint from the borrowed snapshot. The low status byte is 0 for
refusal, 1 for resolved or 2 for a missing leaf. On either success
process bits 8 to 11 in edge order for local misreads. The input
tree is immutable. A missing leaf must retain its high marker.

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

## Typed projection for the Rust fields

ks_env_project borrows a KsEnv whose eight optional offsets contain
presence bits on input. Supply seven KsEnvInsets rows in region,
root, local order and seven KsEnvFontSlot rows in field, textarea,
button, mini, small, medium, large order. The screen and title bar
use KsVec2 and KsRect. These two new row types belong only to this
projection. The shared KsEnv layout is unchanged.

K stages 43 payload words locally and installs the offsets. Supply
exactly 43 writable words, an immutable segment slice and equally
many fresh KsRect slots. The operation has the ks_env_replace
ordinals below. For op 0 supply the new grid and its dimensions in
a and b. For the other edits lend the retained grid. A successful
edit publishes a typed range at zero or the detached marker. An
empty source suffices for a query that needs only the header.
ks_env_finite_rows checks the typed span separately. ks_env_sample
takes this span, a dimension, session word, precision and target
flag. Only the first 255 by 255 records can be addressed. The host
chunks very large clone and validation transfers at the u32 limit.

ks_env_parse_term and ks_env_named_term return the final tagged
KsEnvTerm. ks_env_notify takes the session word and OS setting.
Install the low 32 bits under the mutex, then act on bits 32 to
39 after unlocking. The high 24 bits count message bytes.

## Packed snapshot and resolution

ks_env_new returns a header. Pair it with 43 zero words for an empty
snapshot. A missing optional field has offset 0xffffffff. Payload
offsets are in u32 words. The reader borrows the header and backing
from the same generation. Retain neither across an edit.

| Start | Value |
|---|---|
| 0 | five region quads in edge order |
| 20 | screen width and height |
| 22 | title bar rectangle |
| 26, 30 | root and local quads |
| 34 | border scale |
| 35, 38 | three control sizes and four button sizes |
| 42 | button presence mask |
| 43 | segment x, y, width, height in row order |

ks_env_replace takes exclusive unpublished output. Ops 0 through 8
replace segments, border flag, space flag, screen, regions, title bar,
insets, viewport or copy unchanged. Zero rejects the operation. A
result above capacity gives the required word count. In either case
keep the input and retry without advancing. On success use the edited
header and complete output together. For each present font use
ks_env_copy_font with its metadata and UTF-8 bytes. Zero rejects it,
one means absent, otherwise reserve the result minus two bytes plus
four words. Discard all unpublished buffers on error.

ks_env_measure accepts a KsDimension, the link bit and a precision
flag. It writes one u64 on success. A wide sample keeps the binary64
basis. A point measurement adds the authored offset and narrows to
binary32. Status 1 requests Auto, 2 preserves a different dimension
and 3 signals an invalid request. ks_env_read returns a low binary32
word and requests a local-inset diagnostic in the high word.

## Sessions and readers

The caller serializes ks_env_session and installs its low word before
releasing the lock. Bits 0 to 3 track linking, strict initialization,
strict mode and the one-time warning. Ops 0 to 3 query, link, enable
strict mode or report a misread. The high word answers the query
or requests silence, a warning or a panic (0, 1 or 2). Format the
diagnostic with ks_env_diagnostic outside the lock. The host supplies
the environment variable and performs the requested output.

ks_style_env_browser_css borrows the comparison owner's CSS spelling.
Supply one stack byte per open block. An all-ones u64 rejects the
input and one less reports insufficient stack. Other results give
the output size in bytes. Retry a short output from the beginning.

ks_env_readers borrows four mask words and 256 projected entries.
The low byte is the Dimension ordinal, 254 for tracks or 255 for
an unrelated row. Two dependency bits follow. The comparison input
is a preorder tree and ks_env_grid_inputs computes the flags for a borrowed grid. The
result is the uses_env flag or 2 on refusal. Only success publishes
the four root-font mask words.

## Typed cell calls

ks_cells_convert receives a KsStyleValue and one borrowed text
slot. The shared store, find and read operations preserve the
typed payload. The high word is 0 for absent, 1 for a number,
2 for text, 3 for WrongKind and 4 for malformed metadata. The
low word gives the required text length. Short output leaves the
records unchanged. On WrongKind the KsError has domain 3, tag 0,
the actual row and a reason ordinal for ks_cells_reason. The caller
projects the corresponding static bytes. The parent style validator
links an entire substituted declaration. This converter runs before
that step and must preserve Ok(None) on unrelated and non-cell inputs.

ks_cells_basis borrows a one-entry dimension table. A comparison
uses local reference 1 in that projection. ks_cells_evaluate
separately receives its identity and preorder words, the same
KsEnv and the backing with screen and viewport data. It projects the
evaluation context inside K. Keep the tree and snapshot alive until
the second read completes.

## Comparison dependencies

ks_cells_request uses a KsDimension and signals whether to
resolve through the enclosing style module or supply the projected
comparison. ks_cells_comparison stores the resolved tree once, using
two header words plus two words per node. Its stack needs one word
per node. It calls ks_calc_value on basis zero and, when needed,
10,000. The high word of its result is zero for point bits, one for
the original dimension and four for invalid workspace.

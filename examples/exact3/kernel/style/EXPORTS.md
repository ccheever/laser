# Shared style interfaces

These files are relative to the style directory. Copy each published
file unchanged beside its consumers. Import each record directly from
its defining file. Keep the layout of a published record fixed. The
older declarations in types.lsrk remain frozen.

## Callbacks requested by other crates

| Importer | Operation | Vendor entry and source | Public calls | Lines waiting in importer |
|---|---|---|---|---:|
| contract/lower | [Theme role or color conversion](#theme-role-or-color-conversion-for-contractlower) | `resolve` from [resolve.lsrk](shared/linked/resolve.lsrk) | `ks_theme_color` returns the admitted value or first failure. Use `ks_theme_color_reason` for the diagnostic. | 2,989 |
| contract/cli | [StyleNodeRef::computed_row](#stylenoderefcomputed_row-for-contractcli) | `computed` from [computed.lsrk](shared/linked/computed.lsrk) | `ks_style_node_ref_computed_row` reads direction and inherited font size for `cli_layout_text`. | 632 |

Run `python3 -B shared/vendor.py /path/to/api.lsrk resolve` or
`python3 -B shared/vendor.py /path/to/api.lsrk computed` to include
the required providers. [SEAMS.tsv](SEAMS.tsv) tracks the first
callback as `theme::resolved` and the second as
`StyleNodeRef::computed_row`. Its totals also include local rows.

In an integrated checkout, run `python3 -B shared/oracle/consumers.py`.
The [consumer check](shared/oracle/consumers.py) reads the lower
role fixtures and CLI layout cases from this checkout. It checks role
IDs and canonical spellings. For CLI it supplies direction and font
size from separate ancestors, replaces the font-size bytes in each
input and compares the complete `cli_layout_text` result. It writes
only temporary build and test data. Importers can adopt these calls
without changing their copies of the shared layouts.

## Frozen records and environment

[shared/types.lsrk](shared/types.lsrk) is the sibling import of the
frozen types.lsrk. Both files have the same Git blob. The build and
the importing layout test check equality. Copy one beside a consumer.
When linking groups include these declarations only once.

Use [environment.lsrk](shared/environment.lsrk) beside types.lsrk.
The [client](shared/environment_tests.lsrk) shows calls with typed
rectangle slices. ks_environment_new takes four u32 float bit patterns
in top, right, bottom, left order. It returns a KsEnv with one viewport,
16 px root text, no linked tables and both cell rules off. Each optional
field holds a zero-based table index or all ones. borderScale indexes
a raw float pool. screen indexes a KsVec2. titlebarArea indexes a KsRect.
regions points to five groups of four inset words. rootLocal and local
point to four words each. Font references index the host font snapshots.

ks_environment_required takes the columns, rows and available source
rectangles. It returns the exact reservation count or zero on refusal.
ks_environment_grid copies a complete multi-segment grid to a reserved,
disjoint range of a KsRect arena before publishing it. False leaves
both arguments untouched. ks_environment_single drops the grid reference.
ks_environment_index returns an absolute row-major index or all ones.
Retain each arena until its last snapshot is released. Copy live ranges
before reusing storage. This interface checks dimensions and bounds.
The environment writer validates finiteness and owns host diagnostics.

## Comparison expressions

Import KsComparisonPool and KsComparisonView from shared/records.lsrk
and the following public operations from shared/comparison.lsrk.
[The cross-file tests](shared/comparison_tests.lsrk) show the imports
and exact argument labels.

| Entry | Contract |
|---|---|
| ks_comparison_new | Return an empty owner for a separate u64 backing array. |
| ks_comparison_insert | Pass the owner and its data with edit, a nonzero u64 identity and one immutable tree. Zero rejects invalid input or conflicting content. A result above capacity requests that many words and preserves the previous prefix. Otherwise the insertion or identical reuse succeeded. |
| ks_comparison_find | Borrow a block by full identity. A zero key in the view indicates absence. Read the half-open range starting at first with length words. |
| ks_comparison_remove | Remove the entry and compact the live prefix. False means missing. Reacquire every view after an edit. |
| ks_comparison_inputs | For a complete preorder tree return percentage and rem dependency flags in bits 0 and 1. |

The pool holds used and count as u32. A view holds a u64 key and
two u32 offsets, first and words. Give the operations initialized,
nonaliasing buffers and a prefix maintained by the pool operations.
The caller retains the whole buffer through its last read. No borrowed
pointer is stored. A grow operation copies the used prefix. Release
all storage together when the snapshot expires. A required size over
u32::MAX cannot be supplied in one slice.

Use the preorder pairs in [calc](calc/NOTES.md). This is a snapshot
of evaluated environment leaves for one Env, after substitution of
text entries. The object stores and selects those trees. It does not
parse CSS or mint a new global identity. A key cannot be reused with
different leaves in the same snapshot.

## Authored colors

Import KsColorTable, KsPackedColor and the six public functions
below from [shared/color.lsrk](shared/color.lsrk). The
[tests](shared/color_tests.lsrk) are a separate importing module.
Keep tags and payloads in equal-length, disjoint u32 and u64 buffers.
KsColorTable.count is the length of the initialized prefix. A table
owns its entries and borrows the buffers for each operation. Discard
the buffers together or copy that prefix to grow. A referenced
registry entry must outlive the last use of the color.

| Operation | Contract |
|---|---|
| ks_color_table | Return an empty table. |
| ks_color_pack | Convert the five fields of KsColorValue in types.lsrk into KsPackedColor. Ignore unused lanes. Invalid tags or values outside their lane return tag 7. |
| ks_color_valid | Check the tag and width of an already packed color. No registry lookup is implied. |
| ks_color_set | Edit the table and both buffers. Append at count or replace a live row. A gap, full append or invalid value leaves all three unchanged. |
| ks_color_get | Read by index. Return tag 7 outside the live prefix. |
| ks_color_find | Return the first matching tag and payload or count when absent. |

KsPackedColor holds tag as u32 and bits as u64. Tags 0 and 1 store
a fixed RGBA word or two words with light below dark. Tag 2 is a u8
role. Tags 3, 4 and 6 are u16 platform, wide and profile IDs. Tag 5
holds three raw signed 16-bit components from the low end followed
by u8 alpha. All unused high bits are zero. The registry owns the
target of each ID. A table keeps the authored value independent of
theme, appearance and display color space.

## Vendoring linked APIs

From the kernel/style directory run the following command with the
destination in the consumer's directory. It writes a self-contained K
module from the production sources and their selected providers. It
reads no Rust source or build output. Vendor the resulting api.lsrk
unchanged beside the consumer and import the symbols directly. List
several entries in one command to share one copy of the declarations.
With no entries the command includes every linked API. The generator
uses the source snapshot at the commit being vendored.

```
python3 -B shared/vendor.py /path/to/api.lsrk value
```

For the six requests tracked in [consumers.tsv](shared/consumers.tsv),
use one of the following commands. Choose a destination in the
consumer's directory. The line counts below are the overlapping
file sizes at the time of those requests.

| Importer | Command |
|---|---|
| contract/lower | `python3 -B shared/vendor.py /path/to/api.lsrk value resolve scale shadows` |
| contract/cli | `python3 -B shared/vendor.py /path/to/api.lsrk tree computed mono theme` |

Run `python3 -B shared/oracle/bundles.py` in this directory with
the [compiler environment](README.md) to compile the examples for
each command together. The script runs native, sanitizer, Pilot
and Wasm tests without a Rust source tree. Its output gives the
importer, test count and elided and retained Wasm checks.

After the full check, run `python3 -B shared/oracle/cli.py` with
the same CARGO_TARGET_DIR to test the two CLI operations against
stock Rust. It prints counts for successful batches, unknown nodes,
unknown roots and failures after a prefix. The final line counts
definite, max-content and min-content offers and nonempty baselines.

### StyleValue for contract/lower

Vendor entry `value` from [value.lsrk](shared/linked/value.lsrk).
See [the importing example](shared/oracle/value_tests.lsrk). Import
KsStyleValue, KsStyleLink, ks_style_value_new, ks_style_value_set,
ks_style_value_store, ks_style_value_read, ks_style_value_find,
ks_style_validate and ks_style_css.

KsStyleValue retains its types.lsrk fields. Tags in order are number
(f64 bits), text (immutable pool ID), percentage (f64 bits), auto
and a pair of f32 bits. New returns auto. Set rejects an unknown tag
before editing. Store takes a u64 slice of at least three words,
three per entry. Read returns tag 5 outside that prefix. Find compares
the active fields by bits and returns the first index or the number
of complete entries. The caller retains the exact text for each ID.

Pass a StyleId bit, effective value after metric and theme substitution,
the matching text, the motion link bit and 1,305 f64 scratch elements
to ks_style_validate. The result fields in order are style, status,
detail, first, count, tag, a and b, all u32. First and count locate
the offending source bytes when available. Detail reports the codec,
constraint or provider diagnostic. Nonzero statuses are unknown
property (1), wrong kind (2), disallowed value or range (3), bad
color (4), motion grammar or linkage (5), invalid UTF-8 (6), unknown
enum (7), short motion buffer (8), or requested codec (9).

On success, pass the result and the same text to ks_style_css.
It returns the byte count needed. Retry short output. All ones
rejects an unsuccessful link. Numeric dimensions, absolute units,
viewport, relative em/rem, intrinsic lengths, line height, integers,
pairs and fixed colors have typed writers. Absolute math expressions
fold through the scale evaluator after substitution. Negative math
clamps to zero on nonnegative rows. The linked motion parsers,
container and environment references, relative font lengths, shadow
lists, scheme pairs, wide colors and simple enum names retain their
accepted spelling. Environment failures add 20 to the parser code.
For box and text shadows, subtract 40 from the detail on status 3
and pass the result to ks_shadow_reason from the shadows entry. The exit row rejects paused and non-ending animations.

The link covers these families, without claiming the full generated
StyleProps setter. Status 9 still needs the indicated grammar, including
composite CSS and unresolved calculation text. Registry-backed colors
must already have their theme or profile resolved. The consumer
supplies the original byte span until the last read. The request
accounts for 5,254 consumer lines across eight files.

### Theme role or color conversion for contract/lower

Vendor entry `resolve` from [resolve.lsrk](shared/linked/resolve.lsrk).
The command includes `theme` for the scope operations. The
[importer](shared/oracle/resolve_tests.lsrk) uses KsThemeTable,
KsThemeColor, ks_theme_table, ks_theme_put, ks_theme_role_named,
ks_theme_color and ks_theme_color_reason. This is `theme::resolved`
in the ledger, covering 2,989 lines.

A table has a u32 handle and count. Use a distinct live handle for
each immutable generation. All ones denotes no handle. Reserve six
u32 words per entry. Call ks_theme_put to append at count or replace
a live entry before binding. The fields are the name byte offset
and size, value offset and length, kind and flags. Both spans borrow
the same UTF-8 pool. Kinds 0 through 6 are color, length, number,
box shadow, text shadow, type and family. Bit 0 marks a role and bit
1 a varying value. A failed edit changes nothing. Keep the table,
rows and pool through the final color read, then release them together.

ks_theme_role_named takes a bare theme key or a style role spelling.
It writes the canonical row name. The high u32 is the ID, the low
u32 the byte count required. All ones means absent. Ordinary role
spellings and aliases take precedence over bare keys.

The lower crate's `cl_theme_role_named` distinguishes an absent role
from invalid storage. To keep that convention, validate UTF-8 first.
For valid input translate an all-ones result to `0xffffffff00000000`.
If the required byte count exceeds the destination length, return
all ones and discard the partial output. In the style API the same
short call returns the required length and role ID.

ks_theme_color takes the emitter context, its thread ID, the table
and storage, the query, declared profile names, property ID and
scratch bytes. The raw color query uses property 0xffffffff.
Prefix each profile name with its little-endian u32 byte length.
An empty slice admits only built-in profiles. Give scratch at least
as many bytes as the selected color. A call enters the table,
selects the first matching color, parses its replacement without
recursively substituting, then restores the parent even on refusal.
Only role names ignore ASCII case. Synthetic tokens containing an
opening parenthesis match exactly.

KsThemeColor has u32 status, entry, first, count and tag followed
by u64 bits and named. Entry 0xffffffff addresses the query.
Otherwise first and count select bytes in the retained pool for
that declaration. Named is the read-filter bit of the selected token
or zero. On success, tags 0 and 1 carry fixed and light/dark RGBA
words, with light low. Tag 2 carries a role ID. Tags 3, 4 and 6
borrow validated platform, wide and profile source spans. Tag 6
also gives the one-based source index with declared profiles starting
at 13. The emitter retains any native registry entries separately.

On failure tag 7 carries no color. Report the first failure using
ks_theme_color_reason. Status 1 means a scope error, 2 a malformed
table or entry, 3 invalid UTF-8, 4 a bad color, 5 short scratch
(required size in bits) and 6 a property that cannot take color.
The returned span identifies the failing query or replacement.
A malformed row carries its index and an empty span.

### StyleTree for contract/cli

Vendor entry `tree` from [tree.lsrk](shared/linked/tree.lsrk).
Import KsStyleOp, KsTreeBatch, ks_style_tree_new, ks_style_op_set,
ks_style_tree_apply, ks_style_tree_find, ks_style_tree_root and
ks_style_tree_error. The [consumer](shared/oracle/tree_tests.lsrk)
shows the buffer and argument order. The earlier request covered 1,842 lines.

For `StyleTree::control_start` import ks_style_control_start and
KsRowValue from the same tree module. Supply the metric column,
node kind, appearance, control kind (all ones for none), borrowed
UTF-8 role and a zero-based row position. Increment position until
the returned tag is zero. Read the StyleId from payload and decode
bits by the initial row tags in [tree/NOTES.md](tree/NOTES.md).
The control template excludes header, group and named text starts.

Start with ks_style_tree_new. Each operation occupies eight u32s
corresponding to the fields of KsStyleOp. Use ks_style_op_set to
encode one. First and count address the child IDs. Pass the last
published batch and its immutable graph columns plus independent
staging buffers to ks_style_tree_apply. A batch returns seven u32
fields, status, operation, id, required, nodes, edges and roots.
On success publish the returned lengths and all staged buffers
together. On failure discard all staging, including the action
prefix. No prior graph column changes. The original per-operation
style kernel retains earlier edits on error. This extra transaction
boundary is specific to the CLI.

Use two u64 node words and at least two u64 index slots per node,
one u32 per edge plus a count for each nonempty list, and one
u32 per root. Allow one u64 action per operation. The caller
retains property and patch payloads. Consume actions in order
after success, using the codes in [tree/NOTES.md](tree/NOTES.md).
The batch owns graph changes and payload destinations. It does
not itself evaluate a binding or resolve a typed patch.

Status 6 or 7 supplies the failed operation index and node ID.
ks_style_tree_error renders the matching kernel error. Status
8 through 11 gives the requested column size, 12 indicates
malformed storage or input, and 14 requests more actions.
ks_style_tree_find returns a one-based slot or zero. A valid
root has bit 32 set above its full u32 ID. Zero means absent.

### Column order and scale::evaluate for contract/lower

Vendor entry `scale` from [scale.lsrk](shared/linked/scale.lsrk).
The [example](shared/oracle/scale_tests.lsrk) imports KsScaleResult,
ks_scale_column, ks_scale_lookup, ks_scale_evaluate and ks_scale_all.
This request covers 1,121 lines. Exact schema owns Column and the
scale cell data. This API indexes scale::COLUMNS in order from zero
through four, for ios, mac, neutral, material and terminal. These
indices differ from the schema metric column numbers.

ks_scale_column writes the column name and returns its required
length, zero for unknown. ks_scale_lookup takes a name, index and
nonempty f64 buffer. Result 0 means px, 1 means cells, 2 means
full and u32::MAX means no entry. ks_scale_evaluate takes a length
expression and a column. ks_scale_all takes the same expression
and five output u32s. It writes raw f32 bits in order and stops
before changing the failing slot. KsScaleResult holds four u32s
in order, status, column, byte offset at and result bits. A full
success returns column 5. Status 1 rejects UTF-8 or an invalid
column, 2 rejects syntax or dimensions, 3 reports nesting or term
limits, 4 reports saturation and 5 reports short output.

The folding input is a math function, including calc products,
min, max and clamp. Absolute lengths, cells and the schema base
names are supported. A standalone base name goes through lookup.
This reader does not resolve arbitrary CSS variables, relative
fonts, container or environmental units.

### StyleNodeRef::computed_row for contract/cli

Vendor entry `computed` from [computed.lsrk](shared/linked/computed.lsrk).
It includes the `tree` entry. The [example](shared/oracle/computed_tests.lsrk)
uses KsTreeBatch, ks_style_node_ref_value, ks_style_node_ref_set,
ks_style_node_ref_find, ks_style_node_ref_lend,
ks_style_node_ref_computed_row and ks_style_node_ref_layout.
The CLI request covers 632 lines in `contract/cli/src/bake/layout.rs`.
The other 1,052 lines in SEAMS.tsv belong to the local style tree.
The [consumer check](shared/oracle/consumers.py) compares the full
layout output and validates the untouched header bytes for this loan.

Allocate four u32 words per tree slot. Slots start at one. The CLI
owns this buffer alongside the matching published graph and its
payloads. Populate each slot with ks_style_node_ref_set. For each
mask, bit 0 means Direction and bit 1 FontSize. Supply the own mask,
written mask, first matching platform start mask and bare text start
mask. The setter puts those masks at shifts 0, 2, 4 and 6 in word
zero. Words 1 through 3 hold local, platform and bare text pairs.
Each pair comes from ks_style_node_ref_value with direction 0 for
Ltr or 1 for Rtl and raw finite nonnegative f32 font size bits.
The direction occupies bit 31. Negative zero uses magnitude 0x7f800000.
Use a valid pair, such as zero, for inactive providers.

Pass the graph, its two-word node column, the projection, one-based
slot and the document mask and pair to ks_style_node_ref_lend.
To look up a wire ID directly, pass the graph index too and use
ks_style_node_ref_find. K walks the parent slots independently for
the two properties, respecting written rows and starts. Only after
that walk misses does it check bare text, document and local defaults.
A missing slot, failed graph, exhausted traversal or invalid pair
returns 0xffffffff. Reacquire the loan after changing any input.

The u32 returned by lend or find is a self-contained pair. Use it
as `node` below. The two adjacent u32 arguments require labels.

```
let direction=ks_style_node_ref_computed_row(node:,property: 42)
let emBits=ks_style_node_ref_computed_row(node:,property: 64)
```

Both getters return 0xffffffff for a bad loan or unknown property.
Alternatively, ks_style_node_ref_layout returns the direction and
writes just the font size at bytes 12 through 15 of the existing
48-byte cli_layout_text header. Short storage or an invalid loan
leaves it unchanged. The caller still supplies resolved local
values and applicable platform and text-style candidates.

### Monospace for contract/cli

Vendor entry `mono` from [mono.lsrk](shared/linked/mono.lsrk).
Import KsMonospace, ks_monospace_new, ks_monospace_run,
ks_monospace_find and ks_monospace_measure. See the
[three offers](shared/oracle/mono_tests.lsrk). This remains available for the
632-line layout consumer. New supplies the Rust defaults. The
three fields are raw f32 advance, line height and baseline factors.

Pass eight u32 paragraph words for strut font size, strut height,
height presence, whitespace, overflow wrap, line clamp, text box
trim and text box edge. Write each twelve-word run with
ks_monospace_run. In order these words are end byte offset, font
size, letter spacing, line-height presence, line height, start and
end edge, inline presence, width, height, alignment and shift.
Lengths and sizes use f32 bits. Concatenate the run text once.
Find returns the run containing a byte, or the run count.

Offer 0 takes definite width bits, 1 requests max-content and 2
requests min-content. Provide one u8 mark and one f32 glyph per
text byte and three f32 outputs for width, height and baseline.
Status 1 includes the first baseline. Empty text without an inline
box returns 0 and zero metrics. Status 2 rejects a bad projection
or short buffer. Ranges in one call must fit u32.

### ThemeScope for contract/cli

Vendor entry `theme` from [theme.lsrk](shared/linked/theme.lsrk).
Import KsThemeContext, KsThemeBinding, KsThemeScope, ks_theme_new,
ks_theme_bind, ks_theme_find and ks_theme_restore. See the
[nested binding example](shared/oracle/theme_tests.lsrk).
This request covers 420 lines.

Each emitter owns a context with a unique u64 thread identity,
a u32 table handle, and u64 last and top tokens. Start with
ks_theme_new. The caller holds immutable table storage. Keep
the previous and new tables alive through restoration. Bind
returns the saved scope, parent token and a fresh token. A zero
token refuses the call without changing the context. Find returns
the active handle or u32::MAX when absent or on another thread.
After child emission, including on error, call ks_theme_restore
with the binding. Restore rejects stale, out-of-order and cross-
thread use without changing state. Do not share a mutable context.

### BoxShadows and TextShadow for contract/lower

Vendor entry `shadows` from [shadows.lsrk](shared/linked/shadows.lsrk).
Import KsShadowList, ks_shadow_new, ks_shadow_link, ks_shadow_find,
ks_shadow_css and ks_shadow_reason. The [consumer example](shared/oracle/shadows_tests.lsrk)
covers the two readers used by the same 209-line scale file.

Pass substituted text with kind 1 for a box list and 2 for a text
shadow. Reserve ten u32s per row, at most eight rows for boxes
and one for text. A KsShadowList contains kind, status, count and
byte offset at. Status zero publishes the live prefix. Discard
the buffer on failure. Status 21 requests more rows. Codes 3
through 13 have messages from ks_shadow_reason. Find returns
a word offset, or u32::MAX. Each row holds inset, x, y, blur,
spread, color start and byte count, tag and two payload words.
The four lengths are f32 bits. Colors use fixed RGBA, light and
dark RGBA, or a borrowed role or wide color spelling. Tag 8
preserves the current text color. The same source must outlive
the rows. ks_shadow_css writes the list and returns its required
length. Retry with that much storage. All ones rejects an invalid
list. For platform and registered profile references, substitute
the resolved color before linking.

## Relative rows and StyleProps::set_resolved

Use `python3 -B shared/vendor.py /path/to/api.lsrk relative` for
[relative.lsrk](shared/linked/relative.lsrk), the number writer
and KsRelativeEntry. The [client](shared/oracle/relative_tests.lsrk)
exercises the imported functions. These operations preserve the
frozen fields and use the schema's 256 row bits.

* Give `ks_relative_copy` two strictly increasing lists of row
  bits, four selection words and space for 256 u32 actions. On
  refusal it returns all ones and leaves the plan untouched.
  Otherwise use the returned prefix. Move a slot below 256 from
  the old table. For other slots clone the source at slot minus
  256. Release unselected old entries after the move. Neither
  the input table nor a comparison reference may expire early.
* Give `ks_relative_equal` two KsRelativeEntry values for one
  row. The unit uses declaration order from Rem through FontMath.
  Tag 8 represents absence. For two FontMath values pass the
  comparison owner's equality result. Other arguments compare
  by ordinal. Factors use floating equality, including opposite
  zeros and unordered NaNs.
* `ks_style_props_pixels` accepts the row and raw f32 bits.
  Zero requests a widened number. Otherwise provide the indicated
  byte count for explicit pixel text. A short slice receives the
  exact prefix. Call the typed row setter on a fresh patch.
* Start `ks_style_props_set_resolved` with the row bit, the four
  current mask words, result 0 on refusal or 1 on admission, and
  four destination words. Action 1 asks the typed provider for
  equality. Resume with 2 for equal or 3 for different. Action 0
  leaves the value unchanged. Only action 2 writes a single-bit
  mask. Transfer that value and preserve the authored relative
  entries and written mask. Equality and refusal never edit the
  destination words.

## StyleProps snapshots

Vendor [shared/props.lsrk](shared/props.lsrk) unchanged. Import
KsPropertySnapshot, KsStoredProperty, ks_props_new, ks_props_set,
ks_props_find, ks_props_next, ks_props_remove and ks_props_clone.
The [importing tests](shared/props_tests.lsrk) show the argument labels.
The original KsStyleProps in types.lsrk keeps its owner handles.

The snapshot holds width and count as u32. Give new a width of at
most 256 and an independent u64 buffer of at least 8 + 2 * width
words. The first four words store set bits, followed by four words
of written bits. At 8 + 2 * id store the tag below the handle and
then one u64 of raw bits. KsStoredProperty has fields tag, handle,
bits and flags, all u32 except the u64 bits. The owner must retain
each referenced payload until the last copy releases it.

Use the StyleId bit as index. Set inserts or replaces, rejecting
out-of-range IDs, the absent tag 0xffffffff and flags above 3.
Find returns the absent tag for a missing or out-of-range row.
Remove returns false if absent. A live row with no flags projects
a default. Bit 0 means set and bit 1 means written. Written alone
denotes an explicit unset. Next starts at the supplied ID, requires
all requested flags and returns width at the end. Clone copies
the full snapshot, including default and unset rows, into separate
storage. Later edits affect only one copy. Release each buffer after
its readers finish. Clone retains the same immutable payload IDs.

The finite-row reader uses the declaration ordinals of RowValue
as tags 0 through 36. Tag 37 denotes a pending read. A primitive
number occupies the raw f64 lane. Vec2 stores x below y as f32 bits.
A composite handle addresses a borrowed row of the immutable source.
The finite scan visits only masked rows. Other uses can also retain
unmasked defaults. Typed payload owners and the generated row getters
remain external to this snapshot.

## Dimensions

Vendor entry `dimension` from
[dimension.lsrk](shared/linked/dimension.lsrk) using the command
above. Import KsDimension, ks_dimension_new, ks_dimension_valid,
ks_dimension_set, ks_dimension_read and ks_dimension_find. The
[client](shared/oracle/dimension_tests.lsrk) checks field order,
signed zero and NaN payloads. New returns Auto. Tags 0 through 9
are Auto, Intrinsic, Points, Percent, Calc, Env, Region, Segment,
Viewport and Compare. Kind indexes the intrinsic size, region,
segment variable or viewport unit in declaration order. Edge is
the inset edge, x and y are segment indices. The two raw f32 words
hold the scalar, or percent followed by points for Calc.

Give each immutable snapshot a separate u64 buffer, three words
per entry. The first word packs tag, kind, edge, x and y from
the low byte up. The second holds aBits below bBits. The third
holds the u32 comparison handle into the snapshot's retained
comparison map. Zero cannot name a live comparison. Keep the
map and its pool until every referencing snapshot is released.
The caller owns the initialized length. Pass only that prefix
to find. Set validates the active variant and the byte widths
before replacing an entry. Read returns tag 10 outside capacity.
Find requires an exact field match and returns the row count
when absent. Initialize unused fields to zero for canonical keys.

## Group type index

These entries follow SEAMS.tsv in descending order of waiting lines
after each ledger refresh. A file may wait on several types. Each link names the
defining sibling file. Use the frozen types once and import supplemental
owner records from records.lsrk as needed. The five-module layout test
passes each record through a separate module and reads back every field.

For an unqualified row use the field meanings and owner in PLAN.md and
README.md. All ranges are zero-based and half-open. A table holds its
referenced values through the last reader. Grow or detach by copying
live rows to a disjoint allocation, then publish the new handle. A plain
record copy does not acquire a reference. The owning writer must do that
before publication. Reject malformed references before traversing them.

Published here means a group can import a concrete type for the
listed data. Callbacks, storage algorithms, diagnostics and the point
where a client adopts the type are tracked separately. See NEEDS.md
for types that belong to other providers.

| Rust data | K declarations | Use | Lines waiting |
|---|---|---|---:|
| `StyleValue` | [KsStyleValue](shared/types.lsrk) | See value for retained text and the packed writer. | 13,170 |
| `ColorValue` | [KsColorValue](shared/types.lsrk) | Use the authored color table to pack a value for transfer. | 9,037 |
| `StyleProps` | [KsStyleProps](shared/types.lsrk), [KsRows](shared/types.lsrk) | See the projected snapshot interface above. | 8,997 |
| `Comparison` | [KsComparison](shared/types.lsrk), [KsComparisonPool](shared/records.lsrk), [KsComparisonView](shared/records.lsrk) | Retain the generation with the entry. The comparison pool stores the resolved preorder view. | 8,184 |
| `Dimension` | [KsDimension](shared/types.lsrk) | See the dimension import and its checked value tags above. | 7,695 |
| `Env` | [KsEnv](shared/types.lsrk) | The constructor and checked grid edits are above. | 5,700 |
| `LineHeight` | [KsLineHeight](shared/types.lsrk) | Tags 0 normal, 1 number and 2 length. Zero with either numeric tag stays present. | 5,162 |
| `metrics::Column` | [KsMetricColumn](shared/records.lsrk) | Stored order is Web, Ios, Mac, Neutral, Material, Terminal. Apply the neutral role fallback to Web before use. | 4,943 |
| `OrdinaryRows` | [KsRows](shared/types.lsrk) | Reference-counted ordinary block of row values, in schema order. | 4,925 |
| `GridTracks` | [KsGridTracks](shared/types.lsrk), [KsGridTrackComponent](shared/types.lsrk) | Retain ordered components, line names and authored CSS together. | 4,792 |
| `ColdRows` | [KsRows](shared/types.lsrk) | A separate held range for cold values. Detach before writing shared data. | 4,388 |
| `RareRows` | [KsRows](shared/types.lsrk) | A separate held range for rare values. Detach before writing shared data. | 4,388 |
| `RowValue` | [KsRowValue](shared/types.lsrk) | The tag selects the payload pool or the inline numeric bits. | 4,318 |
| `Relative` | [KsRelative](shared/types.lsrk), [KsRelativeEntry](shared/types.lsrk) | Keep entries ordered and retain referenced comparisons. | 4,304 |
| `Reader` | [KsReader](shared/types.lsrk) | Point pos and limit into the borrowed input. | 3,972 |
| `Writer` | [KsWriter](shared/types.lsrk) | Keep the output limit separate from the full required size. | 3,972 |
| `wide::WideValue` | [KsWideValue](shared/types.lsrk) | Keep both authored colors, modern representations and canonical text live. | 3,905 |
| `roles::PlatformColor` | [KsPlatformColor](shared/types.lsrk) | Retain platform choices, fallback and CSS together. | 3,808 |
| `StyleValueError` | [KsError](shared/types.lsrk) | Domain 3. See the shared error mapping in LEAD-NOTES.md. | 3,531 |
| `relative::Unit` | [KsRelativeEntry](shared/types.lsrk) | Read unit and argument together. The unit is in Rust declaration order. FontMath references the held comparison. | 3,505 |
| `GridPlacement` | [KsGridPlacement](shared/types.lsrk) | Keep the two grid lines and canonical CSS live. | 3,390 |
| `theme::Table` | [KsSpan](shared/types.lsrk), [KsThemeEntry](shared/types.lsrk) | Retain the immutable ordered entry span. Use the resolve module for packed lookup. | 3,027 |
| `calc::EnvTerm` | [KsEnvTerm](shared/types.lsrk) | Use the term tag to select region, edge or segment variable and coordinates. | 2,836 |
| `Env::Rect` | [KsRect](shared/types.lsrk) | Preserve the four raw words even for signed zero. | 2,756 |
| `roles::AccentScope` | [KsAccentScope](shared/types.lsrk) | Restore the previous accent on the owner thread. | 2,532 |
| `roles::Roles` | [KsRoles](shared/types.lsrk) | Retain the color mark with the role entries for this generation. | 2,177 |
| `relative::PreparedLength` | [KsPreparedLength](shared/records.lsrk) | The two optional indices address relative entries and style values independently. | 2,083 |
| `roles::REPORTED` | [KsReportedTable](shared/records.lsrk), [KsReportedColor](shared/records.lsrk) | Ordered key is kind, id, dark. The payload is packed RGBA. | 1,920 |
| `calc::Node` | [KsCalcNode](shared/types.lsrk) | Address the child run in the node arena. Keep the numeric payload as raw f64 bits. | 1,900 |
| `roles::RolesScope` | [KsRolesScope](shared/types.lsrk) | Restore the previous session on the installing thread. | 1,701 |
| `roles::generation` | [KsReportedTable](shared/records.lsrk) | Use the generation field of the reported table, distinct from the session generation. | 1,701 |
| `PropList` | [KsPropList](shared/types.lsrk), [KsPropEntry](shared/types.lsrk) | Each property ID indexes a value in the retained value pool. | 1,670 |
| `PropValue` | [KsPropValue](shared/types.lsrk) | Tags are Str, Bool, Int and Float. Use a text index for Str and raw bits for the other cases. | 1,670 |
| `wide::Values` | [KsValues](shared/types.lsrk) | Keep the settled ID and value pairs in one ordered range. | 1,543 |
| `Gradient` | [KsGradient](shared/types.lsrk), [KsGradientKind](shared/types.lsrk) | Retain the geometry kind, stop list and interpolation reference. | 1,523 |
| `roles::LiveProperties` | [KsLiveProperties](shared/records.lsrk) | Restore the previous switch on the same thread. | 1,444 |
| `roles::PLATFORM` | [KsSpan](shared/types.lsrk), [KsPlatformColor](shared/types.lsrk) | Interned platform rows in ID order. | 1,444 |
| `GridRepeat` | [KsGridRepeat](shared/types.lsrk) | Retain the repeat count, tracks and the line name lists. | 1,442 |
| `GridTrackComponent` | [KsGridTrackComponent](shared/types.lsrk) | The tag selects a single track or a repeat. | 1,442 |
| `BackgroundImage` | [KsBackgroundImage](shared/types.lsrk) | Hold the ordered image layers until the last reader releases the image. | 1,377 |
| `gradient::Stop` | [KsStop](shared/types.lsrk) | Units are Percent, Px and Auto in that order. | 1,326 |
| `control::Choice` | [KsChoice](shared/types.lsrk) | Hold value and label strings while a control reads them. | 1,232 |
| `GridLine` | [KsGridLine](shared/types.lsrk) | Preserve signed line numbers and the optional identifier. | 1,222 |
| `AnimationDeclaration` | [KsRows](shared/types.lsrk) | Retain the animation block independently of ordinary rows. | 1,119 |
| `InheritedStyle` | [KsInheritedStyle](shared/types.lsrk) | Borrow the ordered inherited row span from its snapshot. | 1,083 |
| `StyleNodeRef` | [KsStyleNodeRef](shared/types.lsrk) | Pin the tree, property and style snapshots while reading. | 1,052 |
| `StyleNodeRef::child_nodes` | [KsChildCursor](shared/records.lsrk) | Borrow the child ID range of a stable tree until the iterator expires. | 1,052 |
| `StyleOp` | [KsStyleOp](shared/types.lsrk) | Ordered declaration tags. Only SetChildren uses the child range. | 1,052 |
| `StyleTree` | [KsStyleTree](shared/types.lsrk), [KsStyleNode](shared/types.lsrk), [KsTreeSettings](shared/records.lsrk) | Keep node, lookup and root tables at the same revision. | 1,052 |
| `StyleTree::initial_styles` | [KsInitialStyles](shared/records.lsrk) | All handles address style snapshots or runs of snapshots in column order. | 1,052 |
| `calc::Entry` | [KsCalcEntry](shared/types.lsrk) | A tree owns a node reference. A text entry keeps the spelling and style ID. | 991 |
| `wide::WideMark` | [KsWideMark](shared/types.lsrk) | Retain the mark range through the next published sweep. | 977 |
| `Env::local_inset_diagnostic` | [KsInsetDiagnostic](shared/records.lsrk) | Store strict and warned once per process. | 936 |
| `calc::Calc` | [KsCalcState](shared/types.lsrk) | Count open comparisons separately from the value limit. | 932 |
| `calc::Mode` | [KsCalcState](shared/types.lsrk) | Use mode in Length, Grid, Font, Owner, WithoutKeyboard order. | 932 |
| `ThemeScope` | [KsThemeScope](shared/types.lsrk), [KsThemeEntry](shared/types.lsrk) | Save the previous binding until the thread restores it. | 915 |
| `intern::Table` | [KsInternTable](shared/records.lsrk), [KsInternIndex](shared/types.lsrk) | Both weak indexes address the same entry pool. | 904 |
| `intern::Value` | [KsInternEntry](shared/types.lsrk) | Use the full u64 identity and a strong reference count. | 904 |
| `BoxShadows` | [KsBoxShadows](shared/types.lsrk), [KsBoxShadow](shared/types.lsrk) | Keep the ordered shadows and their color and offset references live. | 802 |
| `TextShadow` | [KsTextShadow](shared/types.lsrk) | Hold a glyph-shadow reference. | 802 |
| `scale::source` | [KsScaleOrigin](shared/records.lsrk) | Formatter input uses Metric, Stretch, Measured, Guideline, Full and Terminal order. The provider owns schema cells. | 796 |
| `wide::Holder` | [KsHolder](shared/types.lsrk) | Retain the mark and thread identity until the holder is removed. | 780 |
| `wide::Keep` | [KsKeep](shared/types.lsrk) | Retain the holder through the last use of its colors. | 780 |
| `theme::Entry` | [KsThemeEntry](shared/types.lsrk) | Name and value index the retained text pool. | 757 |
| `wide::Table` | [KsWideTable](shared/records.lsrk) | Keep live slots, free list, text index, holders and open batches under one writer. | 740 |
| `GlyphShadow` | [KsGlyphShadow](shared/types.lsrk) | Keep the color and offset references with the raw blur bits. | 593 |
| `Monospace` | [KsMonospace](shared/types.lsrk) | Use raw f32 words for the advance, line height and baseline factors. | 537 |
| `mono_text::ParagraphRows` | [KsParagraphRows](shared/types.lsrk) | Retain paragraph row projections for the entire measurement. | 537 |
| `mono_text::TextRows` | [KsTextRows](shared/types.lsrk) | Retain text row projections for the entire run. | 537 |
| `mono_text::run_offsets` | [KsSpan](shared/types.lsrk) | One byte span in the retained UTF-8 pool per run. | 537 |
| `wide::Batch` | [KsBatch](shared/types.lsrk) | Release by token. The start is the full intern counter. | 523 |
| `wide::Slot` | [KsWideSlot](shared/types.lsrk) | Preserve the slot generation even when the value is released. | 523 |
| `wide::thread_registry` | [KsWideThread](shared/records.lsrk) | Use the thread identity as key. A zero start is valid when hasBatch is set. | 523 |
| `svg::Paint` | [KsPaint](shared/types.lsrk) | Tags are None, CurrentColor, Color and Url. Retain the URL fallback. | 501 |
| `svg::PaintFallback` | [KsPaintFallback](shared/types.lsrk) | Tags are Default, None, CurrentColor and Color. | 501 |
| `AnimationTimeline` | [KsAnimationTimeline](shared/types.lsrk) | Retain the timeline text. | 481 |
| `DragTimeline` | [KsDragTimeline](shared/types.lsrk) | Resolve the timeline name in the same snapshot as its axis. | 481 |
| `TimelineScope` | [KsTimelineScope](shared/types.lsrk) | The tag selects the meaning of the name list. | 481 |
| `profiled::ProfiledValue` | [KsProfiledValue](shared/types.lsrk) | Hold the source, component range and text together. | 473 |
| `svg::FilterList` | [KsFilterList](shared/types.lsrk) | Keep the filter functions in declaration order. | 471 |
| `svg::DashArray` | [KsDashArray](shared/types.lsrk) | Retain the complete ordered dash range. | 354 |
| `svg::Viewport` | [KsViewport](shared/types.lsrk) | Keep the environment alive while lengths use the raw viewport dimensions. | 353 |
| `AnimationRange` | [KsAnimationRange](shared/types.lsrk) | The two handles point into the range edge table. | 338 |
| `RotateAxis` | [KsRotateAxis](shared/types.lsrk) | Pass raw x, y and z float words. | 333 |
| `effects::Effects` | [KsGrammar](shared/types.lsrk) | The effects grammar link flag controls both filter and clip. | 322 |
| `SymbolPalette` | [KsSymbolPalette](shared/types.lsrk) | Retain the ordered color entries. | 305 |
| `svg::MarkerRef` | [KsMarkerRef](shared/types.lsrk) | Keep the referenced marker text live. | 304 |
| `RangeEdge` | [KsRangeEdge](shared/types.lsrk) | The offset addresses a pixel or percentage value. | 288 |
| `RangeName::name` | [KsRangeEdge](shared/types.lsrk) | Use name in Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing order. | 288 |
| `svg::FilterFn` | [KsFilterFn](shared/types.lsrk) | The tag selects URL, numeric arguments and color. | 274 |
| `BackdropFilter` | [KsBackdropFilter](shared/types.lsrk) | Use an ordered range of operations. | 265 |
| `ViewTimelineInset` | [KsViewTimelineInset](shared/types.lsrk) | Retain both edge offsets. | 264 |
| `typeface::TypeParts` | [KsTypeParts](shared/types.lsrk) | Hold all component text references until the last longhand is read. | 262 |
| `decorations::Decorations` | [KsDecorations](shared/types.lsrk) | Keep the exact source string and ordered named spans. | 260 |
| `decorations::Resolved` | [KsResolved](shared/types.lsrk) | Preserve span order and the provisional flag. | 260 |
| `decorations::Span` | [KsDecorationSpan](shared/types.lsrk) | Use the name reference and UTF-16 start and end offsets. | 260 |
| `roles::Installed` | [KsInstalled](shared/types.lsrk) | Retain the installed roles on their owner thread. | 257 |
| `TimelineName` | [KsTimelineName](shared/types.lsrk) | Keep the name in the text pool. | 214 |
| `svg::TransformOrigin` | [KsTransformOrigin](shared/types.lsrk) | Retain the x and y length references. | 187 |
| `control::Range` | [KsRange](shared/types.lsrk) | Preserve all f64 bits. hasStep distinguishes absence from a numeric step. | 180 |
| `control::limit_text_borrow` | [KsSpan](shared/types.lsrk) | Return a byte range into the input, ending on a scalar boundary. | 180 |
| `svg::polyline` | [KsSpan](shared/types.lsrk), [KsVec2](shared/types.lsrk) | Retain the ordered point range until path construction finishes. | 177 |
| `svg::AttributeLength` | [KsAttributeLength](shared/types.lsrk) | Use the list flag and range of SVG lengths. | 176 |
| `profiled::DeclarationScope` | [KsDeclarationScope](shared/types.lsrk) | Restore the previous declarations on the owner thread. | 129 |
| `profiled::PROFILED` | [KsSpan](shared/types.lsrk), [KsProfiledValue](shared/types.lsrk) | Store up to 1,024 interned rows in ID order. | 129 |
| `profiled::Source` | [KsSource](shared/types.lsrk) | Select a named color space or an ICC source with its rendering intent. | 129 |
| `BasicShape` | [KsBasicShape](shared/types.lsrk) | The kind controls the coordinate list, radii, center and fill rule. | 0 |
| `CornerShape` | [KsCornerShape](shared/types.lsrk), [KsCorner](shared/types.lsrk) | Use top left, top right, bottom right and bottom left order. | 0 |
| `corner::KEYWORDS` | [KsCornerKeyword](shared/records.lsrk) | Store the seven name, corner and origin triples in source order. | 0 |
| `ClipPath` | [KsClipPath](shared/types.lsrk) | The tag selects the URL, path commands or shape. | 0 |
| `ClipPath::commands` | [KsSpan](shared/types.lsrk), [KsClipCommand](shared/records.lsrk) | Letter is the ASCII byte. The operand range holds raw f32 words. | 0 |

## Shared paint and property callbacks

Generate both sets together with `python3 -B shared/vendor.py out/api.lsrk paint projection`
from the style root. Either selector works on its own. The caller owns all
tables, pools and output buffers. Use `shared/callbacks.tsv` to map a seam
to its selector and public operation.

- `projection` includes `KsPropertySnapshot`, `KsStoredProperty` and
  `ks_props_new`, `ks_props_set`, `ks_props_find`, `ks_props_remove`,
  `ks_props_next` and `ks_props_clone`. Give `ks_style_props_row_projection`
  the table, its eight mask words and two words per row in one u64 slice,
  and the schema bit. A default still projects when both flags are clear.
  Tag 0xffffffff signals absence, an invalid width or a short slice.
  The returned KsRowValue borrows a payload handle for the snapshot lifetime.
- `paint` includes `ks_color_pack`, `ks_theme_table` and `ks_theme_put`.
  Pass a table and six words per entry to `ks_color_parse_light_dark`.
  Set inside during replacement parsing. An unbound plain legacy spelling
  falls through with status 4. `ks_wire_parse_color` requires the declared
  registry tag 3, 4 or 6. Intern the returned span in its registry before
  storing a reference. The caller retains the pool for that read.
- Use `ks_paint_row` to fill a slice of KsPaintRow indexed by
  `ks_paint_lookup` on tag and id. A role stores its override and registry
  entries carry their fallback. Tag 7 means no value. Flags 1 and 2 select
  reports for light and dark. Flag 4 selects an explicit web span.
  Offsets first/count and web/size address the same immutable byte pool.
  `ks_color_fallback` returns a packed value. `ks_color_resolve` takes
  an additional authored accent, or tag 7, and returns one RGBA word.
- `ks_color_reference_css` and `ks_color_wire_text` return the byte count
  needed, including on a short destination. The live setting applies to
  CSS. `ks_wire_color_form` maps missing registry IDs to fixed transparent
  before binary encoding. The registry and profile hosts keep ownership
  of their entries.

The projection selector also exports `ks_storage_capture`,
`ks_storage_project`, `ks_storage_inherit` and `ks_style_props_get`.
Capture stores the 256 source columns in four borrowed blocks of
128, 69, 58 and 1 rows. Project takes those blocks, the payload slice,
both masks and 520 output words. A zero width refuses the loan and
leaves the previous snapshot available. Scope all payload handles to
the pinned source. Publish a replacement only after its children
have been acquired.

## Calculation and grid imports

Generate a single module with `python3 -B shared/vendor.py out/api.lsrk calculation grid_wire`.
Both selectors also work alone. Reuse the frozen types, the group's grammar
and its scratch conventions in [calc/NOTES.md](calc/NOTES.md) and
[grid/NOTES.md](grid/NOTES.md).

### calculation

- `ks_calc_parse_dimension` applies candidate recognition, author limits
  and simplification. A nonzero high word counts two-word nodes. Pass
  exactly those pairs to `ks_calc_parsed_dimension`. A zero high word
  carries the parser refusal, 64 for a noncandidate or 0xffffffff to
  retry from byte zero with more scratch. A zero or odd word count
  gives tag 10. Tag 9 needs the original simplified pairs held.
- `ks_comparison_new`, `ks_comparison_insert` and `ks_comparison_remove`
  operate on the existing two-word directory header and immutable pairs.
  `ks_calc_expression_lookup` returns a KsComparisonView. Key zero is
  absent. Pin the registration for the complete borrow. A view becomes
  invalid on compaction. The local dimension index is distinct from
  the caller's full registration key.
- `ks_calc_environment_lookup` projects the original pairs into disjoint
  scratch using 36 environment words and optional segment rectangles.
  Codes 1, 2 and 0 mean defined, absent term and invalid input.
  `ks_calc_substitution` reads the retained pairs by key and uses
  calc's five-word context. Results 0 through 3 mean undefined or stale,
  a wide result in stack[0], a text receiver request and a request to
  localize the projected tree. Key zero selects the text receiver for
  a comparison. A stale nonzero key refuses substitution.
- `ks_calc_canonical_reparse` checks limits, writes CSS, parses and
  simplifies it, then compares every word. Codes 0, 1 and 2 mean
  refusal, equality and insufficient scratch.

### grid_wire

- `ks_grid_next` finds the next selected bit from 36 to 41 in mask
  word zero, or returns 42. Start at zero. Pass the next field to
  `ks_grid_check_decode` and use KsGridField.consumed to advance a
  wide cursor. On success advance start to id + 1. The operation ends
  at id 42. The values for 36 and 41 are enum ordinals. Status 1
  indicates a short field, 2 excessive length, 3 invalid UTF-8 and
  4 an invalid ordinal. Status 5 requests canonical tracks and 6
  placement, with value bytes beginning just after the u32 prefix.
- `ks_grid_check_encode` accepts the selected ordinal or typed owner's
  canonical UTF-8 text. On a short destination status 1 gives the
  required size in value and leaves the field untouched.
- `ks_grid_parsers` dispatches by id. Supply three times the text length
  plus three scratch bytes. For enum values subtract one from the
  successful result. Placement writes two four-word edges and returns
  one. Tracks return the event count plus one. A missing token stream
  requests lexical input with 0xfffffffe. All ones requests more space.
  Zero refuses the row. Classify decoded names with `ks_grid_parser_token`,
  resolve calculation references in the original canonical mode and
  commit the row only after these requests succeed. For stored placements
  call `ks_grid_line_valid` on both edges and `ks_grid_placement_css` on
  their decoded names. The CSS token carrier and comparison registration
  still belong to the producer.

## Environment and role sessions

Use the `insets` module with the same rectangle arena that backs the
current `KsEnv`. Call `ks_env_hooks` at link time and pass the returned
state to `ks_env_hook_term`, `ks_env_hook_decode`, `ks_env_hook_css` and
`ks_env_hook_resolve`. A missing segment preserves the caller's sample.
Resolution writes the wide side value before applying any pixel offset.
`ks_env_region_substitution` takes the region word pool and replaces
inset tags 5 and 6 with points or an invalid dimension. Segment and
other tags pass through. `ks_env_region_css` rewrites browser text
with a scratch stack.

`ks_env_root_font_readers` takes four mask words and 256 projected
`KsRowValue` entries. For dimension tag 28 use the dimension kind in
payload. For tags 28 and 33 use the two dependency bits in bits.
Resolve arena handles before this call. Supply root, reference, device,
sample and quantity as f32 words to `ks_relative_unit_px`. The caller
supplies viewport or FontMath measurements. `ks_metrics_override`
returns the length of a Mac role name only when the current paint rows
override that role. Keep the measured value on zero.

Use `role_sheet` with the captured paint rows and string pool.
`ks_roles_theme_css` renders the whole rule set in schema order. Size
it first with an empty destination. `ks_roles_unbound` takes the
thread's live count, binding state and a file ID interned by content.
Hold the diagnostic lock while passing the used length and editing
the file and line keys. Bit 0 requests a write and commits one key,
bit 1 requests a debug assertion and bit 2 asks for more space and a
retry. `ks_roles_unbound_message` renders the file, line and column
for either action. The caller owns locking and stderr.

## Recursive checks for rows and wire

Select `validation` once for both entry points. `ks_rows_nested_finite`
uses the declaration ordinal and scalar bits from `KsRowValue`. The
payload holds the child tag for line height and dimension, using the
dimension wire numbering. Pass a dash slice in lanes, backdrop pairs
or six computed SVG matrix components in data, and the timeline
owner's five words for animation ranges and view insets. A transform
origin packs x then y from low to high. Unused slices may be empty.

For tracks, pass the grid event stream in words. Resolve each tag 7
comparison to a high-word offset in pool. Store the word count at the
offset followed by the original admitted preorder tree. Missing trees,
viewport and container units and environment reads fail. Negative
finite lengths are handled separately by structural validation.

For motion rows, put one K result per item into words. Use
`ks_wire_transition_check` with one transition parse row including
the exact stop pairs. Use `ks_wire_animation_check` with the animation
parse header, five-number frames, six-number values and the curve
pool starting at the main easing. Offsets count numbers. Borrowed
ranges must fit the supplied slices. Each low word is the motion
validator status. All low bits set indicates a malformed projection.
Bit 32 records finiteness, including the case of a finite negative
duration that fails validation. `ks_wire_motion_validation` consumes
these same results, checks the list limit before the first failure
and returns zero on success. The wire reader still owns decoding.

## Live and retained wide colors

Import `wide_values` with `paint` for the paint row constructors and
clip fallbacks. `ks_wide_lookup` returns an immutable value handle or
0xffffffff. Live lookup checks both the low 12 slot bits and the
generation. Captured lookup uses the full ID in the supplied
`KsValues` range of parallel key and handle arrays. A captured miss
must stay a miss even if there is a live value with that ID.

Use `ks_wide_capture` once per authored color in order. Zero skips a
duplicate or an unrelated color, one appends, two signals a stale
reference and three asks for a valid range with more room. The caller
retains the immutable value, text and channel stores while a snapshot
exists. A capture keeps no live slot occupied.

`ks_wide_available` returns zero for acceptance, one for refusal,
two for a light query and three for a dark query. Supply the host's
availability bits in query order, one byte each. When unbounded,
no host call occurs. In `KsWideValue`, light and dark are offsets
into five-word channel records as written by the colors group. Use
0xffffffff for an absent dark half. `ks_wide_sample` selects the
appearance and `ks_wide_snapshot_clip` forms a fixed or light-dark
fallback. Tag 7 signals a truncated channel record. Install each valid
clip as a tag 4 paint row. `ks_wide_settle` edits only wide operands in
a caller-selected paint or URL fallback slice, returning the number
changed. Retained gradients need the captured values for interpolation.

## Gradient ramp resolution

Select `gradient_ramp` with `wide_values`. `ks_gradient_linked` takes
the target and registry bits. It returns 6 on unlinked web, 5 on
invalid layer input and otherwise the layer count up to four. For
nonempty layers also select `grammar_ops`. Import `ks_gradient_header`,
`ks_gradient_read_stop` and `ks_gradient_finish` with the gradient
owner's token buffers. This
link check leaves the owner's full grammar and diagnostics intact.

Call `ks_gradient_stop` with the fixed-up percentage as f32 bits, the
active paint session and the immutable wide values. Use the handle
from `ks_wide_lookup` for a wide color, with 0xffffffff for a miss.
The stop retains unrounded data for the requested appearance.
A missing wide ID is transparent in the legacy path. An interpolated
ramp skips it. Pass zero for implicit interpolation or the encoded
method from the gradient prelude in slot 8. `ks_gradient_how` resolves
the implicit mode after inspecting the selected halves.

`ks_gradient_interpolated_with` returns a sample count. All bits set
requests the legacy ramp. One less rejects an invalid space or channel
mask. Each sample has five words, the normalized f32 position then
linear sRGB and alpha as four f64 bit patterns. `ks_gradient_resolved_with`
returns the final count and places the position in the low word of
each u64 with RGBA in the high word. Size first with empty slices.
Supply five scratch words and one destination word per sample on
the second pass. The legacy path needs only the destination.

## Scale substitution and theme reads

Select `variables`. `ks_scale_substitute` replaces complete scale words
in UTF-8 using column indices 0 through 4 for iOS, Mac, neutral, Material
and terminal. The returned length counts bytes even past the end of the
output slice. Pass an empty destination to measure. All ones means invalid
input. Terminal zeros are written as `0ch`, including radius values.

Use `ks_theme_table` and `ks_theme_put` on a caller-owned array of six
u32s per entry. Each row holds name start and size, value start and size,
kind, and flags. Role uses bit 0 and a varying value uses bit 1. Keep the
backing UTF-8 pool live across the read session. The admission mask uses
bits `2*kind` for constant and `2*kind+1` for varying entries.

`ks_theme_measurement` trims the supplied span and returns a step with
its kind, entry index (all ones for no entry), byte range and next
recursion depth. `ks_theme_follow` follows direct aliases through depth
eight with the same admission mask. Use the step's range in the same
pool and dispatch by action.

| Action | Operation |
| --- | --- |
| 0 | No admitted value |
| 1 | Borrow the original value bytes |
| 2 | Read the base length through `ks_scale_substitute` |
| 3 | Measure the alias at the next depth |
| 4 | Substitute base lengths in the entry expression |
| 5 | Substitute base lengths in the shadow value |
| 6 | Resolve the complete math expression |
| 7 | Reject a malformed projection or insufficient span space |

Also select `grammar_ops` to import `ks_theme_scan`, `ks_theme_insert`
and `ks_theme_admits`. The scanner uses modes 0 for base, 1 for math
and 2 for shadow. Insertion trims and parenthesizes a substitution.
Admission checks the kind and schema row. `ks_scale_evaluate` evaluates a
base expression. The caller supplies the surrounding math resolver.

Start with `ks_theme_reads()`. Save that value before assigning
`ks_theme_recorded(saved)`. Measurements record names automatically.
`ks_theme_note` records other explicit reads. `ks_theme_take_named`
consumes the filter bits. The scope's exact list compares bytes and
preserves first occurrence even when two names share one bit. Close
with `ks_theme_record_end(saved:,edit state: reads)` to restore the saved
bits and length. The result packs first index low and count high, or
all ones on invalid nesting. Copy out the returned u64 spans before the
next write. Each packs start low and size high in the shared pool.

## Reserved patch bits

Select `wire_mask`. Fill a four-word u64 buffer once with
`ks_patch_reserved`, which reads mode 5 of the vendored schema mask.
After decoding four words, call `ks_wire_patch_reserved_bits` with
the decoded words and that reserved mask. Code 0 admits the words,
13 means ReservedMaskBits and 12 means a wrong slice length.

Alternatively call `ks_wire_patch_mask` on the unread input with the
same reserved mask and the wire decoder's seven-word scratch buffer.
Slot 0 gives bytes consumed, slot 1 gives the width on short input,
and slots 3 through 6 hold complete little-endian words. Code 1
reports the first short word. Code 13 consumes all 32 bytes.

## Timeline grammar

Select `animation`. The session owns a `KsGrammar` from
`ks_grammar_new()`. `ks_timeline_link` sets bit 0 once under that
session's exclusive edit and returns true on the first call.
`ks_timeline_is_linked` reads the bit. Publish the updated session
before sharing it with readers. Other session flags are preserved.

Call `ks_timeline_grammar` with the session, kind, CSS, five u64 words
and a byte destination. Kinds 0 through 5 are drag, animation timeline,
scope, name, range and view inset in the timelines group's order.
A result of −1 rejects an unlinked session, unknown kind, invalid UTF-8,
bad grammar or insufficient value storage. A nonnegative result gives
the written CSS length. A result of −2 minus the length requests more
destination space. The parsed words use the group's existing layout.

## Byte-key interning

Select `byte_keys` for the calculation table's encoded keys. The
caller serializes access to the same six-u64 index rows used by calc
and one parallel `KsByteOwner` per row. Start both arrays at zero.
The index header occupies slot zero. Keep the key pool immutable
for registered spans. Each owner records its key start, byte size,
payload handle, serial and strong reference count. `ks_intern_hash`
uses base 007 FNV-1a. `ks_intern_equal` checks length and every byte.
Hashes stay internal to this table.

Call `ks_intern_bytes` with the proposed span and payload handle.
A zero result means failure. A nonzero high word requests that many
rows including the header. Grow both arrays preserving their prefixes,
clear the new suffix and retry. The low word on success is the slot.
Read its entry for the retained serial and payload. A hit increments
the existing owner count and leaves the proposal unused. Pass
`wide: false` for a 32-bit handle space and true for a 64-bit space.

`ks_intern_weak_upgrade` takes a serial and returns the acquired slot
or zero. Release each acquired reference with `ks_intern_release`.
Zero rejects an invalid release, one leaves other owners and two
expires the weak handle immediately. In the last case save the
payload handle and call `ks_intern_finalize` with that serial and slot.
This removes both index links and clears the owner. Zero rejects a
stale finalizer, one indicates remaining registrations and two an
empty table. Release the payload after successful retirement.
Preserve the header serial across empty periods. Delayed cleanup
cannot remove a newer entry for the same bytes.

## Border color publication

Select `borders`. `ks_border_prepare` takes side indices 0 through 3
in top, right, bottom and left order. Pass tag 7 for an absent color.
Use the same fallback rows as paint and live slots as wide_values.
The slot value indexes a `KsWideValue` whose light and optional dark
offsets select unrounded five-word appearances. Retain those inputs
while the selector reads them.

Status 0 returns the final packed color. Status 3 rejects invalid
input. Status 2 requests the reported byte capacity and a retry.
Status 1 returns complete linear-sRGB CSS for the wide table. Pass the
written bytes to `ks_border_reparse` with eleven words and a byte
buffer. Use the canonical text for the table lookup. On a valid parse,
`ks_border_table` accepts the existing seven-word table state with
hit, holder and free-slot flags in bits 0, 1 and 2. Command 1 uses the
existing id. Command 2 requests a sweep and retry. Commands 3 and 4
select a free or fresh slot. Commands 5 and 6 refuse the insertion
with and without a diagnostic respectively.

Call `ks_border_color_publication` with the resulting id or 0xffffffff
for a refused parse or insertion. Refusal preserves the original
wide generation. A profiled side always keeps the host reference.

## Control sizes

Select `box_controls`. `ks_control_metric_lookup` resolves the four
requests from the properties_text size pair and preserves other u32
words. `ks_control_default_size` takes a control kind in the group's
order, stored metric column, neutral-role flag and f32 em size.
The stored column runs from web 0 through terminal 5. A zero or
unknown stored column uses neutral 3 when the role flag is set.
An invalid control kind returns all ones. Read the width bits low
and height bits high. Both axes receive em as the root size.

## Filter and clip-path grammars

Select `effect_link` and import `KsClipPath`, `KsEffectParse` and
`KsGrammar` with the functions. `ks_effects_grammar_link` on the web
sets bit 1 once in the same session as the timeline grammar. It leaves
a native session unchanged. `ks_effects_picker` selects filter for
kind 0 and clip-path for 1. Route 0 means unlinked web, route 1
native and route 2 linked web. Status 0 admits the result, 1 refuses
unlinked input, 2 rejects bad input and 3 requests larger buffers.

Filter results give the count of six-u32 rows. Clip results carry
the shapes group's `KsClipPath`. Supply 130 shape words, seven u32
words per path segment and nine scratch words per authored command.
A URL borrows its source span until the caller copies it.

## Inherited text and paragraph rows

Select `font_rows`. `ks_mono_request` fills a four-word mask for twelve
text fields, plus eleven paragraph fields when requested. The index
in `ks_mono_row_id` follows TextStyle::ROWS then PARAGRAPH_ROWS.
Initialize the output rows using `ks_mono_from_style_rows` on the
own snapshot with a zero-length mask. Then use the same call once
per ancestor snapshot with the four supplied mask words. The entire
selection must be present. Failure leaves the prior row values intact.
Keep the owners of all selected handles live.

After inheritance call `ks_mono_resolve_rows` with eight metric words
for paragraphs or an empty slice for text alone. Read raw scalar
values and font payloads from the selected rows. Use the returned
height and physical alignment in place of their authored values.
Height tag 0 means natural metrics, tag 2 is an explicit resolved
f32 including zero. Markup and boldText are zero. Status 1 rejects
insufficient storage, a bad line-height tag or invalid direction or
alignment. Successful paragraph metrics feed `ks_monospace_measure`.

## Build requests

Select `build_files`. Begin with `ks_build_file_start()` and pass
completion 0 to `ks_build_file_requests`. It advances the existing
build protocol and supplies the path or diagnostic in the byte
buffer at the returned request's first and count. Report success
with 0, failure with 1 and cancellation with 2. A result of −2
minus the required length leaves the request unchanged for a retry
with the same completion. A result of −1 rejects an invalid key.
Only the requested I/O goes to the host. See README.md for opcodes.

## Optional CSS grammars

Select `entry_parsers`. Start with the session's `KsGrammar` and
register one family at a time using `ks_css_link`. It returns true
only on a new registration. Family 5 needs registration on every
target. The other five are always available on native builds.
Each web family occupies its own bit numbered as below.

| Family | Entry | Output |
| --- | --- | --- |
| 2 | `ks_shadow_parsers` | Box or glyph list in ten-word rows, status 22 before linking |
| 3 | `ks_space_parsers` | Five words, axis components first and angle in slot 3 for rotate |
| 4 | `ks_corner_linked` | Four expanded u64 values with the corner owner's status |
| 5 | `ks_backdrop_parse` | Zero to two opcode and argument pairs, or a diagnostic above two |
| 6 | `ks_symbols_linked` | Palette reader using fourteen scratch words |
| 7 | `ks_stroke_parse` | Stroke reader using fourteen scratch words |

Families 4 through 7 return all ones when unavailable. The two
paint readers start with event 0. For result 1, resolve the span in
words 11 and 12 and pass event 1 for success or 2 for failure.
`ks_css_paint_response` recognizes the same direct colors as shadows.
Use the full session registry for named replacements and retained
wide identities. Result 2 publishes the stroke with width bits in
word 7. Event 3 advances. Result 0 terminates the list and values
above 2 are diagnostic codes.

## SVG measurements

Select `geometry`. For attribute strings call `ks_svg_text_property`.
For a dimension call `ks_svg_resolve_property` with modes 0 through 4
for x, y, diagonal, default coordinate and optional length. The upper
word is 1 for a value, 0 for absence or 4 for bad storage. The lower
word contains binary32 bits. Pass the five calculation context words
and environment fields from the same snapshot. Supply the admitted
comparison tree, projection space of at least its length and one stack
word per node, at least one word in all. SVG percentages use the
selected local basis. Viewport units keep the outer window dimensions.

Pass seven words per segment to `ks_svg_dash_scale` and the authored
pathLength as binary64. Missing, nonpositive and nonfinite lengths
select unity. `ks_svg_dash_path` writes these segments into caller
storage. It returns the segment count, 0xfffffffe on short buffers
and 0xffffffff for an incomplete path. Reject those errors before
scaling. Existing parsed paths can be measured directly.

## Named range callbacks

Select `arc_ranges`. Pass five words from timeline parser mode 4,
or use `ks_range_read` inside a linked parser. `ks_range_resolver`
accepts the whole interval, one five-word measurement per named
call and an availability bit per call. Each measurement holds start,
size, port, first inset and last inset as binary64 bits. A repeated
name still consumes two calls. The low and high nibbles of the result
identify the names in order. All ones means an error. The two output
words hold the final start and end.

For a custom source, call `ks_range_request` for edges 0 and 1 and
answer every nonzero name. Give `ks_range_replies` the whole pair,
then one pair per edge and a presence bit per edge. In both paths,
`ks_range_opposite_zero` accepts the four binary64 results for min
and max of (+0, -0) and (-0, +0), in that order. Empty input selects
IEEE minimumNumber and maximumNumber. The resulting mask is reusable
across the session. Reject all ones.

## Typeface stack lookup

Select `family`. Append stacks in lookup order with
`ks_typeface_stack_add`. The caller owns the key bytes and pairs of
exclusive end and stack ID. Increment the count only after a successful
append. Pass exactly twice the count in row words for lookup. ID zero
is valid. `ks_typeface_key` writes the canonical key and returns the
needed bytes. `ks_typeface_stack_lookup` returns the first match or
0xffffffff. `ks_typeface_entry` combines parsing, lookup and entry
assembly using kind 5 for type and 6 for family. It returns the output
length, -1 for invalid or missing input or -2 for insufficient key
space. Retry a short output with the returned capacity.

## Diagnostic delivery

Select `dispatch`. `ks_diagnostic_arguments` writes the message without
a newline and returns the required byte count. All ones indicates an
invalid input. Retry if short. For kind 0 pass file, line and column.
Kind 1 takes rejected color text, kind 2 takes the slot identifier in
`a`, and kind 3 accepts a borrowed UTF-8 message.

Start with `ks_diagnostic_start`. Pass that request and completion 0 to
`ks_diagnostic_stderr`. Keep the exact rendered bytes until operation 5
ends the transaction. Execute 1 to lock stderr, 2 to write the requested
slice, 3 to write the byte in `key` and 4 to release the lock. Pass back
the request, completion and number of bytes written. Use completion 0
for success, 1 for interruption, 2 for failure and 3 for cancellation.
K controls retries, short writes, newline delivery and lock release.

## Typed row equality

Select `equivalence`. Use `ks_style_props_typed_equality` for one
borrowed pair of RowValues. Its results are 0 different, 1 equal,
2 invalid. Never equate source-local column handles. Inline rows 29,
31 and 32 carry a binary64 value, two binary32 components in low and
high halves, or a shared vocabulary ordinal in `bits`.

For a composite, borrow an even, nonempty slice of field words from
each snapshot. Each pair holds a kind and a value. Use 0 for an
exact word including variant tags, lengths and bytes, 1 for binary32
bits, 2 for binary64 bits, 3 for a nonzero retained comparison ID in
the same identity table. Include the active fields in declaration
order, prefix variant contents by the discriminant and prefix lists
and strings by their lengths. Empty lists still have a length word.
For comparison IDs keep the strong holds until both loans end.
Numeric signed zeros compare equal. NaNs compare unequal. Exact words
preserve all bits.

Use `ks_inherited_typed_delta` for the 63 compact inherited positions.
Lend two row views, two arrays of 63 KsRows spans and their field pools.
The view start indexes the row views. Span index zero always names the
first compact position. Composite spans carry a nonzero reference count.
The result uses the storage group's compact order. All ones is failure.
The 20 child projections in `shared/oracle/equivalence.rs` illustrate
the field encoding. A producer must supply the complete active arm.

## Shared blocks of typed child handles

Select `hold_rows`. Each table has one fixed width from `initial`.
Pass a separate table per block class. Every column contains either
a live child index or 0xffffffff for no child. Child records are
KsRows spans in one stable arena. Their reference counts include
each occupied physical column once, plus every external hold. Keep
one hold per occupied default column for the lifetime of the table.

Use `ks_typed_rows_at` to read, `ks_typed_rows_bind` to share a
source or release an owner with source 0xffffffff, and
`ks_typed_rows_set` to detach if needed and replace one column.
The read returns status in the high word and the handle in the low
word. Edits return 0 on success, 1 for exhausted capacity, 2 for
invalid owner or column and 3 for stale references. Serialize edits
and keep all inputs fixed through each operation. On refusal a
retry sees the original block and child counts.

Use `ks_row_child_acquire` before retaining a borrowed result past an
edit, and `ks_row_child_release` to drop that reference. A zero count
makes a slot unavailable for reads until its payload owner reuses it.
Keep the comparison and color owners pinned until the payload retires.
The block functions never observe direct mutations through a host Arc.

## Child field storage

Select `block_pool`, `hold_rows` and `equivalence` together. For payloads
with comparison fields also include `byte_keys` and use its live ID table.
Initialize the KsRows descriptors to zero and keep the field pool fixed
while any span is occupied. Serialize edits to both tables.

`ks_row_payload_create` validates the field stream, reserves an unused
descriptor and a contiguous span, pins each retained comparison and
copies the fields. Its result is a child slot with one strong hold,
or 0xffffffff for invalid input, a missing identity or short space.
A failed pin rolls back every earlier pin. Use `ks_row_payload_view`
to borrow the span while holding a reference. A zero count rejects
a stale or released handle.

Acquire before sharing and drop the previous hold after replacement.
Call `ks_row_payload_retire` on descriptors with zero references and
nonzero length. It checks all nested holds, releases the comparisons,
unlinks the last one when necessary and clears the descriptor. A
pending descriptor remains reserved, even at zero references. Drop
external color keeps separately. Only reuse a handle after retirement
and after all outstanding reads have ended.

## Retained relative rows

Select `font_math`, `block_pool`, `hold_rows` and `byte_keys` together.
`ks_relative_payload_create` copies the rows selected by the four-word
style mask. Omitted selected rows disappear. Unselected rows stay in the
old order. Both input tables must be strictly sorted by schema bit.

Use the **storage** column in the following table for this operation.
The `relative` module's `ks_relative_equal` uses Rust declaration order
instead. Translate before moving a row across these interfaces.

| Unit | Storage and lengths | Rust declaration order |
|---|---:|---:|
| Rem | 0 | 0 |
| Em | 1 | 2 |
| TextStyle | 2 | 3 |
| Hairline | 3 | 4 |
| Ramp | 4 | 5 |
| TextStyleAtMost | 5 | 6 |
| Viewport | 6 | 1 |
| FontMath | 7 | 7 |

In both inputs a FontMath argument indexes the same `ids` slice
of live comparison identities. Reserve up to 256 merged entries
and two header words plus six words per output row in field scratch.
Both scratch buffers can change on failure. Only a returned child
slot other than 0xffffffff publishes a new table and its holds.
A successful empty table still has a two-word header.

Borrow its span with `ks_row_payload_view` and read the length with
`ks_relative_payload_count`. All ones rejects a malformed span.
`ks_relative_payload_row` reads a zero-based position, with row 256
on failure. A returned FontMath argument now names that position.
Use `ks_relative_payload_identity` with the position for the retained
64-bit identity. Zero means no expression. Keep the table alive until
the destination has acquired its own holds. Follow the [child field
storage](#child-field-storage) release sequence.

## Style field IDs and masks

Select `field_ids` to reach the unchanged schema provider and the
storage group's compact slot table. `ks_style_field_id` checks an
incoming bit. The high word contains the StyleId bit. The low byte
is the StyleCodec ordinal. Bits 8 through 12 indicate admits-auto,
refuses-percent, layout, text and inherited. All ones rejects the bit.

Use four words in ascending bit order. `ks_style_field_mask` modes
0 through 9 produce empty, all, layout, text, inherited, reserved,
rare, cold, ordinary and singleton masks. Only the singleton reads
the supplied bit. Use `ks_style_field_edit`, `ks_style_field_has` and
`ks_style_field_next` for updates, membership and inclusive iteration.
Iteration returns 256 at the end and all ones on error.

`ks_style_field_select` intersects a changed mask with a physical
block in the storage layout. Blocks 0 through 3 are ordinary, cold,
rare and animation. It returns the count or all ones on bad input.
The schema ordinary mask includes cold and rare. A physical ordinary
block excludes both. Outputs retain the schema bit positions.

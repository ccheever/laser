# Shared style interfaces

These files are relative to the style directory. Copy each published
file unchanged beside its consumers. Import each record directly from
its defining file. Keep the layout of a published record fixed. The
older declarations in types.lsrk remain frozen.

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
The request covers 632 lines in bake/layout.rs.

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

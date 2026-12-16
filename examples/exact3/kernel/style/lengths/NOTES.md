# Lengths interface

## Shared interface

The lengths group selects schema metric and ramp declarations
through oracle/provider.py. It reuses the cell policy, viewport
reader, ordered property handle map and number writer. The wire
group can consume ks_len_read and ks_len_encode unchanged.
The style row writer calls the same public prepare and of
interfaces in the disposable integration workspace.

## Relative values

The low word of ks_len_parse packs the unit in the low byte and
its argument above. The high word preserves binary32 bits.
All ones means no parse. Unit ordinals 0 through 7 mean rem,
em, text style, hairline, length ramp, capped text style,
viewport and font expression. The last is a separate request
to the comparison parser. Mode 0 parses ordinary units. Use
1 for text styles, 2 for named lengths and 3 before font math.

ks_len_policy uses the same bit index as StyleMask. Bits 0, 1
and 2 mean relative allowed, pixel-only and nonnegative. Stroke
width takes pixels only with a nonnegative constraint. It
differs from the signed dash offset. ks_len_accept returns 0
for no conversion, 1 for a retained pair and 2 through 6 for
the five WrongKind diagnostics. ks_len_route returns a request
for relative lookup alone, with a cell fallback, with a pixel
fallback, for a unitless zero, or first for a font expression.
Set attempted after an unsuccessful font lookup.

Supply a sampled viewport basis or evaluated expression to
ks_len_basis. The other tags read only scalar arguments and
schema ROM. ks_len_px caps a text style before returning it.
For other units it multiplies the basis by the authored number.
A relative row's payload can own an interned expression. The
K property map operates on unique opaque slots. The bridge
publishes moved slots in map order and drops a displaced slot.

## Wire progress

Pass four u64 mask words and at most the next ten bytes to
ks_len_read. Set header only for the two-byte count. For the
first row pass u32::MAX as prev. Later calls pass the preceding
accepted bit. Output words are consumed bytes, row or count,
tag, index, number bits and size of an incomplete read. Status
0 rejects the prefix, 1 returns a count, 2 commits a scalar,
3 requests a comparison decoder at the current offset, 4
reports truncation and 5 refuses a short ABI buffer. Advance
by consumed bytes even for status 0 or 4. On truncation the
caller reports all bytes left at that point. ks_len_encode
accepts u32::MAX for the count prefix and writes no partial
field if the buffer is short.

## Text requests

ks_len_scan returns the next requested range relative to the
remaining suffix. Modes 0 and 1 request a base or a math word.
Pass a bit set of already reported scale names for named_in,
or zero to visit repetitions. Mode 2 returns only shadow items
requiring substitution and folding. For a callback loop use ks_len_step with six u64 state words.
It returns 2 for a request, 3 to grow the output and resubmit the
same reply, 1 for a published answer and 0 for refusal. The shared
insert helper handles grouping.

ks_len_parts writes five half-open byte spans for style, weight,
size, leading and family. A missing part uses u32::MAX as both
bounds. An authored empty leading has equal ordinary bounds.
ks_len_member takes the suffix after the previous comma. It
returns a family, a generic or the system alias and writes
the next comma offset and name bounds. ks_len_key emits one
member, including any leading comma and required quotes.

The theme action codes 0 through 4 request the authored value,
the underlying base, another alias lookup, a calculation over
base names or shadow substitution. The caller supplies the
current lookup depth. Decisions are valid for that invocation
only. TLS scope guards, recording and callback lifetimes remain
with the host.

## For the lead

The earlier joined ledger check failed at shared.waiting() with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
Refresh the paths and totals in SEAMS.tsv from the partial rows of
the group ledgers. In particular cells.rs now has status complete.
Lengths uses the brief's physical line counts, 3,224 in total.
The focused check reuses the lead's workspace and binding tools.

The updated shared scale lookup preserves Cells(0) for terminal
radii. The local workaround was removed. Use ks_len_fold for CSS
text after substitution, including unitless and mixed refusals.

For relative.rs the shared relative module now selects the copy plan,
pixel form and resolved row transfer. The insets and calculation entries
supply the initial unit conversion and the keyed comparison view.
A prepared font uses a per-call pool. The published pool lacks a
snapshot-owned hold tying the u64 comparison key to the u32
KsRelativeEntry.argument after the call. Please provide that mapping
with retain and release on replacement, plus conversion of the three
live row blocks to KsPropertySnapshot. A projection of one borrowed
row cannot replace the lifetime of those owners. The focused bridge
continues to use the calc interner for live Comparison handles.

For scale.rs the variables entry handles authored substitution.
The evaluation and shadow paths now call the shared dimension
parser inside ks_len_evaluate. Both scale::fold and the standalone
scale evaluator reject bare 4px. The previous note about them
disagreeing there was wrong. The scale cell source is passed as
separate borrows. To retire those borrows for arbitrary ScaleCell
arguments, add an indexed view for caller-authored ScaleSource data
to the schema interface, including both strings of Stretch.

For theme.rs, KsThemeEntry, KsThemeTable and the shared scope,
measurement and recording calls now participate in live lookups.
The predicate is an arbitrary Fn and may count calls. Supplying
all fourteen answers up front changes behavior. We use the selected
single declaration after the callback. A resumable measurement
that requests the next predicate and consumes its answer would
let the provider own recursion too. ks_color_parse_light_dark
returns a packed color. The public resolved<T> instead invokes a
caller-supplied FnOnce on the original text and returns any T.
Its parser and unwind lifetime cannot be replaced by a color parser.

For metrics.rs the role name is resolved in K and the exact tagged
ColorValue returned by roles::overridden is passed as a KsPaintRow
to ks_metrics_override. Expose a thread-owned Roles snapshot handle
for that read, with a coherent reported-generation lifetime. The
control provider accepts only four sentinel requests with equal em
and rem. It cannot answer arbitrary metric indices, return borrowed
MetricValue text or implement the process atomic. The general
schema queries still use sc_value, sc_length_in and sc_number_in.

For typeface.rs the shared stack table supports canonical keys and
we test its lookup and entry paths. The actual entry API takes an
arbitrary Fn(&str) -> Option<u16>. It can distinguish two spellings
with the same key. Retain the single raw-span request for that case.
ks_typeface_key implements the whole public key_of operation. The
binding converts component spans and returned StyleValue words.

For relative/wire.rs the decoder registers each validated font
tree with its original key before acknowledging the pending row.
KsReader and KsWriter own prefix counts. The caller still supplies
the typed Reader and Writer, the shared font codec and the live
style snapshot. Wire needs the mapping for only one prefix at a
time. The cross-call lifetime belongs to relative.rs and the
comparison interner as requested above.

At 6af607bf61 the command `./check.sh joined build` still reports
`AssertionError: storage` at oracle/groups.py:25. Please reconcile
storage/coverage.csv with GROUPS.tsv. Its twelve assigned paths
are still present in the aggregate coverage.csv. The storage group
ledger has only its header.
The group check now runs the unchanged shared/vendor.py module builder
on the production paths selected from GROUPS.tsv and the published
manifests. It verifies every explicit import and checks both the API
and the flat library with Laser. This checks linkage independently
of the lead's aggregate ownership audit.

The schema, family and callback parsers expose single-slice raw text.
Please publish a segmented text view and a result with an independent
presence bit for ranges ending at u32::MAX, including the final family
or leading in KsTypeParts. This is a separate R12 limit for the five
text-facing modules. Wire uses bounded prefix windows.

Update 7 lets the focused adapter store KsRelativeEntry rows directly
and retain just the strong Comparison loans selected by ks_len_transfer.
The aggregate writer in oracle/writers.py still installs the tuple
version of Relative::copy unconditionally. Please use the retained.inc
implementation for the Relative struct and its methods in that join,
and install only the adapter suffix from k_relative_same onward.
Remove the old lookup and update conversions in map.inc when that
change lands. The tuple paths remain available only for the existing
aggregate writer. The K table uses declaration ordinals per EXPORTS.md.
The storage group's wire-tag validator has a different order.

# Wire calling convention

## For the lead

The original codec source is an input to the schema digest.
Keep it byte-identical in the integration workspace. The
module declaration selects k_codec.rs with the original
tests attached. The storage generator still targets the
ordinary Reader and Writer API. The shared types file is
unchanged. The motion provider selects intact declarations
from the vendored animation, transition, property and easing
files.

At 2eb275736a storage/coverage.csv contains only the header. The lead
generator exits at oracle/groups.py:25 with AssertionError: storage.
Populate that ledger or point the storage ledger check at the root
ledger. Wire uses the same group manifests and production assembly
with the lead's shared/vendor.py module export in scratch. The new
join uses the environment overlay with writers.join_cell_tree.

ks_wire_parse_color validates a spelling and returns a KsThemeColor.
It does not intern the spelling or return a live registry lease.
For full K ownership please expose acquisition by validated spelling
and the corresponding release against the platform, profile and wide
snapshots. KsPlatformColor.text and the other resource IDs also need
a shared lookup to lend their backing bytes by ID. The codec bridge
still calls the component owners for those live operations.
KsReader.pos and KsWriter.pos are u32. Keep the absolute u64 when
advancing between windows. An escaped Rust slice and a const fn
cannot be forwarded through the generated non-const FFI binding.

## Cursor and output

The absolute byte cursor can exceed 4 GiB. ks_wire_take takes
u64 positions and request counts and returns the next offset
or all ones on shortfall. A Rust byte slice cannot end at the
sentinel. ks_wire_pad takes the absolute position and returns
the number of bytes to the next eight-byte boundary.

For ks_wire_decode pass the unconsumed prefix of a single
field. Supply seven u64 output words. Word zero counts bytes
to commit even on a refusal. Word one gives a missing width
or a refused string length. Word two is a tag. The remaining
four words hold fields in wire order. A string supplies its
payload offset and byte count. A moving color supplies three
unsigned 16-bit lanes and alpha. The optional absent color
tag is 256. The caller passes the actual style bit, auto
policy and live segment link state for dimensions.

| Operation | Payload |
|---|---|
| 0 through 3 | One, two, four or eight bytes |
| 4 through 6 | Line height, dimension or auto integer |
| 7 and 8 | Two binary32 values or four mask words |
| 9 | UTF-8 after a four-byte length |
| 10 and 11 | Color or optional color |

A zero result succeeds. Errors 1 through 10 mean truncation,
string too long, invalid UTF-8, invalid line height, auto not
admitted, unknown dimension, nonfinite, invalid comparison,
bad auto integer and bad color. Result 11 requests the
comparison reader at the returned offset. Result 12 indicates
a bad ABI call. Strings are limited to 2^24 bytes by the wire
format. Even an optional textual color takes at most six
header bytes beyond that. A successful text prefix still
needs a parser for its particular platform or color syntax.

ks_wire_encode receives the same operation, tag and four
projected words. For operation 9 use the first word for the
string length. It emits the prefix. Append the original text
afterwards. Append any comparison tree or tagged textual
color after its header in the same way. Zero bytes means the
output was short or the ABI was invalid.

## Motion

ks_wire_sequence takes mode 0 for transitions, 1 for animations
and 2 for a single timing function. Errors 13 through 18 mean
bad animation, too many transitions, unknown transition
property, unknown easing, unknown step position and too many
linear stops. The second word carries any byte in the error.
An accepted sequence has passed structural checks only. Word d[6] holds the required lane count. Use ks_wire_read_motion
for decoding. Status 19 resets the consumed byte count to zero and
returns the required lane count in d[2]. Retry with at least this
many lanes. Discard unpublished rows on any error. Status 20 or
21 carries the exact motion provider error in d[1]. The complete
structural input stays consumed on semantic failure.

Lane zero is the count. Each entry has eleven lanes for key or
name offset, name length, duration, delay, iterations, direction,
fill, paused, frame count, value lane count and curve lane count.
The name borrows the original input. Five lanes per frame and six
per value use the motion provider layout. Each curve starts with
eight lanes plus two lanes per linear stop. Offsets into each
column are local to the entry. Standalone timing payloads carry
binary32 words as exact integer-valued doubles to preserve NaNs.
ks_wire_write_motion measures the complete byte count, or returns
zero for an invalid layout. Publish the result only when it fits.

## Row text

ks_wire_json uses the dimension tags for dimensions. Tags 29
through 31 are normal, numeric and length line heights. Tags
32 through 38 represent a binary64 number, vector, fixed
color, color pair, borrowed text, transition and grid. Supply
names for viewport and segment units and the region prefix.
Provide an already rendered CSS string for comparison trees
and other borrowed text. The returned count includes quotes
and escapes. Retry with the full reported size on short output.

The typed entry ks_row_json_row_json accepts the RowValue ordinal,
subtype, kind, three words and a presence flag with borrowed text.
Use the Dimension ordinal for subtype, including 9 for Compare.
Color IDs refer to a retained snapshot. The calc owner holds each
validated tree through ks_calc_hold, which calls ks_comparison_insert
and ks_comparison_find. Its view supplies ks_calc_write and
ks_comparison_css while the owner remains live. A detached expression
retains the original text. The wire group never interns a second tree.

For a transition or animation writer using projected raw binary32
lanes, set bit 8 of the mode. Modes 0 and 1 also accept the provider's
numeric f64 layout from a successful read. For a row string, set bit
8 of the row if earlier bytes were sent and bit 9 if more follow.
Split only at UTF-8 boundaries. Only borrowed spellings take this form.
One motion call requires the bounded list, output and concatenated
name bytes to fit in K slices. The pinned read limits are far smaller
than that. No multi-gigabyte malformed model was constructed.


## Shared interface use

| Source | Imported owner and handoff |
|---|---|
| codec.rs | KsReader and KsWriter bound each field. Line height uses KsLineHeight. The segment branch uses ks_env_hooks and ks_env_hook_decode. ks_wire_patch_reserved_bits runs on the four committed words, including the checked all-zero reserved set at the pin. |
| codec.rs | ks_grid_check_decode selects the text span for tracks and placement. ks_grid_check_encode writes that span atomically. KsGridTracks and KsGridPlacement carry the owner's parse status. ks_wire_grid_accept distinguishes public validation from the style read. |
| codec.rs | ks_dimension_set and ks_dimension_read translate a valid field to the shared discriminant and active kind or edge. The local slot 1 of a Compare projection borrows the canonical tree. ks_comparison_insert and ks_calc_expression_lookup publish the view after the owner's validation. |
| codec.rs | ks_wire_parse_color checks the requested registry. ks_color_set and ks_color_get handle packed projections. ks_color_wire_text receives the resource window, including KsPlatformColor.text. Missing resources are emitted as the fixed transparent fallback. |
| row_json.rs | The K input is a one-row window over KsStoredProperty. ks_style_props_row_projection returns the KsRowValue with payload and bits. A global StyleId still controls maximum-size Auto. ks_color_reference_css renders Moving. Grid tracks and placements use the literal grid placeholder. |
| animation.rs | The staged list borrows current-entry frames, values and curves. KsReader advances after a complete entry. ks_wire_motion_validation selects the first semantic error. KsWriter.needed measures every append. Its committed length is published only on success. |

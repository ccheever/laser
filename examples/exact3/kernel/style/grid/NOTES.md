## For the lead

No new shared declarations in this group. The integration requests
below concern the shared ledger, wide buffers and the session. Include
grid/oracle/provider.py after shapes for the remaining power helpers.

Bind the bit returned by ks_style_grid_link to the style session.
ks_grid_route and ks_grid_next return one-based operations for IDs 36
through 41. Zero ends iteration and 0xffffffff signals an unlinked
codec. ks_grid_enum validates the ordinal for operations one and six.
Storage and wire must supply value reads, slot publication, byte
transport and error propagation. The group exercises the native
always-linked path. Web admission needs the session's persisted link
word and the web snapshot through clone and release.

## Placement

Pass raw UTF-8 to ks_grid_placement
with eight words and a scratch byte slice of three times input
length plus three. Each four-word edge holds a GridLine tag,
a magnitude with the sign in bit 31, and name offset and length.
Only publish a pair when the result is true. ks_grid_css takes
two typed edges and their decoded names. It returns the required
length, as do ks_grid_identifier and ks_grid_scalar. ks_grid_words
uses the same scratch size for flow, alignment or none in modes
zero through two. A successful enum result is the wire tag plus
one. Zero reports a refusal.

## Track protocol

Use ks_grid_words in mode two for none, then ks_grid_tracks_parse
for a list. The K scanner consumes raw UTF-8. Supply parallel token,
span and event arrays of u64 words and a scratch byte buffer. Start
with 24 words and 96 bytes or grow to fit. Zero refuses the list.
On 0xffffffff discard scratch and retry with more space. The success
count bounds the event prefix. Name and calculation events refer to
spans by index. Each span holds a byte offset below a length in bits
32 through 63. The token array becomes an index. Its first low word
counts components. Each repeat opener has its inner track count in
the high word and each name has its boundary index there.

In a successful prefix the low words are px, percent, fr, auto,
min-content, max-content, calculation, fit px, fit percent,
minmax, repeat, end repeat and line name in order from one.
Minmax is followed by two breadths. The high words hold number
bits, source token index for names and calculations, or repeat
count. Counts 65,536 and 65,537 mean auto-fill and auto-fit.
ks_grid_tracks_parse checks ks_grid_allowed before returning.
Resolve each math span with ks_grid_calculation. Authored mode
uses calc mode 1. Wire mode uses 7 and limits the simplified tree.
Only publish after acquiring all comparisons and checking metadata.
On refusal discard staged values including any earlier holds.

For a typed input use the same events with dense references to decoded
names and canonical math. Flags for a math reference carry length or
percentage in bit zero and a rem dependency in bit one. Send flags and
events to ks_grid_tracks_from_tracks. Bits zero through two report
finite, valid and reads_rem. The high word counts storage. The CSS
writer consumes the same events, spans and bytes. Retry short output
using its returned byte count.

## Integration

The parent build stops at oracle/shared.py:70 with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
The environment ledger marks cells.rs complete, but SEAMS.tsv still
lists it as waiting on StyleValue. Recompute the waiting sets, sizes
and sort order from partial rows and shared/consumers.tsv, including
the 1221 and 219 line counts from the lane brief. The group uses the
same workspace, toolchain, generator setup and calc overlay independently.
Use ./check.sh joined build to reproduce the parent build.

The new scanner accepts one source window and produces token, span,
data and event scratch. For inputs or retained text beyond u32::MAX,
please provide a shared continuation API for calc input and segmented
UTF-8, including a final-window indication and u64 offsets. The existing
KsGridTracks fields work as local handles. A Rust client borrowing
nested Vec and Comparison values still needs a stable projection.

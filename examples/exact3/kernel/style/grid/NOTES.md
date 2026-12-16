## For the lead

Grid now imports shared types, props, storage and linked APIs. Include
grid/oracle/provider.py after shapes for the remaining power helpers.

* For grid.rs (1,221 lines), ks_grid_property uses ks_props_set and
  ks_style_props_row_projection to project one selected column. Please
  publish a session-owned snapshot with typed retain, clone, replace
  and release for the grid handles in ordinary, cold and rare storage.
  KsRows records a range and a reference count. It cannot keep the
  associated bytes or nested component, name and comparison arrays
  alive. A native caller borrowing components needs a stable projected
  array for the full borrow. ks_grid_store fills the shared typed
  records but native GridTracks still retains the public projection.
* Bind ks_style_grid_link to a web session through clone and release.
  ks_grid_route and ks_grid_advance return one-based operations for IDs
  36 through 41. Zero ends iteration and 0xffffffff on advance signals
  an unlinked codec. Native sessions are always linked.
* ks_grid_read_field and ks_grid_write_field handle one selected field.
  ks_grid_check_encode refuses strings over 16 MiB. Rust Writer accepts
  them and only Reader imposes this limit. Please support a split
  prefix and body write in the shared API. The grid extension returns
  status 8, consumed 4 and value equal to the text length. Keep the
  cursor and destination in the shared session across windows.
* The shared StyleValue store supplies raw fields. Generic validation
  defers grid values or rejects valid flow keyword lists. Keep the
  grid grammar dispatch and support CSS conversion of all f64 inputs
  on the four composite IDs. The two enum setters require text.
* For both files (1,440 lines), supply a segmented UTF-8 and payload
  API with u64 offsets, final-window indication and calc continuations.
  A name, comment, escape, number or expression can cross a boundary.
  Grid and calc currently accept a single u32 slice per loan. There is
  no Rust fallback for a larger window.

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

At 2eb275736a shared/vendor.py stops in oracle/groups.py on
`AssertionError: storage`. The storage group coverage file has only
its header. Restore the assigned rows so the lead join can proceed.
The focused checker calls the lead production assembler for the paths
in GROUPS.tsv order and selects the grid and calc declarations and
their dependencies without validating the other groups' ledgers.
Use ./check.sh joined build to reproduce the parent build.

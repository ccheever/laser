## For the lead

Use SOURCES.txt after the shapes, colors, roles and SVG providers.
The focused replay also uses environment/cells. The effects provider
selects sc_rotation and its dependencies from unchanged schema and
base copies. Keep the shared types as published.

The shared runner stopped in oracle/shared.py waiting() with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
Please reconcile SEAMS.tsv with the owner ledgers. The effects ledger
uses the brief's wc -l counts. The focused runner uses the same
production join and builds an overlay of only these seven files.
KS_JOINED_CHECK=1 runs the mutation path in the lead's disposable copy.

## Links and backdrop

ks_fx_link takes a slot from 0 to 5 in backdrop, effects, space,
shadow, stroke and symbols order. Synchronize its state word for the
life of the module. Publishing twice has the same effect as once.
Backdrop needs a link on native too. The route is 0 for unlinked, 1
for direct and 2 for published access. The caller still supplies the
generic picker and grammar table for effects::parse.

ks_fx_backdrop takes four output words. Counts 0 through 2 are
success. Read that many tag and f32 pairs in order. Blur is 2,
saturation is 10, matching SVG. Larger results index BACK in
oracle/errors.inc. Pass pairs, including longer structured lists,
to ks_fx_backdrop_css and ks_fx_finite.

## Staged lists

ks_fx_layers takes kind 1 for box, 2 for glyph, 3 for stroke and 4 for
palette. Keep the same UTF-8 bytes, 18 scratch words, 10 words per row
and equal-size tag and u64 payload slices until completion. Eight rows
and eight colors suffice. Set start only on the first call.

Tag 0xffffffff carries a request or a refusal. Payload 1 requests
scheme-aware color parsing and 2 requests legacy parsing on the byte
range from state[11] up to state[12]. Supply KsPackedColor tag 7
on failure. Other payloads are terminal. Codes through 20 index
PAINT where the Rust API returns an error. On short storage (21)
discard the unpublished prefix and restart. Code 22 reports invalid
state or reply. K deduplicates colors, stages the first three palette
entries and still requests further colors in the same order as Rust.

Success returns row tag 19, 21, 27 or 29 for box, glyph, palette or
width with the count in bits. ks_fx_layer projects a row using 8 for
absent color and 7 for bad index. The first five words are inset, x,
y, blur and spread. A stroke uses x for its width. Release the scratch
after the last read.

For rendering, pass kind 0 to ks_fx_paint_css for an empty list.
Otherwise pass the five words, CSS or wire color text and whether
a previous entry was written. K writes the separators. Writers return
the byte count required. Repeat with that much space on short output.

## Transform and typed rows

Give ks_fx_space five words. Modes 1 through 6 are velocity, rotation,
axis, translate, perspective and stretch. Successful results supply
x and y, three axis components and degrees, three components, two
lengths and two percentages and z, or a scalar. All numbers are f32
bits. Use ks_fx_axis_css for canonical axis text. Pass the index in
IDS and the StyleValue tag in oracle/reference.inc to ks_fx_value.
Its high word is 0 for a declined row, 1 for a scalar in the low word,
2 for WrongKind with ROW indexed by style and 3 to request a stroke.

## Border

Use STYLES order in oracle/reference.inc and sides clockwise from top.
ks_fx_width takes cell and scale flags separately. ks_fx_shade takes
packed RGBA with alpha in the low byte. ks_fx_wide shades three linear
sRGB f64 components in place.

ks_fx_border takes style, side, authored color (7 if absent), current
color, event 0 and an empty reply. Response 7 requests the source
fallback as event 1. Response 8 requests a wide lookup. Send event 3
if missing. Otherwise send the halves as five u64 words each
(component bits, alpha bits and space) to ks_fx_inset_css. Ask the
wide registry to intern that CSS. Event 2 supplies the new color or
absence at capacity. Tag 9 is a malformed input. All other replies
are finished packed colors.

The December 16 merge publishes the named callbacks. The current
group pass uses shared/vendor.py through the production join. The
older shared inventory error above predates this merge. The concrete
effects picker accepts only filter and clip-path. The public Rust
parse<T> also accepts a caller-defined grammar with an arbitrary
result. Please supply an ABI for a runtime-selected picker and its
opaque result if this public API must move in full.

At 2eb275736a the lead's groups.py asserts in groups() for storage.
storage/coverage.csv has only a header. All twelve paths still have
rows in the aggregate ledger. The local join verifies storage against
that ledger until the separate one includes its assigned paths.

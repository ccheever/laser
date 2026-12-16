## For the lead

Use SOURCES.txt after the shapes, colors, roles and SVG providers.
The focused replay also uses environment/cells. The effects provider
selects sc_rotation and its dependencies from unchanged schema and
base copies. Keep the shared types as published.

The lead's groups.py asserts in groups() for storage at 2eb275736a.
storage/coverage.csv has only a header. All twelve paths still have
rows in the aggregate ledger. The local join verifies storage against
that ledger until the separate one includes its assigned paths.
KS_JOINED_CHECK=1 runs the mutation path in the lead's disposable copy.

The concrete picker accepts only filter and clip-path. The public
Rust parse<T> accepts a caller-defined grammar with an arbitrary
return type. Please supply an ABI for a runtime-selected function
and its opaque result if this public API must move in full. Until
then K owns the grammar flags and both concrete selectors. Rust
retains the fn table and calls the generic picker. The filter uses
the SVG owner's projection of the six-word rows. The ClipPath
projection depends on the shapes owner's private representation.

The border source never reads an appearance report or dereferences
a profile. The shared prepare call uses ks_color_fallback and passes
profile IDs through. Calling ks_color_resolve with live reports here
would change the fallback pair. The color registry owns the separate
profile record and the original generation of each wide slot.

## Links and backdrop

ks_fx_link takes a slot from 0 to 5 in backdrop, effects, space,
shadow, stroke and symbols order. Synchronize its state word for the
life of the module. The corresponding KsGrammar bit indices are
5, 1, 3, 2, 7 and 6. Publishing twice has the same effect as once.
Backdrop needs a link on native too. The route is 0 for unlinked, 1
for direct and 2 for published access. The caller still supplies the
generic picker and grammar table for effects::parse.

ks_fx_filter supplies the shared backdrop link. It returns all ones
when unlinked. ks_fx_backdrop takes four output words. Counts 0 through 2 are
success. Read that many tag and f32 pairs in order. Blur is 2,
saturation is 10, matching SVG. Larger results index BACK in
oracle/errors.inc. Pass pairs, including longer structured lists,
to ks_fx_backdrop_css and ks_fx_finite.

## Staged lists

ks_fx_shadow uses the shared parser when no substitution or resource
lookup is needed. A pending code of 23 requests the staged reader.
ks_fx_session takes the shared flags and web bit. Its native ungated
entry ks_fx_layers takes kind 1 for box, 2 for glyph, 3 for stroke and 4 for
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
bits. Use ks_fx_axis_css for canonical axis text. Pass a schema ID, a
borrowed KsStyleValue and the matching text to ks_fx_scalar. It
returns the original row ID and expected text index in KsError.
The low-level ks_fx_value uses the compressed index in IDS.
Its high word is 0 for a declined row, 1 for a scalar in the low word,
2 for WrongKind with ROW indexed by style and 3 to request a stroke.

## Border

Use STYLES order in oracle/reference.inc and sides clockwise from top.
ks_fx_width takes cell and scale flags separately. ks_fx_shade takes
packed RGBA with alpha in the low byte. ks_fx_wide shades three linear
sRGB f64 components in place.

ks_fx_widths projects schema slots 43 through 46 and 88 through 91.
The scale handle borrows one f32 word. ks_fx_prepare reads the paint
rows and the two wide halves. It returns the CSS size and a retained
reference on a short write. Repeat the write, intern the resulting
text and pass the new ID or all ones to ks_fx_publish_border.

The explicit event interface ks_fx_border takes style, side, authored color (7 if absent), current
color, event 0 and an empty reply. Response 7 requests the source
fallback as event 1. Response 8 requests a wide lookup. Send event 3
if missing. Otherwise send the halves as five u64 words each
(component bits, alpha bits and space) to ks_fx_inset_css. Ask the
wide registry to intern that CSS. Event 2 supplies the new color or
absence at capacity. Tag 9 is a malformed input. All other replies
are finished packed colors.

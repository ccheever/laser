## For the lead

Join after SVG and environment. The provider takes whole
declarations for sc_rotation and base_read_decimal from the
unchanged schema and base copies. The schema reader already
provides their common prefixes. Keep types.lsrk frozen.

## Effects and backdrop

ks_fx_route returns 0 when web parsing is unlinked, 1 for the
native grammar and 2 for the published web grammar. The actual
function table and OnceLock stay on the caller side.

ks_fx_backdrop takes four output words. Counts 0 through 2 are
success. Read that many tag and f32 pairs in order. Blur is 2,
saturation is 10, matching SVG. Larger results index BACK in
oracle/errors.inc. Pass pairs, including any longer structured
lists, to ks_fx_backdrop_css and ks_fx_finite.

## Color requests

ks_fx_paint takes kind 1 for BoxShadows, 2 for TextShadow, 3
for stroke and 4 for SymbolPalette. Hold the same source bytes
and fourteen state words until the parse ends. Start at event
0. On result 1 read the byte range [v[11], v[12]) and try the
scheme-aware then legacy color reader. Resume with event 1 for
success or 2 for failure. For palettes retain each color. For
the other grammars hold the color until result 2, then copy the
row from words 6 through 10 and resume with event 3. The row
holds the inset flag, x, y, blur and spread. A stroke uses x
for width. Zero ends a successful list. Larger codes index
PAINT. Discard staged rows on error.

For rendering, pass kind 0 to ks_fx_paint_css for an empty
list. Otherwise pass the five row words, the color in CSS or
wire form and whether a previous entry was written. K writes
the separators too. Writers return the byte count required.
Repeat with that much space on short output.

## Transform and typed rows

Give ks_fx_space five words. Modes 1 through 6 are velocity,
rotation, axis, translate, perspective and stretch. Success
returns either x and y, three axis components and degrees,
three components, two lengths and two percentages and z, or a
scalar. All numbers are binary32 bits. Use ks_fx_axis_css for
canonical axis text. Pass the index in IDS and the StyleValue
tag in oracle/reference.inc to ks_fx_value. Its high word is
0 for a declined row, 1 for a scalar in the low word, 2 for
WrongKind with ROW indexed by style and 3 to request a stroke.
Only a successful stroke supplies its width.

## Border

Use the STYLES order in oracle/reference.inc and a side index
from top clockwise for ks_fx_width. Pass flags for cells and
scale separately. ks_fx_shade takes packed RGBA with alpha
in the low byte. ks_fx_wide shades three linear sRGB f64
components in place. Retain alpha and publish through the
existing color owner, preserving the input on capacity refusal.

## For the lead

The root check stopped in oracle/shared.py waiting() with
`KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
Recompute SEAMS.tsv from the updated ledgers, including the seven
effects rows whose actual wc -l sizes are one smaller apiece. The
group check will join production through oracle/check.py and run its
own overlay. No new shared records required.

## Staged lists

Use ks_fx_layers when the color registry is available. Provide 18
scratch words, 10 words per row and parallel tag and u64 payload
slices with one slot per distinct color. Pass start once. Tag
0xffffffff requests the scheme-aware color reader with payload 1
or the legacy reader with 2. Supply KsPackedColor tag 7 on failure.
A larger payload is a terminal refusal. On short storage (21) discard
the unpublished prefix and restart. Keep rows and colors live until
the final read. Success returns row tag 19, 21, 27 or 29 for box,
glyph, palette or width with the count in bits. ks_fx_layer projects
a row, using 8 for absent color and 7 for bad index.

## Border color events

ks_fx_border takes style in STYLES order, clockwise side from zero,
authored color (7 if absent), current color, event 0 and an empty
reply. Response 7 requests the source fallback as event 1. Response
8 requests a wide lookup. Send event 3 if missing. Otherwise send
the halves as five u64 words each (component bits, alpha bits and
space) to ks_fx_inset_css. Ask the wide registry to intern that CSS.
Event 2 supplies the new color or absence at capacity. Tag 9 is
a malformed input. All other replies are finished packed colors.

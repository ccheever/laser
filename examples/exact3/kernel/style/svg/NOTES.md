## For the lead

The SVG group shares the provider selected by shapes. Its
oracle/inputs.py adds the unchanged transform and view box units.
No shared types changed. The ABI uses little-endian packed words
for optional values and caller-owned output slices. Retain source
text until all requested colors and fragments have been read.

### Length and origin

ks_svg_length returns zero on error, otherwise a tag of 1 for
user units or 2 for a percent above the binary32 value. The
number must be finite before absolute unit scaling. Use the same
words for ks_svg_resolve. Tag 3 takes a percent and an additional
pixel offset. Other dimension tags resolve to zero for transform
origins. ks_svg_attribute takes concatenated keyword bytes with
one exclusive end offset per word and the schema's list flag.
Use ks_svg_diagonal for the normalized diagonal. ks_svg_origin
requires two words and returns success only after validating
the optional third coordinate. ks_svg_origin_css and other text
writers return the byte count required. Repeat with that capacity
if necessary.

ks_svg_dash takes 64 words for every valid list. Zero is none.
All ones signals refusal. One less signals a short buffer.
ks_svg_pattern takes raw binary32 words and returns the required
number of words. No partial pattern is published.

### Paint and filters

ks_svg_order packs three ordinals into the low three bytes.
All ones reports failure. ks_svg_order_css returns zero for an
out-of-range ordinal. ks_svg_paint takes a zeroed array of four
words. The first pair of offsets bounds the local fragment and
the second pair bounds the color request. Ends are exclusive.
The tags are 1 for none, 2 for currentcolor and 3 for a color
request. Add 4 for a URL with a fallback. A URL with no fallback
returns 4. Markers can only return 1 or 4. Zero reports refusal.
For ks_svg_paint_css supply the resolved CSS or wire color text.

ks_svg_filter takes six words per function and returns the
function count or the two dash sentinels. A short result can
be retried with twice the capacity. The first word is the filter
ordinal plus one. The next three are binary32 arguments. The
final two bound the fragment or requested drop-shadow color.
An empty range means no color. Reject the declaration if any
requested color fails. Only commit the list after all requests
succeed.

### Geometry and paths

ks_svg_shape writes seven words per segment. The first selects
move, line, cubic or close in order from one. The next four are
cubic controls and the last two are the endpoint. Each coordinate
uses binary32 bits. Pass the presence of the first and second
radii in the low two flags. Allow 70 words for any result. Zero
means no shape and all ones means short storage. ks_svg_view_box
needs four words for the minimum coordinates and dimensions.

ks_svg_read returns a segment count in the low word and command
count in the high word. Set whole for CSS consumption. Clear it
to retain an SVG prefix and the end segment for each command.
ks_svg_motion returns the command count for complete paths only.
Both take the same row storage as shapes and another slice with
nine words per authored command. Each stores a verb, seven
absolute arguments and the cumulative segment count.
ks_svg_points writes coordinate pairs and returns a point count.
All ones on any of the three asks for larger storage. Discard
tentative output before retrying.

## Lengths and viewport coordinates

The schema's sc_length_spec maps a raw PropId to a list flag and
marker keyword family. The adapter exposes those selected static
strings. Constants for user units, zero and the diagnostic are
projected at build time from the corresponding K definitions.
A typed Length converts through ks_svg_to_dimension. ks_svg_prop
retains the difference between absent and empty input.

ks_svg_view chooses width, height, normalized diagonal or the
supplied basis. Pass stage 0 and a KsDimension projection. A zero
status preserves absence. A status of 1 publishes the raw f32
bits. On 2, call Dimension::resolve with the current environment
and submit its projection at stage 1. On 3, ask the remaining
dimension for its value at the specified basis and submit its bits
at stage 2. A 4 means invalid protocol. The input owner keeps the
dimension and environment through the last request. Simple lengths
and percentages use the same K basis arithmetic as the CSS rows.

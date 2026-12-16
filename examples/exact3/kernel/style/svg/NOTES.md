## For the lead

The five SVG consumers now use the published contracts in
[published.lsrk](published.lsrk). Please include these declarations
in the selection made by shared/vendor.py when building the SVG
client. The named callbacks leave the following frozen records
unreachable, although the consumer needs them.

- KsPropValue, KsPropList, KsVec2 and KsComparison
- KsColorValue, KsPaint, KsPaintFallback, KsPaintOrder, KsMarkerRef and KsDashArray
- KsAttributeLength, KsViewport, KsTransformOrigin, KsFilterFn and KsFilterList

The local build selects those exact declarations from shared/types.lsrk
into the generated sibling module once. The combined library already
includes the frozen definitions. No extra production records are needed.

The shared geometry resolver accepts numeric comparison trees only.
For an Entry::Text it needs the calc owner's substitution and authored
row conversion before it can read a dimension. The SVG overlay uses
calc/oracle/overlay.py for that service. The segment validation in
ks_svg_resolve_property also excludes constructed u8 coordinates of
16 and above. The overlay uses ks_env_measure before that resolver
for all segment values. Please retain this full range in a direct
shared SVG resolver.

The parent check now stops at oracle/groups.py with
`AssertionError: storage`. The storage ledger has a header only.
Restore the 12 assigned rows from the crate coverage ledger. The SVG
check stages those exact rows in scratch and checks every assigned
path before using the production join. It leaves the checkout intact.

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

ks_svg_viewport takes KsViewport and the raw KsDimension. Modes 0
through 4 select x, y, diagonal, fractional default and optional
resolution. Status 1 publishes f32 bits. Zero preserves absence and
4 reports invalid storage. A KsComparison keeps both halves of the
identity through lookup. Detached authored text goes to the calc
owner first. Keep its temporary tree alive during the read. The
shared property resolver supplies the basis for numeric evaluation.

## Node and value calls

ks_svg_shape_input returns a field selector below an operation code.
Query slots zero through five until a zero reply. Operations 0, 1
and 2 read a coordinate through the matching viewport axis. Operations
3 and 4 request optional radii. Operation 5 borrows path or point bytes
by PropId. Operations 6 and 7 ask for a length prop against width or
height. For numeric reads, IDs 1 through 9 are cx, cy, r, rx, ry,
x, y, width and height in that order. Keep the replies in request
order. Submit six words, with zero padding, to ks_svg_shape_geometry.
It uses caller-owned scratch for commands or point pairs and publishes
a count of seven-word segments. Discard both slices and retry on
0xffffffff. Read the resulting KsSpan with ks_svg_vertex. It writes one
KsVec2 per valid index and preserves the receiver on a refusal.
Use ks_svg_path_scale with the exact prefix and the PathLength
position from ks_pt_position. The shared measurement reads only
the Float case of KsPropValue.

ks_svg_shape_radius asks for substitution with reply 2 and a viewport
read with reply 3, encoded in the upper word. Continue with stage 1
after substitution and stage 2 after resolution. Results 0 and 1 are
absence and a used radius. A resolved comparison uses its identity
and the shared comparison pool. ks_svg_shape_comparison borrows
the five calculation context words and the caller's evaluation stack.
It returns presence above the used binary32 value.

ks_svg_color consumes the authored service's KsColorValue. Tag 7 is
a miss and requests plain color parsing in K. The result uses the
shared packed color convention. Keep the registry live through use
of a published ID. ks_paint_fallback returns a non-server paint tag
or zero for absent. ks_paint_resolve selects no receiver, current color
or the stored color with 0, 1 or 2. Call the appearance owner only
for a selected color. ks_marker_ref_url retains a presence word even
for a zero-length constructed ID.

ks_filter_list_css and ks_filter_list_wire take the same six-word
rows used for grammar. For printing, the last two words bound a URL
or an already requested color spelling in the supplied text pool.
Zero means invalid rows. The returned size includes the complete
result even on short storage. Discard short writes before retry.
Do not escape a fragment before calling the CSS writer.

ks_transform_origin_point returns x in the low word and y in the
high word. Set translate for point and clear it for resolve. Each
coordinate starts with the packed origin tag and number, plus a
separate Calc offset. ks_svg_origin_snapshot reads both KsDimension fields through the
shared nested row predicate, including environmental offsets.

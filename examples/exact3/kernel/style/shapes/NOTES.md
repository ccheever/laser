# Shapes

## For the lead

No new shared type. The joined build takes svg_parse_d, SvgPoint
and the seven-word segment storage from the unchanged SVG provider.
Use the same provider for the SVG group. The provider hook selects
whole declarations from the five required math files, the color
helpers and the SVG files. All inputs are unchanged vendor copies.

At 2eb275736a the storage group is open with a header-only
storage/coverage.csv. Please restore its 12 assigned rows. The
vendor.py import and oracle/groups.py check stop at
`AssertionError: storage`. In scratch the shapes check omits
only that empty ledger via the open-group rule in groups.py.
The sources and selectors stay unchanged. When
refreshing SEAMS.tsv, remove the completed shapes paths from the
exact_svg_parse::Path, BasicShape, effects::Effects, effects::grammar_link,
effects::picker, CornerShape, corner::KEYWORDS, corner::LINKED, ClipPath
and ClipPath::commands lists. Recompute sums from the group ledgers,
mark empty lists adopted and sort by decreasing waiting lines.
The shape ledger counts physical lines with wc -l at the pin.

The three source rows now consume all nine requested seams. No
additional record fields are needed. The disposable Rust overlay
forwards the effects link event to ks_clip_register and preserves
the existing filter handler. When combining overlays, deliver that
event once to the session shared between corners and effects.

## Interface

* Pass the same KsGrammar to ks_corner_register and ks_clip_register
  and retain each returned state. Registration uses ks_css_link
  group 4 and ks_effects_grammar_link. ks_corner_dispatch calls
  ks_corner_linked. ks_clip_dispatch calls ks_effects_picker kind 1.
  Web dispatch requires the corresponding registration. Native
  dispatch accepts the initial grammar.
* ks_corner_view returns KsCornerShape indices into the four words.
  ks_corner_at returns KsCorner with tag 2 on an invalid read.
  ks_corner_keyword supplies KsCornerKeyword indices for the packed
  keyword export.

* ks_corner_shape_check takes raw CSS and four u64 outputs in TL,
  TR, BR, BL order. A low word is an exponent in binary32. Bit 32
  denotes the continuous curve. Result 0 succeeds, 1 means missing
  close, 2 wrong arity, 3 unknown keyword and 4 bad exponent. Result
  5 indicates a short table. ks_corner_shape_kind returns 1 for
  round, 2 for continuous, 3 for another uniform value, 0 otherwise.
* ks_outline takes the rectangle, four radius pairs and TRBL widths
  as sixteen binary32 words and a flag to inset the outline. Supply
  389 seven-word records, enough for four corners with 97 points
  each and the closing command. The returned size is in records.
* ks_css_shape_parse needs 130 u64 words. Only the returned prefix
  is live. A zero count rejects the string. Word 0 gives none,
  circle, ellipse, inset or polygon in that order. Word 1 records
  explicit position or evenodd. The rest carry binary32 values in
  the low word and 0 for pixels, 1 for percent, 2 for closest or
  3 for farthest in the high word. Circle and ellipse store radii
  and position. Inset stores four edges and a radius. Polygon stores
  up to 64 pairs. Pass outside=true to force position output.
* ks_clip_path_grammar returns KsClipPath. Tags 0 through 3 select
  none, URL, path or shape. Tag 4 refuses and 5 requests larger
  segment and command buffers. For URL, url and commands are byte
  start and length in the input. For path, commands counts segment
  rows. For shape, shape is the used prefix in the basic shape table.
  Rule 0 is nonzero, 1 evenodd. Segment tags 1 through 4 denote
  move, line, cubic and close. The last two words are endpoints and
  the preceding four words are the cubic control pairs.
* The three CSS writers return the byte count, -1 for invalid
  storage or -2 minus the required capacity on a short destination.

## Retained values

The clip grammar above lends a URL. For a durable result use
ks_clip_path_parse. The linked argument reflects the effects selection.
On tag 6 grow the ID buffer to commands bytes and retry. A successful
URL starts at byte zero in this buffer. On tag 5 grow both scratch
tables with ks_clip_capacity and retry from the original input. The
first call may supply zero words. At 0xffffffff words
ks_clip_capacity returns zero, which signals exhausted storage.
Discard scratch rows on refusal or retry. A path retains only seven
words per emitted segment.
ks_clip_command returns the shared KsClipCommand. Letter is the ASCII
byte. First and count select the operand words within this seven-word row.
Use ks_clip_command_at with a command index for an absolute operand
span within ks_clip_word_span. Invalid commands yield a zero letter
and empty span. Other words are internal to the provider.

ks_shape_outside_parse retains geometry alone. Only circle and ellipse
discard the explicit-position bit. ks_shape_outside_shape returns a
KsBasicShape with indices in the packed row, including the two header
words. Polygon count is in pairs. Tag 5 rejects malformed geometry.
ks_shape_length_at returns KsShapeLength with tag 2 on invalid input.
ks_shape_radius_at validates the radius index and returns KsShapeRadius
with tag 3 on failure. A length radius refers to the same words.
ks_shape_equal and ks_clip_equal compare live prefixes only. Signed
zeros compare equal in the same unit.

ks_corner_keywords writes the name, one zero byte and the origin to
32 bytes of scratch, returning a packed corner. Use indices 0 through
6. The string pair is the source for a KsCornerKeyword in the session's
text table. ks_corner_apple_on_the_web puts the exponent below the
scale in a single u64. Pass arm=true to ks_corner_apple_radius_limit
on AArch64 to preserve the target's signed zero rule.

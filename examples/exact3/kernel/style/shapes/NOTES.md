# Shapes

## For the lead

No new shared type. The joined build takes svg_parse_d, SvgPoint
and the seven-word segment storage from the unchanged SVG provider.
Use the same provider for the SVG group. The provider hook selects
whole declarations from the five required math files, the color
helpers and the SVG files. All inputs are unchanged vendor copies.

## Interface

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

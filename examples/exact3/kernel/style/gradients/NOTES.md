## For the lead

Use shapes/oracle/provider.py with gradients/oracle/inputs.py. The
selector includes the schema line function, color interpolation
grammar and shared single-precision math. No new shared declarations.

* ks_grad_split writes (offset | byte length << 32) for a scalar
  separator. Allocate one more slot than input bytes. ks_grad_layers
  uses a four-word destination. Five reports too many layers.
  Check ks_grad_mask after parsing the layers to preserve earlier
  diagnostics. ks_grad_refused returns a diagnostic number or zero.
* ks_grad_header needs thirteen words and one scratch u64 per input
  byte plus one. The first eight encode direction or shape. Index
  zero is angle, corner, conic or radial in that order. Index one
  holds angle bits or corner signs. Two and three are the center.
  Four carries percent bits for center and radii, then the circle
  bit. Five is the extent or four for explicit radii in six and
  seven. Eight carries the vendor interpolation code and nine the
  repeat flag. Ten and eleven delimit the argument list and twelve
  says whether there is an argument, including an empty one.
* ks_grad_stop requests the color text in a byte buffer as large
  as the argument. Word zero is its byte size, one the number of
  stops and two and three the positions. Pass the returned status
  and color result (0 missing, 1 accepted, 2 profiled) through
  ks_grad_result. ks_grad_finish checks the entire position list
  and fixes it in place. ks_grad_diagnostic emits the error and
  returns the required UTF-8 byte count.
* Pack unsigned binary32 position bits in each low word. High
  words hold the authored unit (percent, px, auto), resolved RGBA
  or a source color index. ks_grad_premultiply returns the required
  word count. ks_grad_geometry writes a tag (line, conic, radial)
  and four component words. ks_grad_place also uses word five as
  status. Retry from the original input if the count exceeds the
  output slice. Status one asks for the normalized ramp to be
  resolved. Pass all statuses to ks_grad_publish with the
  source colors in KsColorValue order and output capacity at
  least max(2,count). High result 1 selects original interpolation,
  2 requests gradient.rs resolution before a second call with ready,
  3 clears interpolation and 4 requests the reference bounds panic.
  Low bits give the returned count. See ../EXPORTS.md for colors.

The stock shared/vendor.py invocation at 2eb275736a stops in
oracle/groups.py:25 with AssertionError for storage. Reconcile
GROUPS.tsv with storage/coverage.csv and regenerate the aggregate.
The parent table still has the old gradient line counts and partial
rows. Use the group ledger with 1179, 145 and 674 lines. The focused
builder reads all the same production manifests and calls the parent's
production(), declared() and shared/vendor.py module() directly.

Gradient_ramp supplies the shared color mixer. The gradients provider
selects only the missing formatter and dependencies. Keep a single
ColorInterpolation and mixer in the flat join. The shared type index
already supplies KsGradient, KsBackgroundImage and KsStop. The linked
selector prunes those three from api.lsrk. External users needing them
should import shared/types.lsrk until gradient_ramp.exports lists them.

The published wide lookup accepts a captured view or slots. The public
Rust Lookup can be an arbitrary closure, including a different return
for each invocation of one ID. It cannot be replaced by a single map.
The host invokes that closure in order. K receives one borrowed
KsValues view per occurrence, retains the selected stop and chooses
the method only after the first pass. For a fully K-owned callback
across the Rust ABI we need an imported callable for the host lookup
that returns the pinned KsWideValue and its two five-word halves.
The role_sheet callback writes a complete sheet. Gradient.rs refers to
theme_css in a comment and never asks for a sheet. The import test
checks this callback alongside the role CSS and wire writers.

## Rendering ABI

* The link owner stores the result of ks_gradient_link once. Pass
  the artifact type and that bit to ks_background_image_parse.
  ks_background_image_gradient returns a one-bit presence flag in the
  high word and a zero-based index or the absent sentinel below it.
* Ask ks_grad_color_request for the next provider, starting at zero.
  The actions are parse_written, parse_light_dark and plain parse, in
  that order. Zero ends the sequence. After ks_grad_result succeeds,
  ks_grad_append publishes into private staging columns. Pass a single
  KsColorValue row and use the returned count for the next request.
  Discard on 0xffffffff or any subsequent gradient error.
* ks_gradient_color_text takes a packed value and the mode-specific
  provider bytes for a role or registry ID. ks_gradient_text takes
  eleven u32 words per layer (eight shape words, method, repeat and
  count), position words, color lengths and concatenated color bytes.
  The method here and for sampling is one plus the Rust MixSpace
  ordinal, with HueMethod in byte one. Absent is zero. Both writers
  return required byte lengths. Discard output on short capacity or
  the invalid-input sentinel u64::MAX.
* Pass twelve u64 words per stop to ks_gradient_interpolation and
  ks_gradient_samples. The first is position bits and color tag.
  For wide colors use the colors group's eleven words with flag bit
  three set for presence. A missing lookup leaves all eleven zero.
  For other colors use the resolved RGBA in the second word. During
  method selection only wide colors need lookup and an explicit
  method needs none. Repeat lookups during sampling in source order.
  The capacity query for sampling returns an upper bound in words.
  A completed result holds five words per sample, the packed pixel
  and position followed by four binary64 linear channels including
  alpha (zero for a legacy ramp). Consume only the returned prefix.

## Layer reader

ks_gradient_step is the binding entry for a whole layer. Supply the
same source bytes on each call. The private frame uses eighteen u32
words, four u64 request words, two u64 scratch arrays each one longer
than the input, a token buffer as long as the input and three output
columns each of 66 entries. Word 16 starts at zero. Supply a single
KsColorValue with tag 7 for no result. Execute request 1, 2 or 3 as
above using the first request word as byte length and resume with the
answer. Action 4 commits words 0 through 9 and the first v[15] stops.
Values above 256 carry diagnostic number action minus 256. Zero rejects
invalid scratch. A rejected frame has no public outputs. Start a fresh
frame after success or failure. Two spare slots record that the limit
was crossed while remaining arguments still receive their diagnostics.

The focused gradient suite replaces every method in both gradient
source files. Refresh the waiting ledger to retire both rows. The
group invokes the parent join via SOURCES.txt, including reader.lsrk.
The shared portable provider needs the interpolation formatter, mix
and linear conversions listed in oracle/inputs.py.

## Placement callback

A mode-one publication requests resolution. Keep the source descriptor
and callback alive, capture the same stop order and lend the normalized
prefix of points to ks_grad_place_positions. Pass the edited KsRampStop
slice to ks_grad_pixels. A second publication with the resulting pixels
uses the shared color table for the solid average. ks_grad_placed_layer
returns the final KsGradient descriptor, with an absent interpolation on
the solid path. A malformed publication returns 0xffffffff in repeating.

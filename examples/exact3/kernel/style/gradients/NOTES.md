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

The shared check currently stops in oracle/shared.py waiting() with
KeyError ('StyleValue', 'kernel/style/src/style/cells.rs'). Refresh
SEAMS.tsv from current ledgers, including the gradient pin line counts
1179, 145 and 674. The focused run uses the parent provider and overlay
helpers independently of the waiting ledger.

## For the lead

Use SOURCES.txt in order after the common numeric, text, radix, words,
viewport, environment and shared comparison providers. No shared type
edits are needed. The public tree representation remains the preorder
pairs used by environment, grid and rows. A local block frame and token
span are private parser state. The group check is independent of root
evidence. KS_JOINED_CHECK still runs the lead's focused mutation job.

## Tree contract

Each node occupies two u64 words. The low byte is the wire node tag.
Bits 8 through 31 hold the unit, environment descriptor, direct child
count or clamp presence mask. Segment x and y occupy bits 16 through
31. Descriptor 40 + 4 × region + edge and 60 are transient owner
terms for local regions and keyboard bottom. Never serialize them.
Bit 32 marks a missing environment result in a resolved snapshot.
The second word carries binary64 bits for a value or resolved leaf
and zero otherwise. Callers must never publish scratch after a refusal.

* ks_calc_parse accepts a UTF-8 slice, mode, limits flag, segment
  link bit and raw output words. Modes 0 through 5 mean length,
  grid, font, owner, owner without keyboard and public candidate.
  On success the high word counts raw nodes. Low-word errors 1
  through 18 follow parse.rs refusal declaration order. 19 and 20
  reject grid or font operands. 33 through 37 carry EnvRefusal,
  49 through 53 its comparison reason, and 64 means no candidate.
  Low word 0xffffffff asks for more raw words. Retry from byte zero.
* ks_calc_simplify takes raw pairs, scratch words and destination.
  The result counts pairs. Zero is malformed and 0xffffffff retries.
  Four scratch words per raw node plus four and room for distributed
  negations are required. The adapter starts at twice that node count
  and doubles on refusal. ks_calc_fold remains the flat child reducer.
* ks_calc_dimension returns a Dimension ordinal and two u32 payloads.
  For Calc these are percent and px. Viewport returns magnitude then
  ordinal. Environment forms return plus then the term descriptor.
  Compare requires interning the original simplified pairs.
* ks_calc_dependencies returns percent and rem bits from the shared
  comparison provider. Bits 2 through 4 indicate viewport, container
  and environment. Bits 8 through 11 mark local edges and bits 12
  through 15 mark safe-area edges. ks_calc_localize consumes an
  editable tree and four binary32 inset words. Simplify after an edit.
* ks_calc_value takes one stack word per node. On success the first
  is the result. Context words are flags, basis bits, viewport,
  screen and root font size. Flag one supplies basis and flag two
  supplies screen. Pack each size with binary32 width first.
  ks_calc_snapshot additionally takes a nonzero key and backing
  of tree.len + 2 words. Its pool view expires at the end of the call.
* ks_comparison_css and ks_calc_write take one extra u64 frame beyond
  node count. Zero is invalid. The byte count returned may exceed
  capacity. Retry with that many bytes. ks_calc_write_text prefixes
  tag 9 and little-endian size. The string key alone adds the row.
* ks_calc_read consumes one raw tree and leaves any following bytes.
  The high word is node count, zero for refusal, all ones for retry.
  The low word gives cursor advance even on refusal. Two words per
  input byte up to 2,112 nodes suffice. ks_calc_limits takes one
  u32 per node. ks_calc_checked checks author limits and compares
  the CSS reparse bitwise. It returns 2 for a workspace retry.
* ks_calc_entry reads a comparison prefix. The high word selects a
  raw tree (0), complete text (1), short input (2), excessive length
  (3) or invalid UTF-8 (4). The low word gives committed bytes.
  The detail slice receives needed and available. For text request
  conversion by the receiving row, then check its full canonical
  key with ks_calc_text_accept.
* ks_calc_fallback reports 64 for a substitution, 0 for none or a
  refusal as in parse. ks_calc_substitute takes columns, rows, segment
  count and title-bar presence. High word 1 commits the low word
  byte count. High word 2 asks for more capacity. Zero rejects.
* ks_calc_index owns two bucket chains and a free list. Zero six
  words for metadata plus six per slot before first use. Call op 0
  again after growing. ks_calc_lookup with ID zero requests generic
  comparison at a hash candidate, then takes the rejected slot as
  cursor. Nonzero ID selects identity lookup. Serialized publication
  uses op 3 with a fresh ID from ks_calc_next. Last drop uses op 4
  with slot and ID under the same lock. Stale drops leave replacement
  slots linked. The Rust host transports generic values and Weak.
  Only scratch bytes or word offsets cross calls, never borrowed
  references.

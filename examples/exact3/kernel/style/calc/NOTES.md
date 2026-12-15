## For the lead

The input to ks_calc_value, ks_calc_write and ks_calc_limits is
a preorder sequence of pairs of u64 words. The low byte is the
wire node tag. Bits 8 through 31 of the first word hold the unit,
environment descriptor, direct child count or clamp presence mask.
Segment indices are in bits 16 through 31. Bit 32 marks an absent
environment value for evaluation. The second word carries the
binary64 value or the requested environment result. Keep it zero
on other nodes. There are no new shared types.

* Give ks_calc_value one stack word per node. On success the first
  is the result. Context words are flags, basis bits, viewport,
  screen and root font size. Flag one supplies basis and flag two
  supplies screen. Pack each size with binary32 width first.
* Give ks_calc_limits one u32 per node. Give ks_calc_write an
  extra u64 frame beyond node count. It returns the required byte
  size. Ten bytes per node suffice including clamp presence bytes.
  ks_calc_write_text prefixes tag 9 and little-endian size.
* ks_calc_read consumes exactly one raw tree, leaving any following
  bytes. The high word is node count, zero for a refusal, all ones
  for workspace retry. The low word is cursor advance, including on
  refusal. Two words per input byte up to 2,112 nodes suffice.
  Call ks_calc_limits separately. For the canonical comparison the
  caller still checks the parse of the serialized tree.
* ks_calc_fold accepts direct child pairs for a sum, min, max or
  product sort. Give it an equal number of output words. The high
  half of each returned header indexes the original child. The
  low half and payload give the reduced term. All ones as the
  count means invalid scratch, shape or operation.
* ks_calc_literal returns the required length. The longest finite
  binary64 decimal including the sign fits in 327 bytes before the
  unit. ks_calc_number returns zero for invalid input and otherwise
  writes one value and returns the byte offset of its suffix.
  ks_calc_unit uses the container tags 13 through 18.
* ks_calc_next reserves three high bits on both target widths.
  ks_calc_unlink compares address tokens only. Never dereference
  them. The mutex holder must perform both requested removals
  before unlocking. Arc and Weak storage are still in the adapter.

Grid and relative should use alternate module paths for adapters
to hashed sources as in oracle/overlay.py. Monitor the calc
comparison boundary when integrating the general row codec.

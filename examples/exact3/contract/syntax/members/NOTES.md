## For the lead

The lead's R6 cleanup is present. All nine rows now occur only in
members/coverage.csv. No shared record changes are needed. Callers of
cs_argument must pass the argument number as a u64. The byte and row
indices used to access document storage remain u32. CS_NONE reserves
the last length, so a text result per loan may use at most 2^32−2 bytes.
All four vendor files already match snapshot 007. The label also
matches. The group checks the actual bytes.

## Calls for parser and expansion

Join the seven files in sources.txt after lex. The exported calls use
zero-based ordinals from shared.lsrk. Pass already checked child handles
from one document. Release all scratch after the synchronous call.

* cs_member_put takes type, variant, ordered u64 fields, a mutable
  [rows,cells] cursor, mutable four-word headers and mutable u64 cells.
  It returns the new ID or CS_NONE with the cursor unchanged. Copy a
  successful cursor back to the document. The tree builder checks target
  IDs, text ranges, optional value rows and lists before this call.
* cs_take_marks takes the root count, breadth-first node words, attribute
  words, UTF-8 attribute names, mutable stack, retention mask and output.
  Each node has five words (kind, first child, child end, first attr,
  attr end). Use kind 0 for Element, 1 for Use and 2 for other nodes.
  Combine child lists in their original order. Only elements have
  attribute entries. Each entry has the name's start and end byte
  offsets and a string ID or CS_NONE for a nonliteral. Supply one stack
  word per node, one mask word per attribute and four words per mark.
  Keep mask 1. The result counts marks in view order. A mark has the
  literal ID or CS_NONE for empty fallback, attr index, node index and
  own flag. Resolve both spans by index. On CS_NONE discard both outputs.
* cs_splice_after takes eight range pairs and writes eight cuts in
  CsSplice order. cs_splice takes flattened host IDs, eight cumulative
  ends, cuts, block IDs and block ends. Supply fresh IDs and end buffers.
  On true publish both. Process successive lines from last to first.
  cs_members_declared uses eleven ends for props, injects, provides then
  the eight splice lists. It writes (source ID, callable) pairs.
* cs_param_attr and cs_sequence_option take a UTF-8 name, name storage
  and triples (start, end, value ID). CS_NONE indicates no result.
  cs_param_text takes a numeric flag, binary64 bits, text and destination.
* cs_failure_named and cs_failure_word take a call flag (false for fetch).
  cs_failure_line takes the step ordinal, text, kind or CS_NONE, count
  presence, count and destination. Presence is separate even at u32::MAX.
  cs_step_kind takes the step ordinal and destination.
* cs_method_form takes name, argument count, first-is-identifier flag,
  its name and destination. cs_argument takes a zero-based u64.
  cs_method_fix and cs_refusal take name and destination. Supply at
  least 640 bytes for a fixed refusal to distinguish an absent match
  from a short buffer. The fallback method message needs room for two
  copies of the name. Writers return the byte length or CS_NONE.

## Large fields and arithmetic

Use cs_mem_window(total, offset, stride) for a u64 byte total. Its
result bounds the input length so the widened output still has a
non-sentinel u32 length. It returns CS_NONE on invalid offset or stride.
End text loans at UTF-8 boundaries. cs_failure_fragment appends escaped
text at a supplied byte offset. It emits no prefix or suffix.
cs_argument keeps release wrapping. In checked builds first query
cs_argument_overflows(name, i, true). K callers that stage a splice
still publish only on success. The Rust compatibility probe observes
completed list ends before an out-of-range panic.

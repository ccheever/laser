## For the lead

The calculation module now supplies ks_calc_parse_dimension and
ks_calc_parsed_dimension directly to the author entry. The reduced
preorder pairs cross the ABI only when the carrier is Compare.
The module still takes one Slice[u8]. For parse.rs and owner.rs we
need a window reader with a u64 position, the token's absolute origin,
a continuation for split CSS escapes, numbers and identifiers, and an
end-of-input flag. A missing chunk must be distinguishable from EOF.
Overflow of the ABI length currently refuses before the scan.
ks_calc_parse_dimension selects author mode 5. For owner.rs expose
a parser mode for a typed keyboard binding and for an absent one.
These are modes 3 and 4 and may retain owner-only terms. Until then
ks_calc_bound_owner invokes the same K builder in the selected mode.

At 2eb275736a storage/coverage.csv has only a header. The lead vendor
command fails its assignment check with AssertionError: storage.
For a local generation check I supplied the 12 matching root aggregate
rows in a disposable copy. Please restore the storage ledger and refresh
the aggregate in the lead checkout. The focused run imports the selected
published declarations from shared/linked in the same flat order.

Use SOURCES.txt in order with the parent's shared/types.lsrk,
shared/records.lsrk, shared/comparison.lsrk, shared/props.lsrk,
shared/environment.lsrk and linked dimension and value exports.
Use the normal base, num, environment, word and viewport providers.
The focused check selects those same declarations. The root check
can continue using KS_JOINED_CHECK=1. The public interchange stays
preorder pairs. A KsCalcNode borrows this arena, with first pointing
at the first child and count giving the number of direct children.
Advance across a child's entire subtree before reading its sibling.

For environment, bridge::flattened(n) supplies the unresolved pairs
and bridge::cell_tree(n, env) supplies a sampled copy. The latter
uses ks_calc_environment_lookup and retains bit 32 on status 2. A
defined zero remains distinct from a missing operand. Consumers can
replace the old two-argument flattened call with cell_tree now.
The lookup and substitution callbacks take borrowed data. An owned
Rust Node projection is still needed for Comparison::node(), and
Env::local_inset still delivers the strict diagnostic.

These operations are still needed at the group boundary.

* For mod.rs, expose a dynamic row conversion that takes
  StyleId, KsStyleValue, borrowed UTF-8, admits_auto and the link bits.
  It must return the actual KsRowValue and KsRelative entries or
  KsError. A Compare needs its held expression or exact authored key.
  The published ks_style_validate status 9 requests a codec. Its
  successful dimension link may also retain unresolved math as text.
  Neither result supplies the generated StyleProps setter's row or
  its ordered relative entries. The adapter still calls the external
  row conversion. K requests Auto or Text and checks the response.
  A reprint via ks_style_css would lose authored bytes in a text key.
* For mod.rs the adapter now gives every tree an immutable pool
  filled by ks_calc_hold. The pool key is local to the registration.
  It retains unprojected words and the flags computed at publication.
  Evaluation resolves into fresh scratch and never writes through
  the stored view. The Rust receiver also retains a Node for node().
  A borrowed K view cannot yet supply this stable Rust reference
  through Arc clones. The edge-specific strict diagnostic is still
  delivered through Env::local_inset when K requests an edge.
* For intern.rs and mod.rs, byte keys use ks_intern_hash and
  ks_intern_equal. A KsByteOwner registration has a host reference
  and a lease from ks_intern_weak_upgrade until the host completes
  Weak::upgrade. Under the lock K releases the lease and checks
  identity on finalization. Size is the borrowed key length, and
  key and value identify host slots. An arbitrary Table<K,V> still
  needs callbacks for Hash, Eq, Arc and Weak. A byte span cannot
  describe a user-defined equality or its side effects. Keep the
  actual host weak upgrade, lock and Drop notification. To lift
  the slab ceiling the index also needs paged storage with u64
  offsets for both chains and the owner records.

* parse.rs now runs reduction and canonical grid limits in the
  same K operation. The ordinary and font wire paths likewise
  finish canonical validation and select compact or font refusal
  in K through ks_calc_canonical_reparse. For wire tag 9 the only
  possible equal key is the same untrimmed authored substitution
  and row. K checks that condition directly. It also requests the
  temporary registrations made on rejection, including a comparison
  tree returned by ks_calc_parse_dimension before a row refusal.
  The adapter lends the schema's percentage flag and row ordinal.
  For substitute.rs the explicit Dimension::resolve and wide calls
  have been eliminated. K chooses the scalar, viewport, segment,
  comparison or fallback operation. A request to the text receiver
  has the same dependency as mod.rs.
* The authored input to parse.rs and owner.rs is borrowed before
  style.rs applies the 16 MiB limit on retained fallback text. For
  input longer than one u32 slice, the shared parser interface needs
  a way to ask for a byte window by u64 offset, report the final
  window and retain offsets for a split token or block. KsCalcState
  carries counters and mode. It provides no source window or pending
  token. This affects the initial owner scan as well as a raw parse.
  The adapter grows ordinary workspace up to u32::MAX. No claim is
  made for a larger authored string.

The K parse, simplification, CSS writer, substitution and wire checks
use no copied provider declarations. Keep the immutable comparison
pool, text and row owners alive for their entire borrowing interval.
The focus build normalizes imports only in the scratch join.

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
  Mode 6 is line height and rejects percentages before folding.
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
  count and title-bar presence. Its frame slice has three words per
  level including the root. High word 1 commits the low word byte
  count. High word 2 requests more bytes and 3 requests more frame
  words. Zero rejects. Retry from the original source.
* ks_calc_request stages one three-word StyleValue. A nonzero
  request is Text (1) or Auto (3). ks_calc_response accepts only
  the dimension row tag (28) with an empty relative projection.
* ks_calc_resolve edits a fresh tree projection. Supply four raw
  inset words, cols, rows, regions and title-bar presence, four
  local insets, five groups of four region insets, the title-bar
  rectangle, then segment rectangles. Each rectangle is x, y,
  width and height in binary32 bits. Return 2 marks absent leaves,
  1 means defined, and 0 rejects malformed buffers.
* ks_calc_index owns two bucket chains and a free list. Zero six
  words for metadata plus six per slot before first use. Call op 0
  again after growing. ks_calc_lookup with ID zero requests generic
  comparison at a hash candidate, then takes the rejected slot as
  cursor. Nonzero ID selects identity lookup. Serialized publication
  uses op 3 with a fresh ID from ks_calc_next. Last drop uses op 4
  with slot and ID under the same lock. Op 5 permits reclamation
  only after the last removal. Stale drops leave replacement
  slots linked. The Rust host transports generic values and Weak.
  Only scratch bytes or word offsets cross calls, never borrowed
  references.


## Combined operations

* ks_calc_build uses the parse modes above. Mode 7 is canonical
  grid and 8 is Comparison::from_css. The high word counts reduced
  nodes. Zero means the low word carries a refusal or a retry.
* ks_calc_owner_decision preserves ordinary substitution refusals.
  Otherwise it requests the typed owner grammar only on a candidate.
  Return 64 means substitution, 0 means no and 0xffffffff retries.
* ks_calc_hold writes a local pool and returns the first pair offset
  above the 32-bit dependency mask. The stored tree is immutable.
  ks_calc_execute resolves and evaluates a copy. Context bit 2
  selects AArch64 zero ties. Bit 3 supplies the segment link.
* ks_calc_wire_tree selects ordinary (0), font (1) or line height (2).
  An all-ones count requests more scratch with no external advance.
  Count 0xfffffffe refuses a relative length after decoding a valid
  tree. Zero refuses a comparison. The low word commits the cursor.
* ks_calc_sub_dimension takes a KsDimension, optional borrowed
  comparison, context and environment. Status 1 returns a wide
  answer in stack[0]. Status 0 means undefined. Respond to status
  2 with the substituted row and 3 with the localized dimension.
* ks_calc_publish returns slot in the low word or a required row
  count in the high word. Grow both arrays before retry. Zero is
  exhaustion or invalid state. The metadata at word 3 preserves
  the last ID until retirement. ks_calc_retire releases one ID
  and slot and reports 2 when the allocation can be freed.

## Archive and transport checks

The full command compares the assigned rows with GROUPS.tsv, counts
LF bytes from the Rust tree, checks each listed K path and rejects
duplicate assignments in the other style ledgers. The normal check
writes only to the supplied output directories. Build mode has no
RUST_TREE fallback. The lead's joined mode creates joined.json in
its disposable copy.

The ABI bounds raw text by u32::MAX. The adapter checks this extent
before any raw input call. An overflow produces no candidate for a
predicate, None for an optional parse or TOO_LONG for a fallible
parse. This transport limit can reject input before the Rust retention
rule would apply. The limit still blocks parse.rs and owner.rs.
The receiving style row applies the 16 MiB retention rule after
trimming. Substitution operates on retained strings. Each segment
grid borrows only its addressable prefix of at most cols times rows
rectangles. Both dimensions are u8.

When ks_calc_publish refuses a new ID at the handle limit, the
adapter preserves Rust's counter after the failure. A checked
increment that overflows usize leaves it unchanged. An increment
past the smaller handle limit takes effect before the panic. Each
case poisons the mutex and leaves no new entry. Host generic callbacks
and the 715,827,881 usable slots of one slab remain limits on the
intern port.

## Callback checks

The full and joined checks both run the focused declarations, then
replay the seven faults in oracle/linked/controls.tsv locally. The
positive Wasm run and every negative run must expose the same tests.
A trap, missing test or compilation failure is an error. Each fault
must change a test result. The sweep receipt covers the complete
vendor inventory and the entire focused K join. Only declarations
actually selected from shared files affect that join. A different
binary at the same pin triggers no reuse of the recorded count.

The original Rust wire receivers are compiled again only for the
negative audit. For each of the seven wire bindings that build calls
K, discards the result and supplies the stock Rust receiver's output.
It must mask the post-call fault and thus fail the same sensitivity
condition used by the normal build. The adapter writer guard is
omitted in this negative build so the discarded writer can return
zero bytes. The real adapter still asserts a nonempty encoding.

# Replacing derive(Data) in game/core

Run `python3 assemble.py "$TMPDIR/gdr"` from this directory. Append the
client's K functions to the resulting derive.lsrk. Keep the generated siblings
types.lsrk, calls.lsrk, text.lsrk, records.lsrk, shapes.lsrk and
values.lsrk next to it. The last three
carry the game/data graph used by other game/data readers. No Rust
source or token generator is needed. The complete [Identity client](identity.lsrk)
runs with `laser test` after appending it. It exercises both directions.

## One declaration per type

Use a preorder Slice[GdrField]. The row is defined in [types.lsrk](types.lsrk).
For game/core/src/sim/types.rs, Identity has two u64 fields, logic and
content. This is its whole type table.

```k
var rows: FixedArray[GdrField, 3]=fixed_new()
rows[0]=GdrField(parent: 0, kind: 15, tag: 0, flags: 0, param: 0, id: gdr_id(b"Identity"))
for i in 1..<3:
    rows[i]=GdrField(parent: 0, kind: 4, tag: 0, flags: 0, param: 0, id: 0)
```

* parent is the enclosing row index, zero for the root. Root kind is
  record (15) or enum (16). Each enum child is a variant (17).
  Other kinds in order from 0 are bool, u8, u16, u32, u64, i8, i16, i32,
  i64, f32, f64, string, sequence, array and option. Sequence, array
  and option take one child. Unit records have no fields.
* id is gdr_id of the UTF-8 declared name, including an override.
  gdr_variant computes the cursor id from enum id and tag. gdr_print
  takes declared enum name and variant spelling. Keep the short type
  spelling separately for About.
* flags are bit 1 for explicit tag, 2 for a default, 4 for owned,
  8 for non-inline SavedField (including Shared). An implicit tag
  starts at zero or follows the preceding sibling. param is array length
  or string/sequence capacity, u32::MAX for String or Vec.
* gdr_layout takes rows, retired (row index, tag pairs), copyable,
  edit tags, edit marks and edit wire. Give one u32 per row to each
  scratch array and at most 17 bytes per row to wire. Success gives
  size, inline_value, tags and marks (capacity or variant planning).
  Codes 1–10 mean invalid tree, misplaced retirement, repeated retirement,
  tag overflow, duplicate tag, reused tag, missing owned, short workspace,
  invalid owned and missing Copy. Discard scratch on refusal.
* Start a graph with gdr_graph. Pass the exact wire prefix and marks,
  the same retired pairs and three byte streams to gdr_declare. Names
  and types contain one length-prefixed UTF-8 string per node. Defaults
  contain one length-prefixed canonical value per node, u32::MAX for
  absent. Lengths are u32 little endian. An empty stream omits a category.
  Use the returned shape handle. Budget 12 + 8 × wire length + retired
  length more u64 words, plus the three streams' bytes. Code 8 asks for
  room, code 9 refuses metadata. See [game/data](../data/EXPORTS.md).

## Values

gdr_encode consumes the first used rows of Slice[GdrValue] with op 3 to open (n is field or
item count, option presence or enum tag), 1 for scalar bits, 2 for a
UTF-8 range at offset at of length n in text, 4 to close. Identity
opens with n=2, sends logic then content, then closes. For 257 and 42
the sixteen bytes are `0101000000000000 2a00000000000000`.
gdr_decode produces the same events, borrowing text from src. Use
whole=false inside a reader and true for a complete value. Copy retained
text before releasing src. gdr_skip checks one prefix without retaining
events. gdr_evolve takes old and current graph handles, one scratch
offset per old node, and writes current bytes with the declared defaults.

The caller owns disjoint initialized buffers. On code 0 publish pos bytes
or count events. Codes 1–7 mirror game/data DecodeError with at, why,
ty and tag. Code 8 asks for more room and 9 means an invalid request.
Discard the unpublished prefix on failure and retry from the start.
A shape can describe a custom value's representation. Its type-specific
constructor and checks still belong to its defining game crate.

## Metadata and callbacks

Use gdr_type for type parameters, unions and enum-level retirements.
gdr_head checks the final path segment for growing fields and interior
mutability. gdr_attribute admits the six Data attributes. gdr_about
takes form (0 named, 1 positional, 2 unit), flags, unit_name, hint count
and clause ids (0 inclusive extent, 1 step, 2 group, 3 colour, 4 angle).
It rejects unknown units, duplicate hints, malformed clauses and repeated
keys. The hint bit mask and style index the caller's original hint values.
Keep optional raw f64 payloads, group text, short spelling and default
bytes with the metadata. The wire shape excludes all of them.

For an incremental declaration, allocate one initialized GdrSlot per
field or variant. Call gdr_slot in order with the slot array, ordinal,
retired tags, explicit, defaulted, owned, checked and tag value. Pass the
consumer's overflow-checks setting as checked. Success appends one tag
and flags. A predecessor of u32::MAX overflows even before applying an
explicit override. A checked overflow gives code 4 and leaves the slot
unchanged. With checks off, the implicit next tag wraps to zero.

For a custom implementation pass the flag bytes, planned and writable
GdrCall storage to gdr_calls. Allocate at least one row per byte.
The returned count is u32::MAX on insufficient storage. Iterate the
index and action fields in order. The scalar gdr_action(flags, next,
planned) alternative returns zero at the end. The low word is the declaration ordinal. The high word
selects direct Data (1), Cursor.field (2) or Cursor.or_default (3).
Call gdr_planned for an enum variant. A struct always uses a cursor.
Use gdr_alt on the resolved variant tags. Its absent result is u32::MAX.
Keep the complete checked value private until the final call succeeds.

## Lists, assets and builds

gdr_section returns the section ordinal for saved, engine_saved, derived,
engine, looks, tracks, resources and cues in that order. 8 means unknown,
9 repeated tracks and 10 repeated nonempty section. For batch lookup put each full path spelling in one UTF-8 pool.
Pass a GdrPath row (start, size, section) for every occurrence in
section order. gdr_bind takes these rows, the byte pool and an equally
long editable GdrBinding slice. Discard output on a nonzero return.
Each binding carries a column and a track ordinal, or u32::MAX if absent.
Read the completed table because a later track can update a look.
For the scalar interface intern the entire path with gdr_path and supply one GdrEntry per occurrence. gdr_component
resolves the final index, identity, class (saved 0, derived 1, look 2,
cue 3), writer and track association. Code 2 suppresses a repeated look,
3 refuses a duplicate tracked path. Resolve the field names of each
tracked type to ordinals and call gdr_member with one track-type byte per
declared field, the tracked ordinals followed by plain ones, and the
tracked count. gdr_deadline takes the ends and presence bytes in tracked
order. Use gdr_qualified for package::module and module::command names.

gdr_asset_kind maps a final path segment to the built-in kind.
Zero means the caller must resolve the constructor. Call gdr_asset once per source declaration. Pass path, numeric kind,
code flag, source line, first fact index, fact count and total facts.
Retain the returned row with the original name, path, file and facts.
Rectangle (kind 3) splits on the last # and returns picture handle and
31-bit key. All other built-in handles use the complete path. gdr_facts
checks the clause spelling. gdr_development and gdr_commands return
visibility and declaration validity. gdr_bake compares the exact
package and decimal u64 description before allowing included rows.


For look rows, gdr_package writes the uppercase package key with
hyphens mapped to underscores. The return value is the byte count,
-1 for short storage or -2 for malformed UTF-8. gdr_description parses
a decimal u64 with optional leading plus. Its code is 0 on success
and 3 for a malformed or overflowing description.

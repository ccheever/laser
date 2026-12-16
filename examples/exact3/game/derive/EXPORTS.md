# Replacing derive(Data) in game/core

## game/core · Data derive · 4,212 lines waiting

Vendor the following files unchanged as siblings of your K entry. Import
records directly from their defining file, including the record types
in imported function signatures. No build step or Rust tree is required.
Keep just one copy of each game/data module if already present.

| Vendor file | Stable interface |
|---|---|
| [shared/gdr_fields.lsrk](shared/gdr_fields.lsrk) | Standalone GdrField, GdrLayout, GdrSlot, GdrCall, GdrValue, GdrResult and GdrAbout. gdr_id, gdr_layout, gdr_slot, gdr_calls, gdr_alt, gdr_planned, gdr_variant, gdr_print and the attribute operations below. |
| [shared/gdr_codec.lsrk](shared/gdr_codec.lsrk) | gdr_graph, gdr_declare, gdr_encode, gdr_decode, gdr_skip and gdr_evolve. Requires gdr_fields and the three game/data files below. |
| [shared/gdr_construct.lsrk](shared/gdr_construct.lsrk) | gdr_find, gdr_stage and gdr_retain. Requires gdr_fields, gdr_codec and their dependencies. |
| [shared/gdr_core.lsrk](shared/gdr_core.lsrk) | gdr_core_fields and gdr_core_register. Requires gdr_fields, gdr_codec and their dependencies. |
| [vendor/records.lsrk](vendor/records.lsrk), [vendor/shapes.lsrk](vendor/shapes.lsrk), [vendor/values.lsrk](vendor/values.lsrk) | Unmodified game/data shared graph, metadata, cursor and writer providers. Import GdsGraph, GdsStatus and GdsShape from records. |

These names and layouts are fixed. A future layout change gets a new name.
The shared files use distinct module names from game/core's calls and
types. [core_test.lsrk](shared/core_test.lsrk) is a separate importing
client. The tests and Python generators are unnecessary for consumers.

* `gdr_core_fields(name, contacts, edit rows)` returns the exact number
  of GdrField rows, zero on an unknown name. Short storage is untouched.
  Use exactly that many rows for gdr_layout. At this pin the largest
  descriptor needs 101 rows. Preserve the returned flags and the
  declaration order. A tag is explicit only if bit 1 is set.
* `gdr_core_register(name, contacts, edit graph, edit words, edit bytes)`
  builds the descriptor and registers it, including field and variant
  names, type names, capacities and cursor marks. On code 0 retain
  `result.shape` with the graph. Code 8 reports required words and bytes
  for retry. Code 9 with why 1 refuses an unknown name. Use the same
  contact setting as the game for all calls.
* Registry clients can also register their own closed descriptors with
  gdr_layout and gdr_declare. The registration file has no separate
  derived type. It consumes type IDs and the game's operations.

| Owner | Exact UTF-8 names |
|---|---|
| sim/types and hierarchy | Identity, exact.links, WorldMatrix (debug) |
| input | PointerPhase, Ray, Pointer, Inbound, InputKind, InputEvent, Held, Axis, Press, ContactState, ContactAnchor, Pending |
| outbox | Message, CueKey, Cue |
| authoring (native tools) | exact.authoring.description, Asset, Listed, Column, Sort, Tool, Role, Node, Form, Member |
| referenced field types | Entity, ContactSlot |

The two-contact switch adds tag 7 and changes the containing InputKind,
InputEvent and Pending layouts. Tick and Player retain their own scalar
Data forms (u64 and u8). Entity retains its hand-written two-u32 record.
The selectors use exact declared names, including both name overrides.

## Checked construction and ownership

[construct_test.lsrk](shared/construct_test.lsrk) is a complete K client
with a named game operation. Keep the concrete target and its private
dispatcher in the consumer. K specializes an operation for each named
target. A game can give different meanings to two fields with identical
wire shapes.

1. Pick the registered shape from trusted game state. The same graph
   can hold many descriptors. gds_shape_find searches by type ID, but
   retain the actual handles when two versions share an ID. For a
   field or variant, gdr_find takes the GdrField rows, the successful
   layout's tags, a parent ordinal and a tag. It returns a direct child
   ordinal or u32::MAX. It never searches into nested declarations.
2. Call gdr_stage with the graph, words, shape handle, expected type ID,
   input and editable scratch events. A wrong or undeclared handle gives
   code 9 and why 1. The reader must consume one whole value. A failed
   read may touch scratch. Publish nothing on error.
3. Apply the defining type's checks while the source is borrowed. The
   example passes the Inbound topic to a game-specific named operation.
   The game policy is additional to the stock Inbound decoder. If a
   custom field can refuse before a later field is read, use gdr_calls
   and execute the defining operation at its ordinal, preserving its
   reader position and first error. A post-read predicate cannot
   reproduce that ordering. Keep custom encode, skip and default
   operations with the field as well.
4. For retained structural values, pass the scratch events, used count,
   original source and a disjoint editable byte pool to gdr_retain. The
   return is the total required text bytes, or u64::MAX for an invalid
   prefix or range. Short storage and invalid ranges change neither
   buffer. On success keep the events and the used pool together.
   Text offsets now refer to the pool. Scalar and vector elements already
   reside in the event rows. Publish only after all checks succeed.
5. For old saves, gdr_evolve consumes the declaration's canonical default
   stream and retirement list. Decode the resulting prefix against the
   current handle. gdr_calls action 3 selects the type's own default
   when executing a typed cursor. The caller supplies canonical default
   bytes, including nonzero values. A zero-length default and an absent
   default have distinct encodings.

Run `./check.sh shared` to regenerate and byte-compare the published
modules, harvest the pinned Rust shapes and test a consumer on all four
targets. Use `./check.sh shared replay` for the committed corpus without
Rust. Regeneration is a maintainer check. Vendoring needs only the
seven K files in the table above.

## Building the whole derive library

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

# Shared game/data interface

These paths are relative to this directory. Copy each listed file
unchanged into the consumer's directory, next to the K file that
imports it. Imports must name a sibling file. Import every function
by name, and import each record from
[shared/records.lsrk](shared/records.lsrk), where it is defined. A
published name keeps its layout. A changed layout gets a new name.

[shared/vendor.py](shared/vendor.py) generates `shapes.lsrk`,
`migrate.lsrk`, `values.lsrk`, `sort.lsrk`, `diagnostics.lsrk` and `fields.lsrk` from the hand-written API in
[shared/api](shared/api), followed by private copies of the crate
declarations that API reaches. Only `gds_*` functions and `Gds*`
records are public, with the `gdsm_*` functions of `migrate.lsrk`,
which `shapes.lsrk` imports. Since the audit of 2026-12-15 the
evolution and conversion code lives in `migrate.lsrk`, so every module
stays under PORTING.md's 1,500 lines. Copy `migrate.lsrk` beside
`shapes.lsrk`. Call the `gds_shape_*` names as before; the `gdsm_*`
names are not an interface. A consumer can therefore also join the crate's
`gd_*` files, as game/core does, and keep one public name for each
declaration. [shared/check.sh](shared/check.sh) regenerates every
module and byte-compares it with the committed copy. It then runs
each client test and replays Rust vectors through the modules. The
replay suite joins the whole crate after its imports. It also replays
65 mutants of the API, which kmutate found and new client tests refuse
(shared/regressions.json). Each must fail a client test. Do not edit a
vendored copy. Change the API or the crate, then regenerate.

Every operation works on caller-owned slices, plus a small record
that tracks the used prefix of those slices. K Arenas only lend slices
of `u8`. When a call needs more room it does one of two things:

* A call that returns a status gives code 8 with the required totals
  in `words` and `bytes`.
* A call that returns a `u32` gives the required byte total.

In both cases the used prefix and the record are unchanged. Grow the
slice, keep its used prefix, and call again. Pass initialized,
non-aliasing buffers. Words and bytes in the used prefix may be edited
only through these operations.

Exact Rust semantics apply to inputs a Rust value can produce. Inputs
outside that set are refused, not repaired.

## game/core · Shape / About / Wire

Vendor [shared/records.lsrk](shared/records.lsrk) and
[shared/shapes.lsrk](shared/shapes.lsrk). The client is
[shared/shapes_test.lsrk](shared/shapes_test.lsrk).

The graph lays shapes end to end in the caller's `u64` words. A
shape's handle is the word offset of its 12-word header. The header is
followed by the crate's eight-word preorder nodes (kind, id, count,
tag, subtree end, least, parent, capacity or planned flag), then its
retired pairs (current node word, tag). Names, record and enum type
names, and defaults live in the caller's bytes. A declaration gives one
entry per node: a `u32` length followed by the bytes. A default may be
`u32::MAX` for none.

| Record | Layout |
|---|---|
| GdsGraph | shapes, words, bytes: u32. The count of shapes and the used words and bytes. |
| GdsStatus | code, at, why, tag: u32; ty: u64; read, written, shape, words, bytes: u32; steps: u64. Codes 1–7 follow DecodeError, 8 asks for room, 9 refuses an argument named by why. |
| GdsShape | id: u64; nodes, node_words, names, names_len, types, types_len, defaults, defaults_len, retired, retired_words, end, declared: u32. end is 0 for an invalid handle. |
| GdsAbout | kind, name, cap, child, count, hint: u32. |

| Operation | Contract |
|---|---|
| gds_graph | An empty graph. |
| gds_shape_decode | `Shape::decode` from the front of src, as a save header holds it. The result has no names, capacities, retired tags or defaults. read is the number of bytes consumed. Refusals match Rust, including nesting over 64 and repeated tags. Code 8 asks for a header (12 words) and eight words for each node the decode reaches; bytes after the shape do not count. |
| gds_shape_declare | A shape a build declares, given its whole wire encoding plus per-node names, type names, defaults, retired (node index, tag) pairs and marks. Marks hold the capacity for Str and Seq, the planned flag (0 or 1) for a variant, and `u32::MAX` for anything else. An empty stream or list means none. The call refuses with code 9 in these cases (why): bad names or a label not on a field or variant (2); a type name not on a record or enum (3); a default that is not one whole value of its field, or that sits on a non-field (4); a retired pair not naming a record or variant (5); a bad mark (6). Trailing wire bytes are refused as Invalid "the end of the value". |
| gds_shape_read | The header of a valid handle. |
| gds_shape_find | The first record or enum shape with this id, or `u32::MAX`. |
| gds_shape_copy | A copy of the shape that shares its names, types and defaults. |
| gds_shape_set_id | Gives a record or enum root a new id, as a migration step does, along with the root enum's variant nodes. |
| gds_shape_equal | `Shape == Shape`: kinds, ids, array lengths, tags, and the names of every record, enum, field and variant. Capacities, planned flags, retired tags and defaults do not count. A decoded shape's names are empty. |
| gds_shape_encode | `Shape::encode` into dst. Returns the byte count, or `u32::MAX` when dst is too short. |
| gds_shape_least | `Shape::least`. |
| gds_shape_evolved | `Shape::evolved(old, now, ty)` mapping each saved node to a current node word, or to `u32::MAX` for a retired field. now supplies the retired tags. read is the saved word where a refusal stopped. |
| gds_shape_order | The record and variant nodes whose wire plans close before a word limit, in the order Rust records them. |
| gds_shape_plan | The wire plan for one saved record or variant node: written is 1 when a plan is needed, and read holds its entry count. Each entry is (saved tag, `u32::MAX` or the saved node index to skip). |
| gds_shape_evolve | Reads one value through `Reader::evolving` and writes now's encoding, with now's defaults filling missing fields. offsets holds one word per saved node. |
| gds_shape_convert | `Shape::convert` (mode 0) or `Shape::locate` (1, or 2 when every hole is required). Holes are sorted (id, path length, step offset) triples. placed holds a count followed by rows of (id, ordinal, output offset, input end, current node). |
| gds_shape_path | `Shape::path_names` using the shape's own names. Returns the text's length; dst holds the text when it fits, otherwise call again with that much room. u32::MAX for an invalid shape or a text past u32. |
| gds_about | About as a value: 0 Plain, 1 Hint, 2 Capped, 3 Items, 4 Record, 5 Enum. The fields index the caller's tables. |

Evidence: 576 Rust equality pairs over declared shapes. Each pair
differs in exactly one part: a name, id, tag, kind, length or order, or
one of the parts equality ignores. In addition, 264 schema, 512
evolution, 72 conversion, 12 path and 17 evolving-read vectors replay
through this API. The replay compares positions, errors, output
bytes, placements and wire plans.

Not published here: `Shape::render` and `first_difference`. The crate
runs them as `gd_view`, which has a fixed 66-frame walker. Also absent:
declarations nested deeper than 64 and declarations that repeat a tag,
because the graph is built from the wire form, which refuses both.

## game/core · Data::encode / decode

Vendor [shared/records.lsrk](shared/records.lsrk),
[shared/shapes.lsrk](shared/shapes.lsrk) and
[shared/values.lsrk](shared/values.lsrk). The client is
[shared/values_test.lsrk](shared/values_test.lsrk).

The graph is the registry: `gds_shape_find` returns a type's shape by
id. A typed read gives one event per call, so the caller applies each
value's effect where Rust's typed decode would. It does not just skip
the value. The read refuses what a derived decode refuses:

* bool must be 0 or 1;
* a String needs a length within the bytes and valid UTF-8;
* a growing Seq (capacity `u32::MAX`) needs a count within the bytes,
  and refuses an item that reads no byte;
* a fixed `Str<N>` or `Seq<T, N>` longer than N is TooLong, with the
  capacity in at and the length in why;
* an unknown variant is UnknownVariant, naming the enum's id and the
  tag.

`gds_read_fail` records the caller's own decode failure at a byte
position it names. Custom why codes start at 100. The first refusal
stands. The writer checks each write against the shape before it
writes any bytes.

| Record | Layout |
|---|---|
| GdsCursor | shape, node, sp, pos, code, at, why, tag: u32; ty: u64; done: u32. The stack takes four u32 per open container. |
| GdsEvent | kind, node, shape, tag, variant, at, len: u32; bits: u64. kind: 0 end, 1 number or bool, 2 text (bytes after the four-byte length at at), 3 open (len items; for an enum, node and shape name the variant and variant is its tag), 4 close, 5 refused. |
| GdsWriter | shape, node, sp, pos, code, why, done: u32. code 8 asks for more bytes and keeps the state; 9 refuses (why 2 wrong kind, 3 no item due, 4 bad bool or text, 5 over capacity, 6 wrong count or close too early, 7 unknown variant) and stays refused. |

| Operation | Contract |
|---|---|
| gds_read_begin | A cursor at byte start of src. |
| gds_read_next | The next event. Refusals repeat. When the stack is too short the call returns code 8 and keeps its place; the next call, with a stack that holds the words already used, retries the step. |
| gds_read_fail | The caller's refusal, with code 1–7, its own at and its own why. Returns false when the cursor was already refused or done. |
| gds_write_begin | A writer at byte start of dst. |
| gds_write_number | A number or bool, with floats written as `Writer::f32` and `Writer::f64` canonicalize NaN. |
| gds_write_text | A UTF-8 string, within a fixed capacity when the shape has one. |
| gds_write_open | Opens the container that is due. n is a Seq's count, an Array's or record's item count, an Option's flag, or an enum's variant tag. |
| gds_write_close | Closes the innermost container after all its items. |

Evidence: 565 Rust vectors from real `exact_game_core::Data` derives.
The types cover bool, u16, String, `Str<4>`, `Vec` of records, `Seq<u16, 3>`,
`[i8; 2]`, Option, a three-variant enum, `Vec<u8>`, i64 and `[T; 0]`.
Each sample is decoded whole, cut at every length, and with every byte
xored by 0x01 and by 0xff. Positions and errors match Rust's
`T::decode`. Every accepted value, rewritten through the writer, equals
Rust's re-encoding byte for byte.

## game/render-core · SortScratch

Vendor [shared/records.lsrk](shared/records.lsrk) and
[shared/sort.lsrk](shared/sort.lsrk). The client is
[shared/sort_test.lsrk](shared/sort_test.lsrk).

This is the engine's one sort driver: stable by a packed u64 key, or by
the caller's comparison. Items with equal keys keep their original
order, as `shared_sort_by_key_with` and `shared_sort_by_with` order
them. The result is a destination permutation (old index to new
index). The caller applies it to its own values in Rust's swap order.
Fault 1 is `SortFault::ReverseEqual`, which reverses ties for
acceptance checks.

Allocation: K allocates nothing. The caller lends the scratch: two u64
slices of 2n words and a destination of n slots. It reuses them on
every call, as a warmed renderer reuses its `SortScratch`. A short slice
gets code 8 with the sizes to lend, and nothing changes. A caller that
lends its largest sizes never sees a request. Rust's
`SortFault::Allocate` drops the warmed buffers. In K the caller owns
growth, so that fault belongs in the caller's own growth path and is
refused here (code 9).

| Record | Layout |
|---|---|
| GdsSort | code, n, pairs, slots: u32. code 0 sorted, 8 lend pairs words for each u64 slice and slots for the destination, 9 refused. |
| GdsOrder | width, start, a, b, at, left, right, request: u32. The state of a resumable comparison sort. |

| Operation | Contract |
|---|---|
| gds_sort_by_key | `shared_sort_by_key_with` over keys[i]. destination[i] receives item i's place. Fewer than two items need no pairs. |
| gds_order_begin, gds_order_step | `shared_sort_by_with` with the comparison as a named step. On request 1, compare items left and right and answer 0 less, 1 equal or 2 greater. On request 2, work holds the destination and order lists the items in sorted order. Request 3 is a refusal. |
| gds_permute_next | The next (at << 32 \| to) swap that applies a destination, as Rust's driver applies it, or u64::MAX. The destination ends as the identity. |
| gds_permute_u64, gds_permute_u32 | Apply a destination to u64 or u32 values. A destination that is not a permutation of 0..n is refused. |

Evidence: 216 Rust sorts through one warmed `SortScratch`, by key and by
a descending comparison, with and without ReverseEqual. Sizes run from
0 to 257, with keys drawn from 2 values, from 5, or from the full
range. Each compares the destination, and the labels permuted by it,
with Rust's order. The crate's 28 `sort` rows also replay through this
API. The client tests cover warm reuse with a smaller sort, room
requests and refusals.

## game/core · Fragment / DecodeError

Vendor [shared/records.lsrk](shared/records.lsrk) and
[shared/diagnostics.lsrk](shared/diagnostics.lsrk). The client is
[shared/diagnostics_test.lsrk](shared/diagnostics_test.lsrk).

A fragment is a value with byte offsets into the caller's notes. Copying
it into a scope error or a load error keeps its site, kind, position,
path, text and receipt. Receipts use refusal.lsrk's argument writer.

| Record | Layout |
|---|---|
| GdsNotes | bytes: u32, the used prefix of the notes. |
| GdsFragment | kind, error, at, why, tag: u32; ty: u64; site, text, text_len, receipt, receipt_len, arguments, path, path_len: u32. kind 1 is a refusal, kind 2 is a DecodeError. |

| Operation | Contract |
|---|---|
| gds_notes, gds_fragment_empty | Empty values. |
| gds_fragment_new | `Fragment::new(text, code, [])`. The code must be five UTF-8 bytes. site is the caller's id for where the fragment was raised. |
| gds_fragment_argument | Appends an argument to the fragment built last: 1 Unsigned, 2 Float bits, 3 Text or Owned, 4 Signed, 6 Formats, 7 Float64 bits. |
| gds_fragment_nested | Appends `Argument::Nested`, using the inner refusal's code and arguments. |
| gds_what | DecodeError::Invalid's text for the crate's why codes 1–12. |
| gds_fragment_decode | A DecodeError with its fields and its Display text. Invalid takes its what. |
| gds_fragment_scope | Puts a scope name before the path, joined by '.'. Everything else stays as raised. |
| gds_fragment_write | `Refusal::write`: a zero marker, then the receipt. Returns `u32::MAX` for a DecodeError. |

Evidence: 10 Rust fragments covering every argument form, including
nested ones, two levels deep and empty. The fragments compare the
development text and `Refusal::write` bytes. There are also 20
DecodeErrors, one for every variant and every Invalid reason, compared
against Rust's Display. Rust has no scope type of its own: the scope
path is the K contract, and the client tests check it.

## game/render-core · Data::shape

Vendor [shared/records.lsrk](shared/records.lsrk),
[shared/shapes.lsrk](shared/shapes.lsrk) and
[shared/fields.lsrk](shared/fields.lsrk). The client is
[shared/fields_test.lsrk](shared/fields_test.lsrk).

A record shape in the graph, declared with its names (see
gds_shape_declare), describes itself field by field in declared order.
Snippet packing reads the widths and offsets. The snippet check
compares a declared name list with the record's names.

| Record | Layout |
|---|---|
| GdsField | index, tag, node, kind, name, name_len, width, offset: u32. kind uses wire numbering (0 Bool .. 10 F64, 11 Str, 12 Seq, 13 Array, 14 Option, 15 Record, 16 Enum). width is the encoded size when every value has it (no Str, Seq, Option or Enum inside, except under a zero-length array, which encodes nothing), otherwise u32::MAX. offset is the byte offset from the record's start when every earlier field has a width, otherwise u32::MAX. name is u32::MAX for a decoded shape. |
| GdsFields | code, index, field: u32. code 0 matches; 1 means not a named record; 2 a malformed list; 3 an unknown name at index; 4 the name at index belongs to field; 5 the list ends at index. |

| Operation | Contract |
|---|---|
| gds_field_count | The record's field count, or u32::MAX for any other shape. |
| gds_field | Field i. Every part, name_len included, is u32::MAX past the fields or for a shape that is not a record. |
| gds_fields_match | The snippet check over names, each a u32 length and UTF-8 text, compared with the fields by position in one pass. Rust's `validate_fields` accepts exactly when the code is 0, in every build where it checks. A release wasm32 Rust build checks nothing (snippet.rs:258–259) and accepts every list; K checks in every build. |

Evidence: 27 Rust rows from real `Data` derives. These are a shader
parameter record (`[f32; 4]`, f32, u32, `[i16; 2]`, bool, a nested
record, `[[u8; 3]; 2]`, u64, i8), the eleven-field Unit with every
variable kind, and a two-field record. Layout rows compare each field's
tag, wire kind and name with Rust. They compare every K width and
offset with the encoded size of the field's value in each sample. A
field without a width must vary in size across the samples. Name rows
compare Rust's verdict (`declared == names`) with code 0 for the exact
list, an empty list, a short list, swapped and late-swapped pairs, a
repeated name, an unknown name and a case change.


## game/physics/3d · Shared

Vendor [shared/handles.lsrk](shared/handles.lsrk). It needs no records.
The client is [shared/handles_test.lsrk](shared/handles_test.lsrk).

`Shared<T>` (src/fixed.rs:179) is an immutable value behind a counted
reference. Physics shares sealed mesh and hull tables this way across
frames. K keeps the counts and the generations. The caller keeps the
tables and names each one by a u64 payload, usually its own table index.
Nothing writes a payload after gds_shared_new.

The pool is a caller-owned `Slice[u64]`, zeroed when first lent:

| Words | Meaning |
|---|---|
| 0 | slots ever used |
| 1 | first free slot + 1, 0 when none |
| 2 | live handles |
| 3+3i .. 5+3i | slot i: references, generation, payload (while free, the next free slot + 1) |

A token is `generation << 32 | slot`, and never 0. Releasing the last
reference frees the slot. Its next use takes the next generation, so
every earlier token of that slot is refused. Rust's ownership makes a
stale token impossible; K refuses one rather than reading another
handle's table. A slot whose generation reaches u32::MAX is retired and
never reused. Free slots are reused last in, first out. Each operation
takes constant time.

| Operation | Contract |
|---|---|
| gds_shared_new | `Shared::new`: one reference to payload. Returns 0 when the pool needs room. Lend at least 3 more words with the used prefix unchanged, and call again. A first pool needs 6 words. |
| gds_shared_retain | `Clone`. false, with nothing changed, for a token that is not live or a count at u64::MAX. |
| gds_shared_release | `Drop`: the references left. At 0 the caller releases its table and the token is stale. u64::MAX, with nothing changed, for a token that is not live. |
| gds_shared_value | `Deref`: the payload, or u64::MAX for a token that is not live. A caller whose payloads may be u64::MAX checks gds_shared_live. |
| gds_shared_count | `Rc::strong_count`, or 0 for a token that is not live. |
| gds_shared_live | Whether the token names a live handle. |
| gds_shared_held | Live handles: the tables the caller still holds. |

Evidence: 240 Rust scripts of 40 operations each (`gdshandles`, from
oracle/shared.rs). Each runs on `Shared<T>` handles whose payload logs
its own drop. Each new, clone, drop and deref is compared with K on a
pool that starts at 6 words and grows whenever K asks:
- the value read;
- the references held for that `Shared::new`;
- whether Rust dropped the payload, which must be exactly when K's
  release reaches 0.

Three flipped-byte rows are refused. The client tests cover room
requests, the free list and generation reuse, forged and stale tokens,
the retired generation and the count limit.

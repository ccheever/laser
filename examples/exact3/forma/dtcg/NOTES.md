# Design tokens

Run `./dtcg/check.sh` from Forma to compare the readers and planner with
the source crate. The stock example exposes private functions in a
scratch copy. It records the input, exact result or error, and work
spent. The check regenerates those vectors before running K on all
three test arms and in Wasm. The public importer uses the same K functions in the integrated tests.

## Reader storage

The exchange reader supplies a sorted JSON tape. Each node begins
with a tag and an absolute end offset. Root starts at byte four.
Each object key ends at the first byte of its value. Offsets are
little-endian u32. Zero means absent. A pointer selects a node in
the original tape, including when the reference comes from a copy.

* `forma_dtcg_name` spells path segments, identifiers and kind tags.
* `forma_dtcg_node` looks up a location or reads its token form,
  token status through aliases, or alias and sub-value decision.
* `forma_dt_extend` walks both inheritance clauses in order. A frame
  keeps its incoming reference long enough to report cycles. The
  merge charges members and copied values separately and writes a
  new object after its inputs. The result packs the object's start
  and end offsets into a u64. A high word of one means an error and
  the low word gives the message size.
* `forma_dt_dump` copies a completed subtree to the output and
  rebases every internal end offset. No tape pointers cross requests.

On a short loan, discard the scratch and any partially written
answer. Retry from the original work state. The caller owns all
storage until it has consumed the result.

## Definition stream

`forma_dtcg_tokens` accepts one file name and a successful JSON tape.
Supply four work cells, tree storage, a merge stack, scratch for pointer
segments and messages, and an answer buffer. The work cells change
only on a complete response. A short loan can be retried.

Word zero is 1 for a file-qualified error followed by its UTF-8
bytes. A success starts with 0. Each following row begins with the
next byte offset, then the five `FormaDef` fields as offsets in row
order. The file, path, type and refusal are counted strings. The
value is a subtree with relocated links. Zero denotes an absent type
or refusal. The final row ends at the returned length.

A whole reference keeps its reference member. A legacy type on the
same node applies only when reading a legacy token. A child keeps
the group's inherited type even if the child supplies an unusable
type. The path includes empty keys and the original spelling of
`$root`.

## File directory and references

`forma_dt_files` takes a count followed by pairs of counted UTF-8
file names and JSON texts. It parses all files before classifying
the source. The directory stores the count and two offsets per file
in input order. A document handle is the byte offset of its pair.
Duplicate names resolve to the first file.

`forma_dt_deref` returns the owning document in the upper word and
the selected JSON node in the lower word. Upper word one denotes a
failure with a byte count. A reference without siblings can borrow
a completed node. Siblings replace whole values. In particular a
local `sources` member changes the directory used for the next lookup.
Resolver pointers preserve whitespace in the fragment. Reference
paths cannot leave the supplied list's root.

## Layers and mode ownership

`forma_dtcg_read` takes the counted source list in directory order
and four live work cells. It borrows a parsed tree, a row table, a
stack, JSON staging space, pointer scratch, a diagnostic buffer and
the answer. All scratch belongs to this call. Retry with larger loans
on the all-ones u32. A complete error has status 1 and the remaining
UTF-8 message. A complete success starts with status zero and the
`FormaRead` fields in declaration order.

List handles in that packet point to a count, first link and last
link. Each node starts with its next link. The definitions list
contains offsets to the individual `FormaDef` rows. Each layer
references a scope list and a half-open range of definition indices.
The unused list has an index and reason for each definition with
no active scope. The written table preserves distinct raw spellings
in sorted order for reports. The dimension table preserves first
appearance order, including the default mode.

* Plain files come first. Figma collections sort by collection,
  mode and original position. The reader resolves errors in source
  traversal order and later publishes base, scheme and axis layers.
* Studio imports register themes in group order and apply selected
  sets in metadata order. Full names take precedence over unique
  basenames. Disabled sets still contribute to the unused report.
* Resolver imports follow references in their owning document.
  Pending sets remain on a bounded stack. Reaching a root set keeps
  it out of the unused report. A failed unused set rolls back just
  its provisional definitions and contributes one refusal.

The K answer owns its values. The planner borrows the packet directly through a complete import. Only the original tests and
oracle examples inspect the reference implementation.

## Typed values and tuple resolution

Use `forma_dtcg_value` on one JSON tape. The reply begins with
zero for text, one for a diagnostic, two for a request to parse a
colour literal, or three for no colour. The payload is UTF-8. A
literal reply contributes a zero word on refusal, otherwise one
plus the length and the text. Retry with the accumulated replies.
K chooses whether to try the hex spelling and how to join shadows.
The adapter forwards each request to the exchange literal reader.

For one mode tuple, lend the packet and winner pairs in bytewise
path order. A pair contains the definition offset and the optional
counted token-name offset. The zero name means a collision. Such
a path still has a definition. Release all cache storage together
when leaving the tuple.

* `forma_dtcg_type` remembers the typed definition's counted string
  offset for each alias it passes. Zero in the result means no type.
  Cache cells distinguish unknown, no type and an active walk. An
  unsuccessful scratch allocation clears the active marks.
* `forma_dtcg_raw` expands a composite on a fresh tape, following
  aliases in leaves. The array and object frames remember the active
  chain at entry, so sibling aliases can use the same target.
  A string from `fontFamilies` inside a composite becomes a list.
* `forma_dtcg_seen` resolves colour references. A successful reply
  holds a zero word, two counted strings for the spelling and its
  resolved colour, and an optional referenced path. A missing path
  is zero, a present one uses one plus its length and the bytes.
  Status one and two use the same payloads as `forma_dtcg_value`.
  A cache entry points at the reply length in a separate byte pool.
  The first word of a new pool is zero. A short pool returns
  `0xfffffffe`. Grow only the pool for this result. A short working
  loan returns `0xffffffff`. Neither result commits the new offsets
  or the budget. An overspend still retains already completed inner
  successes. Only top-level failures can be reused by another walk.

## Planning a source against a design

The two readers produce the same packet. Keep the packet and the
design's checked input alive through report construction. Do not mix
the design, checker or session from another revision. Text fields in
a packet use byte lengths and UTF-8. All handles stay relative to the
packet named in the call. An all-ones u32 means the caller needs a
larger loan. Retry with unchanged input and work state.

1. `forma_dtcg_prepare` accepts the packet, the checker design input,
   the proposed prefix and the four work words. It checks source
   value bounds and spelling before allocating paths. It indexes
   normalized names in declaration order and stores one winning
   definition per tuple and path. A nonzero result other than the
   short-buffer marker is the size of one diagnostic.
2. `forma_dtcg_winners` projects the tuple's pairs of declaration
   and name handles. A zero name still permits an alias to use a
   collided declaration. Give each tuple its own zeroed type and
   colour rows. The memo bytes can share one growing loan.
3. `forma_dtcg_observations` starts a separate text packet.
   `forma_dtcg_cursor` selects each path in lexical order and then
   its tuples. The high word selects the zero-based tuple and the
   low word names the path in the original packet. Zero ends the
   walk. Pass that path's bytes to `forma_dtcg_evaluate`. The
   first result word is the source kind, or 16 for an untyped path
   or 17 for an absent declaration. A mapped kind has a second
   word. Two asks for a literal and consumes no work yet. Supply
   replies using the [literal format](#typed-values-and-tuple-resolution).
   Pass every complete result to `forma_dtcg_observe`. If its loan
   is short, repeat that operation with the same evaluation.
4. `forma_dtcg_cycles` collects the union of successful references
   across tuples. It accounts for repeated graph visits, preserves
   ordinary aliases and replaces unavailable and cyclic references
   with resolved values. `forma_dtcg_choices` emits the candidates in
   path order. It considers less specific conditions first. When a
   combination would otherwise be ambiguous it emits a condition
   even if the desired value matches the default.
5. Lend the checker and landing operation the candidates and axes.
   Pass one optional refusal per candidate to `forma_dtcg_report`.
   Each absent refusal is a zero u32. A present one has a u32
   equal to one plus the byte length, followed by the message.
   The first three result words count source, mapped and reported
   declarations. Reports have five counted strings in source order
   for block, path, value, reason and suggested token. The final
   words are accepted candidate indices. Use these for the existing
   reconciliation, accounting and proposal-bound operations.

The planner table starts with sixteen words. The first five count
axes, combinations per side, the scheme flag, all tuples and
declarations. Words 5 through 9 give the declaration table offset,
the path table offset, the number of paths, the start of the winner
matrix and its end. Words 10 through 12 track the observation cursor
and end of its table. Remaining header words are reserved. The
[adapter](oracle/adapter/plan.rs) borrows this memory and transports
requests. The stock harness compares intermediate candidates before
landing as well as final reports, work charges and literal requests.

## Pencil variables and themes

`forma_pen_read` takes the file name, JSON bytes, prefix and current
work state. It returns the number of bytes of a flat Read packet.
Read the first u32 before interpreting the packet. A one is followed
by a diagnostic and no usable definitions. Success returns zero in
that field. The separate note buffer begins with the end offset, then
a sequence of counted messages. Attach those messages to a successful
plan. A short loan leaves work unchanged.

The reader retains order and duplicates in `themes`, `variables` and
`imports`. Other maps follow the ordinary JSON value rules. The
last declaration of a variable stands. Earlier entries each produce
a report. Scopes combine every condition on an entry. The scheme
axis is the first dark and light or dark and default pair.

For numeric variables the reader follows the frame properties that
actually bind variables. Descendant keys identify nodes. Their
overrides can contribute uses. A shadow offset is a pixel reading
and a gradient position is a number. The reader groups aliases by
their roots, merges per-property counts and promotes a group to
lengths only when every reading uses pixels. The reported property
lists preserve lexical order. A string read exclusively by the
font family property is a family.

`forma_dtcg_flat` initializes storage for another flat input.
`forma_dtcg_register` adds an axis value and returns a scope handle.
`forma_dtcg_insert` links a contiguous batch of definitions beginning
at the packet's free offset. The end is exclusive. Supply either a
counted reason placed at that end or a list of scope pairs. The
empty list selects the base. A scheme pair holds one and its dark
bit. An axis pair holds two and the registered handle.

## Integrated checks

The harness removes the stock readers and planner in the integrated
copy. The adapter lends K byte and word buffers, routes requests to
the exchange providers and projects final replies back into Import.
The public test binaries run unchanged. The harness also repeats all
cases from `import.rs` and `import_pen.rs`, compares their call arguments
and results byte for byte and checks that every case made a call.

The [binding test](oracle/guards.py) runs the shared CLI transfer
example against stock and K. It measures the same DTCG transaction
again so a change to work alone is observable. It skips one generated
binding at a time and also changes a candidate value and mapped count.
It restores the generated binding file afterwards.

Use `./dtcg/check.sh audit MODULE` to sample a changed implementation
file. Use its stem for MODULE. The independent sampler keeps native
arithmetic checks on for [these modules](oracle/mutation-checked.txt).
The targeted mutations all run on the three test arms.

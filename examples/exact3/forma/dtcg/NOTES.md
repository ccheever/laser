# Design tokens

Run `./dtcg/check.sh` from Forma to compare the current reader with
the source crate. The stock example exposes private functions in a
scratch copy. It records the input, exact result or error, and work
spent. The check regenerates those vectors before running K on all
three test arms and in Wasm. The public importer still runs in Rust.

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

The K answer owns its values. The Rust adapter reconstructs the
types borrowed by the current planner. Only the original tests and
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

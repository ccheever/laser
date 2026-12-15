# Choosing a TOML reader

[Snapshot 007](../snapshot/007/INDEX.md) publishes the version 2 reader
with the corrected numeric extension diagnostic and a per-table AVL index. Reserve 16 words per row and use
word 8 of containers for their length. Consumers of earlier 13-word
snapshots must update sizing and stride together.

When replacing iteration over Rust's default `toml::Table`, call
`base_toml_sorted(s, edit events, edit text)`. Follow the first child
at word 10, then each sibling at word 11 until zero. Each table uses
ascending decoded UTF-8 keys, including nested and inline tables.
Arrays retain their source order. Word 12 points to the last child.
Physical event offsets stay in creation order in both modes.

Call `base_toml` for source-order links or named lookups alone.
Both readers prioritize syntax and decoding errors over numeric conversion.
Both report the first failed conversion in Rust's sorted traversal.
`base_toml_get` and `base_toml_position` work with either reader.

Use [this reader](reader.lsrk) with [position](position.lsrk) and the
three [vendored dependencies](vendor/base/) as siblings. All five match
007. For messages, also stage [diagnostic.lsrk](diagnostic.lsrk) from
this directory. The optional projection, rendering, map and encoding
modules are here as well. Earlier snapshots
without `base_toml_sorted` lack the sorted walk and conversion-order fix.
See [the event contract](README.md) for sizing, failure and schema projection.

## Typed consumers

Use the sorted reader followed by `base_toml_project`. Select the
descriptor with the following schema number. The K table in projection.lsrk
is static and the oracle checks it against the pinned field declarations.

| Number | Rust shape |
|---|---|
| 0 | modules/schema ModuleSchema |
| 1 | modules/schema ProtocolSchema |
| 2 | contract/cli ahead Ledger |
| 3 | loop Lock |
| 4 | loop Unit |
| 5 | loop Declarations |
| 6 | loop Owners |
| 7 | loop revision Table |
| 8 | loop privacy exemptions Table |
| 9 | loop defects Table |
| 10 | optional piece-table grow field as Vec of integer and string pairs |
| 11 | loop ownership fields retained and converted to Unit |
| 12 | loop tool path exception map |

Positive results count words in the caller's rows buffer. Zero means
retry with larger rows and byte storage, or check the schema number.
Negative results give the negated length of the diagnostic in dst.
On failure, row words 0 and 1 are byte start and end if word 2 is one.
Value conversions 10 and 11 have no source context. They use key paths
and convert datetimes to strings. Include render.lsrk alongside projection.
Each projected row uses ten words. Words 0 through 2 hold parent offset,
key offset and key length. Word 3 holds the normalized kind. Words 4 and
5 give the scalar bits or string offset and length. Containers store
the child count at 4. Word 6 identifies the source row or u32::MAX for a
default. Words 7 through 9 are private. All byte ranges refer to dst.
The compiler-generated Rust bindings only lend buffers. The Rust derives
under oracle are differential references, never production adapters.

## Formatting

Call `base_toml_render(events, text, node, document, edit dst)` on
a sorted tape. Use true for toml::to_string and false for Value display.
The signed return is the byte count, negative for refusal text. Empty
documents need zero bytes. Pass an empty slice to size the output or
retry with the absolute count when the buffer is short. Discard partial
writes. Keep encoded output below 4 GiB.

## Editing sorted tables

Use map.lsrk on a sorted tape. Reserve extra 16-word slots and append
key and string bytes to text. Pass offsets within this same text arena.
`base_toml_new` initializes a fresh slot (root at zero, detached values
elsewhere). Supply kind 1 for a table, 5 for an array, 7 or 8 for a number
(low and high bits), 9 for a boolean, or 14 for a string or path (byte
offset and size). Success returns 16, invalid storage returns zero and
invalid path bytes return the negated length of the error written.

`base_toml_insert` attaches a detached node, appending for arrays.
`base_toml_remove` detaches a table entry by decoded key. Both return
the old offset, zero for no old value or -1 for misuse. Detached roots
have parent 0xffffffff. Use `base_toml_extend` on a fresh table for
from_iter. Later entries replace earlier entries. Invalid inputs can
leave a successfully inserted prefix. Apply `base_toml_retain` with
one flag per child in sorted order, zero to remove. Traverse a table
by reading view words 10 and 11. Mutable iterators can change values
during the walk. Leave keys and structural fields unchanged.

`base_toml_view` writes the first twelve words with normalized table
and array kinds and Rust's root span 0..0. Kind 0 accepts all values.
The offset is a handle for shared or mutable access. Use
`base_toml_at` for keys or array indices, with mode 0 for optional
access, 1 for Value indexing and 2 for Table indexing. Indexing failures
return negative lengths and write the panic message to the error buffer.
Construct literal tables with the sorted reader, inserting dynamic
values by handle when needed. Keep all windows and live handles valid.

## Rust literals and ordered records

For the Apple manifest, supply the source of the TOML literal, the byte
start and end of the package expression and the raw UTF-8 package name
to `base_toml_expand` in encode.lsrk. It quotes that string and copies
the rest of the literal unchanged. Parse the resulting bytes with the
sorted reader. The return is the required length, or −1 for an invalid
window or string. The caller selects the expression window. The function
does not evaluate Rust expressions.

For arrays of structs such as the SDK fixture ledger, call
`base_toml_records(key, fields, text, data, edit dst)`. The table key
and field names must be nonempty bare TOML names. In declaration order,
append a kind byte, a name and a NUL byte per field to fields. Use kind
7 for i64, 8 for f64, 9 for bool, 14 for strings and 15 for u64 including
usize. Each row of data holds two u32 words per field. Use low then high
bits, a zero or one followed by zero, or byte offset and length in text.
Use a trusted descriptor with unique names and complete rows. An empty
array emits a key with value []. The return is the required byte count.
Invalid inputs can return −1. As for the other writers, discard partial
output and retry with enough room.

The `base_toml_output_fits` predicate checks that a nonempty scalar's
end offset is in 1..4294967295 before it is narrowed to u32.

# Choosing a TOML reader

Version 2 adds a per-table AVL index. Reserve 16 words per row and use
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
two [vendored dependencies](vendor/base/) as siblings. Earlier snapshots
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

Positive results count words in the caller's rows buffer. Zero means
retry with larger rows and byte storage, or check the schema number.
Negative results give the negated length of the diagnostic in dst.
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

Schema 9 reads loop defects. Schema 10 selects the optional grow field
and converts it to a vector of integer and string pairs. Schema 11
retains the ownership fields and converts the resulting table to Unit.
These two Value conversions use key paths in errors and convert
datetimes to strings, as in Rust. Schema 12 reads the tool path
exception map. Use render.lsrk alongside projection.lsrk.

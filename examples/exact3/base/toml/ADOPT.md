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

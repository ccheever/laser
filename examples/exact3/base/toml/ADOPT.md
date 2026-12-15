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

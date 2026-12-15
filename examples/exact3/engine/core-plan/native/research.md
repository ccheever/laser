# Native reader experiment

The initial scan uses base 004 text for UTF-8 scalar decoding and Unicode
whitespace. A local comparison folds ASCII without allocating a lowercase
copy. The Rust split can stop at the first match. K must also reject invalid
trailing bytes. No settings state survives a call. K rejects malformed UTF-8
including a damaged suffix after a match. The Rust input type excludes it.

The isolated first replay used the unchanged leaf definitions from
native_tables.rs. The full command links the crate and compares its output
to those same bytes. The baseline uses the leaf build with rustc -O
and the Lean release ABI. [Nine pairs](baseline.json) gave median K/Rust
1.079 and 1536 KiB peak RSS for all three arms. The process measurement
includes the runner and startup. The shared machine and noisy Rust control
preclude a parity claim. Retain the reference.

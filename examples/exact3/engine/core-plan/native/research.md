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

## Selection and presentation

The integrated base 005 ASCII pair replaces the initial case fold.
The initial mutation at the uppercase Z boundary survived because none of
the original needles has a z. The second sample refused 40/40. K owns
the comparison through the shared base implementation. Frozen public records
do not carry slices. A single graph provides their definitions for the
native and Wasm builds. The command owner reserves both pools before
publishing count. Each occurrence of a key competes by node number, including
the empty key. A scratch rotation and timing row keeps partial updates in
Rust declaration order. Both guarded and direct strings reach the same
motion parser. Motion, its num and color dependencies, schema, base 004
and base 005 supply the selected helpers. The scene generator emits Rust
vocabulary functions. The local K spelling tables and snap axes implement
the subset absent as callable K. Scroll resolution uses the integer
calculation from core's StyleValue and the port basis from CoreSession.

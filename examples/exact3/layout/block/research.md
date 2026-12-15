# Block port findings

## Free interval projection

The private index in layout/block/src/bands.rs cannot be called directly
from an external Rust harness. The harness links exact-layout-block, compiles
the pinned module alongside it with the two parent aliases, and shadows the
fixture's receiver with a recorder. All fixture assertions still run. The
oracle calls the original implementation for the answers. See
[the vectors](oracle/vectors.txt) and [evidence](evidence.json).
The six stock sequences contribute 315 queries. Five additional sequences
include invalid areas, saturation, duplicate bottoms, reversed intervals,
two directions and random signed words from seed 0x36781234.

The initial projection consumed Rust edges. All 865 results matched on three
arms and all four point mutations failed. Native64 and wasm32 builds each
approved 69/70 sites including the vendored unit implementation. This tested
no index allocation, promotion or query work. K allocates no memory for the
scalar projection. Timing will cover the complete index.

Direct dependencies are the frozen La and Te schemas, available API core
and the current unit types and arithmetic. Only unit is needed in this slice.
No local stand-in. The stock full workspace command failed offline with
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The workspace projection follows layout/shapes, preserving the release
profile and registry versions, checksums and paths in the selected closure.
The system ar rejected deterministic mode with `ar rcsD failed (exit status: 1)`.
The runner selects the installed llvm-ar inside scratch.

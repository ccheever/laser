# Core evaluator study

Strings started with UTF-16 ordering. Valid UTF-8 orders supplementary
scalars together. Moving lead bytes EE and EF after those scalars handles
the BMP exception. Validation precedes comparison, an extra scan over
Rust str. No allocation. The six original comparisons and invalid UTF-8
ran on three arms. A seed of 41 gave 4096 matching Rust comparisons.
Lean approved 20 of 27 sites in this slice. This proves no sort order.
The initial test missed ld.lld and the Wasm build missed wasm-ld-21.
oracle/env.sh uses the existing Rust toolchain linkers.

The full workspace build failed with "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
The isolated manifest initially missed exact_stdlib (E0433), then all
13 unchanged integration tests passed with the dependency declared.
Benchmark rule fixed before measurement. Alternate optimized Rust and K
on identical UTF-8 pairs, check result sums and retain raw elapsed times,
a Rust repeat and memory costs. No shipping or integrated parity inference.

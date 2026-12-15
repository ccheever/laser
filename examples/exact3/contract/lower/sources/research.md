# Source lowering experiment

## Pointer slice

Workload and rule are fixed in the README. Each batch checks 250,000
pointers through Rust str or K byte slices. The K ABI validates UTF-8
again. Neither pointer loop allocates. The process peak includes both
implementations and the harness. Shared-machine noise and different
boundary work preclude a performance conclusion. Keep shipping Rust.

The slice uses explicit indices as in directory and layout_graph.
Lean leaves the lookahead bound checked dynamically. Mutation of the
escape alphabet exercises the otherwise valid path.

[Raw pairs](oracle/bench.txt) show K slower on this small workload,
with 1,536 KiB joint process peak RSS. The original build failed with
`error[E0463]: can't find crate for contract_lower` using only release/deps.
The harness now includes release/build/*/*/out from pinned Cargo.
The first evidence writer read a nonexistent laser-pin. It now reads
compiler-pin and hashes the executable.

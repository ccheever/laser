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

## Root names

base 004 table uses byte comparison on collisions. The caller lends a
zeroable table and dense index list. The Rust adapter projects that list
back to the required HashMap type. 22 oracle cases include every split
of duplicate, empty and Unicode names. The group vendors Ct shared and URL
from contract/types and base 004 table unchanged. Foundation provides the
other base imports. Use one copy of each on assembly.

## Request text

The first 137 vectors include every inline fetch test input. The private
Rust helpers are compiled verbatim. Public calls link contract-lower.
The K template scan validates the entire line before emitting its first
secret. Statement projection retains lexical order and span identity.
A preliminary kmutate invocation could not run the bash source builtin
under sh (exit 127). The runner now invokes bash explicitly.

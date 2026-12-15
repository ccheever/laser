# Web data study

## Fixed string queries

Count reads the complete trimmed module, accepts canonical decimal u16
units and visits the two surrogate halves of an astral scalar separately.
Base snapshot 006 supplies UTF-8 and Unicode whitespace. Joining it in
scratch lets Lean see the no-allocation path through base_scalar.
The unmodified private Count impl is included verbatim by the Rust oracle.
The standalone probe can compare this logic without the web build.
The Rust plan and publication still own the surrounding control flow.

The initial 47 three-arm tests include 46 oracle rows. One million seeded
pairs per function additionally exercise malformed and valid inputs natively.
The bench times 30,000 calls on the same 512 ASCII bytes, alternating order
over seven pairs. The first median elapsed times were 14.63 ms Rust and
61.23 ms K. Both processes reported 15,992 KiB high-water RSS on Linux.
Process peak includes launch overhead and is too coarse for heap claims.
K validates UTF-8 and also counts visits. Rust borrows a str. This is a
boundary baseline under shared load and establishes no replacement parity.
See baseline.json. Keep shipping Rust.

## Entry and fold

The scratch join uses unchanged exact-plan types, reader, opcode layout,
decoder and source classification. The view in oracle/adapter/rows.rs
flattens immutable plan rows and active::resource_inputs spans. Facts
has no directory at this revision. K walks derives, slots and resource
inputs, distinguishing initializer dependencies from direct reads.
It selects known resources, checks refreshes and writes, tracks the first
failure row and remaps retained positions and bytecode reads. It builds
request keys, indexes the per-evaluation answer cache and visits each
nested record type in field order. Rust still supplies PlanBuilder, calls
contract::bake, owns the Value pool, checks conformance, formats mismatch
errors and rebuilds page keys. These are partial rows.

The appended private Rust oracle uses original methods in a disposable
copy. Eleven compiled plans match on read order, PCs, opcodes, operands,
entry status and successful selection. Initial adapter trial passed 13
app-data and three home_data tests. The missing esbuild failure also
occurred in the reference. See oracle/failures/reference.txt.

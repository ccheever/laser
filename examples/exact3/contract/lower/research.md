# Contract lowering port notes

## Identity and operand limits

The initial check replayed 101 Rust vectors as ten tests on all three
arms. Seven seeded changes failed their output tests. The three wasm
calls cover identity, the last local and refusal. Native compilation
imports ClOperand from the frozen declarations. The portable build joins
the same files because --target=wasm32 needs one module. No dependency
function has been reimplemented here. Vendor includes the K sources at
c1d03708 and base snapshot 002, with licenses where supplied.

The [12 raw pairs](oracle/bench.csv) measure one million calls via opaque
function pointers on each side, alternating first caller. Both sides
can fold the hash. K includes its checked ABI. On this shared x86-64
host K took 2.41–2.68 ms and Rust 1.34–1.61 ms. Checksums matched every
time. Both bodies use scalar locals and static bytes with zero heap
allocation. GNU time reported 1,536 KiB peak RSS for the combined process.
This measures call overhead and gives no integrated throughput or memory
comparison. Keep shipping Rust.

The Rust toolchain varies by working directory. Running the harness
compiler in scratch first gave E0514 (rustc 1.93.1 reading 1.100.1
artifacts). The driver runs rustc in the supplied Rust workspace now.

## Warning and error vectors

The diagnostic pass uses a borrowed text pool and nine-word descriptors.
K owns admission, output cursors, duplicate detection and all order
decisions. Searching earlier selected rows costs quadratic work for an
uncapped all-distinct list. The ordinary limit is 20. The Rust ABI still
needs to project borrowed strings and occurrence handles. The templates
passed to operand by each caller stay with that caller.

The first replay failed five groups, including
`slice.eq_at(0, len=6) out of bounds (slice len=5)` and
`slice.eq_at(166, len=37) out of bounds (slice len=186)`.
An explicit remaining-length check corrected the search. An escaped
newline in a mutation selector then failed the single-hit assertion.
Correcting the selector gave 25/25 replay groups and 25 refused mutations.
The portable checks include base text 002. Identity timing remains the
baseline. No time comparison for formatting or large error lists yet.

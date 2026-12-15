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

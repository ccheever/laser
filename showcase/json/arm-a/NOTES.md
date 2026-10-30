# Arm (a): ordinary Rust

[observed] `../harness/src/parser.rs` is a standalone, zero-external-crate
two-pass parser. Its first pass validates UTF-8 with `std::str::from_utf8`
and writes scalar structural indexes. Its second pass is a straightforward
recursive byte parser: JSON grammar, scalar-range escape decoding, integer
range and exact decimal overflow checks, and optional event/string writes.
It deliberately has no hand-written vector operations, SWAR scanner,
specialized corpus paths or allocator in the call. The serial parser repeats
classification and whitespace scanning instead of consuming the index list;
that cost is visible in the profile. It is a simple baseline, not a claim
about the fastest ordinary Rust JSON implementation.

[observed] `Workspace::new` allocates indexes, tape, string arena and numeric
scratch before timing. The tape reserves `n+2` 24-byte records, considerably
more space than simdjson's packed tape. Validation/indexing still receive the
same workspace, but do not write unused tape slots. The canonical projection
is generated after timing and compared byte-for-byte by the differential.
`convert_numbers_outside_claim` performs the timed numeric-value conversion
for this arm and both Laser builds. Its long-exponent normalization fixes a
directed Rust/simdjson value disagreement; refusals remain integer/decimal
checks in the parser. Sources: `../harness/src/{lib,parser}.rs`.

[observed] Cargo release uses `-C opt-level=3`; recordings additionally use
`RUSTFLAGS="-C target-cpu=native"`. No Rust dependencies or build dependencies
are declared. The common harness statically links the supplied incumbent
objects and the two Laser objects, so one executable contains every arm.
No arm-(d) implementation or proof is present.

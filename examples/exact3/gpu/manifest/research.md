# GPU manifest study

[observed] The first predicate from tests.rs passed in three arms and
matched all 169 valid device tag pairs. Changing tag 11 to 12 returned
false in all three arms. The K version uses two scalars with no heap.
The device tag subset in device.lsrk is local pending consolidation.
The code uses the record and mutation patterns from directory and telemetry.

[inferred] Benchmark the complete file round trip on the two-entry Metal
fixture. Alternate optimized K and Rust batches after warm-up, compare
all bytes, record elapsed ns and peak resident KiB in separate processes.
Use repeated Rust batches for noise. Keep shipping Rust in place.

[observed] SHA-256 on lengths 0 through 259 matched optimized Rust.
The four MD5 compression vectors passed. The first FIPS run returned
`FAIL test_gm_fips_vectors: pilot=Err("Trap(FuelExhausted)") arm1=\`test_gm_fips_vectors 0 1\` arm2=\`test_gm_fips_vectors 0 1\``.
The CLI hardcodes 5 million units. A separate public K entry keeps the
million-byte test intact. oracle/pilot.sh runs the same interpreter with
2 billion units. Its first harness compared Bool(true) with Int(1),
then passed after checking the boolean type. No compiler edits.

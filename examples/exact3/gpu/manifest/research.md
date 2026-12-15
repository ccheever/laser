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

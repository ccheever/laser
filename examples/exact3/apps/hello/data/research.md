# Empty data source

The result always owns a fresh copy of the source. A short loan or invalid
UTF-8 publishes nothing. Runtime arguments need no projection. The adapter
materializes the Rust String from the K-written bytes. The result buffer
has the exact input length. The benchmark repeats 100,000 queries over seven
names, with fresh allocation in both arms. Samples include boundary overhead.

## Baseline

[Raw samples](bench.json) are [Rust, K] in nanoseconds per batch. A zero in
a single-arm run denotes an unmeasured column. Median paired times were
37,205,875 ns and 56,628,667 ns. Separate high-water marks were 1,982,464
and 1,982,464 bytes for the whole process. The shared host, allocator
reuse and ABI overhead limit what these results establish. Keep shipping Rust.

## Verification

The [run](evidence.json) matched 1,000,002 native comparisons. All 8
tests passed on optimized native, forced-check sanitizer, Pilot and Wasm
builds. Lean approved 66 sites and kept 41 runtime checks.
The [sweep](sweep.json) rejected 3 sampled faults and the [targeted
pairs](mutations.json) rejected 3 changes. Each of the 1
native result challenges changed the observed outcome. These counts
include linked K dependencies and exclude the foreign host.

The adapter now lends successive UTF-8 chunks to K, including one loan
for an empty string. Two additional comparisons put a four-byte scalar
directly on and across the one MiB chunk boundary. A single Rust source
can exceed the u32 K slice range without truncation.

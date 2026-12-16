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

The [run](evidence.json) matched 1,000,000 native comparisons. Its 8
K tests passed on optimized native, forced-check sanitizer and Pilot
builds and on Wasm. Lean approved 66 sites and left 41
runtime checks. The sample rejected 3 kmutate faults. Separately,
[paired witnesses](mutations.json) rejected 3 targeted changes.
These counts include the linked K dependencies. They give no exhaustive
mutation guarantee.

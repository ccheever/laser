# Letters

Only the ASCII units 97 and 98 are observable. Valid UTF-8 contains their
bytes exactly once per corresponding UTF-16 unit. The number fits u32 and
converts exactly to f64. The K owner takes the borrowed first argument's
string tag and payload and the full argument count. Validation checks the
source before inspecting arity. The test links the unmodified standalone
source directly with workspace dependencies, so Cargo needs no new lock.
Compare 100,000 alternating a/b requests over mixed Unicode. The adapter
currently allocates error capacity even for success. This is a cost of the
chosen interface. The foreign module shell is outside the measured query.

## Baseline

[Raw samples](bench.json) are [Rust, K] in nanoseconds per batch. A zero in
a single-arm run denotes an unmeasured column. Median paired times were
205,239,833 ns and 822,251,708 ns. Separate high-water marks were 1,966,080
and 1,998,848 bytes for the whole process. The shared host, allocator
reuse and ABI overhead limit what these results establish. Keep shipping Rust.

## Verification

The [run](evidence.json) matched 1,000,000 native comparisons. Its 49
K tests passed on optimized native, forced-check sanitizer and Pilot
builds and on Wasm. Lean approved 82 sites and left 51
runtime checks. The sample rejected 3 kmutate faults. Separately,
[paired witnesses](mutations.json) rejected 6 targeted changes.
These counts include the linked K dependencies. They give no exhaustive
mutation guarantee.

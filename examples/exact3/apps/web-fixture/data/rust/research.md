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

The [run](evidence.json) matched 1,000,000 native comparisons. All 49
tests passed on optimized native, forced-check sanitizer, Pilot and Wasm
builds. Lean approved 82 sites and kept 51 runtime checks.
The [sweep](sweep.json) rejected 3 sampled faults and the [targeted
pairs](mutations.json) rejected 6 changes. Each of the 2
native result challenges changed the observed outcome. These counts
include linked K dependencies and exclude the foreign host.

The standalone C interface matched 1,000,003 requests including 93,982
refusals. The reference is the original lib.rs compiled as a cdylib.
Both modules run metadata, activation, malformed messages, all tag bytes,
Unicode, bad arity and unknown source cases. Each comparison checks
the return code and the published bytes, including retained replies on
failure. The check rejects a changed query through exact_logic_call.
The exported macro now comes from the K logic/abi owner. The host lends
foreign memory and owns opaque pointer boxes. The module's public wire
limit is 16 MiB. The session and codec build adds 1,219 approved and 260
residual sites, including shared code already counted in the query.

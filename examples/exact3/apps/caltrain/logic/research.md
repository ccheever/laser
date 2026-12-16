# Caltrain module

The declaration selects the data owner and a second draw entry. The absence
of the optional stateless argument means the exported flag is zero even
though the schedule data has no fields. K binds ct_query and ct_draw and
uses labi_export for pointer and size admission. The ABI and data code come
from the existing ports. The foreign host retains its raw pointer boxes.
The probe measures 100,000 version and state-policy reads. It does not measure
drawing or end-to-end wire dispatch. Rust can inline the constant answers.

A first mutation suppressed the op 1 branch. Every version of that
vector used a zero session, so the default arm produced the same flag.
A nonzero slot now checks that the declaration overrides the default.

## Baseline

[Raw samples](bench.json) are [Rust, K] in nanoseconds per batch. A zero in
a single-arm run denotes an unmeasured column. Median paired times were
104,375 ns and 715,375 ns. Separate high-water marks were 1,900,544
and 1,900,544 bytes for the whole process. The shared host, allocator
reuse and ABI overhead limit what these results establish. Keep shipping Rust.

## Verification

The [run](evidence.json) matched 1,033 native comparisons. All 11
tests passed on optimized native, forced-check sanitizer, Pilot and Wasm
builds. Lean approved 471 sites and kept 201 runtime checks.
The [sweep](sweep.json) rejected 3 sampled faults and the [targeted
pairs](mutations.json) rejected 3 changes. Each of the 1
native result challenges changed the observed outcome. These counts
include linked K dependencies and exclude the foreign host.

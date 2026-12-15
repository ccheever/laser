# Core cost port observations

The first slice uses the unmodified grid module at its original binary64
width. Fractional units necessarily fit a signed 64-bit truncation.
Adjacent integers give exact dyadic bounds, so this needs no floor,
ceil or fract library calls. Signed zero, NaN and infinities matter.
Fourteen three-arm tests passed and the inverted integral guard failed.
No heap is needed for classification. Whole-scene comparison and the
Rust call boundary have separate costs. Shipping Rust remains in place.

## Sources and baseline

Snapshot 005 supplies strict UTF-8 validation, search and decimal support.
engine/cost supplies its byte writers and law. The modules list joins
unmodified files because ec_put and ec_uint are private. Each source step
validates before writing. Press replaces the first occurrence, all other
modes require exactly one. The harness includes the pinned source unchanged.
Two grid mutations survived until a zero core against NaN and a saturated
integer against infinity exercised the finite guard. baseline.txt records
process peaks (including startup) and raw timings for the initial grid
corpus before those two extra cases. Both loops allocate only the common
input array before timing. Timings include the generated ABI on the K side.

## Drivers and judgment

The host adapter forwards the ordered effect requests to the real generic
Engine, including consecutive and repeated turns. K selects the work and
bracket sequence. Host closures still bracket composite operations, collect
sample state, project typed scene sides and format diagnostics. These are
partial ports. Cargo's cache can reuse one workspace's library for another
one with the same name and older sources. The adapter now has a distinct
feature and the oracle uses a separate Cargo unit. Discard earlier results
from before this separation.

The observer builds a second copy of tests/judge.rs as an example to
intercept both judge callbacks, keeping the real crate unchanged. Its
27 distinct four-size groups give ordered bracket errors. Pilot compares
the error class, size and attempt. The native adapter also compares text
and duplicates, including floating ratios. The bulk bound specializes
the Rust power of twelve to exponent one because each adjacent ratio is
exactly ten. No general power function is needed. The Rust Notes match
runs against a recorder as well as both actual engines. The recorder
checks order and payload selection. The engine run checks lines, URLs
and frame verdicts. Pilot checks body fingerprints through ten rows,
native replay extends to ten thousand. Hash collisions remain possible.

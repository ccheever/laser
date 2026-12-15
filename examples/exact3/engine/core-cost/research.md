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

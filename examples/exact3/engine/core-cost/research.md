# Core cost port observations

The first slice uses the unmodified grid module at its original binary64
width. Fractional units necessarily fit a signed 64-bit truncation.
Adjacent integers give exact dyadic bounds, so this needs no floor,
ceil or fract library calls. Signed zero, NaN and infinities matter.
Fourteen three-arm tests passed and the inverted integral guard failed.
No heap is needed for classification. Whole-scene comparison and the
Rust call boundary have separate costs. Shipping Rust remains in place.

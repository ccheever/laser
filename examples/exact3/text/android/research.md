# Android shaping port study

The cluster column alone gives a scalar-slice interface with no glyph ABI
assumptions. The first 24 vectors included empty, singleton, equal,
reordered and seeded inputs in both directions. All three builds agreed
and rejected reversing direction. This does not yet test host offsets.

# Conditional key encoder oracle

[observed] This systems-profile example implements the conditional codec of
LLP 0001.002 §17.2. Tags order Null, Bool, Int, String. Integers use big-endian
two's-complement bytes with the sign bit flipped. UTF-8 strings escape zero as
`00 FF` and terminate with `00 00`; concatenated atoms encode tuples.

`tests.lsr` contains hand-computed byte cases for signed extrema, -1, 0, 1,
empty strings, embedded zeros, prefixes and Unicode, plus roundtrip, ordering,
tuple-prefix and malformed-input assertions. They remain independent of
compiler output.

[observed] `laser check examples/key_encoder` passes after explicitly casting
the shift count to `i64`. `laser test examples/key_encoder` passes all four tests,
including recorded bytes, roundtrips, ordering and malformed-input rejection.
The CLI integration suite also runs this complete oracle.
`laser run examples/key_encoder` correctly reports no main function; this
example is a library with test entry points.

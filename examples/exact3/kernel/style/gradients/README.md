# Gradient grammar and placement

Run ./check.sh in this directory using the same environment as
the parent. The [entry points](NOTES.md) implement the active
subset of the [parent inventory](../README.md). For a focused
sweep repeat the following command from the parent for every
file in SOURCES.txt.

```
kmutate gradients/grammar.lsrk --root . --run 'python3 -B gradients/oracle/run.py'
```

K controls layer and mask limits, UTF-8 splitting, unsupported
function detection, directions, conic angles, positions, extent
and radius selection, placement of interpolation clauses, color
text requests, position validation, errors, stop fix-up, geometry,
premultiplied ramps and size-dependent placement. The original
schema provider computes a line. The color provider parses the
interpolation method. The shared math comes from base 007.

Rust presents the public gradient and stop vectors, binds the
Wasm link, dispatches each color request, drives appearance and
wide lookups, resolves and interpolates colors and writes CSS
and wire text. During microscopic repetition it supplies the
requested resolved ramp. K publishes both fixed colors, the
positions and the interpolation policy in publish.lsrk.
The callback trace carries the exact joined token and the status
returned by the original color owner. The K replay compares that
token before consuming the status.

The fixed oracle checks both image and mask results, diagnostic
bytes, placement geometry, stop units, interpolation modes, color
request order, transparent neighbors and placement panics.
Original tests include the patch reader and writer in the style
suite. The seeded generator compares one million inputs per entry.
The math reference uses libm 0.2.16. Platform differences are
reported by call with the maximum ULP distance, with NaNs compared
by class. Positions and geometry otherwise retain all binary32 bits.

The Rust harness has 615 lines and the adapter has 321 lines.
They share another 73 lines of ABI conversions. None count as K.

# Native host experiments

## Held metrics

The oracle runs the fixture from held.rs with a recording call at the
three original sites. Additional images exercise both sides of each
clipping predicate, odd widths, exact percentile thresholds, a trailing
byte and a saturated dimension product. A malformed input returns a
status to the adapter before publication. Rust panics at its public
boundary. K uses the input ABI's u32 length, so images spanning more
than 4 GiB need a segmented interface. The nonnegative integral
histogram sum can be compared with the unrounded quantile threshold.
The bin round uses the fractional remainder to avoid double rounding.

The first comparison is isolated. The Rust harness compiles the exact
function and record extracted from the pin. This avoids charging a GPU
build to the arithmetic workload but misses crate integration. The
histogram occupies 1,024 bytes of automatic storage in K and 2,048 in
Rust. Each ABI call returns eight words in caller storage. Neither
algorithm uses heap allocation. The benchmark alternates order with a
second Rust measurement per pair, retaining warmup and noise. It cannot
establish parity on a shared machine.

## Host ownership

The source adapters must keep graphics objects, OS handles, platform
callbacks and Rust trait objects on the threads required by their APIs.
See coverage.csv for behavior that has yet to move. No dependency
stand-ins in the metric implementation.

[Measured samples](oracle/bench.csv) give median 67.8 ms Rust and
492.1 ms K per 100 images. The second Rust run ranges from 26 to
174 ms. All 11 output comparisons agreed.

## Save and picture bytes

K checks the save signature and both little-endian lengths before
publishing three offsets. It accepts a suffix, matching the source.
PNG output streams filtered scanlines directly into stored blocks,
uses Adler-32 over the filtered bytes and base 005 checksum.lsrk for
IEEE CRC-32. The size query precedes allocation in the Rust carrier.
The first replay passed 93 tests across the three engines including
short buffers. Large block transitions require a separate native test.

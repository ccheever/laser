# Asset bake experiment

## Measurement rule

The first workload is the exported Adler-32 function over the same 64 KiB
byte stream in both implementations. Measure 128 calls per sample including
result comparison and native K ABI guards. Discard one warmup pair, alternate
order and retain nine pairs plus a Rust repeat for noise. Compare paired
times descriptively. This small standalone run cannot demonstrate parity
for a bake. There is one shared 65,536 byte input, a scalar result, no heap
allocation inside either kernel and no history buffer in this computation.

## First slice

The test encoder's dynamic 1 by 64 image and hostile-stream scanlines,
plus seeded and maximum bytes around the reduction interval, gave 23
matches in Pilot, optimized native, forced checks and wasm32. Mutating the
second accumulator failed replay. Lean kept five runtime checks including
the loop cursor and checked accumulators. The first run linked the rlib
from the ongoing stock cargo test build. The regular check requests that
library explicitly with cargo build.

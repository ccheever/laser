# Resource ownership study

## Frame observation and hashing

The unmodified debug tests ran on Apple hardware. In a separate scratch copy,
an entry probe before validation calls the original private draw counter on
each frame. It records the command projection and every index size, including
the otherwise unreachable inputs in refused frames. [Frames](oracle/frames.tsv)
retain the submitting test name. Full payloads, native side effects and
pixel assertions stay with the unmodified integration tests. The projection
collapses unrelated commands and does not test rendering by itself.

[Raw pairs](oracle/baseline.csv) alternate order on 11 seeds. Median elapsed
time for 100,000 128-byte key updates was 24.15 ms in optimized Rust and
35.92 ms in K including the generated binding. Results agreed. Both used one
borrowed 128-byte input and an eight-byte accumulator. The counting Rust
allocator observed no allocations in the loops. It cannot see direct C
allocations. K uses scalar operations and slice reads here. Shared-host
noise and a single microbenchmark prevent a performance claim.

K uses fixed-width counts and byte lengths (LLP 0041.004, Conversions).
The directory and layout graph examples guided the split of retained values
from slots and the reserve-before-publish rule. No private copies of those
algorithms replace the shared Metal directory. See LLP 0041, Parallel handoff,
and LLP 0037, Results and decisions, for the case for separate output oracles.

## Indirect passes

A five-word K loan holds three lengths, the live count and the lazy pipeline
flag. A successful removal moves the last length just as the retain loan
moves the last native buffer. A release clears idle storage without
invalidating a loaded pipeline. The resources owner needs no pointer or
stored closure. The dispatch scan has six words. Its two output words match
the repr(C) parameters observed by a spy on the original command loop.
The standalone oracle substitutes load success and retained identities
for the SDK. The native suite also checks actual readback, bypass, pool
reuse and timing. The first integrated slice passed all 15 assigned cases,
247 Metal and 60 painter tests in total with 5 and 7 ignored respectively.

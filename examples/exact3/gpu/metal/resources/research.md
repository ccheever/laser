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

## Descriptor decisions and staging

A scratch unit in the original module reads the numeric SDK values from all
six conversion functions and inspects real sampler descriptors. For
SampleCount the Rust discriminant is the ordinal. The wire values are 1, 2
and 4. [SDK observations](oracle/sdk.txt) keep these separate. The oracle
also isolates the original flush and allocation-fault logic, mask conversion,
depth condition and binding sort. K sorts a permutation of the validated
unique bindings. This uses two additional u32 arrays. Library selection
lends a sorted key projection to the shared exact and fallback searches.
It adds a linear scan and a temporary 64 bytes per registered variant.
No claim of parity with the original BTreeMap lookup.

One intermediate overlay removed appended bindings while replacing enum
functions. Rustdoc reported E0433 for gm_owners. A shared Cargo target
also linked an observation build into pacing, where the unnamed thread
panicked at indirect.rs:197. Preserve the appended modules and use a
distinct target for each tree. Disregard all earlier integrated counts
until confirmed on the isolated targets.

## Retained slots and encoder sequencing

The K object row is published before disposing of a displaced retain.
Detachment returns the old token and invalidates the row before the host
takes the value. The token is slot plus one. Zero is reserved for nil and
the key still admits index zero. The command adapter holds a synchronous
encoder loan until K requests end. The request carries a device generation
and local ticket. The protocol discards a stale reply without advancing.
A driver error stops the sequence. Completed scratch reservations stay
with transfers even when pipeline or encoder creation fails.

The standalone release build and the joined graph share the frozen schema
by import. The wasm32 K replay passed the same 111 tests. The separate
sweep in [mutations](oracle/mutations.tsv) rejected 39 of 40 edits. The
remaining tie cannot occur between distinct command positions. The sweep
includes syntactic rejections. The hand-selected semantic mutations must
each fail at least one test.

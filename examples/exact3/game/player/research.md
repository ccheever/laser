# Port study

Primary microbenchmark uses the same seeded scalar inputs and checksums across optimized implementations. Alternate order and retain elapsed nanoseconds and process peak RSS. No adoption claim.

First slice covered stretch only. See oracle/bench.txt for eleven pairs of 100000 calls and combined process memory. These scalar paths allocate no heap. Boundary overhead is included. The differential harness follows game/collide with separate regenerated vectors per crate.

## Playback

K controls the mixer requests, resynchronization budget, hold and shrink decisions, tick completion, fades, gain, planar samples, SipHash updates and interleaving. The host executes mixer and ledger operations and holds the frame buffers. The unchanged data digest and music tick and mix code are joined with the local records. These records include floats and nested digest state, outside the plain integer import profile.

The realtime ring uses 32 fixed 65536-byte slots instead of 4096 bytes initially per slot. This costs about 1.875 MiB more initial payload capacity. Its callbacks passed the Rust allocation checks. Ordinary BatchQueue storage and drain still use VecDeque under the host mutex. MusicScheduler and its queue factory remain foreign. The unmodified integration suites include the seeded stalls, late starts, large ticks, clipped music, route changes and allocation laws. The small differential set covers only stretch, admission, empty sample counts, gain validation and stream generation. The fast compile-time negative control is absent in the overlay. No full-crate rung 3 claim.

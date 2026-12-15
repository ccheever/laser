# Clipboard port study

The first slice uses Base snapshot 005 checksum.lsrk unchanged. The Rust
harness feeds the shared PNG chunk type and payload pairs, empty input,
the full byte alphabet and seeded inputs through the original CRC function.
The native optimized, sanitizer, Pilot and wasm32 replays match all 21
distinct cases. Changing the polynomial family fails the comparison.
The macOS 27 SDK caused an lld TAPI error during the first native link.
The driver uses the schema lane's installed SDK discovery for macOS 26.

The second slice preserves PNG refusal order, including a bad CRC on stripped
metadata, the length overflow case and the actual four offending bytes. The
schema comparison checks all serialized fields and ordering. K holds the
declaration in ROM. The Base 005 byte helpers and schema wire writer are
vendored unchanged. Door and doubles interface sources are preserved for
reference. The external ModuleDoor and Reducer trait remain Rust callers.

The initial CRC baseline (oracle/baseline.json) returned identical checksums
over 7 pairs. Median elapsed time was 92.64 ms for Rust and 100.08 ms for K.
Both median peak process RSS readings were 2,064 KiB. Pair order changes the
winner. Shared load and whole-process RSS limit interpretation.

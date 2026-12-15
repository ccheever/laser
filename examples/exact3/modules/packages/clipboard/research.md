# Clipboard port study

The first slice uses Base snapshot 005 checksum.lsrk unchanged. The Rust
harness feeds the shared PNG chunk type and payload pairs, empty input,
the full byte alphabet and seeded inputs through the original CRC function.
The native optimized, sanitizer, Pilot and wasm32 replays match all 21
distinct cases. Changing the polynomial family fails the comparison.
The macOS 27 SDK caused an lld TAPI error during the first native link.
The driver uses the schema lane's installed SDK discovery for macOS 26.

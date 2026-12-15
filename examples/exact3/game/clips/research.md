# clips experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A mutation counts only when a parity test fails. The build uses the installed 26.5 SDK to avoid an lld parser failure on the 27.2 SDK. The local archive is generated with llvm-ar because Apple ar rejects rcsD.

## Measurement rule

Run six alternating pairs of one million calls to the name-to-id function over four fixed UTF-8 names. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

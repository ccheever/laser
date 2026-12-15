# clips experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A mutation counts only when a parity test fails. The build uses the installed 26.5 SDK to avoid an lld parser failure on the 27.2 SDK. The local archive is generated with llvm-ar because Apple ar rejects rcsD.

## Measurement rule

Run six alternating pairs of one million calls to the name-to-id function over four fixed UTF-8 names. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Clocks, markers and springs

K implements the fixed-point cursor with a pair of u64 words. Reduction in four 16-bit steps preserves the phase beyond tick 2^48. The event API returns an unpublished prefix on a short output loan. It has no world access. Independent Rust vectors compare the marker order at both ends and repeated ticks, captured single-run phases and fade weights. The Rust gameplay path still applies root motion and pushes events.

The spring uses the unchanged math port for deterministic exponentials and sine/cosine. K computes the low fraction of a turn before rounding the product. It owns all three damping regimes, the phase anchor, energy checks, retarget, and both seeded evaluation paths. Comparison covers 213 spring inputs including large exponents, before-start reads and nested refusal codes. The partial adapter removes the spring calculations, retains Rust's Data and error types and links generated FFI through a separate private package. The math vendor generates shader definitions from the pinned core sampling macro in scratch. No local replacement for shader arithmetic is needed.

Seven groups passed, 14 mutations failed as required and 99 active clips tests passed through this adapter. The first dependent (clips-indexed) had no tests. Asset-bake exercises the clips API, with 112 active tests passing and one Bun pin failure. The scene lane observed the same host mismatch.

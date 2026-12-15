# clips experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A mutation counts only when a parity test fails. The build uses the installed 26.5 SDK to avoid an lld parser failure on the 27.2 SDK. The local archive is generated with llvm-ar because Apple ar rejects rcsD.

## Measurement rule

Run six alternating pairs of one million calls to the name-to-id function over four fixed UTF-8 names. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Clocks, markers and springs

K implements the fixed-point cursor with a pair of u64 words. Reduction in four 16-bit steps preserves the phase beyond tick 2^48. The event API returns an unpublished prefix on a short output loan. It has no world access. Independent Rust vectors compare the marker order at both ends and repeated ticks, captured single-run phases and fade weights. The Rust gameplay path still applies root motion and pushes events.

The spring uses the unchanged math port for deterministic exponentials and sine/cosine. K computes the low fraction of a turn before rounding the product. It owns all three damping regimes, the phase anchor, energy checks, retarget, and both seeded evaluation paths. Comparison covers 213 spring inputs including large exponents, before-start reads and nested refusal codes. The partial adapter removes the spring calculations, retains Rust's Data and error types and links generated FFI through a separate private package. The definitions in definitions.lsrk are a committed expansion of the pinned core sampling macro with the vendored math shader expander. No local replacement for shader arithmetic is needed.

Seven groups passed, 14 mutations failed as required and 99 active clips tests passed through this adapter. The first dependent (clips-indexed) had no tests. Asset-bake exercises the clips API, with 112 active tests passing and one Bun pin failure. The scene lane observed the same host mismatch.

## Curves and validation

The two curve readers now use one K binary search. The callback driver receives the
next index from K, and a packed key reader is available without a callback. The K
rotation mean uses six Jacobi sweeps. Test input comes from the original key builders
in tests/common/key_forms.rs, including every prefix size, all eight positions,
the invalid weights and fourth-entry guard. The ordinary three-build comparisons
also compare each sampled value before blending. The adapter runs these same tests
through the indexed reader. It converts records but does no interpolation.

A signed-zero difference in space weights showed up only with bitwise comparison.
Using <= 0 in the clamp fixes it. Checking only the innermost refusal code missed a
mutation of the bisection threshold. The replay now compares the exact two binary64
arguments as well. A pending half per binary64 exponent fits the bounded K stack.
The projected overlap of clip building and the data codec remains unported.
The adapter still owns allocation for large noncontiguous point arrays.

## Mixed clocks and typed failures

The mixed clock uses two u64 words. K retains the remainder over its previous
denominator, converts it when the weights change, folds exact seams and maps
travel to each clip. The Rust adapter still performs the loop over winning
markers and root channels. The oracle follows 240 steps, changing weights on
each step, at both extremes of the signed rate and near the maximum length.
Normal samples compare both clip positions and the saved fraction. Native
fault switches are exercised by the adapter tests. The K check does not
assert every private remainder bit directly.

The delivery encoder stores a nibble per argument in the K signature table,
using the unchanged data codec for tagged scalar fields. All 45 original
constructors run in the oracle, including 11 typed panics caught at their
boundary, and the K output agrees with Refusal.write. It accepts already
encoded child bodies and does not own the host panic machinery or the
development sentence formatter.

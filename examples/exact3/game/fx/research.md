# FX port study

Division uses the high-word remainder and consumes five more bytes. This keeps
the low quotient and phase without u128. Compare 200,000 alternating quotient
and remainder calls, varying both words and divisor. Alternate order for ten
pairs, including cold calls. Measure the whole loop with black-box inputs
and checked checksum, including the K ABI. Both kernels use scalar temporaries
and zero heap allocation. No integrated performance claim.

The 120 laws tuples plus 64 seeded inputs matched in all three arms for
both answers. Replacing hi with lo failed. All three variable-divisor
checks remain. See oracle/bench.csv for raw samples. Rustc needed Cargo's
per-package output directories here in addition to release/deps.

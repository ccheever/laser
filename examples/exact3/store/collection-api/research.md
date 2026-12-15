# Collection API study

[observed] Stock workspace resolution stops at
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
A smaller workspace using the same Rust sources passed 15 unit, 12
origin, 17 packet and 25 source tests. No fetch was needed.
The installed Rust toolchain splits rlib and rmeta. Passing both to rustc
resolved the initial "only metadata stub found" linker error.

[observed] The rollback slice uses scalar inputs and stack records only.
All 10,000 seeded comparisons, one three-arm test and one Wasm replay
passed. Lean approved 7/7 sites. An exclusive upper bound failed the
same test on all arms. The error payload reuses both input versions.

[inferred] Measure repeated version checks and a data-dependent collection
workload in release mode. Alternate Rust and K, check all outputs, report
elapsed samples and memory without a replacement claim.

# bench experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A mutation counts only when a parity test fails. The build uses the installed 26.5 SDK to avoid an lld parser failure on the 27.2 SDK. The local archive is generated with llvm-ar because Apple ar rejects rcsD.

## Measurement rule

Run six alternating pairs of one million calls to scramble. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Laws and boundaries

Six parity groups cover 590 cases or packed rows, including the full 60-cell matrix, sparse joins, small partial pages and empty inputs. Eight seeded edits failed. The original six laws also pass in a scratch clone with nine bodies redirected, including both page laws, membership and movement. This exercises the large workloads with actual world counters, including the three fault cases. The Rust simulation, measurement loops, checkpoint queue, payload copies, query iteration and formatting are still present. No dependent of bench exists at this pin. This evidence cannot establish rung 3.

A checked u64 product introduced __multi3 on Wasm. For gb_moves the operands are widened u32 values. For page charges, pages times rows is bounded by entities plus rows and rows times pages divided by 64 satisfies the analogous bound. Explicit wrapping multiplication therefore loses no high bits. For replay the Lean cutpoint check rejected indexing derived from data.len divided by a record stride. A cursor with an explicit remaining-byte check worked.

## Workload comparisons

The journal now writes old rows and full promoted pages into a caller loan.
A short loan returns a failure and an unpublished prefix. The 48 workloads
compare charges with a real warmed Journaled and check the stored word ranges
with distinct synthetic data. The page copy comparison does not inspect
uninitialized Rust padding. The adapter uses K for first-write decisions
and cadence, while Rust still owns the captured payloads and Sim operations.
The sparse K query matches 32 stock world sums before and after a write and
compares structural counts to the law. The full-size tests use real Rust
queries. The timer asks the host to run and time a call, one sample at a
time. Differential checks count those invocations and the empty minimum.
The deterministic reduction uses synthetic elapsed times because two clock
readings cannot be expected to match bit for bit. The verdict comparison
includes ties, infinity and NaN.

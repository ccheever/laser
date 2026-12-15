# bench experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A mutation counts only when a parity test fails. The build uses the installed 26.5 SDK to avoid an lld parser failure on the 27.2 SDK. The local archive is generated with llvm-ar because Apple ar rejects rcsD.

## Measurement rule

Run six alternating pairs of one million calls to scramble. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Laws and boundaries

Six parity groups cover 590 cases or packed rows, including the full 60-cell matrix, sparse joins, small partial pages and empty inputs. Eight seeded edits failed. The original six laws also pass in a scratch clone with nine bodies redirected, including both page laws, membership and movement. This exercises the large workloads with actual world counters, including the three fault cases. The Rust simulation, measurement loops, checkpoint queue, payload copies, query iteration and formatting are still present. No dependent of bench exists at this pin. This evidence cannot establish rung 3.

A checked u64 product introduced __multi3 on Wasm. For gb_moves the operands are widened u32 values. For page charges, pages times rows is bounded by entities plus rows and rows times pages divided by 64 satisfies the analogous bound. Explicit wrapping multiplication therefore loses no high bits. For replay the Lean cutpoint check rejected indexing derived from data.len divided by a record stride. A cursor with an explicit remaining-byte check worked.

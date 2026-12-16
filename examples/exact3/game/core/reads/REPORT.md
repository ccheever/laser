# Game core reads audit

The third independent audit confirmed all six coverage rows and
the repairs from the earlier reviews. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
maps the new mutation, evidence and panic location findings to the
checks that cover them.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3, source complete | 1 | 425 |
| 3, tests replayed | 5 | 1,138 |
| 0, 1, 2 or 4 | 0 | 0 |

The six assigned files have 1,563 lines by wc -l. The assignment's
1,569 counts one extra terminal line per file.

## Verification

The full check used compiler 3214567e and Rust 1.100.1 on Linux x86-64
in a clean archive at 96a631cf54. File names and hashes were unchanged
afterward. The [receipt](evidence.json) records the exact pins, compiler
and Lean checker hashes, commands and measured counts.

- Both standalone targets built with RUST_TREE unset. Lean approved
  210 of 346 sites with 136 residual on each. The combined core build
  passed on both targets with 7,409 of 13,317 approved and 5,908 residual.
  The combined Wasm module exported all 881 public functions.
- All 50 tests passed on optimized native code, sanitizers and Pilot.
  Node matched 537 snapshots across 11 batches and 252 predicates.
  Rust and K returned identical bits for 1,000,022 durations.
  The paired harness also checked all 36 pairs of six full-width
  identity stamps.
- Stock and adapted core passed release wasm32 compilation checks.
  The linked Rust tests ran natively. Core passed 887 tests with 19
  ignored by default. Drift passed 16. The 24 active assigned cases
  matched stock output. The other two passed separately in release.
- The adapted probe matched all 48 boundary observations and the entire
  recorder trace. The check rejected 30 of 30 binding bypasses and
  116 of 116 named K mutations.
- The separate kmutate sweep rejected 157 of 161 changes with zero
  timeouts. Its nonzero exits reflect four [equivalent changes](mutation-survivors.tsv).
  The [raw results](mutation-results.tsv) include new runs for read
  and recorder. The three unchanged files retain the earlier sweep
  under 91ed8193. [Sweep pins](mutation-pins.tsv) identify each run.

## Ownership and limitations

K owns observation order, target selection, mask growth and indexing,
contraction and overflow decisions, deduplication, wake, retry, abort
and diagnostic layout. Rust supplies backing storage, enum transport,
typed provider guards and identity pins. It forwards fields to the
caller's formatter. On a missing required row it repeats the failed
lookup through Store::require so the hook sees the provider location.
The probe compares that exact location and checks K's diagnostic wording
independently. World, Store, Tree and Frames remain separate providers.

The Wasm runtime test executes K in Node. The Rust Wasm check stops at
compilation. I could not test macOS arm64 on this host. There is no
remaining implementation blocker for the reads group.

## Performance

The release rerun missed the 7.68 ms target at 34.26 ms. Rest and
unread met their targets. The paired before benchmark counted 90,000
hits on each side in all nine rounds. Median times were 1.70 ms for
Rust and 7.00 ms for K. Peak combined RSS was 22,692 KiB.
The timings vary widely under shared load. [research.md](research.md)
records the measurements, earlier stock misses and initial failures.

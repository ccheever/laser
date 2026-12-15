# Game core reads audit

I fixed the findings from both reviews. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
maps the findings to the new tests and records the failures before the
fix. The coordinator's independent follow-up is pending.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3, source complete | 1 | 425 |
| 3, tests replayed | 5 | 1,138 |
| 0, 1, 2 or 4 | 0 | 0 |

The six assigned files have 1,563 lines by wc -l. The assignment's
1,569 counts one extra terminal line per file.

## Verification

The full check used compiler 91ed8193 and Rust 1.100.1 on Linux x86-64
in a clean archive at 866ee733d. File names and hashes were unchanged
afterward. The [receipt](evidence.json) records the exact pins, compiler
and Lean checker hashes, commands and measured counts.

- Both standalone targets built with RUST_TREE unset. Lean approved
  198 of 334 sites with 136 residual on each. The combined core build
  passed on both targets with 6,732 of 12,238 approved and 5,506 residual.
- All 45 tests passed on optimized native code, sanitizers and Pilot.
  Node matched 537 snapshots across 11 batches and 252 predicates.
  Rust and K returned identical bits for 1,000,022 durations.
- Stock and adapted core passed release wasm32 compilation checks.
  The linked Rust tests ran natively. Core passed 887 tests with 19
  ignored by default. Drift passed 16. The 24 active assigned cases
  matched stock output. The other two passed separately in release.
- The adapted probe matched all 42 boundary observations and the entire
  recorder trace. The check rejected 30 of 30 binding bypasses and
  110 of 110 named K mutations.
- The separate kmutate sweep rejected 157 of 161 changes with zero
  timeouts. Its nonzero exits reflect four [equivalent changes](mutation-survivors.tsv).
  The [raw results](mutation-results.tsv) include the two repeated
  sweeps after adding the word wraparound and subtree boundary tests.

## Ownership and limitations

K owns observation order, target selection, mask growth and indexing,
contraction and overflow decisions, deduplication, wake, retry, abort
and diagnostic layout. Rust supplies backing storage, enum transport,
typed provider guards and identity pins. It forwards fields to the
caller's formatter and raises the selected provider refusal or panic.
World, Store, Tree and Frames remain separate providers.

The Wasm runtime test executes K in Node. The Rust Wasm check stops at
compilation. I could not test macOS arm64 on this host. There is no
remaining implementation blocker for the reads group.

## Performance

The release rerun missed the 7.68 ms target at 33.33 ms. Rest and
unread met their targets. The paired before benchmark counted 90,000
hits on each side in all nine rounds. Peak combined RSS was 24,148 KiB.
The timings vary widely under shared load. [research.md](research.md)
records the measurements, earlier stock misses and initial failures.

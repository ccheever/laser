# Kept-save verification

Seven calls in harness and migrations exercise save-check. The other cases directly invoke game core. The harness keeps the typed builders, captures bytes, ordered report data, hashes and identity completions and checks terminal statuses against the original. The overlay supplies the same Rust types over a K request loop. Belfry fails its report assertion before invoking check. No rung 3 credit.

## Completion contract

The identity words use game core's frozen GcIdentity. The merged head.lsrk reads both original and resaved identities. The replay compares each at-most-28-byte prefix with the Rust result. The host converts decode tags to the game error type for Display. Game data text handles hex and UTF-8. Snapshot 002 supplies byte comparison. The first call lends 5 + 2n words for n fixtures. Only K writes them. Effects 1 and 2 enumerate identities and registration. Effects 3 through 8 load and compare the ordinary and reported worlds. Effects 9 through 14 invoke the drive and check the new hash, target, save and second load. The caller must complete each effect once. The request names the live fixture, so the game retains its callback and all typed Sim values. There is no cancellation API. The adapter drops its loans and handles at exit.

LoadReport is a pair of ordered vectors of unsigned fields with derived Debug and Eq. The bridge passes Debug bytes for both reports, preserving order, all counters and the development-only visited field. K compares those bytes, chooses the first failure and renders the outer diagnostic. This representation depends on the pinned Debug implementation. K inspects the migrated counters after reloading. The differential generator records the maximum counter because a single nonzero value triggers refusal. Private tests inject a later nonzero counter, a pre-drive hash mismatch and a reload hash mismatch.

The 18 traces include the seven calls from the original fixtures, an empty registration and ten generated successes or short saves. A second capture pass drives typed game operations on the same fixtures, with terminal text and status taken from the unmodified crate. A non-repeatable drive would need instrumentation. The other ten test files and most migration cases exercise core directly, so their successful Cargo runs provide no K evidence for those cases. The stock and overlay Belfry runs each failed kept_second_bell_reaches_the_pinned_summit on an extra field change, id 7553442256161566905. Both include the smoke tests with --no-fail-fast.

## Additional refusal tests

Private diagnostics use lengths 159, 160 and 161 to separate fixed overhead from detail bytes. The exact loan, invalid UTF-8 detail and unrecognized error code are checked independently. The two OR operators on the capacity line are mutated separately in the full check.

## Baseline

The workload is 1,000 full runs of one plain fixture, counting successful checks including typed game calls. Six release pairs with alternating execution order in [oracle/bench.csv](oracle/bench.csv) have equal checksums. The timer covers the workload. Peak RSS covers the whole process including host initialization. Cargo release and optimized rustc are compared with Clang -O3 and contraction disabled. Shared-machine timings are descriptive.

| Engine | Median ms | Range ms | Peak RSS range KiB |
|---|---:|---:|---:|
| Rust | 131.62 | 84.94–144.62 | 9984–10752 |
| K | 133.32 | 64.64–191.96 | 9984–11520 |

## Recorded checks

[Evidence](evidence.json) records 18 Rust comparisons in one group. Optimized native, forced sanitizer checks and Pilot agreed. The WebAssembly group passed under Node. The suite rejected 17 source mutations. Lean approved 125 sites with 67 residual sites on each target, including the joined providers. Residual sites retain runtime checks. The original suite passed 46 tests and ignored one. Both stock and overlay Belfry passed five and failed one. The error appears before the public check call.

## Generated comparisons

The seeded run compared 2,000,000 results across 2 operations. Inputs are shared across related operations. [The generator](oracle/generated.rs) defines the grammar and seed. [The run log](evidence.json) lists per-operation totals, the entries reached by the original integration suites and the test binary used to reject each of 3 skipped calls.

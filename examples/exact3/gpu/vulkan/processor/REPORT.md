# Vulkan processor group

The two test paths total 2,062 Rust lines. Both have rung 2 evidence.
Rungs 0, 1, 3 and 4 each have zero rows at their highest rung.

| Rust file | Lines | Status |
|---|---:|---|
| tests/support/processor.rs | 1,342 | Partial. K owns process evidence, set order, numbering, typed validation, ranking, frequency, counters and block summaries. The test parser, renderer, frame accumulation, attempts and OS operations stay in Rust. |
| tests/support/processor_tests.rs | 720 | Replayed. All nine original tests reached K. |

## Shared records

No coverage rows were raised. Both published records and all seven
published operations are imported by record.lsrk. K now stores the
capacity lists and held-core identifiers, groups and numbers blocks,
and computes summary values from retained samples. Rust converts
typed observations and reconstructs the test return values. The
remaining responsibilities above prevent a complete claim.

## Audit results

1. K 3214567e and rustc 1.100.1 passed 100 tests on each of native O3, ASan/UBSan, Pilot and wasm32. The replay covers 63 numeric and 458 typed vectors plus 96 shared sample rows.
2. The standalone processor check passed from a Git archive on Darwin arm64 with all generated files under the target directory. Linux x86-64 remains unverified.
3. Without RUST_TREE the production K manifest built for native64 and wasm32. Lean approved 252 of 505 sites on each and retained 253 checks.
4. Stock and adapter passed the same 59 tests. All eleven entry skips and all eleven corrupted returns failed as intended. A real dependent is outstanding.
5. The ledger uses physical line counts. The run records those counts, compiler identity, Rust version and the nine original processor cases.
6. One million cases each for CPU identities, block order, summaries and typed records matched Rust. The fixed tests cover 13 diagnostic codes and 78 pairs of defect injections. Six probes passed under each combination of overflow and opposite debug settings.
7. Only record.lsrk changed in this pass. Its sweep refused 39 of 40 changes. The two unchanged files retained their recorded results for a total of 118 refusals in 120 changes. See mutation-survivors.tsv for both equivalences.

The audit benchmark median for 100,000 frequency calls was 1,204,667 ns
K and 444,334 ns Rust. Each launch peaked at 1,605,632 bytes RSS.
Keep shipping Rust.

## Blockers and handoff

The real gpu-census dependency on Vulkan is Linux-only and the processor
helpers are private to the test and example binaries. The lead owns the
dependent overlay. Live affinity, perf and procfs observations remain
unverified on this host. No rung 3 claim.

At 2eb275736a the root `./check.sh build` stopped with exit 1.

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

A separate probe with the three path corrections in NOTES.md linked
106 sources on native64 and wasm32. Lean approved 5,238 of 8,148 sites
on each. No shared type, root runner or other group's files were changed.

See the processor directory under examples/exact3/gpu/vulkan for
coverage.csv, evidence.json, research.md and the replay instructions.

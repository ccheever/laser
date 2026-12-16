# Vulkan processor group

The two test paths total 2,062 Rust lines. Both have rung 2 evidence.
Rungs 0, 1, 3 and 4 each have zero rows at their highest rung.

| Rust file | Lines | Status |
|---|---:|---|
| tests/support/processor.rs | 1,342 | Partial. K owns typed ranking, frequency and counter calculations, numeric columns and process and block validation. The test parser, renderer, frame accumulation, attempts and OS operations stay in Rust. |
| tests/support/processor_tests.rs | 720 | Replayed. All nine original tests reached K. |

## Audit results

1. K 3214567e and rustc 1.100.1 passed 84 tests on each of native O3, ASan/UBSan, Pilot and wasm32. The replay covers 63 numeric and 404 typed vectors plus 96 shared sample rows.
2. The standalone processor check passed from a Git archive on Darwin arm64 with all generated files under the target directory. Linux x86-64 remains unverified.
3. Without RUST_TREE the production K manifest built for native64 and wasm32. Lean approved 204 of 353 sites on each and retained 149 checks.
4. Stock and adapter passed the same 59 tests. All nine entry skips and all nine corrupted returns failed as intended. A real dependent is outstanding.
5. The ledger uses physical line counts. The run records those counts, compiler identity, Rust version and the nine original processor cases.
6. A million CPU identity strings and a million typed records matched Rust. The fixed tests cover 13 diagnostic codes and 78 pairs of defect injections. Four probes passed under each combination of overflow and opposite debug settings.
7. Three changed units received 40 mutations each with two jobs and the Wasm check first. The tests refused 118 and mutation-survivors.tsv explains the two equivalent changes.

The audit benchmark median for 100,000 frequency calls was 1,204,667 ns
K and 444,334 ns Rust. Each launch peaked at 1,605,632 bytes RSS.
Keep shipping Rust.

## Blockers and handoff

The real gpu-census dependency on Vulkan is Linux-only and the processor
helpers are private to the test and example binaries. The lead owns the
dependent overlay. Live affinity, perf and procfs observations remain
unverified on this host. No rung 3 claim.

At 31a620780c the root `./check.sh build` stopped with exit 1.

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

The workers group keeps those native owner files separate. The same
build in scratch with exactly the 47 manifest sources and the published
providers compiled on native64 and wasm32 with 2,818 of 4,229 sites
approved on each. The inventory issue is recorded in NOTES.md for the
lead. No shared type or other group's files were changed.

See the processor directory under examples/exact3/gpu/vulkan for
coverage.csv, evidence.json, research.md and the replay instructions.

# Vulkan processor group

The two test paths total 2,062 Rust lines. Both have rung 2 evidence.
Rungs 0, 1, 3 and 4 each have zero rows at their highest rung.

| Rust file | Lines | Status |
|---|---:|---|
| tests/support/processor.rs | 1,342 | Partial. K owns typed ranking, frequency and counter calculations, numeric columns and process and block validation. The test parser, renderer, frame accumulation, attempts and OS operations stay in Rust. |
| tests/support/processor_tests.rs | 720 | Replayed. All nine original tests reached K. |

## Results

* `./check.sh` passed on Darwin arm64. Each of native O3, ASan/UBSan,
  Pilot and wasm32 passed 73 tests. The 63 numeric and 314 typed
  vectors include the inputs of all nine processor cases. Four of the
  73 tests consume 96 projected GvSample rows.
* Lean approved 189 of 330 processor graph sites and left 141 runtime
  checks. Stock and adapter Cargo suites passed the same 59 tests.
  All nine entry bypasses were detected.
* The two new K files refused 80 of 80 seeded changes after four
  missing tests were added. The unchanged numeric file retains the
  original 38 refusals and two equivalent mutations on compiler
  2f0700f0. The new code ran on 3214567e.
* `./check.sh bench` ran twice. The repeat median for 100,000 mean
  frequency calls was 477,500 ns K and 234,792 ns Rust. Separate
  launches each peaked at 1,589,248 bytes RSS. Keep shipping Rust.
* `npm run check` passed the budget, issue and reference checks and
  22 of 22 regression tests.

## Blockers and handoff

The real gpu-census dependency on Vulkan is Linux-only and the processor
helpers are private to the test and example binaries. The lead owns the
dependent overlay. Live affinity, perf and procfs observations remain
unverified on this host. No rung 3 claim.

At 31a620780c the root `./check.sh build` stopped with exit 1.

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

The workers group keeps those native owner files separate. The same
build in scratch with exactly the 47 manifest sources and the published
providers compiled on native64 and wasm32 with 2,803 of 4,206 sites
approved on each. The inventory issue is recorded in NOTES.md for the
lead. No shared type or other group's files were changed.

See the processor directory under examples/exact3/gpu/vulkan for
coverage.csv, evidence.json, research.md and the replay instructions.

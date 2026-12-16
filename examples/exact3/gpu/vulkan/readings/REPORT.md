# Readings handoff

The 14 paths total 5,131 Rust lines. The ledger credits 8 files
(2,577 lines) at rung 2 and 6 files (2,554 lines) at rung 0. Rungs
1, 3 and 4 have no rows. Rung 2 comprises two complete source files,
four partial rows and two replayed test files. Rungs measure the
claimed portions only.

## Shared type follow-up

No row changed status. The 700-line run.rs remains partial. K now
retains launch cache requests and handles, stores numeric process and
block records, computes the busy fraction and cycle estimates and checks test
compilation return order. Driver setup, physical measurements and TSV
publication are still outside this integration. The 57-line private.rs
was already complete at rung 2 and now resolves the retained directory
and file through the shared cache type. See [the lead notes](NOTES.md)
for the additional inputs needed.

## Seven audit checks

1. The environment supplied Laser 3214567e49a7 and rustc 1.100.1.
   Both the initial and revised comparisons passed on Darwin arm64.
   The group has no f32 arithmetic.
2. A fresh archive of the staged code passed with empty compiler and
   target caches. All 85,553 files kept their digests and modification times. Fresh
   results go to `$CARGO_TARGET_DIR/vulkan_readings/evidence.json`.
   See [the recorded snapshot](evidence.json) for commands and counts.
   The three vendored base files match snapshot 007. Linux was untested.
3. With RUST_TREE unset, `./check.sh build` built native64 and wasm32.
   Lean approved 481 of 729 sites per target with 248 residual.
4. All 24 runtime bypasses failed as required, including 3 comparison,
   5 joined, 2 cache and 14 judge bindings. The 7 joined and cache
   cases also caught replaced return values. There is no rung 3 row.
5. The coverage gate checks newline counts and ownership. The launch
   tests supply all five cases' medians. Rust still parses their tables
   and checks README text, so the row is partial.
6. The checks cover unsigned sampling, NaN results, counter overflow in
   both modes, stale tickets, capacity, cleanup and diagnostic order.
   Three joined entry points matched a million generated inputs apiece.
   Each of six vendored judge entry points matched 1,000,006 inputs.
   The UTF-8 comparison ran a million inputs. See [research](research.md).
7. The three edited K files refused all 120 seeded changes on the fast
   stage. The two unchanged files retained 80 verified refusals. Three additional
   mutations failed on historical frames, reports and medians.

## Test and benchmark results

- 784 tests passed on native O3, native sanitizers and Pilot. The counts
  were 22 initial vector and guard tests, 34 cache, 91 launch, 23 frame,
  95 attempt, 6 historical frame, 15 admission and 498 median tests.
  The 243 cache, launch, frame and attempt tests passed on Wasm too.
- The initial harness passed five cases. Three joined tests passed.
  Four Unix overlay tests passed,
  including both original filesystem cases. The stock and K admission
  runs each passed 46 original cases plus the invalid reading check.
  Only 32 of those 47 cases reached a judge binding. None used a GPU.
- Nine alternating pairs matched the checksum for 200,000 span triples.
  Median times were 1.046 ms Rust and 1.614 ms K. Both processes had
  median peak RSS of 1,616 KiB. Keep shipping Rust.
- The repository gate passed, including 22 caps tests.

## Remaining blockers

- Corpus baking stops at bake_corpus.rs:37 with
  `provide the pinned validator with EXACT_SPIRV_VAL`. No pinned
  executable is supplied. The six untouched files are laps, probe,
  probe_frame, probe_models, probe_pipeline and probe_threads. They are
  Rust corpus instrumentation and test inputs for live owners.
- The Vulkan library and physical examples are gated off on Darwin.
  The gpu-census Vulkan dependency is Linux-only. The live queue,
  baked corpus, device command reader and processor counters are not
  available together. Matched quad execution and reading/run.rs still
  need that integration, including real setup, timing and TSV output.
  No crate-plus-dependent rung 3 claim.
- The top-level admission tests include Android script dry runs, lists
  and text checks with no K counterpart in this assignment. All observed
  judge records were replayed. The enclosing test file stays partial.
- `../check.sh build` fails before readings. The exact inventory
  diagnostic and the separate scratch build with corrected paths are
  in [NOTES.md](NOTES.md).

## Friction

The first Python run rejected strict zip on 3.9. The checker now explicitly
compares lengths. An early negative-control run sent a failing mutation
to the success-only report parser and stopped on AssertionError. Negative
runs now require a completed report with genuine test failures. Capture
names for expected panics needed the display suffix removed. The first
mocked launch stopped at a deliberately wrong loaded flag. Its capture
now accepts only the specific stock assertion for that input. See
[research.md](research.md) for the cache trace mismatch, initial mutation
survivors, compiler output parsing and benchmark correction.

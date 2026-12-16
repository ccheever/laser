# Readings handoff

The 14 paths total 5,131 Rust lines. The ledger credits 8 files
(2,577 lines) at rung 2 and 6 files (2,554 lines) at rung 0. Rungs
1, 3 and 4 have no rows. Rung 2 comprises two complete source files,
three partial rows and three replayed test files. Rungs measure the
claimed portions only.

## Reproduction and results

- `./check.sh` passed. See [evidence.json](evidence.json) for the
  pinned tool versions, commands, mutation inputs and test names.
- Both joined group builds passed Lean with 416 of 556 sites approved
  and 140 residual on each target. These include imported providers.
- 711 tests passed on native O3, native sanitizers and Pilot. There
  were 20 initial vector tests, 29 cache, 86 launch and fixture,
  11 frame, 46 process, 6 historical frame, 15 admission and 498
  median tests. The 172 cache, launch, frame and process tests also
  passed on release wasm32 under Node.
- The five original group harness tests passed. The cache overlay
  passed two original filesystem tests plus its recording test.
  The admission suite passed 46 on stock and 46 with the K judge,
  including Rust-only controls. No count here is a live GPU test.
- Four new K files refused 160 of 160 sampled mutations. The unchanged
  readings.lsrk campaign retains its 40 of 40 under 2f0700f0. All
  three entry bypasses and three judge or median mutations were detected.
- `./check.sh bench` matched the digest on nine alternating pairs.
  Median times for 200,000 triples were 1.215 ms Rust and 3.392 ms K.
  Both processes had median peak RSS of 1,616 KiB. Keep shipping Rust.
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
  diagnostic and the separate manifest-only compile are in
  [NOTES.md](NOTES.md). The latter is no substitute for the full gate.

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

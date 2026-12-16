# Vulkan corpus handoff

The corpus group owns test inputs, with no production entries in join.txt.
Only two input files meet the replay criterion. Leave shipping Rust in place.

| Highest rung | Files | Physical Rust lines | Result |
|---|---:|---:|---|
| 0 | 4 | 1,971 | Build hook, shader bake and two live suites blocked |
| 1 only | 0 | 0 | No build-only claims |
| 2 | 2 | 1,129 | fixtures.rs and generated_frames.rs replayed |
| 3 and 4 | 0 | 0 | No driver integration or independent audit |
| Total | 6 | 3,100 | All assigned paths accounted for |

## Results on Darwin arm64

[Evidence](evidence.json) records both pins, host, toolchain and commands.

- Nine native Rust differential tests submitted 29,190 frame inputs
  containing 1,037,300 commands to K. This includes source and keyed
  versions of 14,391 generated frames from 4,097 seeds, the 37 fixtures
  with 42 frames in each representation, fallback and fault variants,
  38 gallery scenes, device, render and compute cases. Shared device
  validation agreed on 28 refusals, including error text and index.
  The draw-state suite's Vulkan-specific checks remain untested.
- The classifier received 29,190 calls. The queue saw 42,375 reap calls
  and 42,375 fault publication calls. The shader provider answered 4,234
  calls. Ordered vectors preserve duplicates. The three-arm comparison
  uses 8,671 distinct work projections, 781 queue loans and 26 shader
  inputs including empty text. The 126 tests passed on optimized native,
  ASan/UBSan, Pilot and wasm32. Native Lean approved 964 of 2,143 sites.
  The other 1,179 retain checks. The wasm32 replay approved 293 of 374.
- Eight independent entry bypasses and four changes to K decisions were
  refused. The [measurement](bench.json) has twelve paired samples.
  Prepacked K took 2.34 times the Rust time at the median. Including
  conversion with a reused buffer took 3.52 times the Rust time. Noise
  and missing integrated measurements rule out a parity claim.
- No pixel comparisons ran. The fixture inventory requests 6,697,686
  readback bytes. The queue probes use injected completion statuses,
  retirement counts and ordered fault identities. See [ownership](README.md)
  and [research](research.md) for their limits.

## Blockers and unsuccessful runs

- The real Cargo corpus feature check exits 101 at
  tests/support/bake_corpus.rs:37:32 with
  `provide the pinned validator with EXACT_SPIRV_VAL`. The required
  SPIRV-Tools v2025.1 executable is unavailable. No replacement validator
  was used. build.rs and bake_corpus.rs remain Rust oracle support.
- Vulkan src/lib.rs excludes this target. The stock library list printed
  `0 tests, 0 benchmarks`. The gpu-census Vulkan dependency is Linux-only.
  Live corpus.rs and generated.rs need the same supported adapter for
  Vulkan and wgpu, with the Khronos layer for validation. The queue still
  lacks submit and poll. The lead owns the final dependent overlay.
  Real reply order, image bytes, native barriers, teardown logs, registration,
  counters and injected driver errors remain outstanding. No pass is
  claimed for the 16 tests declared in corpus.rs or the 12 in generated.rs.
- During expansion the original classifier-only vector reader stopped at
  `AssertionError` on the first queue row. It now reads both formats.
  Cargo initially reported `error[E0463]: can't find crate for
  exact_gpu_ring_fixture`. The harness uses the dependency directories
  from Cargo JSON. The first manifest join reported
  `[LSR0102] unknown K function` for base_compare and base_validate.
  The hash provider now takes only its byte helper dependencies. All
  three issues were fixed and retested.
- The lane brief forbids reviewers and remote calls. Astra 6.3, Fable and
  Neon were not convened. No performance adoption or review credit is claimed.

## Reproduction checks

The default ./check.sh regenerated both archives byte for byte. Running
./check.sh replay with a nonexistent RUST_TREE gave identical K module
and replay hashes. ./check.sh bench completed twelve pairs. The six
coverage paths and line counts matched the assignment and pinned files.
Rust formatting, shell syntax and git diff checks passed.

Both attempts at npm run check reported `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` All four
components passed separately. Caps checked seven categories, 22 of 22
regressions passed, issue formatting passed, and ref-check validated
337 documents and 2,475 references with zero errors or unchecked references.

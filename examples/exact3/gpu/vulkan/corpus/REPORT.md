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

- Eleven native Rust tests passed. The fixture campaigns submitted 29,190 frame inputs
  containing 1,037,300 commands to K. This includes source and keyed
  versions of 14,391 generated frames from 4,097 seeds, the 37 fixtures
  with 42 frames in each representation, fallback and fault variants,
  38 gallery scenes, device, render and compute cases. Shared device
  validation agreed on 28 refusals, including error text and index.
  Another 54 comparisons combined a pass-order fault with a capability
  refusal and checked both orders. The draw-state suite's Vulkan-specific
  checks remain untested.
- The ordered capture contains 29,190 classifier calls, 42,375 reap calls
  and 42,375 fault publication calls. The shader provider answered 4,234
  calls. Ordered vectors preserve duplicates. The three-arm comparison
  uses 8,671 distinct work projections, 781 queue loans and 26 shader
  inputs including empty text. The 130 tests passed on optimized native,
  ASan/UBSan, Pilot and wasm32. Native Lean approved 964 of 2,143 sites.
  The other 1,179 retain checks. The wasm32 replay approved 317 of 401.
- Eight independent entry bypasses and four changes to K decisions were
  refused. The [sweep](oracle/sweep.json) rejected 40 of 40 faults in
  the replay helper. The [measurement](bench.json) has twelve paired samples.
  Prepacked K took 2.38 times the Rust time at the median. Including
  conversion with a reused buffer took 3.72 times the Rust time. Noise
  and missing integrated measurements rule out a parity claim.
- No pixel comparisons ran. The fixture inventory requests 6,697,686
  readback bytes. The queue probes use injected completion statuses,
  retirement counts and ordered fault identities. See [ownership](README.md)
  and [research](research.md) for their limits.

## Seven audit checks

1. The environment selected K `3214567e49a7` and Rust 1.100.1. The initial full check reproduced the prior evidence byte for byte. The final run recorded both versions, the module hash and fresh Lean totals.
2. The checker now uses the supplied environment and writes its outputs under CARGO_TARGET_DIR. The full host run is Darwin arm64. The staged Rust test passed cargo check for Linux x86-64. No Linux execution is claimed.
3. With RUST_TREE and LANE_ROOT unset, the standalone replay built the K library and passed all 130 tests on each of four targets.
4. Independent bypasses were detected for all eight runtime entries. There are no rung 3 claims.
5. Each of six paths appears in exactly one coverage table. Physical newline counts match wc -l. Only the two input generators have replay credit.
6. All 54 competing-error cases agreed on the first command and reason. Tests also cover malformed loans, oversized flight counts and growth up to u32::MAX.
7. A first sweep reported `SURVIVED replay.lsrk:25 false -> true` for the classifier error branch. Short and misaligned inputs now reach it. The new sweep refused every fault at the wasm32 stage. No survivors remain.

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

The full run used `git archive HEAD` at 89e1ee9d42 extracted into a
fresh directory, with LANE_ROOT unset and new Cargo and Laser cache
directories. No archive path was newer than the pre-run timestamp.
The generated K library source, test source and wasm32 source matched
the Rust-free run byte for byte, as did the replay results. The full
runner compared both ordered input streams byte for byte.
The unchanged pins and archived vectors are sufficient for the K-only
run. The separate bench run completed twelve pairs. Rust formatting,
shell syntax and git diff checks passed.

For the Linux cross-check, the installed Rust toolchain emitted metadata
for the generated bridge with `--target x86_64-unknown-linux-gnu`. The
same staged workspace then passed `cargo check --offline --locked
--release --target x86_64-unknown-linux-gnu -p exact-gpu-vulkan --test
gv_corpus` with that metadata supplied by target rustflags. Cargo
reported five dead-code warnings for the shared queue fixture and test
properties. This checks target configuration and types only.

The repository gate `npm run check` reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` All four commands passed when
run separately. Caps inspected seven categories, 22 of 22 regressions
passed, issue formatting passed, and ref-check validated 337 documents
and 2,475 references with zero errors or unchecked references.

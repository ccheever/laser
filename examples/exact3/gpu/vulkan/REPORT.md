# Vulkan lead handoff

The crate is **incomplete**. Core has rung 2 evidence for all five files.
The workers group has three complete sources, two partial sources, two
replayed test suites and two GPU suites awaiting a supported host.
Shipping Rust remains unchanged. [PLAN.md](PLAN.md) and [GROUPS.tsv](GROUPS.tsv)
cover all 120 files. The assigned paths have not moved.

## Coverage at Exact3 fa6a2bcc

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 108 | 45,438 | Two GPU suites and 106 paths in the remaining 13 groups |
| 1 only | 0 | 0 | No build-only claims |
| 2 | 12 | 2,583 | Seven complete sources, two partial sources and three replayed tests |
| 3 or 4 | 0 | 0 | Native dependent execution and independent review outstanding |
| All | 120 | 48,021 | Each path assigned once |

Complete source files account for 1,323 lines and replayed test files for
591. The two partial source files contain 669 lines. Their full length
contributes to file-level totals only. [Core](coverage.csv) and
[workers](workers/coverage.csv) own separate rows. The
[aggregate](combined-evidence.json) recomputes coverage from the ledgers.

## Checks on Darwin arm64 with rustc 1.100.1

* With compiler 2f0700f0 and base 006 the [core build](evidence.json)
  had 196 of 273 sites approved by Lean. The separate K slot owner
  also built. [Workers](workers/evidence.json) had 622 of 701 approved.
  The joined library had 795 of 940 approved and kept 145 runtime checks.
* All 64 shared records, including 407 fields, passed through two sibling
  consumers on native O3, native ASan/UBSan and Pilot. The explicit
  native64 build passed as well. Every group can use the same schema.
* All 185 core tests and 119 worker tests passed on each of those three
  builds. The 7,301 core vectors cover 6,362 conversions, 228 timing
  operations, 218 slot operations and 493 profiles. Workers cover 387
  batch steps, 16 join schedules, 437 cache cases, 196 launch observations
  and 159 pipeline and cache-read observations.
* The 59 original host tests passed on both workspaces. Four timing tests
  actually called K. The overlapping 20-test supplement passed on both
  workspaces, reached all 13 instrumented entries and matched the reference
  byte stream. These suites must not be added together.
* The 12 thread tests, nine of them original Rust tests, passed stock,
  with the worker adapter and against the joined archive. The cache run
  passed four original tests on both sides, three cache supplements and one
  launch comparison. A separate pipeline capture passed. The native
  generator compared one million paired seal and open cases. A further
  78 scripted reads compared errors, bytes and unread tails. Launch and
  pipeline methods ran with a scripted host. A separate uninstrumented
  joined-archive run matched all 792 cache, launch and pipeline rows.
* The runner detected all 25 early returns across both sets of bindings.
  It refused all 15 targeted changes and 397 of 400 kmutate changes.
  One [core](mutation-survivors.tsv) and two [worker](workers/mutation-survivors.tsv)
  changes were equivalent. No mutation timed out.
* The Android production library, exact-game-android library and
  exact-game-android-surface-ffi test interface passed metadata checks
  against stock, core and the combined core and worker overlay.
* Seven [paired samples](oracle/texture-base006.csv) matched checksums.
  For 6,291,456 conversions median time was 21.01 ms in K and 13.39 ms
  in Rust. Peak RSS was 2,277,376 and 2,293,760 bytes respectively.
  This was a shared host and the workload measured no GPU execution.

## Outstanding work and failed checks

* **Group integration.** Through aa1a78cb3 the only groups present here
  are core and workers. No requests appeared in group notes on any of the
  four refreshes. The worker implementation still needs live object and generation integration.
  Driver dispatch and timed probe instrumentation remain Rust. The 11
  pool and 15 launch integration cases require a real queue, registered
  shaders and driver. Their 1,341 lines remain at rung 0.
* **Dependencies.** The access, admission, adapter, objects, commands,
  windows, clock, present, queue and processor groups can start on the
  frozen records. Walk and corpus require queue results. Readings needs
  corpus and processor. No evidence is claimed for those 106 paths.
* **Native qualification.** The shipping library is gated off on macOS.
  The Linux gpu-census test path needs a Vulkan driver and validator. No
  real Vulkan-dependent test executed on this machine. No wasm32 backend
  exists in the Rust reference.
* **Android test builds.** Stock and overlay fail with the same output
  below. The complete Android game test suite and the Vulkan surface-tests
  feature have no passing cross-target claim.

      error[E0599]: no variant, associated function, or constant named `Window` found for enum `present::Attachment` in the current scope
         --> vulkan/src/../tests/support/host_window.rs:59:25
      error[E0433]: cannot find module or crate `exact_game_render_core` in this scope
         --> android/tests/mobile_audio.rs:64:19
         --> android/tests/support/mobile_soak.rs:83:19

* **Compiler and linker.** The standalone owner build joins the frozen
  schema. The main ABI and replay use a sibling import. macOS SDK 27.2
  produced an unknown arm64e.x1 target, so the check uses installed SDK
  26.5. Reproducers are in the lane blocker file.
* **Repository gate.** The initial run timed out as shown below.
  A retry passed. After the aa1a78cb3 merge, npm run check passed in
  38.57 seconds and again in 18.10 seconds with base 006. The latter run
  passed all 22 cap tests, issue validation and 1,673
  references across 271 LLP documents with zero errors and zero unchecked.

      LLP references and metadata: spawnSync python3 ETIMEDOUT
      Gate exceeded its 60-second budget.

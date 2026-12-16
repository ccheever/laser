# Vulkan queue lane report

Partial at rung 2. Keep the shipping Rust implementation. The scope is
the seven queue paths in gpu/vulkan. No other group, compiler or Rust
source was changed. The lane forbids independent reviewers, so the
Astra 6.3, Fable and Neon seats remain open.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 4 | 2,326 | Physical test files untouched |
| 1 | 0 | 0 | |
| 2 | 3 | 1,470 | Partial source files |
| 3 | 0 | 0 | Native dependent gate open |
| 4 | 0 | 0 | No independent review |
| Total | 7 | 3,796 | No fully replaced files |

These are whole-file sizes. They give no credit for untested lines in
partial files. See coverage.csv, NOTES.md and research.md under
examples/exact3/gpu/vulkan/queue.

## Queue checks

Run ./check.sh from the group with the lane environment sourced. Rust
1.100.1, Exact3 fa6a2bcc0b30 and K 3214567e49a7 ran on Darwin arm64.
Cargo uses --offline --locked. The oracle stages pinned method bodies
with controlled inputs and effect doubles. No unmodified physical test
or dependent ran through K.

| Comparison | Rust cases | Saved vectors | K tests per build |
|---|---:|---:|---:|
| Completion, fault prefix and admission | 3 | 200 | 26 |
| Manifest and adapter name | 1 | 32 | 35 |
| Record projection | 1 | 9 | 11 |
| Registration | 1 | 17 | 9 |
| Launch, properties, counters and cache | 3 | 509 | 44 |
| Submission | 1 | 40 | 10 |
| Poll and loss | 2 | 172 | 19 |
| Generation closure, retry and recovery | 3 | 285 | 31 |
| Total | 15 | 1,264 | 185 |

The oracle refused all 19 entry bypasses and compared 1,000,000 seeded
inputs each for the manifest and adapter name. The 185 tests plus six
shared-owner tests run on optimized native, ASan/UBSan and Pilot. The
six also run on wasm32. Lean approved 2,083 of 3,467 sites across the
eight separate builds, leaving 1,384 residual checks. Some providers
repeat. The shared-owner build approved 448 of 576 on each target,
leaving 128 residual checks.

Seeded mutations gave 357 refusals in 360 attempts. Two equal-bound
writes and the empty adapter name are equivalent under the tested
contracts. See mutation-survivors.tsv. The original 40 refusals use
the lead's historical 2f0700f0 campaign. The other eight campaigns
use 3214567e. The script verifies hashes before reuse.

Run ./check.sh bench for the completion baseline. The median paired
K/Rust time ratio was 1.032 with a 95% interval of 0.994–1.166 over
21 pairs. Both arms used a 208-byte row and median process peak RSS
of 2,555,904 bytes. The equivalent Rust loop and noisy repeat control
do not establish parity. No integrated or shipping comparison is available.

## Open gates and next work

1. For lib.rs, link the full device descriptor transaction, finished
   command reader, native object, hazard, encoder and presentation
   lifetimes, and typed reply storage. The handle trial exercises
   publication and cancellation with simulated driver outcomes.
2. For host.rs, retain interned keys, artifact bytes and reflection
   through recovery. Connect real module creation, target attachment,
   exact native diagnostics and validation log drain.
3. For generation.rs, connect worker and driver waits, surface finish,
   replacement context, native release or abandonment and message
   delivery. The trace oracle supplies time and effect outcomes.
4. Run qualification, second_frame, surface_failures and surfaces on
   a supported Vulkan host with the pinned validator, validation layers
   and window system. The lead owns the native overlay and Linux
   gpu-census run. Rerun the shipping and integrated benchmarks there.

The stock library listing from rust/gpu returned no tests. Darwin is
outside the crate's Linux, Android and Windows cfg.

    cargo test --offline --locked -p exact-gpu-vulkan --lib -- --list
    0 tests, 0 benchmarks

The feature build stopped before test discovery.

    cargo test --offline --locked -p exact-gpu-vulkan --features corpus,surface-tests --lib -- --list
    error: failed to run custom build command for `exact-gpu-vulkan v0.1.0`
    thread 'main' (1069011653) panicked at vulkan/tests/support/bake_corpus.rs:37:32:
    provide the pinned validator with EXACT_SPIRV_VAL

The shared Vulkan ./check.sh build stopped twice at the manifest check.

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

The lead has the diagnostic in NOTES.md. A scratch copy with just the
50 listed sources from 15 manifests and 30 shared modules built for
native64 and wasm32, each with 3,014 of 4,526 sites approved. Unlisted
worker and admission files were excluded from that diagnostic build.

## Earlier failed experiments

The initial Rust fixtures failed with E0433 and then E0425, E0432 and
E0433 in the clock fixture. The trace generator reported
`mixed indentation. Use one tab or two spaces per level throughout the file`.
Nesting the fixture, qualifying imports and emitting tabs fixed these.
The record-prefix reproducer reports `[LSR0107] unsupported call target in K`.
The owner now checks the active count before editing the entire loan.
See the lane BLOCKERS.md for exact diagnostics.

Initial fault assertions reported survivors in generation (2), poll (3),
projection (5), registration (1), host (5 plus two timeouts) and shared
commit (7, then 2). Boundary tests and a bounded decoder loop closed
the differences apart from the three documented equivalents. The first
timing ratio of 5.87 included a bypass lookup and an unoptimized binding.
The retained baseline uses the optimized generated binding.

## Repository checks

The first npm run check passed all seven budget categories, 22 caps
tests and issue validation. It exhausted the shared time limit.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.16s.

A second attempt also reached the shared time limit.

    22/22 passed
    Issue format passed.
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    3 check(s) failed in 60.35s.

The standalone python3 ref-check passed.

    ref-check: ok — 337 LLP docs, 2475 refs in 74447 files, 0 errors, 0 unchecked

The final unchanged npm run check passed in 41.65 seconds, including
all seven budget categories, 22 caps tests, issue and reference checks.
All seven Rust file sizes and the seven added vector hashes match.

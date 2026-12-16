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

## Shared registry and loan update

Merged the published providers and used all 19 requested modules.
No row changed rung. All four new K files refused 40 of 40 seeded
mutations each. The remaining work requires a finished frame, native
effects and ownership of the real backing storage.

- lib.rs gained an ordered flight loan with serial, encoder, pool,
  dedicated flag and readback range checks against the accepted front.
  Typed K tests cover pinned descriptor and reflection reads, worker
  handoff, submit failures, staging, callbacks and publication tables.
  Those internal helpers have no shipping adapter.
- generation.rs gained private replacement chains, sorted rebuild
  attempts and transfer of the attachment count on success. Faults can
  publish at a deadline even when closure must retain the native owners.
- host.rs gained a generation-local registry with complete keys,
  compact SPIR-V storage, module identities and reflection references.
  The oracle exercises register_manifest with a decoder and controlled
  creation outcomes. Pin and census admission are tested separately.

The ten joined queue files include four typed owners. The manifest
and device tables remain on their separate provider graphs. Their
checks stage the same sources under the same module names.

## Changes after Update 7

The requested pre-change run matched the prior evidence on compiler
3214567e. No file changed rung. K now owns more of each partial file.

- lib.rs gained a combined typed flight and retirement queue, ordered
  reply and legacy-view delivery, suffix compaction and debug counter
  behavior for each overflow setting.
- generation.rs gained a fault arena and a byte-exact loss journal.
  K removes obsolete recovery advice, preserves existing recovery
  suffixes and reports the oldest unrepresented flight first.
- host.rs gained a sorted offscreen table, attachment results, extent
  diagnostics, validation log handoff and full shader key and artifact
  interning. It compares immutable packed bytes in the generation loan.

The lead's vendored base text differed from the latest snapshot. The
queue uses a private copy of 007 checked byte for byte on each run.
Staging that provider changed both the projection and bundle inputs.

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
| Launch, properties, counters and cache | 3 | 549 | 48 |
| Submission | 1 | 40 | 10 |
| Poll and loss | 2 | 172 | 19 |
| Generation closure, retry and recovery | 3 | 285 | 31 |
| Combined completion and retirement | 1 | 48 | 5 |
| Loss journal | 1 | 48 | 49 |
| Target map and teardown | 1 | 33 | 35 |
| Shader catalog | 1 | 5 | 7 |
| Front retirement and readback loans | 1 | 28 | 5 |
| Replacement chains | 1 | 25 | 5 |
| Host registry | 1 | 32 | 35 |
| Total | 22 | 1,523 | 330 |

Four additional Rust profile runs contributed 40 of the session vectors.
The 330 replay tests, 14 composition tests and seven boundary examples
passed on optimized native, ASan/UBSan and Pilot. The 14 composition
tests also passed on wasm32. All 27 emitted queue entries refused
a skipped call, a changed status after dispatch and a substitution of
the Rust result under that challenge. These are test bindings. No
shipping Rust adapter is present.

Ten million generated iterations made eleven million comparisons,
one million each for the name,
manifest, projection, combined drain, loss journal, target map, log,
catalog, flight loans, replacement and host registry. The name and
manifest generator visits both per iteration.
The inputs have integer fields and byte loans. No float parameter is
present at these boundaries.

Lean approved 3,319 of 5,720 sites across 15 differential builds with
2,401 residual checks. Shared providers repeat. The commit composition
build approved 448 of 576 on each target. The frame composition build
approved 126 of 176 on each target.

Seeded mutations gave 672 refusals in 680 attempts. Eight equivalent
changes are explained in mutation-survivors.tsv. The original 40
refusals use the lead's historical 2f0700f0 campaign. The other 16
campaigns use 3214567e. The check verifies the saved input hashes.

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
2. For host.rs, retain the module and context owners across native
   recovery. Connect real module creation, target attachment,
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

The official shared Vulkan ./check.sh build stopped at the manifest check.

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

The lead has the diagnostic in NOTES.md. A scratch assembly resolved
the four worker paths, used the owner files already in access/join.txt
and resolved the windows surface_entry import to surface.lsrk.
The audit included all 113 production sources in 15 groups with 32
shared modules. Both native64 and wasm32 built with Lean 5506/8605.
These are diagnostic builds. No other group's files were edited.

The lane BLOCKERS.md maps every file to its outstanding capability.
Each case under repro/ runs up to the missing provider or exercises
a supplied response. These tests give no physical-suite credit.

## Shared provider checks and corrections

An early Rust belt stand-in produced E0502. Returning an owning
iterator fixed the borrow. A public arena parameter initially failed
the Wasm build with "Wasm Arena, Pool and Handle values must stay
inside a call." The front helper is now private. The joined diagnostic
caught "duplicate function gv_queue_cache". The pass helper has a
distinct name and a fresh campaign. The first registry build reported
"gv_queue_registry (function 0) failed Lean cutpoint check". Splitting
out receipt encoding fixed the release build. The Rust harness then
needed the VULKAN_SHADER_ABI import after E0425.

The first registry mutation control timed out before seeding.

    kmutate: the command does not pass on the unchanged copy (exit timeout after 60 s)

A retry with a longer timeout exposed four survivors. The final standard
campaign passed with the usual 60-second per-command budget. Early
campaigns also exposed seven flight, four frame and four recovery
survivors. Direct stale-table tests and boundary cases now distinguish
all of them. Earlier failure history below covers the prior update.

## Steering failures and corrections

The first completion test passed a serial above u32::MAX as an encoder
index and received 4. It now uses a distinct valid index. The first
loss fixture failed with E0433 and E0425. After fixing imports, its
short prefix check produced `Err(BoundsTrap)`. Guarding the byte
window fixed it. Earlier campaigns left one survivor for the drain,
five for the journal and three for targets. The revised tests cover a
maximum command, trailing empty cause, storage exhaustion and a maximum
native ID. The catalog initially reported the following outcome.

    kmutate: catalog.lsrk: 40 seeded, 37 refused, 1 timed out, 2 SURVIVED

The search now takes at most 32 halvings. The new cases include a short
second record and a same-length conflict. Its rerun refused 40 of 40.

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

The pre-steering npm run check passed in 41.65 seconds, including
all seven budget categories, 22 caps tests, issue and reference checks.
All seven Rust file sizes and the seven added vector hashes match.

## Repository checks after steering

The full queue run passed. The separate repository check passed all
seven budget categories but ran out of shared time in its test stage.

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.02s.

Standalone validation then passed all 22 caps tests, issue format
and 2,475 references across 74,475 files with zero errors and zero
unchecked references. The queue hash audit verified each captured vector
file and the line counts of all seven pinned Rust sources.

The next repository check passed caps, its 22 tests and issue format,
then timed out during the reference check.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

A final retry reproduced the same two timeout lines and elapsed time.
Every component passed individually at that point.

## Current repository check

The shared-provider run of npm run check passed in 50.92 seconds.
All seven budget categories, 22 caps tests and issue validation passed.
The reference check found 2,549 references and 337 LLP documents
across 83,084 files with zero errors or unchecked references. The
earlier repository timeout is resolved. The separate Vulkan production
manifest issue remains open.

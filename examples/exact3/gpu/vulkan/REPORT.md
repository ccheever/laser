# Vulkan lead handoff

**Partial at rung 2.** On branch `lane/gpu-vulkan-lead`, [core is done,
adapter is assigned to the lead, and 13 groups are open and ready](GROUPS.tsv).
The handoff was committed on its own in e22d8b9ea3. All 15 directories
already exist. No further open group meets the directory-free takeover
condition. There are now 32 [shared interfaces](EXPORTS.md). [Lead notes](LEAD-NOTES.md) map imports to each group.

The [production build](#integration-at-2eb275736a) passes after the
lane changes are merged locally into 2eb275736a. The full check still
fails in **admission**, **objects** and **commands**. Access now passes
its portable checks. No supported Vulkan driver ran on this Mac.
Coverage reflects the writers' ledgers and includes partial files.

## Coverage at Exact3 fa6a2bcc

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 49 | 21,777 | Untouched source and unreplayed suites |
| 1 only | 0 | 0 | No build-only claims |
| 2 | 71 | 26,244 | 24 complete, 35 partial and 12 replayed |
| 3 or 4 | 0 | 0 | No supported dependent execution or independent audit |
| All | 120 | 48,021 | Every file is assigned exactly once |

Complete source files total 4,590 lines and replayed tests total 4,819.
The other 16,835 lines are the full sizes of partial files and include
unported logic. The [aggregate](combined-evidence.json) reconciles
the local ledgers. The [adapter ledger](adapter/coverage.csv) has five
complete files (1,205 lines), two partial files (1,261 lines) and five
untouched files (1,123 lines).

## Work on Update 7

Four files totaling 1,087 lines reached complete at rung 2 in this round.
Provider negotiation and retained-instance recovery landed in 0520bbe7db.
Submission, fences, timelines and late idle collection landed in
c977aeed8d. Context setup and retirement landed in 6cfbb836c6. Queue
selection, feature queries and ranking landed in 9772e7dbe7. The model,
ordered diagnostics and device plans landed in fa19754257. The model
is the fourth complete file. The context and physical adapter remain
partial. [The calling convention](adapter/README.md) describes the host
requests and storage lifetime. Further work adds instance version
and extension negotiation, validation settings, compiler replacement,
and the allocation and cleanup sequence for two memory pools. Physical
driver calls were scripted. The 75 context scenarios include failed
construction, cleanup before publication and successful preparation
with a refused cache. The latest 84 traces cover native and provider
creation, null handle refusal, validation startup and ordered teardown.
K directs the transfer of the instance and the destruction of the debug
messenger. Real Vulkan calls and provider lifetimes remain unverified.

| Additional comparison | Cases or traces | Steps or answers | Tests per build | Seeded changes refused |
|---|---:|---:|---:|---:|
| [Provider and reopen](adapter/runtime-evidence.json) | 272 | 1,224 | 36 | [40 / 40](adapter/runtime-sweep.json) |
| [Submission](adapter/submit-evidence.json) | 218 | 727 | 30 | [40 / 40](adapter/submit-sweep.json) |
| [Restrictions and callback filters](adapter/rules-evidence.json) | 1,050 | 1,050 | 141 | [38 / 40](adapter/rules-sweep.json) |
| [Context setup and teardown](adapter/lifetime-evidence.json) | 256 | 1,590 | 33 | [40 / 40](adapter/lifetime-sweep.json) |
| [Physical probes and ranking](adapter/probe-evidence.json) | 733 | 733 | 96 | [39 / 40](adapter/probe-sweep.json) |
| [Per-thread model state](adapter/model-evidence.json) | 173 | 173 | 24 | [40 / 40](adapter/model-sweep.json) |
| [Driver violations](adapter/audit-evidence.json) | 1,105 | 1,105 | 142 | [40 / 40](adapter/audit-sweep.json) |
| [Diagnostic bytes](adapter/note-evidence.json) | 1,280 | 1,280 | 163 | [40 / 40](adapter/note-sweep.json) |
| [Device plan and refusals](adapter/device-evidence.json) | 609 | 657 | 79 | [40 / 40](adapter/device-sweep.json) |
| [Instance planning](adapter/instance-evidence.json) | 472 | 472 | 61 | [38 / 40](adapter/instance-sweep.json) |
| [Context creation](adapter/bootstrap-evidence.json) | 75 | 558 | 11 | [40 / 40](adapter/bootstrap-sweep.json) |
| [Instance dispatch](adapter/dispatch-evidence.json) | 84 | 117 | 13 | [40 / 40](adapter/dispatch-sweep.json) |
| Added on Update 7 | 6,327 | 9,686 | 829 | 475 / 480 |

The total counts comparisons. Several suites reuse inputs, especially
when checking both a violation and its text. All 164 skipped or replaced
calls failed the corresponding Rust comparison. The five surviving
mutations are [equivalent](adapter/mutation-survivors.tsv). No timeout
counts as a rejection. The joined Wasm and [native archive](oracle/adapter_replay.rs) replays
each checked all 9,686 steps and the earlier 785 native result cases. Exact-length rows and a
sentinel check guard the output end.

## Shared types and group results

[SEAMS.tsv](SEAMS.tsv) ranks 32 modules by the size of the affected files.
Waiting lists overlap. The original inventory is 2a09c6093. [Checkpoints](shared/checkpoints.tsv)
record publication and joined checks. These modules expose 39 records
and 105 functions. Eleven have complete consumers. The new validation
and flight side tables retain the original 64 record layouts.
[NEEDS.md](NEEDS.md) tracks seven dependency areas. The device texture
descriptors have landed. Handles, shader keys, command writing and binding
rows now cover parts of three other requests. The new device tests check
publication, cancellation and stale handles. They leave file coverage unchanged.

| Group | Files at rung 2 / assigned | K tests per build | Original archive calls | Remaining dependency or limitation |
|---|---:|---:|---:|---|
| [core](coverage.csv) | 5 / 5 | 185 | — | Live Vulkan and dependent execution |
| [workers](workers/coverage.csv) | 7 / 9 | 176 | — | Driver compiler, probe timing and prepared object lifetime |
| [access](access/coverage.csv) | 7 / 9 | 160 | 1,292 | Submission overlay, staging belt and native queries |
| [admission](admission/coverage.csv) | 5 / 6 | 415 | 4,077 | ValidationView, shader reflection and format discovery |
| [adapter](adapter/coverage.csv) | 7 / 12 | 955 | 620 | Instance and device integration, physical qualification |
| [objects](objects/coverage.csv) | 5 / 7 | 171 | 256 | Object commit and release, allocation, rendering and repair |
| [commands](commands/coverage.csv) | 10 / 11 | 177 | 386 | Native encoder, full render and compute passes, readbacks |
| [windows](windows/coverage.csv) | 9 / 9 | 218 | 178 | WSI queries, multi-format negotiation and actual presentation |
| [clock](clock/coverage.csv) | 2 / 11 | 41 | 416 | Source startup, callbacks, worker joins and executor lifecycle |
| [present](present/coverage.csv) | 1 / 6 | 12 | 7,676 | Chain replacement, retirement, faults and physical timing |
| [queue](queue/coverage.csv) | 3 / 7 | 26 | 200 | Registration, full submission, generation recovery and shutdown |
| [walk](walk/coverage.csv) | 6 / 6 | 44 | — | Model and sample replayed, physical walk outstanding |
| [corpus](corpus/coverage.csv) | 0 / 6 | native only | — | Pinned validator and same-adapter pixel parity |
| [processor](processor/coverage.csv) | 1 / 2 | 15 | 1,134 | Host counters and the Rust record reader, writer and judge |
| [readings](readings/coverage.csv) | 3 / 14 | 20 | 192 | Qualified live devices, fixtures and saved-record judge |

The [Wasm replay](wasm-evidence.json) covers 1,719 group tests and
64 schema tests. The adapter adds 67 [native result tests](adapter/native-evidence.json)
and 829 tests from the other suites, all included in its table row.
Another 35 [shared tests](shared/evidence.json), 103 [editable row tests](row-evidence.json)
and two [device import tests](device-row-evidence.json) bring the total to
**2,819 fixed tests per build** on native O3, native ASan/UBSan, Pilot and
Wasm32. Walk contributes only the 44 model tests. Its repeat of present
is excluded. The shared consumer also rejected 37 invalid contract
arguments. The native corpus comparison covered 128 generated sequences
with 447 frames and 13,432 commands.

The [archive check](linked-evidence.json) matched 16,427 native calls in
11 harnesses. Of 133 Rust tests, 100 entered K and 33 ran as controls.
The archive column excludes the 10,471 adapter comparisons and the
2,745 extra object, command and window rows on each target. All seven
portable presentation cases reached K. Only six of nine processor cases
did, so that Rust test file stays untouched.

Before the expanded owners landed, the [original campaigns](oracle/previous-sweeps.json) rejected 833 of
840 changes with seven equivalents on 2f0700f0. The [shared campaigns](shared/sweeps.json)
rejected 843 of 844 with [one equivalent](shared/mutation-survivors.tsv)
on 335a4d45. Those pins are retained for unchanged inputs. The 475 new
rejections above brought that total to 2,151 of 2,164 with 13 equivalents.
All 54 targeted changes were detected, including [39 original group
changes](targeted-evidence.json). All 64 original entry bypasses and
the two native result controls were detected separately.

The [input ledger](oracle/sweep-history.json) keeps prior compiler pins,
hashes of the exact staged K and vector inputs and the 54 hand-written
fault results. The 52 campaigns on earlier pins are historical. The
adapter reports on the current pin account for 475 of 480 refusals
across twelve files. Only dispatch.lsrk changed in that adapter sweep. The new fast stage
rejected all 40 after a missing boundary case was added. The original
run rejected 39 before native fallback confirmed the gap. The fast
stage and the full command passed their unchanged controls.

## Checks on Darwin arm64 with rustc 1.100.1

Compiler 3214567e corresponds to Update 7. Base 006's active radix
formatter matches 007 byte for byte. The [core build](evidence.json)
had 197 of 273 sites approved by Lean and the worker run had 647 of
729. Lean approved 5,019 of 7,703 joined sites on each target. That
leaves 2,684 unapproved sites. The compiler separately reported 2,674
emitted checks. The result renderer had 192 of 213 approved and the
shared test consumer had 152 of 198 on Wasm. The separate imported
array and device checks had 419 of 461 and 528 of 662 respectively on
both targets.

* All 64 original exchange records, including 407 fields, passed through two sibling
  consumers on native O3, native ASan/UBSan and Pilot. The explicit
  native64 build passed as well. Every group can use the same schema.
* All 185 core tests and 176 worker tests passed on each of those three
  builds. The 7,301 core vectors cover 6,362 conversions, 228 timing
  operations, 218 slot operations and 493 profiles. Workers cover 387
  batch steps, 16 join schedules, 437 cache cases, 214 launch observations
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
  joined-archive run on the earlier integration matched all 792 cache, launch and pipeline rows.
* The earlier core and worker runners detected all 25 early returns across both sets of bindings.
  They refused all 15 targeted changes and 397 of 400 kmutate changes.
  One [core](mutation-survivors.tsv) and two [worker](workers/mutation-survivors.tsv)
  changes were equivalent. No mutation timed out.
* The Android production library, exact-game-android library and
  exact-game-android-surface-ffi test interface passed metadata checks
  against stock, core and the combined core and worker overlay.
* [Seven new pairs](oracle/texture-update7.csv) matched checksum
  323158016 for 6,291,456 conversions. Median K time was 50.00 ms
  and Rust time was 31.64 ms. Peak RSS was 2,310,144 bytes for both.
  These are shared-host CPU measurements. The [earlier sample](oracle/texture-base006.csv)
  is retained. No physical GPU timing was measured.

## Outstanding work and failed checks

* **Adapter.** The remaining parts of ffi.rs and ffi/adapter.rs need
  actual instance dispatch, device enumeration and creation, allocator
  and shader registration, profile and provider handoff, and native
  callback ownership. The provider, profile and model suites require a
  live driver for full replay. The layer fixture has no executor logic
  and the confinement test audits Rust source. The [adapter findings](adapter/research.md)
  include the exact test gaps found by mutation, the incorrect initial
  feature mask, staging failures and their corrections.
* **Shader bake.** The pinned corpus build stopped in bake_corpus.rs at
  line 37. The exact error was “provide the pinned validator with
  EXACT_SPIRV_VAL”. The native command classification check passed without
  baking. No pixel, shader validation or parity result follows from it.
* **Missing integrated dependencies.** The K decision routines consume
  typed snapshots and effect completions. Rust still owns portions of
  the device tables, registration and recovery, native resource lifetimes,
  worker and presentation callbacks, integrated queue submission, other diagnostics
  and physical calls identified in the ledgers. No K measurement judge was
  present in this checkout. The worker pool and launch integration tests
  require real registered shaders and GPU completion.
* **Initial differential failures.** The access staging code incorrectly
  rejected zero alignment instead of attempting a new size class.
  The presentation sample initially accepted a skipped extent call because
  all its extents were valid. The corrected K uses an explicit acceptance
  flag. The first negative queued test also panicked while unwinding a live
  fence. Its separate child now reports the mismatch before unwinding.
  Replays and both overriding controls passed after the fixes.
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

* **Draft mutation failure.** A change from `size=size*2` to
  `size=size*1` timed out in the first timestamp pool sweep. Three
  redundant saturation checks also survived. The final implementation
  tests the finite thresholds directly. The rerun rejected every seeded
  query pool change. No timeout counted as a refusal.
* **Compiler and linker.** The standalone owner imports the frozen
  schema and joins its executable helpers. The main ABI and replay import
  the same schema. macOS SDK 27.2
  produced an unknown arm64e.x1 target, so the check uses installed SDK
  26.5. Reproducers are in the lane blocker file.
* **Repository gate.** The repository-wide `npm run check` passed
  before the latest integration. Two runs after aa4e82d684 exceeded
  the shared 60-second budget, at 60.11 and 60.02 seconds. The first
  timed out during the cap suite. The second passed all 22 cap tests
  before the issue and reference checks timed out. Both reported

      LLP references and metadata: spawnSync python3 ETIMEDOUT
      Gate exceeded its 60-second budget.

  The seven budget categories passed. Separate unmodified invocations of
  `node scripts/caps.test.mjs`, `node scripts/issue.mjs check` and
  `python3 ref-check` all passed. The reference check took 107.04
  seconds and checked 2,371 references across 66,384 files and 337 LLP
  documents, with zero errors and zero unchecked references. The third
  unchanged `npm run check` passed in 59.20 seconds with all 22 cap
  cases, issue formatting and the same reference totals.

## Earlier verification

The sections below through the worker manifest trial describe earlier
revisions. See [the current integration](#integration-at-2eb275736a)
for the expanded group results.

Earlier checks passed at 03cc742837 in 11 minutes 36 seconds and after
merging aa4e82d684 in 15 minutes 57 seconds. The schema import change
is 6a38752f64, the device refresh is ff1d4722ea and the instance and
allocation work is 2fc72d82cd. That merge was already up to date
at aa4e82d684. No group had a pending request or a visible running lane.

The bounded mutation runner is cbc813bafe. The first combined run stopped
when the group runner parsed the targeted runner's `--staged` argument.

    File "oracle/targeted.py", line 4, in <module>
      import group as g
    File "oracle/group.py", line 12, in <module>
      assert mode in ("check","record","test")
    AssertionError

Loading the group runner only for standalone staging fixed the failure.
The instance lifecycle is 6994c55aea. That `./check.sh` passed in
4 minutes 4 seconds across all 15 groups, the joined native and Wasm
builds, shared contracts, targeted checks and linked archive. A separate
scratch build reproduced the joined source digest and Lean counts.
All four mutation runner tests and 15 unmodified fast baselines passed.
With new fault executions disabled, the unchanged inputs reproduced
all 64 saved campaign results and 54 targeted verdicts.

The accompanying `npm run check` passed on the first try in 33.33 seconds,
including 22 cap tests, issue formatting and 2,371 references across
66,393 files and 337 LLP documents, with zero errors or unchecked
references. A separate audit verified 120 path assignments, aggregate
and per-group evidence, 30 published module hashes, campaign counts,
linked and Wasm totals and 294 local links. The lane's BLOCKERS.md
contains individual file limits and reproduction commands.

## Fleet build

At aa4e82d684 the coordinator's `./check.sh build` stopped in the core
runner with the following output.

    use check, record, test, mutations, integration or bench

The first two attempts to include all 30 modules encountered these
compiler diagnostics.

    vulkan.lsrk: K line 1: [LSR0202] unused import `gv_native_outcome` from module `native_result` (Go/Roc hygiene rule)
    error: vulkan.gv_compile_turn_find: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.

Commit 1e484cc2b2 builds the shared bodies as a sibling of the production
root. All 15 manifests, 34 group sources, 30 published modules, the frozen
schema and the vendor providers enter the same graph on each target.
The full check uses that graph too. The build-only path bypasses the Rust
inventory, test generation and execution, and all mutation work.

A clean local clone of port/exact3 at aa4e82d684 fast-forwarded to
1e484cc2b2 passed in 5.08 seconds with empty caches. The original
integration sources with only the three changed scripts passed in
3.76 seconds. Both runs executed exactly two Laser builds with Lean.
Neither needed the Rust tree or changed tracked files. Nine deliberately
broken builds failed as expected. See [the build trials](research.md#production-build-without-test-inputs).

The full `./check.sh` passed in 5 minutes 13 seconds. The cold build
and full check produced byte-identical native archives and Wasm modules,
and matching digests for all three staged K files. The root C and Rust
bindings matched the previous build after removing the generated command
comment. The previous mutation inputs were unchanged. The audit checked
1,740 tests per build, 12,009 linked calls, 10,471 adapter comparisons
per target and 295 local links. The repository's `npm run check` passed
in 35.73 seconds with 22 of 22 cap tests, valid issues and 2,371
references across 337 LLP documents and 66,393 files. There were zero
errors and zero unchecked references.

## Fleet command regression

Commit 18e58ec969 routes the full check through `./check.sh build`.
It clears the Rust checkout variables, removes the previous build report
and checks the fresh command list and group order before replay. The
build compiles once per target. Substituting the old integration script
reproduced the mode error above. A no-op with a stale report stopped at

    fleet build did not produce a fresh build.json

The remaining four controls rejected a missing group, an extra command,
a missing Lean flag and an incorrect native target. In a clean clone of
aa4e82d684 advanced locally to 18e58ec969, `./check.sh build` passed
in 4.20 seconds. A separate command recorder confirmed that only the two
reported release builds ran. The three K inputs and both binaries matched
the preceding full check byte for byte.

A direct run of `python3 oracle/combined.py joined` bypassed the SDK
selection in check.sh and invalidated the schema test on this host.

    native-o3: clang multi-module link failed (exit status: 1):
    ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd: malformed file

With SDK 26.5 the same command passed all 64 schema tests and the joined
Wasm comparisons. The invalidated run earns no test credit.

The full run passed in 235.12 seconds across 15 groups. The recorded
`./check.sh build` invocation is the only change to combined-evidence.json.
It ran once and compiled the production graph once per target. Its
scratch report, three K files, archive and Wasm module matched the clean
build. The count remains 1,740 tests on each of the four builds,
12,009 linked calls and 10,471 adapter comparisons on each target.
No K or vector changes required fresh mutation sweeps. The repository
gate passed in 18.84 seconds with 22 of 22 cap cases, valid issues and
2,371 references across 337 LLP documents and 66,393 files. There were
no reference errors or unchecked references.

## Expanded owners

Merged 9103dc16d5 and then 31a620780c. The latter brought no further
Vulkan changes. The lane's commits are local. Coordinator integration
is still required. A clean clone of 31a620780c alone exited 1 with

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

After fast-forwarding that disposable clone to 33cc6dee81, the same
command passed in 9.60 seconds with a fresh cache. It compiled all 60
production units from 15 groups, 32 shared modules, the original schema
and selected vendor providers. Both targets approved 3,121 of 4,758
sites with Lean. The Wasm image was 242,343 bytes. Only the two release
K builds ran. Neither the Rust tree nor test tools were available to
the command. The earlier cold run at 450c658d90 took 10.13 seconds.
All six negative controls failed as intended with stale artifacts on
disk. Compiler refusal, missing output and missing Lean counts on each
target left no success report.

The first version at f109b6ffd8 attempted a separate owner build. A
guard detected a rustc metadata invocation and reported
“native K build: Rust binding failed to compile”. Commit 450c658d90
moved it to integration. A checker already running the old recipe
then stopped at “expected two production targets and the native worker
session”. The new checker requires exactly two fleet commands. Owner
mode rejects an explicit target on this compiler. Native execution
uses the separate session ABI. Wasm checks the declarations and the
portable logic. No persistent Wasm session is claimed.

All three requests were answered in [LEAD-NOTES.md](LEAD-NOTES.md).
The combined check copies the pinned GPU workspace for Darwin fixtures
and exposes existing target-specific test dependencies there. Earlier
runs stopped on the workers registration assertion for missing rustix,
access E0433 for exact_gpu_web_fixture with two E0614 errors, and
eleven admission import errors for exact_gpu_manifest. The test copies
resolved these. No group's tracked files changed.

* **Workers** passed after the fixture change. The 125 portable tests,
  46 meter tests and two handoff and queue tests ran on each build.
  The archive replay passed 12 thread tests. The Android metadata
  overlay uses kept, thread_join, cache, ffi/pipelines and resources/warm.
  Four historical campaigns and six published worker keys matched.
* **Access** exits 1 at oracle/check.py:207, asserting the full linked
  symbol set. The pinned library excludes Darwin. Stock and overlay
  each passed 59 tests with no access tests or Vulkan symbols. The
  dependent passed 33 with 15 ignored. Frames passed one with no Vulkan
  symbols, both surface runs executed zero, and the indirect build
  exited 101 requesting EXACT_SPIRV_VAL. The four host-only support
  tests passed with 7,168 trace cases and one million periods. The
  joined image matched 1,254 fixed rows on each target.
* **Admission** exits 101 at generated.rs:106 on viewport 3900.
  The 3,482 fixed rows matched on both targets. The generated case
  differs in the group and joined native archives. Rust returned 22
  with first word 0. K returned 0 with first word 1. A minimal
  native/Wasm difference and the four-million-comparison scratch trial
  are described in [research.md](research.md#native-viewport-mismatch).
  These trial results earn no coverage.

The new validation module refused 32 of 32 seeded changes. Flight loans
refused 39 of 40. The one [equivalent comparison](shared/mutation-survivors.tsv)
at the end of an empty span cannot reach a read. Both campaigns used
the fast stage with a 40-fault cap and two jobs. The archived shared
results including the earlier native renderer now total 914 refusals
out of 916. No unchanged K file was swept again.

The independent `./check.sh joined` run passed with 64 schema tests,
103 mutable row tests, two device imports, 35 shared tests and 37
Wasm contract refusals. A Vulkan-only sparse checkout initially lacked
the published base snapshots required by the test inventory. Adding
base, device and manifest to the test checkout resolved it. Build mode
passed in the Vulkan-only checkout. The cold and warm K roots, build
reports, native archives and Wasm images matched byte for byte. The
generated C and Rust declarations matched after normalizing the output
directory in the command comment.

The repository gate passed in 36.46 seconds. It ran 22 cap tests,
validated issues and checked 2,475 references in 337 LLP documents
and 74,413 files, with zero errors or unchecked references.

The final full run took 450.66 seconds. Thirteen group checkers passed.
The command returned 1 after finishing the independent checks and
reporting both remaining failures.

    access: 1
    admission: 101

The [combined evidence](combined-evidence.json) preserves both exits.
The test total uses 1,185 group and schema replays, 896 additional
adapter tests and 140 shared, row and device tests. The audit checked
all 120 assignments, 295 local links, the 32 provider sources, the
successful group evidence hashes and the cold and warm artifacts.
The repository gate passed again in 33.32 seconds with the new evidence.

## Worker files in the fleet build

The fleet report named 9103dc16d5. A fresh checkout reproduced the
failure before the first compiler invocation. The integration tip
31a620780c still has the same input list and fails with the same message.

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

The production fix is in f109b6ffd8 and 450c658d90. The lead reads the
six portable worker units and adds the four private session sources in
their dependency order. Both targets use one K root. The separate
session binding stays in the full run because emitting it invokes rustc.

Commit b56e2d513f checks each group's staged bodies against the original
files, independently of the manifest list. The check covers the same
root passed to both compilers and verifies its digest before replay. In
scratch, each private worker source was removed, duplicated and truncated.
Its manifest entry was also removed and duplicated independently. The
checker rejected all 20 variants and a separate stale digest. These are
assembly controls, outside the K mutation campaigns.

The Vulkan-only diff through b56e2d513f applied cleanly to both integration
bases and produced the same subtree on each. The following runs used
empty output and compiler cache directories with the lane and Rust source
paths unset. A command guard refused Rust builds and tests. Each successful
run made exactly two production compiler calls with release and Lean.

| Clean checkout | Local change applied | Wall time |
|---|---|---:|
| 9103dc16d5 | Lead through 313effd8db | 13.84 s |
| 9103dc16d5 | Vulkan-only patch through b56e2d513f | 17.70 s |
| 31a620780c | Lead through b56e2d513f | 30.83 s |

The latter two checks produced byte-identical K roots, native archives,
Wasm images and build reports. All 60 production units and 32 shared
modules were accounted for. Lean approved 3,121 of 4,758 sites on both
targets. The shared integration branch still needs the coordinator's
merge. The lane did not push or change the shared branch.

Four repository gate attempts reached the reference checker after
22 of 22 budget cases and issue validation passed. Each reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` at the
60-second limit (60.01, 60.02, 60.01 and 60.01 seconds). Running `python3 ref-check`
separately passed in 74.93 seconds, checking 2,475 references in 337
LLP documents and 74,413 files, with no errors or unchecked references.

The complete check took 810.58 seconds. The new source checks passed.
Thirteen groups passed. The two failing groups reproduced the errors
under [expanded owners](#expanded-owners).

    access: 1
    admission: 101

The access overlay had 59 passes, no access tests and an empty linked
symbol list. Admission stopped at viewport 3900. Both failures are
recorded in [the lead notes](LEAD-NOTES.md). The 2,221 fixed tests per
build, 15,790 linked native calls and 10,471 additional comparisons on
each target reproduced the previous evidence without a change. No K
file or vector changed, so no new mutation campaign was required.

After the other lane work finished, the unchanged repository gate
passed in 32.44 seconds. All 22 budget cases, issue formatting and
reference validation passed. No timeout was extended.

## Integration at 2eb275736a

The coordinator merged the earlier lead work in c18c32e65d. Workers
also moved the four private K files to owner/. The unmodified integration
checkout failed before either target ran.

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

The [reader](oracle/combined.py) in e6167f85d5 uses the new worker paths,
the twelve entries in access/join.txt, both admission lists and the
Windows surface alias. The clean build covers 104 production files in
15 groups, 32 shared modules and the original schema. Lean approved
5,019 of 7,703 sites on each target. The Wasm image is 321,395 bytes.
The native session bindings are emitted separately during the full run.

Two clean local clones of the integration branch failed at the worker
inventory and then passed after a local fast-forward. No shared branch
was modified. The first passed at e6167f85d5 in 12.77 seconds. The second
passed at 65e029c743 in 14.49 seconds. Each used empty caches and made
exactly two compiler calls. The checks rejected any Rust build, test
or Node invocation. All [520 damaged source or report variants](research.md#production-sources-after-the-2eb275736a-merge)
and one stale root digest were rejected in a separate check.

The updated [seam inventory](SEAMS.tsv) includes the context loan for
ffi/resources.rs, encoder dispatch for copies and encode, four surface
consumers and four generation replay files. The decisions for all seven
requesting groups are in [LEAD-NOTES.md](LEAD-NOTES.md). The upstream
device reader and descriptor requests are in [NEEDS.md](NEEDS.md).
The manifest's inactive copy of snapshot 001 stays byte-identical to
the published peer.

### Full check on Darwin arm64

Twelve group checks passed. The lead retained all three group failures
and separately checked the replays that finished before each exit.

| Group | Exit | Reproduction and requested change |
|---|---:|---|
| [Admission](LEAD-NOTES.md#admission) | 101 | Generated viewport 3900 returned code 0 and wrote 1. Rust returned 22 and wrote 0. Test the signaling NaN and negative y with four ordered early returns. |
| [Objects](LEAD-NOTES.md#objects) | 1 | At oracle/adapter/run.py line 125 neither Darwin workspace reached gv_objects_lazy. Both passed 59 tests. Report native qualification unavailable on this host and keep the symbol requirement on supported hosts. |
| [Commands](LEAD-NOTES.md#commands) | 1 | The scratch build in oracle/graph.py raised FileNotFoundError for admission/owner.txt. Run the complete parent build and read the current provider digests. |

Access now reports the unsupported macOS qualification separately.
The 12 worker thread tests passed against the joined library. The Android
library and two dependent interfaces passed metadata checks. No Android
binary or live Vulkan driver ran. The shader bake still requires the
pinned validator. Independent comparisons matched all 1,292 access and
4,077 admission rows in the joined Wasm image. The additional archive
checks matched 2,745 rows per target. See [the replay boundaries](research.md#what-the-larger-check-measures).

The first full run took 518.75 seconds and stopped after the joined
build and Wasm comparisons. Commit 65e029c743 preserves complete replay
logs for the additional suites. The independent archive check passed
in 61.40 seconds. All 39 targeted changes were refused. Admission source
and command vectors changed, triggering five and three new targeted
checks respectively. The other 31 used their verified records.

The repository gate passed in 41.43 seconds. All 22 cap tests and issue
format checks passed. The reference check found zero errors and no
unchecked references across 2,549 references, 337 LLP documents and
82,975 files.

The rerun took 767.09 seconds. The combined runner completed all archive
and Wasm comparisons and then exited 1 with the three group results
above. The audit verified each passing writer's evidence hash, the
coverage totals, all 306 local document links and the 2,819 tests per
build. The final repository gate passed again in 46.30 seconds.
The merge of 6af607bf61 changed compiler feedback only. The Vulkan
tree, its providers and the pinned compiler were unchanged.

# Vulkan lead handoff

**Partial at rung 2.** On branch `lane/gpu-vulkan-lead`, [core is done,
adapter is assigned to the lead, and 13 groups are open and ready](GROUPS.tsv).
The handoff was committed on its own in e22d8b9ea3. All 15 directories
already exist. No further open group meets the directory-free takeover
condition. All 30 [shared interfaces](EXPORTS.md) were published before
this handoff. [Lead notes](LEAD-NOTES.md) map imports to each group.

## Coverage at Exact3 fa6a2bcc

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 72 | 29,345 | Untouched source and unreplayed suites |
| 1 only | 0 | 0 | No build-only claims |
| 2 | 48 | 18,676 | 12 complete, 30 partial and 6 replayed |
| 3 or 4 | 0 | 0 | No supported dependent execution or independent audit |
| All | 120 | 48,021 | Every file is assigned exactly once |

Complete source files total 2,528 lines and replayed tests total 1,431.
The other 14,717 lines are the full sizes of partial files and include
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

[SEAMS.tsv](SEAMS.tsv) ranks 30 modules across the original 34 partial
files and 15,880 distinct lines. Waiting lists overlap. The original
inventory is 2a09c6093. Each [checkpoint](shared/checkpoints.tsv) records
one publication and a joined check. The modules expose 30 records and
100 functions. The production build includes all 30 modules. Callers use
native_result, provider, context and adapter. The first two have a complete consumer.
[NEEDS.md](NEEDS.md) tracks seven dependency areas. The device texture
descriptors have landed. Handles, shader keys, command writing and binding
rows now cover parts of three other requests. The new device tests check
publication, cancellation and stale handles. They leave file coverage unchanged.

| Group | Files at rung 2 / assigned | K tests per build | Original archive calls | Remaining dependency or limitation |
|---|---:|---:|---:|---|
| [core](coverage.csv) | 5 / 5 | 185 | — | Live Vulkan and dependent execution |
| [workers](workers/coverage.csv) | 7 / 9 | 119 | — | Driver compiler, probe timing and prepared object lifetime |
| [access](access/coverage.csv) | 5 / 9 | 44 | 494 | Submission overlay, staging belt and native queries |
| [admission](admission/coverage.csv) | 3 / 6 | 45 | 461 | ValidationView, shader reflection and format discovery |
| [adapter](adapter/coverage.csv) | 7 / 12 | 955 | 620 | Instance and device integration, physical qualification |
| [objects](objects/coverage.csv) | 3 / 7 | 29 | 256 | Object commit and release, allocation, rendering and repair |
| [commands](commands/coverage.csv) | 3 / 11 | 40 | 382 | Native encoder, full render and compute passes, readbacks |
| [windows](windows/coverage.csv) | 4 / 9 | 18 | 178 | WSI queries, multi-format negotiation and actual presentation |
| [clock](clock/coverage.csv) | 2 / 11 | 41 | 416 | Source startup, callbacks, worker joins and executor lifecycle |
| [present](present/coverage.csv) | 1 / 6 | 12 | 7676 | Chain replacement, retirement, faults and physical timing |
| [queue](queue/coverage.csv) | 3 / 7 | 26 | 200 | Registration, full submission, generation recovery and shutdown |
| [walk](walk/coverage.csv) | 1 / 6 | shared | — | In-memory sample replayed, physical walk outstanding |
| [corpus](corpus/coverage.csv) | 0 / 6 | native only | — | Pinned validator and same-adapter pixel parity |
| [processor](processor/coverage.csv) | 1 / 2 | 15 | 1134 | Host counters and the Rust record reader, writer and judge |
| [readings](readings/coverage.csv) | 3 / 14 | 20 | 192 | Qualified live devices, fixtures and saved-record judge |

The 653 original group tests, 67 [native result tests](adapter/native-evidence.json),
829 new tests, 64 schema tests, 31 [shared tests](shared/evidence.json),
94 [editable row tests](row-evidence.json) and two [device import tests](device-row-evidence.json)
give **1,740 passing tests on each of native O3, native ASan/UBSan, Pilot
and Wasm32**. The [original Wasm replays](wasm-evidence.json) include
the schema. The additional reports above record the new Wasm tests.
The walk reuses present. The shared consumer also rejected 34 invalid
contract arguments. The native corpus comparison covered 128 generated
sequences with 447 frames and 13,432 commands.

The [uninstrumented archive check](linked-evidence.json) matched 12,009
calls. Of 78 tests in those executables, 55 entered K and 23 ran as Rust
controls. The table's archive column covers the original comparison
and excludes the additional adapter suites. All seven portable presentation
cases reached K. Only six of nine processor cases did, so that Rust test
file stays untouched.

The [original campaigns](oracle/previous-sweeps.json) rejected 833 of
840 changes with seven equivalents on 2f0700f0. The [shared campaigns](shared/sweeps.json)
rejected 843 of 844 with [one equivalent](shared/mutation-survivors.tsv)
on 335a4d45. Those pins are retained for unchanged inputs. The 475 new
rejections above bring the total to 2,151 of 2,164 with 13 equivalents.
All 54 targeted changes were detected, including [39 original group
changes](targeted-evidence.json). All 64 original entry bypasses and
the two native result controls were detected separately.

The [input ledger](oracle/sweep-history.json) keeps prior compiler pins,
hashes of the exact staged K and vector inputs and the 54 hand-written
fault results. The 52 campaigns on earlier pins are historical. The
current pin accounts for 475 of 480 refusals across twelve files.
Only dispatch.lsrk changed in the latest sweep. The new fast stage
rejected all 40 after a missing boundary case was added. The original
run rejected 39 before native fallback confirmed the gap. The fast
stage and the full command passed their unchanged controls.

## Checks on Darwin arm64 with rustc 1.100.1

Compiler 3214567e corresponds to Update 7. Base 006's active radix
formatter matches 007 byte for byte. The [core build](evidence.json)
had 197 of 273 sites approved by Lean and the worker run had 622 of
701. The joined library had 1,990 of 2,585 approved on both targets.
That leaves 595 unapproved sites. The compiler separately reported 594
emitted checks. The result renderer had 192 of 213 approved and the
shared test consumer had 147 of 187 on Wasm. The separate imported
array and device checks had 390 of 427 and 528 of 662 respectively on
both targets.

* All 64 original exchange records, including 407 fields, passed through two sibling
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
* The core and worker runners detected all 25 early returns across both sets of bindings.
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

## Verification

Earlier checks passed at 03cc742837 in 11 minutes 36 seconds and after
merging aa4e82d684 in 15 minutes 57 seconds. The schema import change
is 6a38752f64, the device refresh is ff1d4722ea and the instance and
allocation work is 2fc72d82cd. The latest merge was already up to date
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

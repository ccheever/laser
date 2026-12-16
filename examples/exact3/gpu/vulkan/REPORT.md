# Vulkan lead handoff

**Partial at rung 2 on compiler Update 7.** Core is done. The lead
retains adapter. The other 13 groups are open and ready as of e22d8b9ea.
All 15 have directories, so no additional directory-free group is
available to the lead. All 30 inventoried shared interfaces are present.
The 13 groups can start with the [existing handoff](LEAD-NOTES.md).

The provider and instance recovery changes move two more Rust files
(132 lines) to complete at rung 2. The [runtime oracle](adapter/runtime-evidence.json)
compared 1,224 requests and results in 272 traces. All 36 additional
tests passed in optimized native, native ASan/UBSan, Pilot and Wasm.
Skipping and replacing each of three operations failed the comparison.
The [runtime sweep](adapter/runtime-sweep.json) rejected 40 of 40 changes.
A joined run checked both the 785 result vectors and all 1,224 new steps.
The native host is scripted. The ignored physical-device tests still
need a supported driver.

## Coverage at Exact3 fa6a2bcc

| Highest rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 | 72 | 29,345 | Untouched native interfaces, build hook and unreplayed suites |
| 1 only | 0 | 0 | No build-only claims |
| 2 | 48 | 18,676 | 10 complete, 32 partial and 6 replayed |
| 3 or 4 | 0 | 0 | No supported native dependent run or independent audit |
| All | 120 | 48,021 | Each file appears in exactly one ledger |

The complete sources total 1,573 lines and the replayed tests total 1,431.
The other 15,672 lines at rung 2 are the full sizes of **partial files**.
They include unported logic and do not measure translated lines.
The [aggregate](combined-evidence.json) reconciles each local ledger.

## Update 6 shared modules

[SEAMS.tsv](SEAMS.tsv) ranks 30 seams across the 34 originally partial
files, covering 15,880 distinct Rust lines. The lists overlap. The first
inventory landed in 2a09c6093. Each [checkpoint](shared/checkpoints.tsv)
records one publication, in order, and the joined native and wasm32 result.
All 30 records and 100 functions are in [EXPORTS.md](EXPORTS.md).
[LEAD-NOTES.md](LEAD-NOTES.md) maps them to each group's files.
[NEEDS.md](NEEDS.md) lists seven remaining requests for the device,
manifest and measurements owners.

The largest seam was native_result, spanning 20 files and 9,722 lines.
Commit dcf991a45 adopted it for **gpu/vulkan/src/native_result.rs**
(118 lines). The [adapter ledger](adapter/coverage.csv) moves this one
file from partial to complete at rung 2. The [oracle](adapter/native-evidence.json)
compared 785 outcomes with the unmodified Rust source. The nine-line
Rust adapter lends a byte buffer and returns K's bytes and loss bit.
A skipped call failed the success check and replacing K's loss result
failed the comparison. The joined wasm32 library also returned all 785
expected answers. At this checkpoint 29 other modules were published for adoption. Update 7 also adopted provider.
Their K tests establish storage and operation contracts. They give no
additional file credit or evidence of live native resource management.

## Earlier Update 6 group results

| Group | Files at rung 2 / assigned | Existing K tests per build | K calls in the added archive check | Remaining dependency or limitation |
|---|---:|---:|---:|---|
| [core](coverage.csv) | 5 / 5 | 185 | — | Live Vulkan and dependent execution |
| [workers](workers/coverage.csv) | 7 / 9 | 119 | — | Driver compiler, probe timing and prepared object lifetime |
| [access](access/coverage.csv) | 5 / 9 | 44 | 494 | Submission overlay, staging belt and native queries |
| [admission](admission/coverage.csv) | 3 / 6 | 45 | 461 | ValidationView, shader reflection and format discovery |
| [adapter](adapter/coverage.csv) | 6 / 12 | 59 | 620 | Provider callbacks, loader, creation and candidate diagnostics |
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

The 11 added implementation groups passed 349 K tests covering 3,337
recorded calls on native O3, native ASan/UBSan and Pilot. With core and
workers this makes 653 tests per build. Add 64 schema tests, 67 result
tests and [31 shared tests](shared/evidence.json) for **815 passing tests
per build** on native O3, native ASan/UBSan, Pilot and [wasm32](wasm-evidence.json).
Wasm also rejected the first invalid argument in 34 contract tests.
The result replay and both shared consumers are counted once each. Walk reuses
the present campaign. The supplemental native corpus check compared 128
generated sequences comprising 447 frames and 13,432 commands.

The [uninstrumented archive check](linked-evidence.json) matched the
isolated comparisons on 12,009 native calls. Of 78 tests in these
executables, 55 entered K and 23 ran as Rust controls. Repeated calls
and reused test suites do not increase the replay count. All seven
top-level cases of the portable presentation sample reached K. Six of
nine processor cases entered K, so that test file stays untouched.

The 11 new implementation campaigns rejected 436 of 440 mutations.
The four equivalents concern the alignment clamp, updating a timestamp
to itself, moving identical sort keys and canonicalizing a NaN payload.
Their exact locations and reasons are in admission, clock and processor.
All 39 new adapter entry bypasses were detected. Across the original
groups 833 of 840 mutations were rejected, seven were equivalent and
64 entry bypasses were detected. [Those campaigns](oracle/previous-sweeps.json)
retain their compiler 2f0700f0 pin and input hashes. The [new sweeps](shared/sweeps.json)
of the 30 modules and adapter/reason.lsrk under 335a4d45 rejected 843 of
844 changes. The [one equivalent](shared/mutation-survivors.tsv) reaches
the identical point bound in the nested lookup. The final sweeps have
no timeouts. The new skipped and replaced answer controls are separate.
A separate walk control also requires
the original blocking sample to fail if either presentation call is
skipped. No new text or byte parser is claimed.

[Targeted fault injection](targeted-evidence.json) changed one behavior
in each of the 39 new entries. Each altered program compiled and failed
at least one test. Together with the original 15 targeted changes, all
54 were detected. These campaigns are separate from kmutate.

## Checks on Darwin arm64 with rustc 1.100.1

* With compiler 335a4d45 and base 006 the [core build](evidence.json)
  had 197 of 273 sites approved by Lean. The separate K slot owner
  also built. [Workers](workers/evidence.json) had 622 of 701 approved.
  The joined library had 1,277 of 1,512 approved on both targets.
  Lean left 235 sites unapproved. The compiler reported 234 emitted
  checks. The isolated result renderer had 192 of 213 approved, and
  the Wasm shared test consumer had 147 of 187 approved.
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
* Seven [paired samples](oracle/texture-base006.csv) matched checksums.
  For 6,291,456 conversions median time was 21.01 ms in K and 13.39 ms
  in Rust. Peak RSS was 2,277,376 and 2,293,760 bytes respectively.
  This was a shared host and the workload measured no GPU execution.

## Outstanding work and failed checks

* **Shader bake.** The pinned corpus build stopped in bake_corpus.rs at
  line 37. The exact error was “provide the pinned validator with
  EXACT_SPIRV_VAL”. The native command classification check passed without
  baking. No pixel, shader validation or parity result follows from it.
* **Missing integrated dependencies.** The K decision routines consume
  typed snapshots and effect completions. Rust still owns portions of
  the device tables, registration and recovery, native resource lifetimes,
  worker and presentation callbacks, queue submission, other diagnostics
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

## Update 6 verification checkpoint

The integration merge through b6a8643bd supplied 335a4d45. Each publication
passed `./check.sh seams`, which reconciles the ledgers, builds the joined
library on both targets, compares the 785 Wasm answers and runs the
growing shared graph on all four builds. The full `./check.sh` passed after the first adoption and again after
the last publication. The final run took 4 minutes 22 seconds, covering
the 15 group checkers, generated Wasm replays, targeted faults and linked
archive. The shared consumer imports
all 30 modules. The production library imports only the adopted result
module from that set. Device and manifest copies match the peer sources
in the merge. Base 006 supplies the active formatter.

A separate audit reconciled all 120 file assignments with the ledgers,
verified the evidence digests, checked all 130 exports and verified the
line totals for all seven dependency requests. Each published module's
source and tests retained their original hashes through the last commit.
The repository gate `npm run check` passed in 33.41 seconds. It checked
22 cap cases, issue formatting and 2,169 references in 328 LLP documents
with zero errors or unchecked references.

The next work is to adopt the published storage in the waiting groups
and run the native and dependent suites on a supported host. File-level
blockers and reproductions are in the lane's BLOCKERS.md.

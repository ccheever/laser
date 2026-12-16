# Game 3D lead results

The 13 groups cover 142 files and 37,373 physical Rust lines. All 41
source files and all eight examples have integrated K counterparts.
All three shared operations are adopted. No source file remains partial.
Of 93 test files, 90 are replayed, one is partial and two are blocked.
Each Rust path has exactly one writer and one coverage row.

| Highest rung reached | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0, blocked | 2 | 155 | The registration test and its shared helper |
| 1 only | 0 | 0 | No rows only at this rung |
| 2 only | 0 | 0 | No rows only at this rung |
| 3, integrated | 140 | 37,218 | 41 sources (13,400), 91 test files (23,633), 8 examples (185). Includes the partial animation_states test file. |
| 4 | 0 | 0 | Reserved for the coordinator |

## Current result

The [build-only check](oracle/wasm-build.json) now links the native
archive and freestanding Wasm module with Lean in a clean checkout
of aa4e82d684f plus the three-file fix. It passed in 54 seconds with
Clang 20.1.8 targeting the Wasm MVP plus bulk memory. The full lane
checkout passed in 60 seconds with Apple Clang 21. Both produced
zero Wasm imports and all 449 expected ABI exports.

All 13 groups are done on compiler 3214567e. No open group or
unanswered type request appeared at the 19:43 or 19:59 merges.
The [combined receipt](evidence.json) records the commands and
hashes of all twelve child receipts. The 20:03 run passed 374 replay
batches on optimized native, checked native, Pilot and Wasm. It
revalidated the original refusals of 1,544 directed edits and caught
449 native early returns and nine substitutions in the original Rust
test programs. Lean approved 4,852 sites and
retained 3,766 runtime checks on each target.

The gate also required 82 named tests and clients to reach 371
bindings. All 371 trace omissions were rejected. The other 78 bindings
have direct probes without a named consumer in this set of traces.
Trace omissions, native early returns and client substitutions measure
different things. The counts overlap.

The [seam ledger](SEAMS.tsv) covers eight distinct source files
and 4,266 Rust lines. Each row below links to a cumulative check.
The last three playback files also use the animation work record.

| Shared operation | Affected files | Affected lines | Newly complete files | Newly complete lines |
|---|---:|---:|---:|---:|
| [Model accounting](shared/checks/model_work.json) | 4 | 2,568 | 4 | 2,568 |
| [Animation and socket accounting](shared/checks/animation_work.json) | 4 | 1,698 | 1 | 115 |
| [Playback lookup and publication](shared/checks/playing_slots.json) | 3 | 1,583 | 3 | 1,583 |

[Imports by group](EXPORTS.md#imports-by-group) cover all assignments.
[NEEDS.md](NEEDS.md) has no outstanding external type requests.
The [provider comparison](oracle/provider-501.json) reconciles
the 413 files present at the start of the checks with the current 501.
All 26 compiled production and replay inputs matched byte for byte.

The unmodified release programs passed 232 3D and five sky tests
with 31 ignores. Terrain and foliage passed four each. The producer
selection passed 70 cases, two also selected by other groups. The
seven extra clients matched 14 frames, 6,520 glossy pairs, 288 energy
totals, the setup digest and 3,844 loss values. The [paired development run](oracle/development.json)
used the same native archive. All 399 outcomes matched stock Rust,
including 354 passes, 44 ignores and one registration failure. These selections overlap. Their counts
must not be summed.

[Two blockers](BLOCKERS.md) remain. The registration check requires
Bun 1.4.5 and the available runtime is 1.4.2. The lane forbids installs.
No evidence rung is claimed for tests/suite.rs or its registration
helper. The ignored paused-owner test in tests/animation_states.rs
fails at line 299 in both the unchanged reference and the overlay.
Twelve other cases from that file passed. This row is partial.

The sections below retain earlier runs, exact failures and fixes.
The coverage table and current result supersede interim totals.

## Carried-light frames and socket shader

At 10:32 the standalone socket gate passed 16 batches and refused 109
directed edits. Lean recorded 591 approvals and 447 residual checks
on each target. In the first run a seeded missing-entry mutation
attempted to slice at 0xffffffff. Checking the valid entry before
missing inputs now detects that edit by return value, with the original
failure cases retained.

All 32 original socket cases passed in the scratch overlay. The extra
client compared all three carried-light frames through the device wire
provider. The full 21,840-byte shader matched Rust. All 333 native
early returns were refused in that library. The receipt for the full
join still trails the final socket implementation.

## Joined animation work and drawing

The 09:58 run finished at 10:20 on 91ed8193. The eight-group library
had 3,855 Lean approvals and 2,852 residual checks per target. The
root and seven children passed 270 replay batches and caught 814
directed changes. All 296 independent native early returns were refused.
The original release suite passed 232 3D cases and five sky cases,
with 31 ignored. Terrain and foliage passed four each. Development
runs added 40 animation cases and five clients. The original paused
owner failure remains excluded.

The ignored CPU timing case itself has no animation entry. Its default
input ran separately in animated_stages, which matched K against Rust
for 1,000 frames. The ignored 120-frame device case has 34 distinct
animation witnesses. All receipts are linked from evidence.json. The
matching animation receipt is animation/oracle/receipts/step26.json.
The session revision and socket operations postdate that build.

## Attachment resolution

At 10:18 the socket gate passed nine batches, including 128 host pose
updates and exact matrix products. Both targets had 275 approvals and
130 residual sites. All 48 directed mutations were caught. In the
first run, reversing winding classification on both sides of the
transition left the comparison unchanged. Testing classification
directly caught edit 44. A preliminary name test assumed a missing
empty name, but the fixture actually gives node 2 an empty name.

The native scratch overlay passed all 32 socket cases and rejected
317 individual early returns. All 32 reached the list and draw flags,
31 also reached pose and refusal decisions, 27 resolved names and 26
sampled and composed matrices. The 10:16 merge was already current at
513a16a27 with no new notes or groups. Its joined check includes the
first socket stage. Resolution is staged for the next one.

## First socket comparison

The standalone socket check passed both replay batches on all three
arms and caught all 15 directed edits. Both targets had 158 approvals
and 55 residual checks. The original attachment builder produced 32
looks and draw words. The private encoder supplied 65 complete rows.
The test also checks short destinations, malformed matrices, resets and
the untouched suffix. No socket file has a joined claim yet.

## Joined run through animation sampling

The 09:40 run finished at 10:05 on compiler 91ed8193. All eight groups
passed. Each target had 3,662 approvals and 2,641 residual checks. The
root and seven child gates passed 260 batches and caught 745 changes.
All 279 native early returns were caught. The release run passed
232 3D tests and five sky tests, with 31 ignored. Terrain and foliage
each passed four additional tests. The 40 passing development animation
cases include 35 direct witnesses each for admission, pairing and pose
sampling. The paused-owner case still fails on both sides. The raw crowd
case reads a fixture without a call. That fixture is now also fed to K
for numerical comparison. The animation receipt for this join is
animation/oracle/receipts/step25.json.

## Joined run on compiler 91ed8193

The 09:22 run completed at 09:50. All eight groups passed on native and
Wasm. The joined library had 3,406 Lean approvals and 2,285 residual
checks on each target. The root and seven child gates together passed
251 replay batches and refused 687 directed changes. Independent native
early returns were refused at 272 entries. The main suite passed 232
3D tests and five sky tests. It ignored 31. Terrain and foliage passed
four each with receiver witnesses.

The separate animation run passed 40 cases, including ignored scene
tests and both private clock tests. There were 39 direct animation
witnesses. The raw crowd fixture had no direct animation call. The
paused-owner case failed in both trees and is excluded from those 40.
The joined animation receipt is in animation/oracle/receipts/step24.json.
The animation group's own receipt is newer and includes drawing.
The full rerun for pose, pairing and material publication started at 09:40.

The second rig sweep detected 36 of 40 changes. Three surviving
comparisons require equality at a section or payload boundary excluded
by the checked asset layout. The last is an idempotent stride assignment.
The initial snapshot of that sweep lacked the pairing and cache cases
and detected 17 of 40.

## Joined run through rigid sync

At 09:21 compiler 9d7587d8 passed the seven-group check. The archive
in models/oracle/receipts/sync-joined.json records 3,358 approvals
and 2,262 residual checks per target, 237 passing tests, 31 ignored and
257 refused early returns. Its matching models receipt records all 224
directed refusals. The 43 development cases include three without a
direct 3D entry. Separate live clients drove their compressed inputs,
colour refusal and reserved part partition. All eight additional clients
recorded K entries. The original corpus case used three locally baked
models. The allocation census exercised its handshake only. The browser
exporter matched both frames. The setup example remains at rung 2.

Compiler 91ed8193 arrived during this run. The old totals above are
historical. A whole rerun started at 09:22. The upload comparison added
two boundary cases and the new sweep refused 39 of 40 edits. The last
edit requires an impossible byte length, documented in the survivor log.
The earlier palette sweep refused 22 of 23, with one equivalent edit.

## Joined run through model arrival

At 09:00 the combined suite passed all seven child and library stages.
Both targets had 3,219 approved sites and 2,150 residual checks.
The root passed 30 batches and 21 mutation checks. The six child
receipts passed 201 batches and 532 mutation checks. The model slice
is preserved in models/oracle/receipts/arrival.json. The unmodified
release run passed 232 tests in 3D and five in sky, with 31 ignored.
Terrain and foliage each passed four more tests. The 16 shader and
96 capacity comparisons passed. All 234 native early returns were
refused. Of 43 additional debug model tests, 40 reached K model calls,
including all five setup and picture layer tests. The next full run
includes the subsequent sync and browser additions.

## Joined run through visibility

The 08:19 run accepted the pinned six-group build. Both targets
reported 2,539 approvals and 1,307 residual checks. Root, geometry,
clusters, effects, sun and visibility passed 30, 45, 52, 40, 43 and
five batches respectively on native optimized, sanitizer, Pilot and
Wasm. Their directed suites refused 21, 158, 75, 101, 21 and 37 edits.
The joined adapter refused 210 early returns. The unmodified 3D and sky
release run passed 237 tests and ignored 31, with no failures. All 21
geometry and 40 visibility debug cases entered K. Each visibility test
used a pane, shape order or spatial culling entry. Producer and renderer
internals remain separate. The native archive SHA-256 is
6ee9519de07c252f582d5c423d753df046687f1477fd785099274125e11654a9.
This receipt predates model integration.

## Earlier verification

The compiler and Exact3 pins, toolchain, host and command exits are in
evidence.json. All build output is in scratch. No reference source,
shipping code or compiler was edited.

* The 142 paths, file counts, 13 groups, dependency order, single-writer
  rule, three initial coverage ledgers, 309 vendor checksums and frozen schema passed
  validation. The 91 record tests read all 502 fields on native optimized,
  sanitizer and Pilot builds. The independent multi-file test also passed
  on all three builds and Wasm. A separate build with RUST_TREE set
  to an absent directory produced both libraries and ran the graph.
* Lean verified the library for native64 and wasm32. Each has 754 approved
  sites and 447 residual checks. The three-arm differential passed 30
  values batches over 1,189 rows and 43 sun batches over 272 rows.
  The clusters gate added 43 batches over 566 rows. Node ran all 116
  batches on Wasm.
* The gate refused 21 directed values edits plus 21 sun and 55 cluster edits. The
  independent sweeps refused 199 of 200 values edits and 155 of 155
  sun edits. The one equivalent
  case is in mutation-survivors.tsv. No final trial timed out.
* The native shader comparison covered 16 shaders at six output lengths
  each. The integrated release run passed 232 3D tests with 31 ignored
  and five sky tests with none ignored. All eight test programs finished.
  The additional wire example compared all 325 ordinary records and 15
  declaration rows with stock and checked 258 evolution cases.
* All 39 development tests in the five sun modules returned through K.
  Of those, 31 reached the sun functions and eight used the values layer
  alone. The full development and release probes recorded 810 and 79 fit
  calls respectively. Every matrix word and publication decision matched
  stock. The combined release and targeted debug run independently
  rechecked 161 live fit calls. The two direct consumers of the receiver shader passed four
  terrain and four foliage tests in release.
* The differential used a million generated inputs per reader, including
  invalid UTF-8, malformed flags, missing shader anchors and partial
  fields. A separate million-camera probe matched all inputs, including
  15,626 near-plane refusals. All 93 lead binding bypasses failed their
  Rust comparisons.
* For 8,192 three-cascade fits the median was 1.670 ms for Rust and
  2.642 ms for K. Peak RSS was 2,113,536 bytes each. The repeat Rust
  measurement varied by 49%. Raw results are in sun/oracle/bench.json.
* Stock release passed 232 3D and three mesh-gen tests with 31 ignored
  in 3D. The sky suite is the dependent used for the adapter.
* The named benchmark recorded 11 pairs, two warmups and three separate
  process memory readings. Update 4 median time for 256 shader calls was 4.668 ms
  Rust and 29.447 ms K. Peak RSS was 2,113,536 and 2,097,152 bytes
  respectively. Machine noise was high. Retain the shipping implementation.

## Failures and recovery

* The stock development test `every_test_file_is_registered` failed.
  The exact Bun diagnostic and the 317-pass, one-failure suite line are
  in BLOCKERS.md. The adapter development run finished all eight programs
  with 354 passes, one failure and 44 ignores. Its sole failure reproduced
  the stock Bun diagnostic exactly. No installation or filtering was done.
* The default SDK produced `ld64.lld: error: could not load TAPI file`
  and `unknown target arm64e.x1-macos`. SDK 26 resolved the link.
  `xcrun` alone reported `SDK "macosx26" cannot be located`. The
  first package probe reported `awk: nonterminated character class`,
  then matched two paths. The final receipt query selects one installed
  SDK. The same native tests pass with it.
* The first scratch adapter failed with
  `error[E0432]: unresolved import f32`. A typed from_bits helper fixed
  the conversion. The first cross-file write attempt gave LSR0203.
  BLOCKERS.md contains the reproducer and joined-source boundary.
* While adding the wire fixture, the interim suite reported
  `[LSR0102] unknown K function g3_test_wire`. The full reader replay
  and seeded mutations now pass. Earlier mutation misses and one stopped
  non-advancing mutant are described in research.md and BLOCKERS.md.
* The first repository gate printed
  `LLP references and metadata: spawnSync python3 ETIMEDOUT` and
  `Gate exceeded its 60-second budget.` All four prescribed commands
  passed separately. Caps inspected seven categories, 22/22 regression
  tests passed, issue format passed, and ref-check found zero errors or
  unchecked references in 1,640 references and 271 LLP documents.
  The subsequent complete `npm run check` retry passed in 54.01 seconds.

* The branch-wide whitespace check reports
  `vendor/game/math/types.lsrk:74: new blank line at EOF.` The file
  compares byte-identical with its provider. The brief requires unchanged
  vendor copies. The check excluding vendor passes.

* The first sun adapter had five E0599 diagnostics. Rigid and moving
  solids have separate method implementations. The adapter now uses
  typed callbacks for both. The first combined mutation run stopped at
  `assert code.count(old)==1` because the baked guard appeared three
  times. Matching the return expression identifies the intended site.
* The first named-call probe failed with
  `FileNotFoundError: test-entries.tsv`. The instrumenter stopped at the
  closing brace of the generated unsafe call. It now checks coverage
  of the generated wrappers before Cargo runs. A second development
  probe matched the complete set of 39 test names.
* CPU fitting initially rejected a fourth cascade. Rust computed three
  matrices and used all four split boundaries. The new CPU guard and
  ten boundary vectors preserve this while the renderer keeps its limit.
* The subsequent repository check passed in 12.04 seconds, including
  22 regression cases, 271 LLP documents and 1,641 references.

## Local lights

The first native spotlight call failed with `expected G3Spot, found
&G3Spot`. The generated interface passes this small record by value.
The corrected release run passed 232 3D and five sky tests. The combined
gate now passes for this addition. The first 301 stock rows cover
illuminance, projection, light packing and cell ranking. The larger
32-batch standalone replay passed 15 frames, refusal cases and one
stable distance sort. It rejected all 32 directed K mutations.
Every frame compares binding, offset, length, every data word and all
seven work counts. A directed grid fault that inserts a weak candidate
at slot 14 escaped the original ranking fixture. The weak late
arrival now fails the mutation. Split-only updates and 10 refusal cases
exercise the preflight. Two further frames cover a camera translation
and exactly 15 candidates. The refreshed grid sweep refused 39 of 40
edits. The equivalent edit visits an empty old box. The projection
and illuminance sweeps each refused 37 of 40, with six equivalent
cases in clusters/mutation-survivors.tsv.

The combined integration with the grid adapter passed release and all
41 development cluster tests. Of these, 38 entered the grid, one
reached K values only and two ran their own arithmetic. Independent
Rust replay matched 3,524 frames, 403 selections, 75,130 ordered
writes and 66,728,720 bytes. The ledger credits the grid and the six test files where
every case reached the grid.

Lamp validation matches 126 stock batches on Wasm. A separate integrated
probe passed all eight lamp unit tests and both ignored cluster
cases in isolation. Their additional 3,007 frames matched stock. The first batch harness needed an explicit iterator
lifetime (E0700). A short writable slice needed take_mut (LSR0105).
The separate native fault probe rejected early returns in all 87
then-current lead bindings.

## Latest integration probes

The receipt from 712763f7c covers lamp validation, sorted updates,
socket poses and tile work. All seven revision cases and eight lamp
unit tests entered K, including the negative-range refusal. The two
additional cases and the six scene helpers used in these suites now
have integrated coverage. The optional recording path still awaits
the gate with the frame encoder. Since this run, the provider set grew
to 313 files including the upstream game-core changes in 2cd2451f3.
The callback, example and glow integrations are running separately.
The separate callback build verified on native64
and wasm32 with 863 approved sites and 470 residual checks on each.
It passed 232 active 3D tests and five sky tests in release, four terrain
and four foliage cases, 39 sun and 41 cluster development cases, all
eight lamp units and both explicitly selected ignored cluster cases.
The picture and timing runs added 3,007 frames and 27,323 ordered
writes. A separate probe rejected all 102 early-return injections.
The tolerance harness matched 185 lights and 3,844 samples on Wasm.

The first frame mutation sweep reported `40 seeded, 35 refused, 0 timed
out, 5 SURVIVED`. Additional malformed and exact-boundary loans exercise
the missed tile checks. The repeat sweep refused all 40 without timeouts.

The independent 43-batch cluster run passed all three native arms
and Wasm with 55 directed faults refused. A later 50-batch build
also passed its clean native and Wasm tests. Its batched fault
experiment hit the documented filename issue with `faults-0.lsrk`.
Clang reported `expected ';' after top level declarator`. The regular
gate uses the valid name `bad.lsrk`.

The browser example matched 116,055 bytes, two frames and five real
CPU loop totals. The K device encoder also matched all 147 recorded
revision and slice frames. With explicit stream retry and the seed
setter, both targets verified with 989 approved and 605 residual sites.
The separate binding probe rejected all 108 early returns.

The local-light benchmark repeated the 141 illuminance cases 1,024
times per sample. The median output-word time was 1.211 ms in Rust
and 4.364 ms in K. Peak RSS was 2,113,536 and 2,129,920 bytes
respectively. The paired median change was +92.7%. The machine was
busy and the middle half ranged from +42.4% to +238.0%. See
clusters/oracle/bench.json for all 11 pairs.

The repository gate later reported `spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` The four separate checks passed.
All seven budget categories and 22 cap tests passed. Issue format
passed and the reference checker found 1,707 links in 32,214 files
across 271 documents with zero errors and zero unchecked references.

## Glow tracks

The first effects gate adds a fourth ledger. Seven tracks, 190 tick
readings, 48,640 displayed phases and 17 extra samples matched on all
three arms and Wasm. Each tick checks both edge phases and a rolling
64-bit digest over every RGB word. All 12 targeted edits were refused.
Lean approved 193 sites per target with 72 residual checks in the
values and glow library. The first combined boundary test produced
`suite.test_g3_glow_boundaries ... Lean cutpoint check failed`.
Splitting admission, short loans and sample comparisons into three
tests retained all assertions. This receipt is effects/evidence.json.
Producer state and text remain in Rust in this first slice.

## Earlier checkpoint before glow integration

Eight ready groups remain open. Geometry has been claimed. The lead finished local lights
and is verifying effects, glow and particle emitters (six paths, 3,017 lines). The other groups’ path lists, owners,
prerequisites and K entry points are in GROUPS.tsv, PLAN.md and README.md.
Their code and test adapters have not landed here. Integrate them in
provider order before claiming any whole-crate rung. The separate
development failure also requires the project's pinned Bun runtime.
See BLOCKERS.md for the toolchain constraints and research.md for the
limits of the release experiment.

## Glow owner replay

The expanded effects receipt supersedes the four-batch track receipt.
All eight batches passed on native optimized, sanitizer, Pilot and Wasm,
with all 30 directed mutations refused. Lean approved 298 sites and
retained 192 checks per target. The gate also compared 200 owner changes,
36 deadline cases and 4,429 shader bytes. The first shader join reported
`[LSR0102] unknown K function base_find`. Adding the unchanged base text
provider resolved it. The live adapter is awaiting integrated verification.

## Compiler update 4 in progress

The branch merged 3b5476346 and the pinned compiler is now 9d7587d8.
The earlier receipts and benchmarks identify their original compiler.
Two pre-update scratch runs were superseded, one during isolated
mutations and one after its release command. Neither supplies a receipt.
The manager sweep reported `40 seeded, 37 refused, 0 timed out, 3 SURVIVED`.
It missed the separate view and position preconditions and the inclusive
stage 2 and 0x3fffffff source limits. The new checks use independent short
loans and the exact maximum. A fresh sweep and joined run are pending.


A standalone probe of the complete glow adapter ran all nine original
development tests and observed 14 distinct native entries. Its 123
lead binding refusals and the associated pre-update run are historical.
The four-group build on update 4 passed with 1,115 approved and 746
residual sites per target, unchanged from the corresponding glow build.

The update 4 effects gate verified 441 sites with 275 residual checks
per target. All 29 tests passed on three arms and Wasm and all 56 directed
edits were refused. It checked 16 atmospheres, 20 growth endpoints, 192
owner and view changes and 16 shader combinations. The first Rust harness
failed with E0277, `cannot add i32 to u32`. Typing the fixture lane as
u32 fixed the generator. The adapter uses runtime calls for GrowTrack
construction and end_tick, so it cannot serve Rust const evaluation.
The two affected source files remain partial until integrated results
are available. The combined receipt at the top predates update 4.

A run that started before compiler update 4 finished its Rust tests and
its comparisons. The root and clusters named 2f0700f0, while the sun
and effects checks named 9d7587d8. This run earns no coverage. The
integration gate now compares both pins before accepting each lead
receipt and defers publication until the joined checks pass. The guard
accepted both group receipts from the earlier consistent run and
rejected the two mismatches with `compiler pin 9d7587d8… differs from
joined pin 2f0700f0…`.

The surface adapter first failed with three E0308 diagnostics including
`expected &G3Atmosphere, found G3Atmosphere`. The generated ABI borrows
the larger records. After borrowing the atmosphere and growth track the
joined native probe rejected all 141 early returns. The public one-field
float import passed on all three arms. The writable-record call still
reports LSR0203. The latest repository gate reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` Rerunning the four components
passed seven budget categories, 22/22 cap cases, issue format and 1,842
references in 36,157 files across 299 LLPs with zero unchecked.

## First complete rerun on compiler 9d7587d8

The joined run and all three child receipts agree on both pins. Values,
sun, clusters and glow passed 30, 43, 51 and eight batches on optimized
native, sanitized native, Pilot and Wasm. The respective directed refusal
counts were 21, 21, 75 and 30. The manager boundary rerun independently
rejected 40 of 40 edits with no timeout. The joined verification reported
1,115 approvals and 746 residuals per target. The release overlay passed
232 3D cases with 31 ignored and five sky cases. Terrain and foliage
each passed four. All nine development glow cases entered K. The run
rejected 123 early returns and compared 161 live cascade fits.
The cluster observer compared 3,524 frames, 403 selections, 75,130 writes
and 66,728,720 bytes. The example compared 116,055 bytes over two frames,
five CPU runs and 147 recorded frames. Only one slack case enters the
renderer, so its file remains at rung 2. The other two calculations use
the original inputs with the standalone K replay.

The root receipt identifies the glow-only child preserved at
`effects/oracle/receipts/glow.json`. The newer effects receipt also
covers atmosphere and surface changes. A separate development run
passed all 12 cases in the two effect suites and their private unit
tests, still using the stock particle implementation. The next joined
run includes that surface adapter. Batching independent edited call
graphs is now the default. The isolated mode remains available.

## Particle differential

A first directed run stopped on `AssertionError: ('dst[3]=0x3f800000', 2)`.
The glow and particle encoders shared an assignment. Five edits now carry
the surrounding statements to identify just one fault each. The corrected
34-batch suite rejected 97 edits. The next run added enum transport and
seven off-grid glow phases, passed the same 34 batches and rejected all
101 edits. Each target reported 723 approvals and 368 residuals. The
new cases compare 64 constructor and edit sequences, 96 emitter payloads
and validation results, 64 placement queries and 240 scoped changes.

The separate page sweep reported `40 seeded, 30 refused, 0 timed out,
10 SURVIVED`. The expanded tests exercise the largest allowed frame,
both short loans independently, incorrect and repeated completions,
the empty stream, exhausted CPU state and a native-only device command.
The first independent glow sweeps missed one phase edit, seven table
edits and five shader edits. These totals are independent of the
directed suite. Boundary probes and a second sweep are in progress.

The standalone renderer probe passed 12 development cases with the
particle implementation removed. Eleven test threads recorded native K
returns. These included four independent particle validation callers
in the wave suite, one exercising removal, placement, draws and time.
The cone, ring and torus case still invokes the unported geometry group.
The new native probe rejected all 162 injected early returns. The
independent surface sweep rejected 39 of 40 changes. Its equality edit
writes the positive-one bits already present in the payload. The effects
survivor ledger also records three checks implied by the exact glow
reservation and the equality branch in the sorted owner lookup.

## Joined surface result

The December 15 run completed at 07:05 Pacific on 9d7587d8. The parent
and all child pins and hashes matched. The surface receipt is preserved
in `effects/oracle/receipts/surface.json` while its group moves on to
particles. Compared with the previous joined run, the effects suite
grew to 29 batches and 56 directed refusals. The parent recorded 1,258
approvals and 829 residual sites per target, 141 early-return refusals,
161 live fits, 232 3D and five sky passes with 31 ignored, and four
passes each for terrain and foliage. The public growth methods execute
through K at runtime. The adapter cannot evaluate them in a Rust const
expression. This is a limitation of the mixed build.

The repository gate passed in 42.01 seconds including 22 cap tests,
issue format and 1,842 references in 36,170 files with no unchecked
references. The refreshed sun and cluster timing medians are in
research.md with the measured noise and peak process memory.

## Geometry assignment

At the 07:07 merge the shared ref was unchanged at 3b5476346 with no
geometry directory or lead requests. Geometry was the prerequisite
of six open groups counting transitive dependencies, the largest
remaining number. Its standalone claim changed only the state field.
Seven initial rows account for 2,680 lines and carry no coverage credit.

The repeated frame and page sweeps each rejected 40 of 40 edits with
no timeouts. The eight local light implementation files have now all
had an independent sweep. Every surviving non-equivalent edit has a
test. The 22 rows are covered, with the standalone slack file retained
at rung 2. The cluster group is marked done.

The first primitive probe failed on `[LSR0002] expected binding name;
found out`. A local name change exposed `[LSR0107] parameter mode
mismatch for ix` because edit applied only to the first of two
parameters. Both mutable loans now carry their own mode. The geometry
gate then passed ten batches on all four arms, 325 Lean approvals and
131 residuals per target. All 39 directed mutations were refused.

All ten original shapes cases passed in development with the primitive
module replaced. The trace recorded 60 distinct test and entry pairs,
including sphere, cylinder and capsule for every segment count from
3 through 256. The probe also refused 178 early returns independently.
These checks precede the joined dependent run.

The new glow sweeps rejected 40 of 40 on track sampling, 39 on owner
rows and 37 on shader edits. The 13 initial deadline survivors fell to
one after adding malformed loans and owner keys. Both original shader
room survivors were caught on rerun (40 of 40). The five surviving
changes on these reruns are covered by the effects survivor ledger.
A first emitter sweep caught 34 of 40. The new cases exercise exact
argument lengths, an invalid world-space flag, the binary32 value
2^64 and unused components of a point spawn.

## Particle integration and heightfields

The combined run ending at 07:24 passed 237 release tests with 31
ignored. All five wave0 cases, all three unit cases and three of four
effects integration cases reached K. The remaining cone, ring and
torus case reached four K entries in the separate geometry probe.
The joined run refused all 162 early returns. Native64 and wasm32
each had 1,486 Lean approvals and 922 residual checks. Values, clusters,
effects and sun passed 30, 52, 36 and 43 batches respectively with
21, 75, 101 and 21 directed faults rejected.

The first heightfield fault run caught a bad final neighbour as
`Trap(Overflow ... integer overflow: -35 outside Scalar(U32))`.
A direct endpoint assertion now catches that edit before a bad
address is computed. All 62 directed refusals then passed. The
12 geometry batches include six grids, 1,519 samples and twelve
error cases. Each target reported 417 approvals and 182 residuals.

At 07:26 the shared ref advanced to 49a000de2. No new group or
request landed. Three new and five updated core sources brought
the unchanged vendor set to 320. The next joined check includes
the primitive and heightfield adapter.

## Mutation follow-up

The first independent particle-owner sweep refused 28 of 40 changes.
The missing probes covered exact row capacity, malformed keys and
scopes, blend validation, per-view deadlines and empty headers. The
second owner and emitter runs each refused 40 of 40. Placement initially
refused 37 of 40. The corner order is now checked before taking extrema.

Vertex records rejected 40 of 40 and primitives rejected 39 of 40.
The remaining private branch is documented in geometry/mutation-survivors.tsv.
The initial heightfield sweep missed four edits. The new probes test
each non-finite endpoint, the exact 1,048,576 vertex boundary, damaged
dimensions and an extra completion after the final sample. The repeat
refused all 40 edits with no timeouts.

## Architectural meshes

The stock observer reproduced all six closed meshes in the original
heightfield suite plus twelve probes including reversed and repeated
points, open and closed profile ends and the springline boundary.
All twenty batches matched on the three native arms and Wasm. Native64
and wasm32 each had 723 approvals and 245 residual checks. An initial
mutation run stopped with `AssertionError: ('0x40490fdb', 3)` because
three angle calculations now use the same constant. Naming the
primitive binding in that mutation restored a unique target. All
98 edits were refused. The separate joined ABI probe rejected 192
early returns. The placement sweep now refuses 38 of 40. Its two
remaining equivalent changes are in effects/mutation-survivors.tsv.

## Joined primitives and effects

The 07:38 run passed 232 3D tests and five sky tests with 31 ignored.
Every one of the twelve effect entries and all ten shape tests returned
through K. The two heightfield probes also used K. Architectural tests
still used the stock builders in this run. All 184 early-return edits
were refused. Native64 and wasm32 each had 1,732 Lean approvals and
1,056 residuals. Values, geometry, clusters, effects and sun passed
30, 12, 52, 39 and 43 batches with 21, 62, 75, 101 and 21 directed
faults refused respectively. The matching geometry receipt is saved
as geometry/oracle/receipts/height.json. The newer standalone geometry
receipt includes architectural primitives. Effects is marked done.

## Organic mesh replay

The development probes passed the original 16 shapes and heightfield
cases and 12 surface cases, with 87 and 261 distinct test and entry
pairs. All six architectural builders and all three expected panics
reached K. The initial architectural and profile sweeps each missed
four changes. The new checks cover a coplanar winding, each equal
bevel extent, zero depth, the exact springline threshold, minimal and
odd profile sizes, the radial cap threshold and a marginal ear.
Both reruns refused all 40 changes with no timeouts.

The first organic compile reported `[LSR0010] mixing operator precedence
classes requires explicit parentheses` at the edge-table key test.
After grouping the shift, the 17 grass, boulder and canopy meshes
matched on Wasm. In the first independent fault run, truncating a
midpoint index gave `test_g3_refuse_106 ... slice.set(1134) out of
bounds (len=1134)`. Each subdivision now checks the welded vertex
count against the number of triangles before starting another pass.

The rerun passed all 39 batches on the three native arms and Wasm
with no fuel exhaustion. All 128 mutations were refused. Both targets
reported 938 Lean approvals and 339 residuals. The 07:45 merge brought
no additional group directories, requests or provider changes. The
combined run includes the three new organic entry points.

## Joined check failure and correction

The 07:45 combined run failed in the effects suite at 07:52.
`test_g3_refuse_78` returned `Trap(Overflow { detail: "integer overflow:
4294967296 outside Scalar(U32) [0, 4294967295]" })` in Pilot.
The deliberate change from rows+1 to rows+2 reached the maximum row
probe before a comparison could refuse it. The test now checks a
one-row reservation before both upper bounds. The ten original
mutations in that batch and 40 ordinary checks passed on all three
arms. The whole joined check was restarted with the ribbon port.
The last successful aggregate receipt remains the 07:38 run.

## Ribbon differential and geometry baseline

The geometry gate matched all twelve ribbon paths including vertical,
climbing, mitered and sharp lateral and vertical joins. It passed 42
batches on all four arms and refused 158 directed edits. Both targets
had 1,194 Lean approvals and 417 residuals. The separate ABI probe
refused all 198 early returns. With all four geometry sources replaced,
the 21 original geometry cases passed in development. The two remaining
test files await the full release and dependent run before promotion.

The first independent noise and organic sweeps refused 35 and 39
of 40 changes. After checking the upper clamp and the exact squared
normal threshold, the reruns refused 36 and 40. The four equivalent
changes are recorded in geometry/mutation-survivors.tsv. The newest
threshold assertion postdates the 42-batch geometry receipt.

The boulder baseline matched every word on 96 meshes. Median time
was 2.562 ms for Rust and 1.896 ms for K, with peak memory of
2,621,440 and 2,211,840 bytes respectively. See geometry/oracle/bench.json
for the raw timings and the separate typed Rust result.

## Next group and repository checks

At 07:54 the shared branch still had visibility open with no directory.
It has five downstream groups, the largest remaining number. The lead
claimed only its state in 31294e094. Nine paths account for 1,631
Rust lines. Seven open groups account for 85 files and 23,696 lines.
The repository check passed in 15.06 seconds, including all 22 cap
tests and 1,889 references in 39,682 files across 299 LLP documents.

## Fault-target repair

The next aggregate attempt stopped at `AssertionError:
('if ((corner>>i)&1)==0: shift=-shift', 0)`. The corner calculation
had moved to a helper returning the offset. The directed edit now
changes the sign of that returned offset. All 101 effects targets
are unique. The corrected standalone gate passed 40 batches and
refused all 101 edits. Each target reported 724 approvals and 368
residual checks.

The first ribbon sweep caught 27 of 40 edits. After factoring out the
capacity, miter, alignment and side decisions, the new selection caught
32 of 40. The next cases cover the exact reversal, vertical, diagonal
and face-normal thresholds, a degenerate miter and the tied projections.
The active implementation and these cases passed the Wasm replay.

## Visibility replay

The oracle compiled the three original Rust modules against recording
registrar and record callbacks. A first observer build failed with
`E0382: use of moved value` because the probe for the shadow-read handle
lacked Copy. The observer now copies that handle like the reference.
The first mutation stage could not locate the shader edit inside a
function. The suffix now lives in the text routine itself. The replay
passed five batches on all four arms with 178 approvals and 63 residuals
per target and all 37 directed changes refused. The vectors contain 20
cell validations, 576 record placements, six pipeline sequences and
both shader texts. Static and moving registrations matched each other.
The native bypass probe caught all 210 early returns. Initial independent
sweeps rejected 38 of 40 culling edits and 39 of 40 pane edits.

## Models and sweep follow-up

The 08:04 merge was current at 49a000de2. The lead claimed models
in 97239f8d8 after checking the ref again at 08:05. Six open groups
remain, totalling 69 files and 18,874 lines. The last ribbon and
culling sweeps each refused 39/40. The surviving edits are equivalent
on the reachable inputs documented in the two groups' survivor tables.

The model replay passed three batches and 35 directed changes. There
were 205 approved sites and 50 residuals per target. The first sweep
refused 36/40, then 40/40 with the extra capacity and disabled-field
checks. The first K parse refused an elif at joined line 1430. The
tags now use separate branches. The initial ABI probe gave three
E0308 argument errors for look values passed by value. Passing the
generated references fixed these and all 219 early returns were caught.

The first model development overlay passed 43 active tests across
the models binary and six suite modules. Twenty-six cases called
model-look entries. The others exercise admission, setup or another
owner. This slice gives those test files no coverage credit.

## Model catalogue and pool admission

The setup digest, original 320 looks, 72 pool layouts and 86 catalogue
cases passed seven batches and 70 directed changes. Native and Wasm
each reported 351 approvals and 212 residuals. The native bypass probe
rejected all 224 early returns. This ledger counts models.rs as partial.
The masked resident bits, transfer control and draw callbacks still
need integration. Setup's two test files and Wasm example have rung 2.

The observer first failed with E0583 for the nested setup module and
E0308 for an eight-bit border. The explicit module path and u32 fixed
both. K refused a shortened mutable slice with LSR0105 and LSR1003.
Exact-sized storage exercises each capacity. The first directed change
to the pool classifier triggered a Pilot bounds trap at index 4294967295
of six. Admission now rejects an invalid pool before indexing. The first
independent sweep caught 37/40 catalogue changes. The three remaining
edits concern equality at 512 MiB and decreasing layer numbers.

Four more catalogue vectors now cover descending layers and the byte
total immediately below, at and above the budget in steps of one
vertex. Rust accepted equality and refused 36 bytes more. Both guards
use the same limit check. The updated gate passed all seven batches,
90 catalogue cases and 72 directed edits. Lean reported 353 approvals
and 212 residuals per target.

## Integration at 08:23

The shared ref remains 49a000de2. No new group requests or directories
were present, and all 320 vendored files matched their providers. The
repository check passed in 14.66 seconds including 22 cap tests and
1,889 references across 39,726 files and 299 LLP documents. The model
admission overlay passed all 43 active cases. Forty entered a model K
function. The live GPU sample, invalid normal admission and part-number
separation tests made no such call. The full models, lifecycle, stand-in
and compressed-model test files have no replay claim on this basis.

The first setup sweep caught 32/40. One edit removed the successful
layer-255 case without changing the digest. The export now releases
the hash only after that row passes. The directed repeat caught all
73 changes. The other seven edits affect unreachable failure paths or
unused capabilities in this fixed uncompressed, single-picture example.

## Joined mutation selection

The next joined run passed all six child gates but stopped at
`AssertionError: ('if (over.mask&2)!=0', 2)` before the integrated
Rust run. The new model payload has the same presence test. The
original mutation now selects the complete metallic assignment in
values/finishes.lsrk. All 21 original mutation targets occur once in
each of the joined setup, arrival and sync builds. No case was removed.

## Group arrival

The model gate passed 16 batches on the three native arms and Wasm.
All 140 directed edits and 234 native early returns were caught.
Each target has 831 approved sites and 891 residual checks. The
development adapter passed 43 tests. Thirty exercised the new
arrival module and all nine of its arrival entries were witnessed.
The initial observer failed with E0639 on the non-exhaustive Material
literal. Compiling the original declaration locally fixed it. Two
Lean cutpoint failures and the bounded trace reader are in BLOCKERS.md.
The first standalone scratch runner also imported an old groups.py
and failed with AttributeError. With the project module first, all
14 initial batches passed, followed by the two extra payload and
capacity cases in the full gate.

The catalogue sweep repeat caught 39/40. The pool classifier can
return 0 through 5 or u32::MAX, so the remaining comparison at 6 is
equivalent. The setup repeat caught 33/40. The other seven changes
are documented above.

## Rigid sync development

After the 08:39 merge, six files from the core provider changed. The
324-file vendor snapshot matches the local origin at 74a884c05. In a
separate development overlay, 43 debug model tests passed. Forty
called model entries. The other three check reserved part IDs, the
asset provider's colour refusal and compressed texture sampling on
the device. The trace does not give those three cases direct credit.
All 253 early-return checks failed as expected in the subsequent
build with the group hash, layer index, motion and debug decisions.

The first 208-edit sync run stopped on test_g3_refuse_180 with
`Trap(Overflow { detail: "integer overflow: 4294967296 outside Scalar(U32) [0, 4294967295]" })`.
The edit had disabled the full-count guard and overflowed the counter.
The replacement falsely reports that adding to the full counter
succeeded. The same test still requires an explicit refusal and checks
the exact ordinary increment and decrement. Its input is unchanged.

The first seeded arrival sweep rejected 29/40 changes. The repeat
rejected 36/40 after adding version selection, short transfer and
payload buffers, insufficient metadata, shutdown and search cases.
Three equivalent changes remain at equality. When written equals
the bound, subtraction returns zero. When either section is empty,
the index check still refuses part or picture zero. The other change
joins two capacity guards with AND. Separate shortages for order
and slot storage are now in the repeat suite.

## Model scene and browser inputs

The repeat stopped at `test_g3_refuse_192` on all three arms. Negating
the products on both parent edges had cancelled. A one-edge identity
case now distinguishes them. The targeted repeat also caught a missing
intermediate observation at `test_g3_refuse_201`. Swapping two disjoint
shader edits changed neither final output. The first expected length
was off by four bytes and failed `test_g3_model_metadata`. The corrected
intermediate size is 380 bytes, followed by 384 bytes. The repeated
checks at indices 190 through 223 all passed, including all 27 original
batches. The separate Wasm replay and all 257 native early-return checks
passed. The full combined run is pending.

The development overlay passed the 43 model tests again, plus eight
focused cases. The latter include three unmodified ignored tests for
a three-model contact sheet, the census input with 1,000 owners and
the 90-tick measurement at 1,000 and 8,000 owners. The census release
file was already present. No separate memory claim uses that run. Five
additional checks covered the original reserved IDs, colour mismatch,
24 compressed or reference records, browser bundle contents and every
byte of the two exported GPU frames. The device produced a 1,920 by 96
contact sheet and three manifest entries. This is a generated corpus.
The browser test uses the original renderer to supply frame inputs.

The upload sweep improved from 36 to 39 refusals out of 40. The one
surviving conjunction now has separate short-state and short-plan
cases. One trial was suspended between compiler jobs during a release
build to respect the host process limit. The timed interval includes
that pause. The 08:58 merge found no upstream changes or group requests.

## Model gate with clock-independent sync

The follow-up gate passed all 27 original batches on optimized native,
sanitized native, Pilot and Wasm. All 224 directed mutations were refused.
Both targets have 1,062 approved sites and 1,131 residual checks. The
root receipt still refers to the arrival version archived above until
the joined run with the later implementation finishes.

## Clock and palette bytes

The standalone gate passed four batches on all three arms and Wasm,
with 156 approvals and 54 residual sites on each target. All 21 directed
changes were refused. The first repeat failed on `test_g3_refuse_4`.
The old and new IDs had happened to match during a same-tick edit.
The replacement test keeps three distinct rows. The independent sweep
rejected 40/40 clock and 21/23 palette edits. One palette edit leaves
the row count unchanged at equality. The other now has a 49-row input
with room for 50. All 264 native early returns were refused.

The development run passed 40 cases, 37 with direct clock or byte
encoder entries. The ignored paused-owner case failed at the same
assertion in the overlay and unmodified Rust. See BLOCKERS.md for the
stock command result and why that test is excluded from the pass count.
The initial mixed-precedence expression in the K replay failed with
LSR0010. Parenthesizing the packed selector fixed the build.

The sync, metadata and bundle sweeps rejected 38, 36 and 36 changes
respectively out of 40 each. The repeat adds disabled colour channels,
one bad channel at a time, truncated and exact catalogue rows, u32
vertex totals, slot capacity, an exact device arena and exact frame
output lengths. Wasm passed these additions. The sole equivalent bundle
edit is recorded in models/mutation-survivors.tsv.

## Palette staging and repository check

The upload gate passed seven batches on all three native arms and
Wasm, with 184 approvals and 84 residual checks per target. All 50
directed edits and 272 native early-return probes were refused. The
observer captured 1,152 bytes, including gaps, and all three ranges.
Integrated evidence is pending for this slice.

At 09:15 the repository check passed in 19.89 seconds. The budget
checks and 22 cap tests passed, issue format passed, and reference
validation checked 1,978 references in 43,482 files and 299 documents
with no errors or unchecked references.

## Compiler transition and pose replay

The 09:17 combined run failed during the pin switch. Geometry failed
with “suite.gm_large_angle (function 81), declared on K line 1486:
Lean cutpoint check failed. Function not proved.” Its Wasm gate reported
1,229 of 2,154 sites. Cluster native verification reported
`"certify_ok":false` and `gm_sin_cos` blocked by a cutpoint. The effects,
sun, visibility and models gates reported compiler 91ed8193 differing
from the joined 9d7587d8 pin. No mixed receipt was accepted. The 09:22
rerun on the new pin cleared geometry and clusters without a source
change, with 45 and 52 passing batches respectively.

On 91ed8193 the animation replay passed 11 batches on the three native
arms and Wasm. It refused all 78 directed changes. Both targets reported
525 approvals and 612 residual checks. A separate joined native build
refused 274 early returns. The first dynamic three-clock loop failed
the Lean cutpoint check. Handling each of the three bounded positions
explicitly and separating the replay's inner case resolved it. The
initial replay used read-only take on writable buffers and failed
LSR0105 and LSR1003. The writable take_mut form passed.

## Rig binding, cache and pairing

On 91ed8193 the group check passed 16 batches on native optimized,
sanitized, pilot and Wasm builds. It reported 570 approvals and 678
residual checks per target, 108 detected changes and no exhausted fuel.
The joined library refused all 279 early returns in a separate probe.
The five baked fixtures include motionless and mirrored geometry.
All 256 cache selections and all paired clip error combinations passed.

The first native adapter attempt reached the scenes but failed the entry
assertion. The phase-key lookup had moved inside the K evaluator and
no longer crossed the ABI. The adapter now independently compares the
selected key with the K clock endpoint contract. The repeat passed
40 original tests. Of those, 39 have direct K witnesses. The remaining
case checks the crowd fixture itself. Its data also drives the K replay.
The paused-owner assertion still fails identically in stock and overlay.
The independent pose sweep first missed seven changes. Range, header,
unchanged scratch and motionless cases brought that down to one.
The ledger awaits the full dependent check for the new entries.

## Animation drawing

The native, sanitized, pilot and Wasm runs passed all 20 replay batches,
with all 134 directed changes refused and no exhausted fuel. Lean
reported 736 approvals and 772 residual checks per target. This includes
all 17,529 expanded shader bytes and 12 placements, with separate
missing-part and short matrix checks. All 282 native early returns
were refused. All 40 passing original animation cases passed again,
including direct shader, fragment and placement witnesses. The existing
stock divergence is unchanged. The aggregate rerun is still pending.

The initial shader test used the reserved name `out` and failed LSR0002.
The placement replay initially failed its Lean cutpoint check on the
three conversion loops. Giving the float and camera conversions separate
helpers resolved it.

## Owner lookup and animation slot reuse

The group passed 25 replay batches across all three native arms and
Wasm and detected all 169 directed edits. Both targets reported
789 approvals and 838 residual checks. A separate joined native check
refused all 293 early returns and passed 40 scene cases, including the
typed animation sync callback. The 192 transitions compare both sorted
tables with the Rust implementation. The full aggregate check for
these new paths is pending.

## Browser and crowd workload

The timing gate passed 26 replay batches on native and Wasm with
177 refused directed edits, 847 approvals and 910 residual checks per
target. A native joined probe refused all 296 early returns. Three
additional clients matched the two socket frames, byte-count loops
at 0, 1 and 4, and all three timing stages. The two ignored timing
tests passed with their original inputs. Of these, the 120-frame
device test reached K and the default 1,000-frame timing loop stayed
in Rust. The direct comparison now also asks for 1,000 frames. The
three workload rows remain at rung 1 until this path is integrated.

## Session check at 10:07

The standalone animation gate now passes 30 replay batches on all three
arms, with 863 approvals and 919 residual checks per target and all
197 directed changes refused. An independent native check rejected 304
early returns across the eight-group build. In the first adapter run the
required notification witness was missing. Original models arrived
before any owner existed. Moving slot iteration into K made empty
arrivals observable and added checks for holes and repeated matches.
The rerun passed all 40 animation cases and five extra clients, including
the native 1,000-frame checksum comparison. The joined receipt trails
this step. The paused-owner failure is unchanged.

The first placement sweep caught 26 of 40 edits. The shader sweep caught
34 of 40. Added malformed spans, short outputs and incomplete shader
inputs to exercise the surviving guards. Repeat sweeps are in progress.

## Native socket bridge and refreshed baselines

At 10:12 all 32 original socket tests passed in a scratch overlay,
including the ignored work and pixel cases. All 32 reached the K draw
word update. Of those, 31 constructed an attachment, 27 set an offset,
22 encoded a row and two set the view. All 309 early returns in that
library failed their independent native probes. The joined check will
rerun the suite before any rung 3 upgrade.

The repository check at 10:08 passed in 14.17 seconds, including 22
cap checks, issue formatting and 2,089 references in 47,048 files
across 310 LLP documents. The 91ed8193 benchmarks below are 11 paired
runs each on the shared machine. Times are medians in nanoseconds.
Percent changes are medians of paired changes. Raw samples, typed
Rust timings and separate process RSS are in each oracle/bench.json.

| Input | Rust | K | Paired change | Rust peak bytes | K peak bytes |
|---|---:|---:|---:|---:|---:|
| Lit shader preservation | 3,096,875 | 14,569,416 | +385.14% | 2,113,536 | 2,113,536 |
| Three shifted cascades | 1,095,958 | 1,790,292 | +61.83% | 2,097,152 | 2,097,152 |
| 144,384 illuminance samples | 1,169,500 | 1,991,959 | +68.78% | 2,113,536 | 2,113,536 |
| 96 boulders | 2,662,875 | 1,783,375 | −32.85% | 2,637,824 | 2,211,840 |

## Animation registry and repeated mutations

At 10:25 the animation registry passed 31 batches and all 199 directed
edits. Each target had 867 approvals and 919 residual checks. Both K
IDs match the original list. The 40 scene cases and five supplemental
clients passed in a native overlay, with 319 refused early returns in
that build. The shader sweep now detects 40 of 40 changes. Placement
detects 37 of 40. Its three equal-coordinate assignments are recorded
in animation/mutation-survivors.tsv. The original paused-owner failure
remains reproducible. Its input reaches K, so animation_states.rs stays
partial even though the production group has no pending bodies.

## Attachment scheduling and projection

All 32 socket clients passed with the K scheduler, slot and pipeline
selection and rigid fallback projections. There were 329 refused native
early returns. The standalone gate passed 13 batches and all 85 directed
mutations with 407 approvals and 243 residual sites per target. The
initial part-boundary mutant trapped on the first material word. The
harness now includes a valid zero-factor material so a wrong return is
caught before a trap. Original boundary cases remain in the replay.
The scheduler harness records 96 traces from the Rust frame body with
borrowed test doubles at palette evaluation and device output. The
projection harness records 18 real camera answers, including hidden
geometry. The vertex shader and carried-light export remain separate.

## Model material shader

At 10:34 both replay batches passed and all 17 targeted edits were
caught. The first mutation driver selected two occurrences of the
override mask. Its selector now includes the UV assignment unique to
the model vertex. Both targets had 191 approvals and 74 residual
checks. The complete 13,397-byte output matches the pinned Rust
material_text body and three shader inputs.

## Joined socket construction and motion

The 10:17 run finished at 10:39 with 276 replay batches and 849
directed faults detected across nine groups. The joined library had
3,875 approvals and 2,862 residual checks per target. All 309 early
returns were refused. The original release suites passed 232 3D and
five sky cases with 31 ignored. All 32 socket cases reached K in the
separate scene run, including ignored tests. This receipt precedes
the complete list, projection, shader and carried-light frame work.

The debug material overlay passed 19 tests. Sixteen used the K shader.
Two sampling cases use GPU commands directly and the compressed
sampling case was selected by a substring. Those three supplied no
model shader evidence.

## Model pipeline registration

At 10:45 the isolated gate passed six batches and detected 53 edits.
The native and wasm builds each recorded 321 approvals and 143
residual checks. All 340 native early returns failed as required.
The captured registrar used the original animated registration loops
with shadow and socket options independently toggled. Its pipeline
order, slots and flags matched. The six layer arrays and two samplers
matched across eight encoding and layer combinations. The 216 words
of cube data and 72 indices matched in both windings.

All 19 selected native cases passed at 10:49. The same 16 shader
cases reached the new registration calls and 12 requested capacity
for a model. The first standalone compilation caught a read-only
second slice. A replay-only call to the white block provider also
fell outside the production dependency closure. White bytes remain
covered by models, with the array choice and format covered here.

## Socket boundary checks

The first seeded 40-change runs detected 38 in flow, 36 in resolve,
40 in joint and 32 in vertex. I added individual short slices, an
empty name at the last byte, a bad node span with valid names,
degenerate matrix lengths and short shader workspaces. The second
runs detected 40, 40 and 35 in flow, resolve and vertex. There were
no timeouts. The final five survivors on vertex remove a redundant
failed append or absent span check, exceed the fixed internal entry
name length, or distinguish three-frame sizes at or beyond 4 GiB.
The last two sizes were not allocated.

The new independent checks passed 18 batches and all 109 directed
changes at 10:43. A short mutable slice initially lost write access
through take. An additional local array in the projection test then
failed the Lean cutpoint check. A separate length test with its own
arrays passed. The malformed entry case initially trapped on a
mutated search guard. The test now checks a valid append first and
preserves both negative cases.

## Rigid and animated draw commands

The standalone run finished at 10:51. All eight batches passed and
all 92 directed changes were detected. Each build recorded 371
approvals and 222 residual checks. The native library refused all
341 early returns. All 19 selected scene tests passed and 12 passed
through g3_model_draw. Reference data uses the original two draw
loops and captures command order, geometry choice, pipeline slots,
index ranges, signed vertex offsets and sort intervals for 96 passes.
The K planner takes the six registration offsets from the attached
catalogue and stages each model in caller-owned output space. The
producer still supplies its own stand-in batches and motion pipeline
substitution through typed callbacks.

## Reported bounds and socket size limits

At 10:58 all ten maps replay batches and 117 directed faults passed,
with 475 approvals and 244 residual checks per target. The projection
observer captured 48 orthographic and perspective placements using
the original pose and matrix loops. All 256 class bytes were tested.
An initial guard mutation that admitted an 11-word matrix trapped
on element 11. The negative case remains. The directed check now
rejects an off-by-one that excludes a valid 12-word matrix. All 344
early returns failed. Three of the 19 native scenes reached the K
report owner, request and box projection paths.

The socket length check now runs at 0xffffffff, a byte short and a
byte over, with no large allocation. The expanded gate passed 19
batches, detected all 110 changes and recorded 593 approvals and 446
residual checks per target. The three equivalent shader changes are
listed in sockets/mutation-survivors.tsv. The maps ledger has been
restored after a scratch copy replaced its first partial source row.

## Ten-group join at 11:04

The check staged at 10:35 passed 293 replay batches, detected 962
directed edits and refused all 334 early returns. Lean recorded
4,032 approvals and 2,959 residual checks on both targets. The two
release suites passed 237 cases with 31 ignored. All 32 socket
cases and the separate three-frame client had direct K witnesses.
This receipt covers the animation and socket lists, the full socket
path and the first material shader slice. Later map registration and
drawing work is in the next joined run. The stock debug animation
failure remains separate.

## Browser materials and sample acceptance

At 11:03 the isolated maps check passed 12 batches and detected all
131 directed changes. Both builds recorded 608 approvals and 409
residual checks. The native check refused all 348 early returns. The
18 selected cases passed, followed by five browser clients at 11:08.
The client suite imports the original four sampling tests unchanged,
checks each frame against its example, then submits K's output to the
GPU. The baked material client compares every encoded byte with both
the browser example and the first frame written by the material test.
These are native example comparisons and Wasm wire replays. No
browser execution is claimed. The placeholder material is now set
and encoded by K.

Following extraction of the maximum-size check, a fresh vertex
mutation sample detected 36 changes out of 40. It hit three more
workspace checks and the redundant used-offset check. The expanded
socket gate passed 20 batches and all 110 directed changes at 11:06.

## Diffuse sky lighting

The first sky gate passed three batches and detected 27 directed edits.
Lean recorded 212 approvals and 91 residual checks per target.
The unmodified bounce tests both passed in the native overlay. The
first early-return build passed a reference for a one-field ABI
value. After correcting that, an all-zero patch and zero destination
made a skipped writer indistinguishable from success. The test now
poisons all 128 destination bytes and also asserts rejection of a
short patch range. All 354 native early returns failed at 11:12.

## Provider refresh and repository check

The 11:14 merge brought four new world providers and five changes
to asset, core and data. The manifest now has 336 unchanged copies.
No new group directory or request appeared. The compiler remained
91ed8193. The joined run at 11:14 includes the new manifest.

At 11:14 npm run check timed out after 60.01 seconds during reference
validation with “LLP references and metadata: spawnSync python3
ETIMEDOUT” and “2 check(s) failed”. The four component commands
finished at 11:15 with exit status zero for each. All seven budget
categories passed, all 22 caps tests passed, issue format passed and
ref-check reported 310 documents, 2,120 references in 49,120 files,
zero errors and zero unchecked.

The third vertex sweep refused 39 of 40 edits. The extra long normal
and two individually short replacement destinations detected the
three newly sampled guard changes. The surviving invalid append
offset is rejected again by gd_copy.

At 11:32 the join through material registration and the draw loops
passed 301 replay batches and rejected 1,037 directed edits. Both
targets had 4,131 Lean approvals and 3,067 residual checks. The K
library refused 341 early returns. Release results remained 232
3D and five sky passes with 31 ignored. The map trace included 19
passes. Seven map test paths move to rung 3. The reporting and
browser entry points and the direct sampling fixtures came later.

## Sky lighting

The standalone gate passed all 11 batches and rejected 99 directed
changes. Each target had 313 Lean approvals and 328 residual checks.
The native early-return check rejected all 371 replacements. The
isolated overlay ran two original bounce tests, three preset tests,
three cinematic cases and five IBL and surface cases. Each test
recorded a K entry. Full-join coverage follows the aggregate receipt.

The first cloud gate missed mutation 35 at the 1e-5 axis threshold.
The initial vector lay on the fallback axis, so either branch gave
the same result. A perpendicular threshold vector now distinguishes
them. The next setup found two identical baked returns. Scoping the
target fixed that ambiguity. Another setup rejected an edit to a
constant outside the function graph. The fault now changes the copied
slice by one byte and the observer still compares the entire source.

At 11:32 the scheduled merge was already current, at 7ed7c602a.
All 336 vendored K files matched. No group requests were waiting.
The new aggregate run includes all seven sky files. Future runs also
retain the isolated sky receipt after hashing it in the parent.

At 11:34 the widened maps gate passed 15 batches and all 131 directed
faults. The first independent sweep had refused 29, 38, 36, 36 and
35 out of 40 edits in material, registration, draws, report and
browser respectively. Added exact index and storage limits, partial
rows and a native-only device command. The seven equivalent changes
are listed with their reasons in maps/mutation-survivors.tsv.

Of 40 independent changes per lighting file, bounce rejected 39,
cloud 38, IBL 38 and presets 39. Three more tests now cover a
four-patch slice with no prefix, a malformed coefficient count at the
encoder and a short buffer for the sky colour replacement. The other
three changes have equivalent results as recorded in the sky ledger.
The widened gate passed at 11:37 with 11 batches and 99 refusals.

## Local shadow checks

The configuration and shader gate passed 64 configurations, the list
identifiers, 12 shader variants and all 32 directed changes at 11:37.
At 11:38 npm run check passed in 26.82 seconds, including 22 caps
tests and 2,120 references in 49,145 files with zero unchecked.

The initial fit replay reported “suite.g3_atlas_scene ... Lean cutpoint
check failed. Function not proved.” Splitting candidate decoding from
output checking preserved all 24 scenes and passed the Wasm replay.
The initial native harness failed E0308 at local_shadows.rs:279:52
in both generic implementations. The generated binding takes the
two-word G3LocalShadowWork by value. Removed the extra borrow.

At 11:48 the map and bounce join under 91ed8193 passed 310 replay batches and rejected
1,104 directed changes. Each target recorded 4,224 Lean approvals and
3,105 residual checks. All 354 early returns were refused. The release
suite passed 232 3D tests and five sky tests, with 31 ignored. The
additional traces contain 18 original map cases, five map clients
and two bounce cases. The rerun of independent map edits rejected
36, 39, 40, 38 and 40 of 40 respectively, leaving only the seven
documented equivalent changes.

At 11:49 the merge to b6a8643bd picked up 335a4d45. All 336 providers
were unchanged. No outside group or request appeared. The current
published aggregate still records 91ed8193. A complete rerun began
at 11:49 under 335a4d45. The two receipts must stay distinct.

At 11:51 the three-file writable import probe passed on 335a4d45
with zero diagnostics. A new 91-record experiment edited all 502
fields and wrote them to a second slice across a module boundary.
All 91 passed on native optimized, native sanitizers, Pilot and
Wasm. Both real encoders passed on all four as sibling imports.
The source and test assignments remain unchanged.

The 335a4d45 atlas gate passed nine batches and rejected 105 directed
changes. Both targets recorded 386 Lean approvals and 309 residual
checks. The first gate missed the inverted initialised flag, reported
as test_g3_refuse_48. A second sync with no edits at the same tick
now distinguishes the retained endpoints. The previous native build
on 91ed8193 rejected all 386 early returns. With the corrected adapter,
three unchanged local shadow cases passed including both negative
shader seeds and the six-face illumination scene. The aggregate rerun
will check that adapter again on the new compiler.

At 11:53 the overlapping join refused to publish. The messages for
maps, animation and sockets were “compiler pin
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 differs from joined pin
91ed8193ec878057442a32463ff2c33e4a7b57be”. It earns no new coverage.
The replacement started at 11:49 and a second with atlas at 11:54.

## Producer diagnostics

Two replay batches and 34 directed changes passed on 335a4d45.
Both targets had 180 Lean approvals and 89 residual checks. The
native bridge rejected 389 early returns and 43 unchanged cases
passed across example, steady, overrides and light. This first pass
covers the diagnostic flags and source edits only. The rest of the
producer and its complete test surface remain under verification.

## Producer configuration

The second stage on 335a4d45 passed eight batches and refused 77
directed edits. Both targets recorded 284 Lean approvals and 152
residual checks. The native adapter rejected all 400 early returns.
The new vectors include 96 shadow configurations, 16 mip biases and
20 mesh admissions. The fit tests cover the view cache, signed zero,
refitting, missing fits, publication and forgetting views.

All 50 original example, steady, light, override and cascade cases
selected in this stage passed the debug bridge. Their traces include
the K fit operations. The aggregate began at 12:09.

## Atlas mutation follow-up

The independent seed-1 runs rejected 40 of 40 config changes, 34 of
40 sync changes and 32 of 40 fit changes, with no timeouts. Seven
equivalent changes are recorded in atlas/mutation-survivors.tsv.
The additional checks exercise malformed edit streams, an empty
bank, unknown operations, removal of an absent key, an invalid
atlas and both exponent boundaries for squared distance. All 11
batches and the 105 directed refusals passed after those additions
with 386 approvals and 309 residual checks per target.

## Producer scheduling and rendering

The full producer adapter passed the same 50 unchanged cases in the
development profile. The intermediate library through record and
pipeline selection refused 414 bypasses. The first Rust compile of
the schedule failed with E0597 at the stand-in loop in the adapter.
An explicit borrowed Owner argument let that callback accept rows
from distinct change feeds. The 50-case result is after the fix.

The first directed run against the full schedule failed in batch
81–90. The change from kind >= 2 to kind > 2 was missed, and a seeded
extra mip operation exceeded the test buffer at slot 14. The replay
now includes kind 2 with no seeded diagnostic and reserves scratch
space for the erroneous extra operations. Both original fault edits
are retained. The numeric harness adds 48 rows with separate direct
terms and both glossy coefficients. The initial K replay passed.
The coverage ledger still reflects the earlier published checks.

## Compiler 335a4d45 through sky

The joined check at 12:27 passed 320 batches across the root and ten
child receipts. All 1,176 directed changes and 371 native early returns
were rejected. Both targets recorded 4,325 Lean approvals and 3,342
residual checks. The release run passed 232 3D and five sky tests,
with 31 ignored. Terrain and foliage passed four tests apiece. The
sky development trace includes 13 cases. This snapshot predates
the atlas and producer adapters. All child pins and hashes matched.

The standalone producer check on the same pin passed 21 batches on
both native builds, Pilot and Wasm, rejecting 169 directed changes.
Lean recorded 517 approvals and 216 residual checks on both targets.
This supersedes the failed pipeline mutation run described above.
The complete combined run began at 12:27.

The joined library with the numeric witnesses passed a native build
and rejected all 431 seeded early returns. Its producer adapter passed
55 unchanged development cases, including five additional seeded
shader checks. The release and ignored-case results are tracked
separately.

## Shared measurement filter

The first complete producer selection stopped at the harness assertion
`AssertionError: 70` after 55 development, ten release and five ignored
cases passed. The filter `measure::` also selects
`cluster_measure::frame_cpu` and
`model_measure::rigid_models_sync_and_frame`. Both passed. The harness
now requires both names and 68 other distinct passing cases, including
the seven numerical cases. The two overlapping cases are also recorded
by their original groups. The 12:27 aggregate snapshot predates this
fix and retains the original assertion.

## Producer retention

On 335a4d45 the standalone gate with K material rows, vertex and
index banks, diagnostic counters and reserved part values passed 23
batches. The optimized build, checked build, Pilot and Wasm all agreed.
All 179 directed edits were rejected. Both targets recorded 593 Lean
approvals and 287 residual checks. The joined gate will additionally
compare the native setup example and cluster loss law for the two
earlier rows that still have only direct evidence.

## Joined shadow atlas

The 12:39 receipt on 335a4d45 covers the root and eleven child
groups, with all pins and hashes checked. The check passed 329 batches,
rejected 1,281 directed changes and rejected 386 native early returns.
Lean recorded 4,476 approvals and 3,564 residual checks per target.
All three original local-shadow cases included K traces. The unchanged
release suites passed 232 3D tests and five sky tests, with 31 ignored.
The later standalone atlas receipt includes two more boundary batches.

## Producer boundary audit

The first independent seed-1 sweep of config.lsrk refused 34 of 40
edits. Two changed the maximum counters, one removed the fit guard,
one reinterpreted integer keys as floats, one narrowed a capacity
limit and one rejected an exact mesh loan. The added cases exercise
both possible operand positions for equal limits. An invalid fit
count with a matching first row detects a missing guard without
depending on a trap. The complete native library rejected all 438
early returns in the separate binding check.

The initial core sweep caught 37 of 40. The new cases pass a short
scale loan on each side independently, then vary one draw parameter
at a time. Shape 0xffffff is the last accepted index. The following
value, class 32, either pass selector 2, a short base table and a
short index descriptor each have to issue no draw request.

At the 12:45 merge origin still pointed at b6a8643bd. All 336 provider
copies were unchanged. There were no group requests. The 55 selected
development tests passed with the retained K mesh and material banks.

## Combined producer clients

At 12:49 the isolated joined library passed 55 development tests, ten
release tests and five explicitly ignored cases. Of those 70, two are
also selected by other measurement filters. A further seven native
clients passed. The three page comparisons saw eight ordinary frames
(399,673 bytes), four empty-cluster frames (300,243 bytes) and two
linked-culling frames (89,176 bytes). The remaining clients matched
6,520 pairs of glossy coefficients, 288 integrated energy values,
the acceptance digest of the original setup example and 3,844 loss
samples over 185 lights. These numbers describe the test inputs. They
are not extra Cargo cases. Registration failed separately with
`error: Bun 1.4.2 is older than the pinned Bun 1.4.5` and one failure,
as in the original workspace.

Schedule mutations initially rejected 29 of 40. The complete and
failing registration fixtures had left optional commands in the
successful minimal setup underconstrained. New cases check every
command in that setup, selection with the default mip bias, short
corner, index and selection buffers, and the individual retirement
bits. The 12:49 combined run includes these cases and the earlier
core and configuration changes.

## Cluster replay syntax

The independent loss sweep initially refused to start. The child
check in the 12:49 snapshot reported the same failure in the new
test harness. The direct command was `./clusters/check.sh replay`.

```text
suite.lsrk: K line 4359: [LSR0002] expected binding name; found `out`
```

Renaming the result buffer to samples in clusters/oracle/slack.lsrk
allowed the unchanged Wasm replay to pass at 12:54. The production
loss calculation was unchanged. The snapshot with the failed child
cannot provide joined evidence.

## Configuration and diagnostics in the joined renderer

At 12:54 the 12:09 snapshot passed all 13 group checks on 335a4d45.
The eight producer batches in this build cover configuration and
diagnostics. All 337 batches passed across the root and children, and
all 1,358 directed changes and 400 early returns were rejected. The
library recorded 4,561 approvals and 3,640 residual checks per target.
Release passed 232 tests for 3D, five for sky and four apiece for
terrain and foliage. Thirty-one 3D tests were ignored. All 50 producer
development cases in this build invoked K. The child checksums match
the pinned receipts, including producer/oracle/receipts/step34.json.
The two producer source rows now carry rung 3. Subsequent work on
ownership and scheduling awaits the later aggregate.

The 12:49 check was stopped after its cluster child failed, with
exit 143. A fresh combined check began at 12:54 with the repaired
cluster replay and 53 Rust lighting rows.

## Extended producer differential

The seed-1 diagnostic sweep rejected 39 of 40 changes. The remaining
comparison is always true at the last reachable table slot. The first
lighting sweep rejected 24 of 40. The ledger explains eight equal
endpoint changes. Five new original Rust cases force the low clamps,
a zero-length half vector at the horizon, a negative half-height and
a negative view dot product. Short input and output cases check the
two exports separately and retain a sentinel. The first 48 original
lighting rows stayed byte-identical.

The 12:56 standalone producer receipt on 335a4d45 includes these
53 lighting rows, covers all 27 batches on optimized, checked, Pilot
and Wasm paths, and refused all 208 directed mutations. Both targets
recorded 593 Lean approvals and 287 residual checks.

The second configuration sweep rejected 39 of 40. The remaining edit
compares the existing vertex count to its maximum with an inclusive
comparison. Valid meshes contain at least one vertex, so the adjacent
remaining-capacity check always refuses that input. Changing either
of the other two comparisons on the same line now fails by test.

## Exact cluster tolerance

The repaired cluster child passed 53 batches and rejected 80 directed
changes on both native builds, Pilot and Wasm. The independent loss
sweep rejected 39 of 40. The surviving `e >= r` to `e > r` change
requires a positive range equal to the computed tolerance. An eye
at (65535, 0, 0), a lamp at the origin and unit range produce that
equality exactly. The added case checks the count, epsilon and a
sentinel beyond the header. The 12:54 aggregate started before this
additional test. The core sweep now rejects all 40 changes.

## Update 6 measurement and independent checks

The 13:03 merge had no new 3D work, requests or vendor changes.
The compiler instructions now explicitly retain independent sweeps
for unchanged code and tests. The fresh 335a4d45 producer sweeps
refused 39, 40, 40, 32 and 39 changes in config, core, schedule,
lighting and faults respectively. All 190 refusals returned before
timeout. The ten equivalent edits are explained individually in
producer/mutation-survivors.tsv. The cluster equality case is under
separate verification.

The four benchmarks on this pin each recorded two warmups, eleven
alternating pairs and peak process RSS. K took 385.2% longer on shader
preparation, 45.9% longer on cascade fitting and 56.5% longer on light
samples. It took 29.0% less time on the boulders and used 409,600 fewer
peak bytes there. The other process peaks were equal. See
[the timing table](research.md#joined-library-on-compiler-335a4d45)
for exact medians, Rust repeat noise and links to the raw pairs.

At 13:05 the older 12:27 aggregate reached the predicted assertion.
The three producer invocations passed 55, ten and five cases. The
original output ended with

```text
  File "producer/oracle/adapter/overlay.py", line 57, in scenes
    assert len(entries)==68,len(entries)
AssertionError: 70
```

This run exited 1 and supplied no aggregate receipt. The two measured
overlaps and the correction in e0dc1b6a2 are described above. The
12:54 and 13:03 snapshots both contain the correction.

## Full unfiltered development run

At 13:08 the complete producer overlay ran the unfiltered 3D and sky
development programs with no extra tests installed. The [record](oracle/development.json)
names the archive, exact pins and invocation. Cargo exited 101 with
354 passes, one failure, 44 ignores and no filters. The 293 distinct
test names in the producer trace all matched passing test names.
The failing suite reported

```text
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
test result: FAILED. 317 passed; 1 failed; 42 ignored; 0 measured; 0 filtered out; finished in 36.68s
```

The 13:03 aggregate's cluster child passed 54 batches, including the
new equality input, and rejected all 81 directed changes.

## Independent replay audit

The repeated cluster loss sweep rejected all 40 edits, including the
exact equality case. Auditing the file list also identified three
animation files with directed checks but no saved independent sweep.
Session initially refused 37 of 40, slots 32 of 40 and workload
13 of 40. New checks exercise the 40-byte header, last complete
palette and weight rows, depleted searches, full and corrupt slot
tables and invalid retirement scopes. Two slot conditions are
equivalent and documented. The new workload client supplies all six
full Wasm loans, compares the original crowd vectors and checks the
65-command upload. Previously this full workload ran only through
the native client.

The second sweep of the refactored bundle reader caught 37 of 40.
The added cases check a zero-length catalogue, a digest shorter
than eight bytes and the original native-only device vector shared
with the map tests. The latter exercises the native encoding policy.

The cluster projection resweep matched its previous result at 37 of
40 with the same three equivalent edits. The first full Wasm workload
check increased the result from 13 to 38 of 40. The remaining changes
skip one repeated composition and use world rows for both halves of
a checksum. The amended client scales one inverse bind and also calls
a test-only copy with stale output. Its ordinary call still checks
all original matrices, bytes and commands. Both the amended animation
and model bundle replays passed at 13:22. The 13:22 merge had no new
requests, providers or compiler changes. The fresh aggregate includes
both extended clients.

## Mutation results on the extended clients

On compiler 335a4d45, the final workload, session and bundle sweeps
rejected 40 out of 40 each. Slots rejected 38 out of 40. The two
equivalent changes check an already handled equality and assign the
minimum allocation to itself. They are listed in
animation/mutation-survivors.tsv.

A second audit revisited the earlier atlas, model and sky findings
after new fixtures landed. Testing all candidate positions for the
reported operators caught 25 of 26. Changing the second disjunction
in the atlas fit guard still escaped. The additional test independently
shortens the camera and the light row and checks that the allocation
count stays untouched. No production code changed.

## Integrated cluster boundary

The first full production run at 13:24 passed 359 batches and refused
1,494 directed edits. The 13:35 run added the exact tolerance case.
It passed 360 batches and refused 1,495 edits. Both rejected 438
early returns, linked all 13 groups and ran the same original release
programs and producer clients. The 13:29 repository check passed in
19.89 seconds with 22 of 22 self-tests and 2,169 references across
328 LLP documents, with no errors or unchecked references.

At 13:36 the standalone atlas check passed twelve batches and refused
106 edits. The unmodified Wasm replay exited 0. Independently changing
the second disjunction at fit.lsrk line 124 exited 1 with
`AssertionError [ERR_ASSERTION]: laser_test_g3_atlas_incomplete_rows`.
This accounts for the last of the 26 targeted positions. The later
aggregate includes the extra batch.

The ledger audit checked the disjoint groups against the entire Rust
tree, per-file lengths and every K path. It found 77 implementation
files plus types.lsrk, with 9,603 lines total. No shared declaration
is duplicated. All 336 vendor checksums matched. The full development
run and aggregate release run have the same archive digest.

## Observer and mutation targeting

The expanded animation replay passed the unchanged tests and the
Wasm workload, then stopped in the 13:22 aggregate before edit 176.
The assertion in oracle/faults.py was

```text
AssertionError: ('or commands.len<260: return g3_anim_refuse(2)', ['g3_palette_work', 'g3_probe_recompose'])
```

The test-only stage copy contains the same guard. The harness now
selects the target from production functions only and retains the
entire graph, including test helpers, when looking for callers. It
still requires a unique edit and a failed comparison. Staging all
210 animation edits resolves edit 176 to g3_palette_work and its
test_g3_page_timing caller. The 13:40 upstream merge was unchanged.

The 13:22 aggregate exited 1 on the observer assertion. The 13:33
snapshot had the same harness. It was stopped with status 143 after
its atlas child passed and before it launched the affected animation
child. A clean 13:46 run began from the fixed harness. A separate
preflight resolved all 1,510 mutation targets across the 13 groups
and retained the original comparisons.

At 13:49 the corrected animation check passed 35 batches on all
four paths, caught all 210 directed changes and recorded 867 Lean
approvals and 919 residual checks on each target. Its receipt identifies
g3_palette_work as the target for edit 176. The extra Wasm client
compared 128 matrices per owner, 65 commands, 200,704 bytes and six
one-element-short loans.

## Shared state audit on compiler 335a4d45

At 14:01 the follow-up aggregate was interrupted during models.
The first seven groups had passed 209 batches and refused 603 edits.
There was no complete receipt for this attempt. The 14:02 merge
brought no compiler, provider or group changes.

The group ledgers initially had one partial test and no partial source
rows. Reviewing the adapters against the new ownership requirement
found three exceptions. Rust still counted model visits and batches,
updated the animation and socket readout and searched the active slot
list. [SEAMS.tsv](SEAMS.tsv) lists the affected files by dependency.
Eight distinct source rows covering 4,266 lines are reopened as partial.
The active slot rows overlap the animation readout. The two reference
failures are independent of these changes.

## Publishing model work

The first standalone native link used SDK 27 and failed with
`error: unknown target arm64e.x1-macos`. The normal SDK 26 selection
fixed it. The first scratch adapter compile reported
`error[E0308]: expected G3ModelWork, found &G3ModelWork` in the
two draw paths and the two sync paths. The generated Rust signature
takes its 16-byte delta by value. Updating the four calls to match
made the unmodified steady-frame test pass.

Both sibling tests passed on native, checked native, Pilot and Wasm.
The joined library verified on both targets with 4,834 approvals and
3,764 residual checks per target. An independent sweep caught 16 of
17 changes. The survivor was `requires event<=1` changed to allow 2.
The new direct Wasm checks require status 4 and unchanged row and
result bytes at tags 2 and 0xffffffff. The second sweep caught 17 of 17.
The real stand-in test rejected three separate substitutions at the
constructor, event update and publication calls. Combined checks follow.

## Publishing animation and socket work

The first sibling test reported `K line 32: use an explicit return,
binding or assignment` for the unsupported elif spelling. K uses
else if. The first mutation preflight also reported
`AssertionError: ('if fresh:\\n\\t\\tbook.hosts', 0)` because the
selector contained escaped text in place of whitespace. Both fixes
are in the new gate. All 21 directed changes across the two imported
modules were refused by the native, sanitizer and Pilot tests.

A palette session now has one K record for counters and retained
sizes. Each of the two new cross-module tests passed on the three
native test paths and Wasm, including reset without release. The
independent sweep caught 40 of 40 sampled edits. The joined builds
recorded 4,835 approvals and 3,773 residuals for each target. The
original socket work tests rejected a skipped reset, a skipped charge
and a skipped size update. The three model substitutions were also
caught in this workspace.

## Snapshot 007 and playback lookup

The 14:21 merge brought base 007, a changed game-data reader, and
updates to the asset and core providers. The first two combined runs
for model work and then animation work had started on 006. Each
stopped with exit 1 when a later child checked the new provider list.

```text
AssertionError: (PosixPath('vendor/base/006/checksum.lsrk'), '007', ['003', '004', '005', '006', '007'])
```

All three used base files are identical in 006 and 007. The refreshed
tree names 007 and pins 350 unmodified vendor modules. New runs use
the full snapshot list from the same checkout as the provider copies.
The first model-only check uses commit 44d704a78 with the provider
refresh from 4ffbdc46e8. The second uses 4ffbdc46e8, which also
includes animation accounting.

The first playback client build found two old tuple accesses in
animate_upload.rs, lines 82 and 83. Rust reported
`error[E0609]: no field 0 on type Vec<u64>`. The upload now iterates
the published K length and borrows the plain buffer. The active index
sweep caught 39 of 40 changes. The unobserved pivot divides by three
instead of two. It still strictly reduces the same search interval.
See shared/mutation-survivors.tsv.

Moving the lower-bound function changed the sample in animation/slots.lsrk.
It caught 37 of 40. The equality branch at line 26 is already excluded.
The other changes replaced an or in the row-width guard at line 11
and the and in the pending removal guard at line 125. Added tests
shorten the search key and candidate independently, then check both
a missing removal and a present owner under an unrelated operation.

## Publishing the active slot index

The new lookup and publication calls both reached the unchanged
socket_work assertion at line 210 when suppressed. Replacing the
constructor with a nonempty index failed sooner than the harness
expected, in animate.rs at the publication guard. The harness had
required the later children count text. The adapter now checks the
live prefixes against the borrowed lengths before every edit. The
constructor fault must fail that check, with the exact
`active slot prefix` diagnostic. No later comparison was removed
from either lookup or publication. All nine substitutions across the
three seams were rejected on the next run.

The second animation slot sweep caught 38 of 40 edits, including
the two previous guard changes. It exposed a missing saturated deadline
check at line 88. The new replay raises a scope count to u32 maximum,
then checks that another addition is refused without changing either
buffer. The unchanged replay exited 0. The two short-row guard changes
failed test_g3_owner_seek, a missing removal failed test_g3_animation_sync
and the dropped limit check failed test_g3_animation_saturated_scope.
The remaining line 26 comparison is equivalent because equality
already returned.

All seven shared tests passed on optimized native, sanitizer, Pilot
and Wasm. All 31 directed shared mutations were refused. With the
new providers the joined library had 4,841 approvals and 3,777
residual checks per target. The isolated native bypass preflight
initially omitted a file that the normal integration stages and
reported `error[E0583]: file not found for module text` twice.
Copying the original text.rs as the gate does made all 449 probes
pass. All 1,544 directed targets resolved in the complete tree.

## Development run on all three shared records

At 14:36 the unfiltered 3D and sky development run on the new native
archive exited 101. It ran eight test programs with 354 passes, one
failure, 44 ignores and no filters. The original suite accounted for
the only failure. The other seven programs passed. See
[the development receipt](oracle/development.json) for the command,
archive hash and combined totals.

```text
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
test result: FAILED. 317 passed; 1 failed; 42 ignored; 0 measured; 0 filtered out; finished in 59.57s
```

## Provider and compiler changes during verification

The 15:24 merge added new core and render-core modules and changed
game-math's gm_exact_lerp, which is reachable from the 3D join.
The 383 provider files in 909cbbf41b are unchanged copies. Snapshot
007 remains current. The earlier checks ran on 350 providers.

The lane compiler changed during those checks. The combined check
with the playback index finished its child tests at 15:33 and exited
1. The producer child correctly refused to join the earlier receipts.

```text
producer compiler pin 3214567e49a7c269f30b969994aa3e2fde1541a2 differs from joined pin 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039
```

The two-record check built its native library before the switch and
ran Wasm and mutation steps across the switch. I stopped that run
at the last mutation batch and stopped the first provider refresh
during clusters. Both exited 143. Neither establishes a pass. The
replacement checks use the compiler merged at e8e8008207, the same
provider manifest and the same base snapshot for each revision.

## Initial model work result and the version 2 audit

The first model check finished at 15:58 with exit 0. Across 13 groups
it counted 368 batches, 1,517 directed edits and 441 early returns.
The three suppressed K calls failed the original stand-in comparison.
The native library and the Wasm suite predate the compiler switch,
but the last mutation batches ran across it. This is a diagnostic
result only. Adoption uses the replacement run.

Compiler 3214567e reports each entry and test status. All test calls
here name one file. The new validator rejected a missing entry, a
wrong path, a skipped test, an invalidated entry, a mismatched count,
an entry error, a false success flag and a rejected entry. The first
geometry check on this compiler ran 45 tests plus 158 directed edits.
Lean approved 1,202 sites with 415 residuals on each target. This
is one more approval than the earlier geometry run.

## Unfiltered development and timing on 3214567e

At 16:09 the unfiltered 3D and sky development run against the refreshed
library exited 101 again. The eight programs reported 354 passes, 44
ignores, one failure and zero filters. The same 293 distinct producer
callers were observed. The selected release run is separate.

```text
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
test result: FAILED. 317 passed; 1 failed; 42 ignored; 0 measured; 0 filtered out; finished in 84.86s
```

All four benchmark commands passed. The [timing table](research.md)
links to eleven pairs per workload on this compiler. The shader,
cascade and local-light timings regressed against Rust. The boulder
sample had a large change in the repeated Rust control. Only this
workload showed a difference in peak resident bytes.

## Provider comparison at 16:39

The 16:38 merge added 30 unmodified modules and updated four more.
The [comparison](oracle/provider-refresh.json) pins both manifests.
The combined check compiled against the 383-file manifest. After
refreshing to 413 files I composed all 13 production units and their
13 replay suites again. Every one was byte-identical to the input
of its original compiler invocation. The three schema inputs also
matched. The new vendor and assignment audit, including 91 record
round trips and edits on both targets, passed on the refreshed tree.
The combined receipt keeps the count from the original invocation.

## Direct imports for the staffing handoff

At 17:05 the group-only commit 07eb7e02b5 opened all assignments
except animation. Each already had its own directory. The shared
modules and their per-group import table cover all assignments.

A first direct invocation in shared/ used a relative link there
pointing to the root schema. It exited 1 with two passes and two
entry errors. The diagnostics were

```text
animation_work.lsrk: K line 1: expected a unique sibling file for types.lsrk
playing_slots.lsrk: K line 1: expected a unique sibling file for types.lsrk
```

The compiler requires an actual sibling. Moving the unchanged schema
into shared/ and leaving the root path as the link fixed both imports.
The SHA-256 is unchanged. All three entries completed, with seven
passes on each native arm, Pilot and Wasm. The staged shared gate
also passed. [Direct checks](shared/handoff.json) include commands
and output hashes. Repeating the 91-record audit through the original
path and recomposing all 26 production and replay inputs reproduced
the provider comparison byte for byte.

## Matching the newest base snapshot by content

The 17:20 review notes described the same issue that stopped the two
earlier checks on 006. The guard already compared digests, but also
required the local directory name to be the newest label. It now
chooses the newest publication by numeric order and requires each
digest to match that publication. A missing file cannot fall back to
an older version. All three staged 006 files matched identical bytes
in 007, 9 and 10. Changed upstream bytes, a missing upstream file,
an empty latest directory and a changed local copy each failed.
The offline manifest and the current 007 directory both passed.

## Adopting model work

The [model-only check](shared/checks/model_work.json) ran the code
from 44d704a78 with the base 007 paths from 4ffbdc46e8 and provider
files from 909cbbf41b. Both targets verified 4,847 sites and retained
3,755 checks. All 368 batches passed. The suite caught 1,517 directed
edits, 441 native early returns and three substitutions in the original
stand-in test. All 173 version 2 entries completed. Four rows with
2,568 lines are complete, including the animated catalogue.

## Adopting animation work

The [two-record check](shared/checks/animation_work.json) used
4ffbdc46e8 with providers from 909cbbf41b. The counts per target
were 4,848 approvals and 3,764 residuals. All 370 batches passed,
with 1,531 directed changes, 444 early returns and six adapter
substitutions caught. All 176 version 2 entries completed. This
accounts for four rows and 1,698 lines. Only the 115-line upload
row became complete at this step. Three rows still needed playback.

## Adopting the playback index

The [three-record check](shared/checks/playing_slots.json) at 909cbbf41b
verified 4,852 sites and retained 3,766 runtime checks on each target.
It passed 374 batches, rejected 1,544 edits and caught 449 early
returns and nine adapter substitutions. All 179 version 2 entries
completed. The validator added during the runs was also applied to
the raw reports from all three checks. The last three rows account
for 1,583 lines already included in the animation total.

The three full runs wrote their receipts after the steering message
interrupted foreground monitoring. They continued in the original
scratch directories. The full receipt names the 12 checked group
reports by SHA-256. The final native archive has the same digest as
the one in the separate development receipt.

## Final reconciliation on 3214567e

All 13 assignments have directories and verified implementations.
There is no remaining open group without a directory. The pre-existing
eight groups were checked against the frozen inventory, source ledgers,
K files and new receipts before being marked done again. The final audit
matched all 142 paths and their physical lengths to the Rust pin. It
verified all 413 vendor digests, all 12 child receipt hashes, the
development and release archive hashes and four benchmark receipts.

The repository check at 17:38 passed in 37.73 seconds. Its 22 self-tests
passed. The reference check covered 337 LLP documents and 2,306
references, with zero errors and zero unchecked references.

## Paired development check and audit controls

The two unfiltered development commands on 15 December selected
399 cases apiece across eight programs. Both exited 101. The first
comparison stopped at `assert a==b and len(a)==sum(counts[:3])`.
The three differences were rustdoc locations. Vertex examples moved
from lines 25 and 34 to 13 and 22, and Spot::illuminance from 37
to 39. All three passed in both builds. The comparison now reads
the fenced examples at those locations and requires identical bytes,
file, item, compile mode and outcome. All 399 outcomes agreed on
the original logs. Changing the illuminance assertion in scratch
changed its identity. Three additional controls rejected an unrelated
failure, a filtered case and disagreement with the summary counts.

The direct early-return sweep now compares the complete generated
binding list with the K declarations. A separate check requires
one named Rust caller for each binding seen in the 19 execution
traces. Reassigning just the model work constructor to a different
caller in a scratch trace produced this failure.

```text
missing successful K calls: [('g3_model_work_new', 'cluster-entries.tsv', 'cluster_pixels::room_picture')]
```

The model shader retry now visits the last representable output size.
A scratch build with unchecked doubling restored failed as intended.

```text
error[E0080]: attempt to compute `2147483648_u32 * 2_u32`, which would overflow
```

At 18:38 `./check.sh development` completed a fresh build and both
unfiltered runs. The [receipt](oracle/development.json) records all
399 matching outcomes, 293 producer callers and both exit statuses.
The 18:39 merge brought the provider selection to 501 files. The first
scratch comparison imported the live shared modules into a staged
tree and failed Python's relative path check. Separate processes
rooted in each copy resolved the paths. All 26 input files were
identical, including all shared operations. The 88 added and nine
updated provider files are copied from aa4e82d684.

The unfiltered whitespace check reported “new blank line at EOF”
in the unchanged provider copies game/core/shared/diagnostics.lsrk,
shapes.lsrk and values.lsrk. All three matched the upstream files
with `cmp`. The authored changes passed the whitespace check.

## Mutation report verification

The combined run had already executed every mutation batch when
the 19:05 sweep guidance arrived. No result in this run came from
the new cache. Future runs store the raw successful reports in
lane scratch. Each batch still compiles at most ten independent
edits against fixed vectors. An unchanged batch can reuse the result
only after checking its inputs and validating the complete report.
All 161 raw batch reports from this run, covering 1,544 edits, passed
the new verifier in an isolated cache. A fresh compiler invocation
and a subsequent cache hit agreed on a ten-edit producer batch.
Changing either pin, host, scripts, vendors, suite or batch forced a
miss. A report with a skipped test and a matching recomputed digest
was refused. The untouched suite, Rust comparisons, Lean and Wasm
builds remain live checks.

## Final comparison after the staffing update

The complete `./check.sh` run exited zero at 19:17:56 Pacific. An
independent replay of the report validator checked all 179 raw
Laser entries. The 12 child receipts regenerated byte for byte.
All 26 actual compiler inputs matched the refreshed provider hashes.
The native archive digest matched the paired development run. The
seven generated reader comparisons each used 1,000,000 inputs.
All 501 provider files, 142 coverage paths, physical line counts,
dependency order, target checks and four timing receipts passed the
final audit. The three historical shared-operation receipts retain
the revisions and hashes from their respective adoption checks.

The full gate executed the fault batches before the cache change.
A separate end-to-end test regenerated the producer's first batch
byte for byte, compiled it, and replayed the verified cached result.

At 19:15 the initial repository gate reported the following timeout
after passing the budget checks and 22 self-tests.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

The standalone `python3 ref-check` passed. The unchanged
`npm run check` then passed in 54.07 seconds with 22 of 22
self-tests and 2,376 references in 337 LLP documents. No errors or
unchecked references remained.

## Clean freestanding build after integration feedback

The integration report at aa4e82d684f gave a 319-second failure
in `./check.sh build`.

```text
wasm-ld: undefined symbol: memmove
```

The earlier successful comparison used a Clang that already lowered
the copies. In the first local control, `-mno-bulk-memory` still
produced `memory.copy` because bulk-memory optimization remained on.
The expected-failure check therefore returned 1. With Clang 20.1.8
and `-mcpu=mvp`, both the original K from request 59 and the full
library failed with the reported undefined symbol. With the wrapper's
`-mbulk-memory`, both linked. The fleet's Clang 18.1.3 was unavailable
locally. The [reproducer](BLOCKERS.md#friction) uses the MVP target.

The [receipt](oracle/wasm-build.json) compares three clean builds from
empty caches, each with an absent Rust tree. The integration checkout
contained only the changes to check.sh, oracle/check.py and
oracle/wasm-cc.py on top of the reported revision. The 68-second
compiler override and 54-second MVP builds passed there. A separate
clone of the full lane passed in 60 seconds. Each ran exactly two
Lean verifications and two production builds, left the checkout clean
and emitted the same native archive as the previous Rust comparison.
A scratch copy missing the producer directory stopped before verification
with `missing groups in joined build: {'producer'}`.

The post-build checks instantiated the three Wasm outputs with zero
imports, checked the 449 ABI exports and exercised the model work and
shadow defaults. The request 59 result preserved both identical copies
and the intervening flag for 256 inputs. The verification of private
record and function imports again gave LSR0203 for both on 3214567e.
All 91 original public 3D records retain their frozen layout.

The full `./check.sh` ran from 19:48:59 to 20:03:52 Pacific and
exited zero. All 13 groups passed. The native archive, Wasm module
and generated production source matched the clean lane build byte for
byte. The two reference failures reproduced with the same diagnostics.

No K implementation or vector changed. Before the run I regenerated
each complete faulty unit, compared its bytes with the previous
compilation, and verified the 161 original version 2 reports from the
run recorded in 3819ee1ede. Only matching inputs entered the local
cache. The new receipts label each reuse and store its input and
report hashes. A second audit compared every reused report with the
original raw log and checked all 1,544 edits. The other 18 Laser test
entries ran live. The audit matched all 12 child digests, 501 vendor
digests and all 142 unique coverage paths to the Rust inventory.

The repository gate passed in 33.21 seconds. It passed 22 self-tests
and checked 2,376 references across 337 LLP documents with zero
errors and zero unchecked references.

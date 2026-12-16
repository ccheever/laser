# Session lead report

The writer plan and frozen interface cover 109 files and 46,576 lines.
Editing is done at rung 2. The other 17 groups are open, ready and staffed.
The combined build stages K from all 18 groups at 2eb275736a.
The lead command comparison publishes the close findings requested by origin.
The adjacent api, host, ios, verify and web crates are separate assignments.

| Rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 23 | 12,310 | 19 untouched, three partial tests and one test listed as replayed at rung zero |
| 1 | 22 | 6,832 | Three partial sources and 19 tests listed as replayed |
| 2 | 64 | 27,434 | 30 partial sources, five complete sources and 29 replayed tests |
| 3 or 4 | 0 | 0 | Full integration is blocked |

The [aggregate](evidence.json) covers all 18 published coverage tables
and charges absent rows at rung zero. GROUPS.tsv lists the writers.
After the merge, `./check.sh --collect` validated the combined build,
shared consumer and replay. It read every group report without an
inventory error and exited 1. None of the 18 reports had a matching
saved exit status for an independent lead rerun. Collection runs no
tests. The individual group checks still need a fresh run in scratch.
[checks/evidence.json](checks/evidence.json) retains unfiltered Cargo
failure output from the previous comparison.

## Shared K interfaces

[SEAMS.tsv](SEAMS.tsv) tracks 47 interfaces in descending order of
affected lines. Eighteen have a production caller and 29 are published
for adoption. [EXPORTS.md](EXPORTS.md) covers 42 new records and
149 functions across 46 K modules. The existing Carried.sent map
belongs to carriers/channel.lsrk. The original 49 layouts are unchanged.

The largest interface, SourcePath, touches five files with 3,134 lines.
It and Staged moved [edit_stage.rs](editing/coverage.csv) from partial
to complete at rung 2. K chooses and checks both images, builds the
lease names, uses the claim, verifies the preimage again at commit and
orders cleanup. The host lends the storage and executes the requested
I/O. The extended adapter detected all 52 skipped calls and all 52 result substitutions.
Sources also adopted the ranked path index in authored.rs. Its external
compiler and identity dependencies keep that row partial.

| Group | Original lines affected | Newly complete | Remaining partial | Main interfaces |
|---|---:|---:|---:|---|
| editing | 2,092 | 2,092 | 0 | Paths, staged images, parsed files, mapped nodes, targets, calls, refusals and compile requests |
| launch | 1,518 | 0 | 1,518 | Started, prepared collection and Plan and SourceMap loans |
| resident | 1,492 | 0 | 1,492 | Repeatable engine factory, replay and Post verdict loans |
| origin | 1,130 | 0 | 1,130 | Prepared collection transfer and cancellation |
| archive | 980 | 0 | 980 | Retained payloads, generation checks and spill operations |
| sources | 789 | 0 | 789 | Ranked paths, captured shifts and provenance requests |
| jobs | 741 | 0 | 741 | Work, wait senders, verifier and open callbacks, design and permits |
| carriers | 634 | 0 | 634 | Sent map, starts, process and module callbacks |
| driver | 623 | 0 | 623 | Started and suite tickets |
| checks | 586 | 0 | 586 | Fault admission, hits, errors, carrier asks, request bodies and diagnostics |
| transport | 252 | 72 | 180 | Paged client refusal log and canonical root operation |
| **19 distinct Rust files** | **10,837** | **2,164** | **8,673** | **15 still partial** |

Each file counts once here. Multiple interfaces can block a single
file. The 18 requests in [NEEDS.md](NEEDS.md) include external-only
dependencies such as the Contract frontend for condition.rs.
[LEAD-NOTES.md](LEAD-NOTES.md) names the imports and remaining calls
for each waiting group.

Archive now consumes all three published interfaces, including
the two paged channels, borrows and spill directory handle. Rust still
converts the public projection on demand. The transport exports are
ready for the group writer. Neither change adds completed session lines.

### Image projection requested by core-engine

[shared/image_projection.lsrk](shared/image_projection.lsrk) converts
the six-word exact-image-api reports into an ordered K arena and
attaches an independent core slot and generation to each report.
Its packet feeds both primary and companion scene validators. A second
pass publishes the complete slot updates only after all selected
indices and tags check out. Core-engine retains the live map and
core-plan owns the layout turn. This publication has no local line
credit. Core-engine counts 674 lines in its image_sizes.rs.

In the [separate comparison](oracle/image_projection.json), all 50
captured engine batches matched the original API reader and projection
on native O3, ASan/UBSan, Pilot and wasm32. Nine accepted, nine were
idle, 14 dropped, 16 refused and two had a wrong session. The test
checked every word of the reconstructed packet and every accepted
dimension and destination slot. The sample rejected 31 of 32 mutations.
The eighth header word cannot form an update pair by itself.

## Integration status

The commands lane supplied a parallel port while the lead was working
on the same group. The merge at 4f63ea503a keeps the integration tree's
commands directory intact, including its evidence. Only that directory
contributes the six command coverage rows. The lead's earlier tests and
K code live in cli/. The combined command replay includes 760 writer
tests and 337 lead tests. The writer recorded 648 Rust vectors,
94 rejected changes, 33 early returns and 33 result substitutions.
Its unfiltered [Cargo results](commands/REPORT.md) retain the reference
failures. Rung 3 remains open.

The initial join rejected duplicate FormaScan declarations. The next
verification found duplicate exports and shadowed imports for hit
tracking, revision readers and base helpers. Replay also diagnosed
a duplicate ses_engine_registry import on line 35. The lead assembler
now checks that the imported and embedded readers agree, gives the
inlined base implementation private visibility and deduplicates the
registry imports. The original source trees of the group writers
remain unchanged.

The [rebuilt library](joined.json) passed native64 and wasm32
verification, with 9,855 Lean approvals and 5,729 residual checks on
each width. All 49 shared record round trips passed. The [adapter
build](oracle/history/commands-merge.json) ran Cargo offline with a
locked dependency graph and one job. All seven adapters compiled,
including 17 lead replacements in the writer's CLI dispatch. The
library build reported 22 warnings, including unused imports and
functions. The original origin_tests::closed test for each unsaved
edit sentence passed with this archive.

The first native replay link after import resolution failed with
duplicate laser_base_char_case and other base symbols. The test linker
loads every module's object code. The library archive exposes a smaller
set of symbols. The replay now qualifies 38 functions shared across
module scopes. Removing the qualifiers restored the entire 5,668-test
program byte for byte. The [combined replay](suite.json) passed
all 5,668 group cases and 55 shared consumer cases, 5,723 in total
on each of native O3, ASan/UBSan, Pilot and wasm32.

The first unfiltered Rust library run exceeded the Unix socket path
limit. I stopped that process with SIGTERM and reran the same binary
using a short, resolved temporary path. [Linked and stock
results](oracle/history/commands-merge.json) agreed on all 290 named
cases. Each run passed 270, failed three and ignored 17, exiting 101.
The same three cases failed when run alone on stock. Two ambiguous
selection cases fail to find the expected badges or calls. The Notes
driver expects three tests and reports four. The assertion output
matches after removing thread IDs and the optional backtrace hint.
These results cover the library tests only.

The earlier [seven-adapter comparison](oracle/history/commands-cargo.json)
ran against the 4,769-case library plus the separately compiled
transport owner. It installed 12 command replacements. Both runs
used a single test thread and one Cargo job. Exact-session passed
427 cases, failed 16 and ignored 73 on each side. The verifier
passed 114, failed six and ignored 16 on each side. The multisets
of failing test names matched for each package. The separate browser
handles case passed once on each side. Restoring two test threads for
the children of the notebook and close tests yielded 12 passes per
side in isolated repeats. These remain separate from the unfiltered
counts. Later engine, input, host and handle paths need a fresh join.

The preceding eight-group build included six Rust adapters for the
combined Cargo run. The six-adapter run and the stock control
had identical top-level failure lists in exact-session and its
dependent verifier. Both passed the separate browser case. The
individual rerun was interrupted during archive after the six-adapter
comparison completed. No file reached rung 3.

## Results

* The command host step matched 328 Rust answers in total, including
  67 host traces. Its 337 tests passed on native O3, ASan/UBSan, Pilot
  and wasm32. Lean approved 288 sites with 90 residual checks per
  target. The tests detected 130 targeted changes, 11 omitted calls
  and 11 substituted answers. The [first step
  sample](cli/oracle/history/step.tsv) detected 39 of 40 changes.
  The survivor treated a successful filter retaining zero rows as
  a storage failure. I added a transition with no free ordinal slots
  and identical work before and after the operation. It checks the next
  request and resets a previous nonzero count. On the full native replay
  337 cases passed. Replacing the line 45 comparison with `n<=0`
  then failed test_ses_cli_step_loans and passed the other 336.
* The first repaired seven-adapter comparison used one test thread
  while other groups were running. It reported 427 passes, 16 failures
  and 73 ignored for the linked session. The five additional failures
  compared with the earlier two-thread control were in notebook and
  close_tests. Both start subprocesses and read stdout by line prefix.
  Running the same linked binaries with RUST_TEST_THREADS=2 in their
  children passed all six close tests and all six active notebook
  tests. Repeating those checks on stock Rust also passed all 12. My first isolated notebook run used too long a socket path
  and failed all six with `path must be shorter than SUN_LEN`. The
  retry used the resolved scratch root. See [the outputs](oracle/history/cli-children.json).
* The first seven-adapter CLI build failed with four E0433 errors for
  `k::host::Session` and two E0425 errors for `not_saved`. The output
  is in [commands-link.json](oracle/history/commands-link.json). The
  joined build now includes the native transport owner and its generated
  host module, with the same Send implementation as the transport group.
  The command installer preserves the callable close function when
  removing its former helper. The CLI built with these changes.
* Commands including engine settlement matched 261 Rust answers and
  passed 269 tests on native O3, ASan/UBSan, Pilot and wasm32. Each
  width had 268 Lean approvals and 74 residual checks. The replay
  rejected 111 targeted changes, nine omitted calls and nine substituted
  results.
* The engine comparison matched 37 additional scripted clients and
  their transaction order. The first fault check failed with
  `AssertionError: ('skip:ses_cli_settle', ... invalid K settlement request)`.
  Returning -1 for the omitted call makes it stop at the action assertion.
  The three surviving changes among 40 sampled faults have equivalent
  bounds checks documented in cli/mutation-survivors.tsv.
* The eighteen-group build including settlement and refusals passed
  4,769 tests each on native O3, ASan/UBSan, Pilot and wasm32. The
  library has 9,116 Lean approvals and 5,481 residual checks per width.
  Both the assembled sources and replay digest matched a fresh staging.
* Commands matched 224 Rust answers through the adapter. Its 231 tests
  passed on all four arms with 216 Lean approvals and 51 residual checks
  per width. The tests detected 90 targeted changes, seven omitted calls
  and seven substituted results. The final samples rejected 40 of 40
  mutations each in settlement and refusal. The first settlement sample
  had 38 demonstrated refusals, one hung process I stopped and one
  survivor at line 108 (`end<=prev` changed to `end<prev`). The
  corrected tests reject both including a direct rerun of the truncation
  change. See cli/oracle/history and research.md. I interrupted
  the earlier 156-answer run during mutation checks to add refusal cases.
  The command handlers, client sequencing and host routing still run
  in Rust. Five command test and support files await replay.
* The eighteen-group clock build passed 4,640 tests each on native
  O3, ASan/UBSan, Pilot and wasm32. The library has 8,967 Lean
  approvals and 5,454 residual checks on each width. The replay
  includes both additional close buffer assertions.
* The clock and close build matched 98 captures and passed 102
  tests on native O3, ASan/UBSan, Pilot and wasm32. Lean approved
  78 sites and retained 24 runtime checks on each width. All 44
  targeted changes, 40 sampled clock changes, four skipped bindings
  and four substituted answers were detected. An earlier 97-vector
  trial was interrupted during mutation testing to add +-0.

* The first eighteen-group library builds on both widths. Lean
  approved 8,949 sites and retained 5,452 checks per target. The
  initial run passed 4,580 tests on native O3, ASan/UBSan, Pilot
  and wasm32. Its suite digest predates two additional assertions
  in the command buffer tests. Those passed in the group replay.
* The command close replay matched 39 Rust answers and passed 42
  tests on native O3, ASan/UBSan, Pilot and wasm32. The library
  has 62 approved and 22 residual sites on each width. It rejected
  all 29 targeted changes, two omitted calls and two substitutions.
  The initial binding harness failed with `AssertionError:
  ('skip:ses_cli_not_saved', ... assertion left == right failed)`.
  The release profile aborted on the intended Rust mismatch. The
  harness now requires SIGABRT at the expected comparison site.
  The first 40 sampled changes left three survivors. Two exposed
  missing end-of-buffer and unpublished-row checks. One is equivalent
  because a successful decimal write always advances by at least one.
  The repeat rejected 39 of 40 and left only that equivalent change.

* The seventeen-group library has 8,885 Lean approvals and 5,430
  residual checks on each width. All 4,538 tests passed on native
  O3, ASan/UBSan, Pilot and wasm32. These include 55 shared tests.
  The first wasm replay failed with `Wasm arena loans between modules
  exclude custom shims and linker arguments`. The test assembly now
  places the driver hit arena helpers alongside their caller. The
  production library retains the imports.
* The 1,330-answer editing run passed 1,426 tests on each of the
  same four targets, including the 29 new identity tables. Lean
  approved 3,830 sites and retained 2,731 runtime checks on each
  width. All 234 targeted mutations and 24 sampled selected-site
  mutations failed their controls. All 81 binding omissions and 81
  substituted results were detected. Eleven generated comparisons
  each agreed in one million trials. The 31 original tests passed
  stock and linked, with a binding return recorded for each test.
  The adapter lends paths, keys and use numbers to K for comparison.
  This completes edit.rs at rung 2. Full integration is still open.
* The complete 1,301-answer check passed 1,396 tests each on native
  O3, ASan/UBSan, Pilot and wasm32. It rejected 225 targeted faults
  and all 80 binding omissions and 80 replaced answers. The original
  and installed modules both passed 31 edit tests with no missing
  binding returns. Lean approved 3,814 sites and retained 2,725
  runtime checks on each target. Each of eleven generated comparisons
  agreed in one million trials. The installed component module uses
  22 K entries, with none of the 14 original function bodies retained.
  This moves edit_component.rs to complete at rung 2.
* The sixteen-group library built for native64 and wasm32. The
  joined implementation has 5,189 Lean approvals and 3,315 residual
  checks per target. The build includes the release output reset.
* The earlier sixteen-group replay passed 2,592 tests on native
  O3, ASan/UBSan and Pilot, including a registry and resident
  publication test. The seventeen-group replay above includes wasm32 and the release reset.
* All 31 original edit tests passed in both stock and K-linked
  release builds with the 499-vector edit adapter. This is a filtered
  comparison. The additional component target projection and per-test
  call log were outside that run.
* All 55 shared tests passed on those three arms and wasm32. The
  shared consumer has 259 Lean approvals and 53 residual sites on
  both target widths. It rejected 60 invalid calls on the three arms.

### Previous eight-group build

* The inventory check accounted for each Rust file exactly once.
  Compiler 3214567e passed 49 cross-file record calls on all three
  native test arms, wasm32 and through generated Rust bindings.
  The joined library had 4,285 Lean approvals and 2,871 residual sites
  per target.
* All 2,009 cases passed on native O3, ASan/UBSan, Pilot and wasm32.
  This includes 126 archive, 143 waits, 25 carriers, 544 transport,
  1,125 across checks, jobs, sources and editing and 46 in the shared consumer. Its 59 negative calls
  all trapped on both native builds and Pilot. Native and wasm32 also
  rejected the bad index through their exported bindings. The consumer
  had 245 Lean approvals and 44 residual checks per target.
* The current 46 shared mutation samples rejected 459 of 467 changes. The eight
  equivalent changes are [documented](shared/mutation-survivors.tsv).
  The source path wrapper rejected 12 of 12. The editing wrapper
  rejected ten of twelve with both equivalents documented separately.

* The separate editing consumer used the syntax owner's published K
  and passed three written-attribute cases per arm. Both invalid
  calls trapped. Its Lean counts were 58 approved and 13 residual on
  each target. These cases are separate from the 2,009 joined cases.
  The new sample rejected 46 of 48 changes. The remaining two
  remove an early exit on an exhausted attribute list.
* The new declaration lookup passed three more cases on each arm.
  Rank zero trapped on native O3, ASan/UBSan and Pilot. Lean approved
  21 sites in the test entry and left six residual checks per target.
  The lookup consumes a published Contract file and walks component
  views in order. The full parser and structural comparison still run in Rust.
  The sample caught 23 of 24 changes. Omitting an early exit when
  the file has no members leaves the same absence check in the
  syntax provider.

### Group reproductions

* The [current archive run](oracle/runs/archive.json) passed 137 cases
  per arm including wasm32, with 96 Rust vectors. It detected 65
  targeted changes, 33 omitted calls and 32 substituted answers.
  The lookup test masked a substituted ses_archive_get_ram result.
  Stock and linked exact-session each passed 432 cases, failed 11 and
  ignored 73. Both passed all 14 host-engine cases. The comparison
  found no change in outcomes. The session failures keep rung 3 open.

* The preceding archive comparison passed all 122 cases on each arm. Its check caught 39
  targeted faults and 24 skipped calls. Both oversized routing cases
  passed. Omitting close left a directory even though the test
  returned zero. The normal archive comparison found no changed
  test outcomes. One million inserts ended with 593,764 spills,
  406,199 replacements and 37 live rows.
  A million encodings and a million segment inputs matched Rust.
  Stock and archive-linked runs passed all 14 host-engine tests.
  Session totals and failing names matched the lead controls below.
  The status helper was missing from the first isolated archive
  run. I verified the actual browser link and corrected the staging.

* Waits passed all 143 portable cases. Its native comparison matched
  14 Plan images and rejected eight omitted calls and nine Rust
  substitutions. Nine generated workloads ran one million trials
  each. The run rejected 14 audit changes and 291 of 293 sampled
  mutations. The two equivalent changes are explained in
  waits/mutation-survivors.tsv. Session and host-engine
  together reported 446 passes, 11 failures and 73 ignored. Both
  hourly web cases passed separately. The failure list matched the
  stock control. See [the waits run](oracle/runs/waits.json).

* Carriers passed 25 cases on all four arms. It detected 14 seeded
  faults and 21 skipped adapter calls. One million generated inputs
  yielded 534,673 valid and 465,327 invalid cases. All 19 public
  observations matched. The group still reports two partial files
  at rung 1. See [the carrier run](oracle/runs/carriers.json).
* Stock and carrier-linked session each had 427 passes, 16 failures
  and 73 ignored after excluding filtered child summaries. In both
  runs, setting concurrency only on the parent restored three close
  and two notebook cases. JavaScript carrier passed 53 of 54 cases
  on each path. The module-only assertion and login case now pass.
  The missing runner, one Caltrain assertion and one hourly station
  assertion failed on both. See [whole-package totals](oracle/runs/carrier_totals.json).

### Lead checks and benchmarks

* For checks, native64 and wasm32 each had 284 Lean approvals and 323 residual sites.
  All 287 tests passed on native O3, ASan/UBSan, Pilot and wasm32 via Node.
  There were 276 regenerated Rust vectors and eleven private checks.
* All three request entry points matched one million generated inputs
  apiece. All 1,112,064 Unicode scalar values matched in both positions.
* All 30 targeted K mutations and 22 skipped adapter calls were detected.
  The new payload sample detected seven of twelve changes initially
  and all twelve after the boundary assertions. The other five
  checks files rejected 19 of 20 sampled mutations. The equivalent
  change is explained in checks/mutation-survivors.tsv.
* The 11 paired samples for owned failure messages gave a median
  paired overhead of 54.6% for K. Each process peaked at 1.5 MiB RSS.
  See checks/bench.json for raw samples.
* The 18-group rerun reproduced sources/evidence.json byte for byte.
  The source suite regenerated 245 stock vectors and ran 250 cases
  per arm, including wasm32. Lean approved 195 sites and retained
  157 residual checks per target. The check rejected 45 seeded
  faults, 23 dropped calls and 23 substituted results. The ranked
  path index matched Rust across 10,000 updates. One million generated edits
  matched Rust, including 521,721 stale results. All 499,968 invalid
  UTF-8 suffixes were refused. A million manifest inputs agreed,
  including 484,911 with names. The separate source mutation sample caught
  37 of 38 changes. The remaining case is documented in
  sources/mutation-survivors.tsv.
* The range workload gave medians of 46.74 ms for Rust and 91.52 ms
  for K. Each peaked at 1.5 MiB. See sources/bench.json.
* Jobs matched 61 stock vectors and passed 66 cases per arm. Lean
  approved 119 sites with 115 residual checks per target. The check
  rejected 28 targeted faults and 15 skipped binding calls. One million
  generated host and offer comparisons agreed. The mutation samples
  detected 22 of 24 faults after adding a host-prefix case. The two
  equivalent results are documented in jobs/mutation-survivors.tsv.
  Three unit cases, all three handle integration cases and the hourly
  browser case passed on both stock and K-linked sessions. The iOS
  simulator test remains untouched. Median time for one million host
  name validations was 19.30 ms in Rust and 7.46 ms in K. Both had
  median peak RSS of 1.5 MiB. See jobs/bench.json.
* The parsed source index build passed all 31 original tests on
  both the stock and linked builds. The linked session called
  63 different generated functions and 20 tests entered ses_edit_files.
  The first 1,301-answer adapter rejected 80 omitted calls and 80
  replaced results. A separate refresh of the syntax and Forma
  providers passed 1,391 tests across all four builds.
* A previous 1,271-answer run passed 1,358 cases on each native arm
  and wasm32. Its seed run stopped after 136 recorded refusals with
  `AssertionError: position[3]=range.column` changed to `range.line`.
  Spelling and compiler ranges had the same assignment. The changed
  spelling assignment returned a column where the only explicit check
  had equal line and column. Three captured spans now reject that fault
  and the reverse substitution. Seven compiler cases reject the
  independently targeted compiler column fault.
* The final 1,195-answer sample covers 220 changes in eleven files.
  Twenty-eight survived initially. Four placements of the two missed
  publication checks and an oversized structural field failed on
  focused rerun. The transcripts and hashes are in editing/oracle/history.
* The first 80 mutation samples at 1,195 answers had seven
  survivors. Two selected-site order faults and five removal
  faults failed added tests. Where the source line repeated
  a comparison or boolean operator, every placement was tested.
* The target compaction build matched 1,271 answers, including
  36 ordered target lists. All 1,357 tests passed on native O3,
  ASan/UBSan, Pilot and wasm32. The adapter refused all 79 omissions
  and all 79 replaced answers. The generated differential passed
  one million inputs per category.
* The compiler and timing build matched 1,235 answers and passed
  1,320 standalone tests on O3, ASan/UBSan, Pilot and wasm32. The
  first omitted graph opener timed out after 60 seconds. With the
  progress check, all 78 omitted calls and 78 replaced answers were
  rejected. The original and linked builds passed all 31 edit tests
  with a K binding return in each linked test. Each of eleven generated comparisons passed a million
  inputs. The archived 1,110-vector sample rejected 89 of 100 faults.
  Six further changes failed new boundary tests and five were in
  guards removed or combined. Both surviving caller-order changes
  from the selected-site sample failed a new test.
* The structural comparison build matched 1,195 answers through
  76 entries. All 1,277 tests passed on the four builds.
  Both original and linked sessions passed all 31 editing tests.
  The joined suite at 4d764db0ec passed 3,393 cases on native O3,
  ASan/UBSan, Pilot and wasm32. The 16 groups supplied 3,345 tests
  and shared supplied 48. Suite and shared input hashes matched.
* The linked publication build returned from K in all 31 unmodified
  edit tests. Both builds passed. The 964-vector seed record confirms
  160 rejections against its recorded inputs.
* The publication build matched 1,172 answers through 75 entries
  and passed all 1,253 tests under O3, ASan/UBSan, Pilot and wasm32.
* The opening build matched 1,160 answers and passed 1,240 K tests
  on all four builds. Root and overlay failures were replayed on
  actual temporary directories and symbolic links.
* The path search build matched 1,153 answers through 73 entries
  and passed 1,232 K tests under O3, ASan/UBSan, Pilot and wasm32.
  All 73 omissions and 73 substitutions changed the result. Eleven
  generated families each matched a million inputs including file
  order on paths containing non-UTF-8 bytes.
* The walker build matched 1,121 answers through 72 entries and
  passed all 1,199 K tests on four builds. The preceding preflight
  snapshot passed 31 unmodified tests with calls into K in each
  case. The preflight mutation sample rejected 20 out of 20.
* The 1,110-vector adapter matched through 71 K entries. All 1,187
  tests passed on four builds including the mounted source probes.
  The preceding preflight build rejected all 69 omitted calls and
  all 69 replaced answers. Ten generated families each matched a
  million comparisons.
* The 1,083-vector build matched the stock adapter output and passed
  1,159 tests under O3, ASan/UBSan, Pilot and wasm32. It adds 27
  mapped compilations and 14 preflights. The mapped comparison uses
  real compiler outputs and checks the compiled source images.
* The editing adapter matched 1,042 stock answers through 67
  generated entries. All 67 omissions and 67 substitutions were rejected.
  Ten generated families matched a million cases each. All 1,116
  standalone tests passed under native
  O3, ASan/UBSan, Pilot and wasm32. The 30 Forma cases include
  explicit token and dial selectors, aliases and malformed designs.
  The 48 compiler range cases use both edited and captured files.
* The 964-vector CSS build rejected 65 omissions and 65 substituted
  answers and matched a million inputs in each generated family.
  All 31 original tests reached K and passed on both builds.
* The earlier editing adapter matched 846 stock answers through 63
  generated entries. All 913 standalone tests passed under native
  O3, ASan/UBSan, Pilot and wasm32. These include recorded edits,
  proof removals, ordinary and mounted source lookup, and changes to
  the caller and declaration in the same graph. The 806-vector build
  passed all 31 original tests with a recorded K return in each.
  The graph driver reached 19 original tests. All 31 returned from
  K across 49 distinct entries. The standalone adapter rejected all
  63 omissions and 63 substituted answers. A million comparisons
  agreed in each of ten generated families.
* The 16-group replay failed once with status 1 before the runner
  reported compiler stdout. A fresh assembly passed 2,873 group
  tests under the three native arms. The subsequent 871-edit joined
  run passed native replay but the wasm32 linker refused the extra
  arena loan across modules with a custom stack. The rerun includes
  the selected-site provider in the test module. The library still
  uses the shared module directly. All 3,029 tests passed on native
  O3, ASan/UBSan, Pilot and wasm32. The 16 groups supply 2,981
  tests including 913 for editing. Shared supplies the other 48.
  Library, suite and shared evidence hashes matched.
* The selected-site adapter matched 743 answers. Its standalone
  replay passed 800 cases on native O3, ASan/UBSan, Pilot and wasm32.
  It adds 21 source and caller cases, 24 diagnostic captures and six
  mounted, absent or stale answers. The original edit-only Rust run
  passed 31 cases. Its first instrumented build failed with E0425 on
  note_edit_call. The generated bindings are nested inside ffi, so the
  recorder now uses a crate-qualified path. On the rerun all 31
  passed on both builds. Every case returned from at least one of
  42 distinct generated K bindings. This covers all 30 cases in
  edit_tests.rs and the component indexing case. See the [per-test
  records](editing/oracle/history/743-tests.json). All 134 targeted
  seeds were rejected against that replay. The archived [results
  and hashes](editing/oracle/history/743-seeded.json) cover only
  those earlier inputs.
* Six of 20 sampled component faults survived the earlier 692-vector
  suite. The expanded 38-test subset rejected five. The remaining
  endpoint check is equivalent for every possible length. See
  editing/mutation-survivors.tsv. The extra checks also cover bad
  argument name spans before calling eq_at.
* Editing matched 692 stock cases through generated bindings.
  All 745 K tests passed under native O3, ASan/UBSan, Pilot and wasm32.
  The two additional syntax consumers passed three cases apiece and
  rejected three bad loans. The adapter refused all 52 skipped calls
  and all 52 replacements. The captures include 11 mounted component
  programs, 22 argument edits, 129 typed inputs and 31 ordinary edits
  in addition to the earlier 499 cases. These are standalone results.
  The generator agreed on one million cases for each of the eight
  prior families, one million typed-value lookups and one million
  spelling, range and quotation checks. The fixed-vector stage refused
  20 of 20 sampled changes each in exclusion and style. The full
  targeted seed and group checks for these additions are pending.
* At 510 vectors, all 37 omitted calls and 37 replacements failed.
  The original eight million generated comparisons agreed. At 499
  vectors the adapter covered the earlier reader set. The live comparison
  rejected all 35 skipped calls and all 35 substituted answers. This
  includes the checked staging writer, header and instruction readers,
  test-ID selection, compiler failures, mapped nodes, state domains,
  proof control, public places, compiler overlay order, component use
  exclusion and style admission. The generator
  compared a million cases apiece for edits, headers, instructions,
  names, style reads, publication and both diagnostic readers. It saw 991,109 invalid instructions
  and 499,968 invalid UTF-8 suffixes.
  The 522-case group replay passed both separately and in the joined
  library on native O3, ASan/UBSan, Pilot
  and wasm32. These results precede the current component work.
* The original editing comparison matched 63 stock vectors, including 14 real file traces.
  All 71 cases passed on the four builds. The suite caught 39 seeds,
  all 15 omitted calls and all 15 substituted answers. One million generated edits
  agreed, and 499,968 invalid UTF-8 suffixes were rejected. Of 36 sampled
  mutations, 34 were rejected directly, one loop stopped making
  progress and one equivalent return was ignored. The loop's native
  workers were terminated. See editing/mutation-survivors.tsv. The median for 50,000
  changed_lines calls was 17.60 ms in Rust and 25.91 ms in K. Both
  peaked at 1.5 MiB. See editing/bench.json.
* The last repository gate passed 22 cap tests, issue formatting
  and 2,371 references with zero errors or unchecked items.

## Open integration gate

The Cargo comparison exits 1. An earlier build_why bus error is in
checks/oracle/interrupted-stock.json. Two later overlay links used a
stale build script in a shared Cargo target. Giving the generated
package and archive an identity based on both input files resolved
the link. Stock Rust and the K overlay each reported 432 passes, 11 failures and 73 ignored for exact-session.
The dependent exact-session-verify had 114 passes, six failures and
16 ignored. The failure names match on both paths. The passing and
failing filtered child summaries are recorded separately.
All 31 edit and six archive tests, four test_faults tests and pinned_sources passed on
both paths. The six default jobs cases and the separate hourly browser
case passed on both. The shared library serves checks, archive,
sources, transport, jobs and editing. The two
[stale links](checks/oracle/stale-link.json) predate transport.
A pinned playwright-core 1.65.2 cache cleared the five web failures
from the earlier control. No package was installed.

BLOCKERS.md lists the failing areas, the remaining Rust ownership,
the ABI size limit and a reduced compiler example. The comparison
cannot establish whole-crate equivalence while these suites are red.
The next integration work is to extend the seven Rust adapters to
the remaining groups, remove the local digest stand-in
once launch publishes it and repeat the resident tests through K.
Only the worker host predicate was faster in these paired samples. No shipping change is
recommended.

During an earlier comparison, two Cargo builds and mutation workers
may briefly have exceeded the four-heavy-process limit. The archive integration later started two mutation workers during
a two-job Cargo build and a command regression run. I paused its
mutation scheduler after noticing the overlap. It resumed after
archive integration finished.

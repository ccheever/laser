# Render core lead integration

The 13 groups cover the 128 paths at the pin. **Keep shipping
Rust.** Of 53 source files, 18 are fully implemented in K,
34 are partial and baked.rs remains in Rust. See the
[group boundaries](README.md#ownership-by-group) and the
[reproducers](BLOCKERS.md). A rung measures the checks on the
claimed behavior. It does not measure how much of a file moved.

The shared types were frozen in 5e03c9cd and the original plan
landed in 55adc112. Later sections below retain earlier attempts,
including failures that changed the test strategy.

## Expanded device join on 3214567e

The 105-unit production graph includes the GPU handle, command and
shader-key modules and device/stream/module.lsrk. The root build
passed on native and Wasm. Each verified 495 functions, approved
2,886 of 3,906 sites with Lean and retained 1,020 runtime checks.

The [stream check](device/stream/results.json) passed 72 packet
replays and five ownership tests on three native configurations
and Wasm. Both linked targets matched all 120 Rust frame encodings,
1,776 commands and 1,146,408 bytes. The revised copy lowered the
live source median from 106.6 to 14.6 microseconds. Matched Rust
took 11.6 microseconds. The [study](research.md#shader-module-command-stream)
records the paired intervals, memory costs and 39 of 40 sampled
faults refused. The surviving change removes a check on a fresh
scratch command that always fits. Rust still owns live submission.

A separate [recorded-frame replay](device/stream/recorded.json)
used six stock packets from the prior GPU comparison. Four source
commands with 45,998 bytes of shader text were removed and reissued
through K. Both linked targets reproduced the ten frames in recording
and live modes and rejected eight short calls each. The 161 surrounding
commands came from the Rust device. The first replay used saved inputs.
An independent rerun of [the GPU comparison](oracle/adapter/readbacks.json)
then exercised the expanded archive. All ten selected tests passed,
including stock and adapted runs. Its six captures matched the earlier
hashes and the new replay reproduced both encodings again.

The expanded graph is undergoing its full combined run. The earlier
101-unit result below remains the last published combined evidence.
Keep all coverage claims unchanged pending that run.

## Fleet build on compiler 3214567e

The clean Linux audit of 9103dc16d5 failed in four seconds on
`wasm-ld-18: undefined symbol: memmove` in the record-loan test.
Commit 375366c4b6 separates the production join from the test suite
and enables bulk memory for Wasm on Linux. A fresh archive of the
commit built 101 production units for both targets in 12 seconds
with cargo, rustc and node blocked and no Rust checkout supplied.
Both builds checked 432 functions and approved 2,367 of 3,242 sites
with Lean. The other 875 retain their checks. An independent run
of the original loans probe through the wrapper passed on Clang 22
with 98 copies, 484 fields and 196 short loans per target. The Linux
Clang 18 audit still needs a rerun on that machine.

## Earlier 101-unit result on compiler 3214567e

Merge e7f71a1808 took the integration versions of both conflicting
files, keys/evidence.json and values/evidence.json. A second fetch
and merge of 9103dc16d5 reported “Already up to date.” Both group
directories match that commit. The compiler pin is unchanged.

The merged ledgers record 3,732 complete and 14,485 partial source
lines. Rung 3 covers 52 sources and 74 test files, or 41,364 lines
in the original inventory units. Rung 0 holds baked.rs and
tests/suite/registered.rs, or 52 lines. Rungs 1, 2 and 4 are empty.
The [combined rerun](evidence.json) passed on the merged sources.
The subsequent merge of 31a620780c changed no render-core files.
All 101 production files match the tested copy. The original group
reports remain in keys/ and values/. The combined check publishes
the group reruns at the root and updates only the lead's own device
report in a group directory.

* Native and Wasm each verified 432 functions. Lean approved 2,367
  of 3,242 sites and left 875 runtime checks. The 98 import probes
  covered 484 fields.
* The differential suite passed 304 tests covering 15,082 rows,
  plus 11 shared tests. The four configurations were native O3,
  ASan with UBSan, Pilot and Wasm. The suite refused all 618
  directed changes. The sampled runs rejected 3,525 of 3,629 edits.
  The [survivor ledger](mutation-survivors.tsv) explains the 104
  exceptions. Separate contracts passed 86 tests per target with
  records of 1,460 rejected changes. The new sibling copy checks
  and contracts ran separately against the same schema. The first
  key-session sweep missed two edits to inclusive bounds. The
  corrected vectors refused all 40 edits in the fast stage.
* The original default suites passed 500 render-core and 236
  exact-game-2d tests. Separate runs passed all eight and two
  normally ignored cases, one selected post case and two selected
  3D cases. The longer shelf law checked 3,266,103 complete frames
  and reports and 56,458,680 state invariants.
* The [six GPU readbacks](oracle/adapter/readbacks.json) matched
  across 64,236 bytes. The [model guard mutation](oracle/adapter/model-mutation.json)
  failed the negative case and left the positive draw intact.
* Unmodified tests rejected 370 early returns and 42 wrong answers.
  The direct probe rejected 25 early returns, some overlapping.
  Of 100 device entries, 99 have an original positive witness.
  rc_view_forget has a direct invalidation probe only.

The [paired measurements](research.md#values-and-keys-in-the-device-build-on-3214567e)
used the same native archive and Wasm build. The repeat frame
regressed 45.75% with a 95% interval from 27.81% to 62.56%.
Keep shipping Rust. The lane excludes reviewers and remote
commands. Astra 6.3, Fable and Neon remain open.

## Before the keys and values handoffs

The 16 complete sources cover 3,535 lines and the 37 partial
sources cover 14,715. Rung 3 includes all 53 sources and 74
test files, totaling 41,397 lines. The 19-line Cargo and Bun registration
test remains at rung zero. No files are at rungs 1, 2 or 4.
[SEAMS.tsv](SEAMS.tsv) has 96 published interfaces, 12 in use
throughout their consumers and 0 still open. Those counts include
external dependencies and overlap in source lines.

The earlier joined run verified 398 functions on each target.
Lean approved 1,918 of 2,504 sites with 586 runtime checks.
The 98 import probes covered 484 fields. All 267 differential tests
(14,646 rows) and 11 shared tests passed on native O3, native ASan
and UBSan, Pilot and Wasm. Standalone handoffs passed 82 tests per
target and rejected 1420 sampled edits. All 534 directed faults were
refused. The cumulative sample rejected 3,012 of 3,112 changes.
The earlier sample left 100 exceptions.

Unmodified suites passed 508 render-core and 238 exact-game-2d cases
including eight and two normally ignored tests, plus the selected post
test. The [six packets](oracle/adapter/readbacks.json) matched all
64,236 bytes. The [model mutation](oracle/adapter/model-mutation.json)
was rejected while the positive draw test passed. Original tests
rejected 332 skipped calls and 31 wrong answers. A direct probe
rejected 25 skipped calls, some also covered by original cases.

The [named target study](research.md#named-targets-on-3214567e)
measured a 24.22% lookup win over shipping Rust and an 8.48% loss
against the equivalent control. The integrated repeat regressed
40.21% with a 95% interval from 1.41% to 55.34%.

Keep shipping Rust. The lane excludes reviewers and remote commands.
The Astra 6.3, Fable and Neon seats are open.

## Group assignments

Commit 239b30c937 opened eleven ready groups. Schedule is done and
the lead retains device. Keys and values subsequently landed through
the integration branch. Every open group has a source directory,
test harness and coverage ledger. The first new handoffs cover
frame::Writer and renderer::Seat. External types stay with their
owning crates.

## Coverage at the Exact3 pin

| Highest rung | Sources | Tests and fixtures | Files | Rust lines |
|---|---:|---:|---:|---:|
| 0 | 0 | 1 | 1 | 19 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 | 0 |
| 3 | 53 | 74 | 127 | 41,397 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 53 | 75 | 128 | 41,416 |

All 128 paths and counts match BRIEF.md. Its rust_lines entries
include the empty row after each final newline. This adds one per
file compared with wc -l (41,288 physical lines). Keep the dispatch
counts for comparison with the coordinator’s ledger. The separate
code-only counts in the brief exclude comments and blank lines.

## Integrated run before Update 6

The root check and the post-publication coverage audit passed.
The complete join on Laser 2f0700f0 and Exact3 fa6a2bcc
verified 345 functions on native64 and wasm32. Lean approved
1,781 of 2,295 sites on each, leaving 514 residual sites. The
schema checks covered 98 records and 484 fields. The group
differentials passed 240 tests on the three native arms and Wasm,
with 14,082 recorded rows and 471 directed mutation refusals.
These counts exclude the large generated checks and the independent
kmutate sample.

The unmodified programs passed 500 render-core and 236 exact-game-2d
cases in the default run. The 18 allocation tests passed. The
combined run also passed the selected post case and all eight
ignored render-core cases, including the release measurement
program. The supplemental run passed the two ignored 2D cases.
That brings the two packages to 508 and 238 distinct passing cases.
No device readback was skipped. All six frame packets matched,
64,236 bytes in total.

The original test witnesses rejected 262 individual early returns.
A [separate generated-binding probe](oracle/adapter/direct.rs)
rejected 11 more, including the default constant. In the
render-core unit and suite traces, 50 of 51 and 411 of 415
respectively made successful K calls. The exceptions were a
Rust layout check, registration with Bun and three shader checks
without a renderer call. We reran the key differential on the same
K source with the latter three inputs, comparing the exact text
and token ranges. The original validator tests remain in Rust.

The only untouched path is tests/suite/registered.rs. It executed
successfully on the joined test binary but checks only Bun and
Cargo registration data. See [the blocker](BLOCKERS.md#registration-helper-outside-the-renderer).
The schedule and draw examples in suite.rs both call K. All
source rows have integration evidence for their claimed behavior.
See [the ownership table](README.md#ownership-by-group) for the
ten complete sources and 43 partial sources. Earlier results below
are retained to explain the corrections.

The joined frame measured 47.30% slower than shipping Rust. The
95% paired interval was +46.51% to +51.60%. Peak memory medians
were 3,604,480 bytes for the joined process and 3,506,176 for
Rust. Before reconsidering adoption, resolve the remaining host
ownership in [BLOCKERS.md](BLOCKERS.md), compare the complete
renderer with equivalent optimized Rust and rerun the primary
workloads. The lane prohibits reviewers, so the Astra 6.3, Fable
and Neon seats remain open.

## Initial schedule and mirror run

The first three complete sources were schedule.rs, depth_fit.rs
and mirror.rs.
The four lit_scheduled and three post_baseline cases ran through the
adapter. The three baseline cases were also rerun with visible output
to verify the Metal readback. They count only once. K owns generation
of dirty ranges, storage size requests, fill and retryable publication.
The adapter supplies backing storage up to the u32 slice limit.

## Shader integration

The first keys overlay ran 500 render-core and 236 dependent tests,
then the original ignored baked probe. The latter checked all eleven
crates, inspected objects and the linked executable, and reproduced
the golden selections. The root rerun on 2f0700f0 passed all 736 tests again,
ten ignored, plus the selected post and baked probes. No device
readback was skipped. Lean approved 1176/1420 sites on both targets.
The direct comparisons include a million generated inputs per shader
path. The joined frame median increased 28.91% against shipping Rust
(95% interval 26.59% to 37.69%). The Rust control changed by −1.41%
(−6.23% to 5.41%). See oracle/frame-2f0700f0.csv for paired RSS,
checksums and times. See
keys/research.md for coverage and comparison limits.

## Values integration

The values overlay passed 500 render-core and 236 dependent tests,
with ten ignored and one extra post case passing. The 17 fallback
cases were repeated with visible device output. The 1,271 vectors
ran under 21 tests and rejected 18 directed mutations plus 191
generated ones. The combined run included the mirrored
fault in K. Lean approved 971 of 1092 sites on both targets. The fault
tag set is complete. Component registration, refusal formatting and
some value wrappers stay in Rust. Projection took 26.78% longer than
shipping Rust. See values/research.md for the workload.

## Earlier storage and schedule run

The combined run after merging d45a2a5d3 at 11c78d1e4 used
compiler 378c10b8 and Rust 1.100.1. Lean approved 779/856 sites on
both targets. All 77 residuals are checked at runtime inside unchanged
game-data functions. The original suites passed 500 render-core and
236 exact-game-2d tests with eight and two ignored respectively. One
selected post test passed. Metal produced visible output for all
three baseline and both pose endpoint cases. See
evidence.json for this run. The joined source and archive SHA-256
also agree with oracle/adapter/routing-integration.json. The
supplemental GPU cases used this same native archive.

The 33 storage cases plus seven schedule cases cover eight test files.
K selects order traversal and rekey neighbours, and owns all three
pose indexes. Order still uses physical Rust owner vectors and their
moves. Poses still retains taken owners, callback transport and
borrowed payloads. Both files remain partial. No coverage is claimed
for the surrounding applications or groups.

The 46 storage and ten schedule tests passed on native release,
ASan/UBSan, Pilot and Wasm. There are 846 storage rows and 654
schedule rows, counting the 64 final tile publications. Longer traces
include 14,240 native operations, 512 generation frames and 4,032
scoped-owner operations over 32 rounds. All 159 storage mutations
and 54 schedule mutations caused an output test to fail. The separate
680-fault generated audit rejected 612 and left 68 equivalent survivors
explained in mutation-survivors.tsv. It includes compiler refusals.
No generated change in owners.lsrk survived.

The integrated list beat shipping Rust by 20.99% but trailed the
batched implementation by 60.61%. Settlement cost 236.16% more
than shipping. Owner churn cost 18.36% more. The hostless frame
regressed 28.50%. The control and both Rust comparisons, memory
and uncertainty are in research.md and storage/research.md.
Keep shipping Rust.

## Record imports and standalone build

The 98 schema tests exercised 484 fields on all three test arms.
The native binding and the separate Wasm execution each copied
98 records and refused 196 short loans. The standalone probe
verified 392/392 sites per target. The Wasm replay, added after starting the
combined run, is recorded separately in oracle/record-loans.json.
The revised import stage passed with native and Wasm execution. An independent clean build under
d45a2a5d3 used an empty compiler cache and no lane, Rust tree or
coordinator variables. The joined K source, native archive, Wasm
and record-loan Wasm matched the combined build byte for byte.

## Earlier supplemental device checks

The [additional device run](oracle/adapter/readbacks.json) passed
four normally ignored render-core cases and two normally ignored
2D cases. The counted draw readbacks ran on Metal. The four-event
sprite and tile test compared 28,561 paths and 114,244 events. All
six binary fixtures matched the original Rust producers byte for
byte, 64,236 bytes in total. The default suites still report ten
ignored. The other four are two measurement tests, the six-event
exhaustive model and the hourly multi-crate baked-shader probe.

## Earlier repository checks

The repository check passed the budgets and all 22 regression
cases, issue formatting, 271 LLP documents and 1,522 references.
The work is committed on lane/game-render-core-lead. No shipping
Rust source was replaced and types.lsrk retains its frozen hash.

## Earlier schedule handoff checks

* `./check.sh build` passed with LANE_ROOT, RUST_TREE and KPORT unset.
  It built the native units with shared imports, the joined release
  library and Wasm. Compiler dc92ac9b, Exact3 fa6a2bcc.
* `./check.sh` verified 28 functions. Lean approved 81/81 sites with
  zero residuals. Nine of nine tests passed on release, ASan/UBSan,
  Pilot and Wasm. 590 Rust inputs agreed plus 64 final tile rows.
  Each of 54 seeded mutations caused an output test to fail.
* With the K slice replacing the original bodies, the 38 Cargo programs
  passed 736 tests, failed zero and ignored ten. Render-core passed 500
  and ignored eight. Exact-game-2d passed 236 and ignored two. One extra
  exact-game-post cinematic case passed, with 81 other cases filtered.
  Tests under tests/ were compared byte for byte. The shipped sources
  were never edited. Commands, host, pins and counts are in evidence.json.
* `./check.sh profile` found 65 boundary calls per frame before composition
  and 42 after it. `./check.sh bench` checked equal outputs and retained
  21 paired samples per workload after three warmups. The composed frame
  ran 25.15% slower than shipping (95% interval +19.92% to +32.51%).
  Median peak RSS was 3,522,560 bytes per arm. Builder and fit regressed
  against shipping. Projection and matched fit parity remain unresolved.
  See research.md for raw pairs, uncertainty and memory costs.
* `npm run check` passed the repository budgets, 22/22 regression cases,
  issue formatting and LLP references and metadata.

## Earlier integration constraints

* The lead took every unstaffed group in GROUPS.tsv. The values
  group uses the shared
  orthographic depth constant.
* Native record parameters across modules still fail LSR0203. The K
  implementation uses scalars for those calls and joins the ABI, replay
  and Wasm builds. The verifier needs explicit maximum offsets after
  checked products. BLOCKERS.md includes both small reproductions.
* The Rust adapter cannot provide const evaluation for callers building
  arbitrary passes. Only SCHEDULE uses a build-time result from K.
* Performance does not justify adoption. Rung 4 remains open. The lane
  brief bars agents, reviewers and remote work. The Astra 6.3, Fable
  and Neon review seats are open. No substitute reviewed it.

## Earlier failures and fixes

The following are excerpts from failed runs. All affected checks were
rerun after fixes. Absolute scratch prefixes are omitted.

* Apple ar printed `ar: illegal option -- D` and
  `ar rcsD failed (exit status: 1)`. Select the installed llvm-ar in
  the scratch bin directory.
* The first joined fit proof approved 56/75 sites. One diagnostic was
  `cannot prove at <= 4294967278 from cutpoint facts`. Additional
  upper bounds yielded 75/75, then 81/81 with the composed builder.
* The initial stock test every_test_file_is_registered failed twice,
  each with 414 passed, 1 failed, 5 ignored. First it reported
  `Bun 1.4.2 is older than the pinned Bun 1.4.5`, then
  `build the development programs together with cargo test -p exact-game-render-core --tests to list steady_alloc`.
  With Bun 1.4.5 and siblings built together, 415 suite tests, 51 core
  unit tests and nine 2D unit tests passed before adapter testing.
* The first workspace copy failed with
  `failed to load manifest for dependency exact-apple-world` and
  `No such file or directory (os error 2)` for apple/world/Cargo.toml.
  Include the Apple and Android workspace paths. The first binding
  lookup gave `error[E0463]: can't find crate for rc_ffi_5a2acd59dfc2328c`.
  Use the direct library search path for the generated binding.
* The first full overlay reported
  `ENOENT: no such file or directory, open '…/overlay/package.json'`.
  The suite passed 414, failed one and ignored five. A concurrent
  benchmark also replaced a binding of the same name. Doc tests hit
  `error[E0463]: can't find crate for exact_game_render_core` and
  `error[E0460]: found possibly newer version of crate rc_ffi_5a2acd59dfc2328c`.
  Six core doc tests failed and seven passed. Copy package.json and
  include the work directory in the binding identity. The full reruns
  passed without changing the test cases.


## Storage attempts

* The initial K sorter used elif and failed with
  `use an explicit return, binding or assignment`. Use else if.
* The first storage replay hit `[LSR0010] mixing operator precedence classes requires explicit parentheses`.
  Parenthesizing the packed-word shifts fixed it.
* The first Wasm test harness failed with
  `error: wasm32 Lean certify gate failed (151/238 sites Lean-certified)`.
  A second attempt reported 169/239. Separating updates from snapshot
  comparison passed the full gate and the resulting Wasm ran in Node.
* An adjacency mutation survived the initial check with 5/5 passing.
  Added touching intervals to both ends in the stock Rust oracle.
  The expanded trace refuses that change and all 32 others.

* Selecting the first available rlib for an order fixture produced
  error[E0463], can't find crate for exact_game_core. Use Cargo's
  artifact paths from the same offline build.
* The span upper-bound mutation survived 67 queries. The expanded
  83-query suite catches it. A rewrite after the final chunk was
  rejected by the initial edit checker. Allow the directory end.
* The first profile with the complete join failed with
  FileNotFoundError for imports.json. Run the import probe first.
* The first allocation comparison raised AssertionError, native
  storage trace mismatch. First run search count was six instead of
  two. Start the run counter at activation and retain previous
  single-slot statistics separately. The rerun matched all 8,192
  decisions. A targeted mutation script saw page_insert twice across
  production and oracle. The selector now includes the branch ending.

## Pose and allocator attempts

* The 510-site joined build and 16 storage tests passed, including
  96 deliberate mutations, but the first integrated suite had
  414 passed, 1 failed and 5 ignored in its main binary. The error
  was `lifetimes::seeded_unchecked_allocations_are_refused ... FAILED`
  and `refusal has no fix` followed by `assertion failed:
  k::rc_runs_give(&mut s, &mut self.free, index, len, many, self.scan).unwrap()`.
  The fault bypasses the producer check. The strict allocator must
  still reject a double release. A separate status reports that
  the tail was already returned, leaving the prefix unchanged.
  The seeded and normal cases passed in the next full integration.
* The failed check also printed `unexpected EOF while looking for
  matching double quote` after the launcher changed during execution.
  bash -n passed. Use a staged copy of the adapter and preserve the
  launcher through each run.
* The compiler flagged unknown K functions rc_replay_endpoints,
  rc_replay_codec and rc_replay_generation in intermediate oracle
  builds. Added their actual vector replays. The local names out
  and fail each produced LSR0002 expected binding name. The tests
  use output and rejected.
* Slice copy in the first fill and hole shift optimization gave
  565/572 sites. The unresolved cutpoints included
  `cannot prove -data.len + __k1115_b + __k1115_r <= -1`.
  Explicit bounded loops passed. The 31-test rerun and both
  benchmarks completed with matching results.

* A stale new_cells mutation produced `AssertionError: new_cells`
  and `Combined failures: storage`. Its replacement used an obsolete
  loop variable and failed with `[LSR0102] unknown identifier i`.
  Using the current cursor made the test fail for the intended data
  mismatch. The next combined run passed all 120 storage mutations.
* The first index audit missed the observable header change on a
  refused retry. The revised old-id and comparison assertions caught
  both changes on rerun. See mutation-survivors.tsv for the remaining
  equivalent mutations and their preconditions.

* On the first sparse mutation run, sparse_raw produced
  `[LSR0105] type mismatch: expected u64, found u32`. An explicit
  u64 zero caused a valid failing test. The sparse_missing change
  passed 43/43 until the reference included an absent erase while
  a different page was live. All twelve targeted mutations then
  failed a replay. The 46-test run includes scope and route cases.
* The first storage profile hit `AssertionError` on the compact
  Rust control. It called rc_mirror_new and rc_mirror_prepare once
  each. The corrected control calls neither. All twenty profile
  processes returned matching digests within each workload.
* The initial sparse loop produced `storage.function 124 failed
  Lean cutpoint check`. Saving the range limit as a local and
  spelling edit on each loan fixed it. Chaining a tail and a
  prefix left a residual until an explicit length guard was added.
* The loan checker rejected a mutable view in a reassignable local
  with LSR1013 and a second borrow of the parent with LSR1003.
  The final edit uses one let-bound page for both data and count.
  An early tail reproducer returned `index a named slice`. Binding
  the final loan reproduced the proof issue at 3/4. The named
  and guarded version passed 4/4.

* The first manual invocation of the extra renderer cases lacked
  the overlay link flags and failed with `error[E0463]: can't find
  crate for rc_ffi_9023b67e697105bd`. The standalone runner supplies
  the same library search directory as the main integration.
  All six extra tests and both sets of fixture exports passed.

## Spatial integration on 2f0700f0

The five-group root check passed 500 render-core and 236 dependent
tests with 10 ignored. The separate post selection and baked warnings
probe passed. All 21 spatial cases ran, including both bound and all
four transition readbacks on Metal. Lean approved 1455 of 1729 sites
for each target. Two spatial sources remain partial at rung 3. The
observer and backing-store ownership limits are in BLOCKERS.md.

## Assets integration

All 24 asset cases passed via the combined K archive. The root run
also repeated the three modules with visible GPU output. The trace
of unchanged unit, suite and dependent tests identified 133 K
entries. Suppressing each entry independently failed its witness.
The recorded list is a lower bound for subsequent integration runs.
The retained mirrors, upload queue and device objects remain Rust.
The sampler descriptor implementation joins the complete sources.

## Producer differential

The initial sample tag assumption was wrong. The Rust harness
records SampleCount::One as zero. An initial replay build reported
LSR0010 for missing parentheses on bit masks. The first directed
run returned AssertionError on alignment. Separating the width and
height cases fixed that hole. Short destinations exposed a second
gap in the splice tests. All 22 tests and 25 directed faults now
pass their gates. Of 235 generated edits, 230 failed and the five
equivalent edits have individual explanations in mutation-survivors.tsv.

## Records integration

The seven-group run passed 500 render-core and 236 dependent tests
with 10 ignored. All three ignored counted cases also ran separately
including a device check and distinct ordinary and seeded fixture
exports. The 53 records cases include the six records unit tests,
two membership tests and two counted unit tests. All 160 observed
K bypasses caused failures. The original traversal of payload users
and per-scope ownership remain open in BLOCKERS.md.

## Device differential

All 21 tests passed on native and Wasm. The first build reported
invalid assignment target for *= in a one-line loop. An explicit
assignment fixed it. The Rust harness initially named Stages::Both
and rustc reported E0599. The pin calls it VertexFragment. After
adding mixed visibility, empty spans and exact range endpoints, all
243 generated mutations and 29 directed changes failed as required.
The zero-base comparison regressed on both controls.

## Arrival differential

An initial local edit produced SyntaxError in the group source
selector. Correcting its newlines restored the independent build.
All 528 rows pass in eight tests. The 14 directed faults and 75
of 80 generated changes were refused. The five equivalent changes
are documented per site. The optimized Rust batch is faster.

## Producer integration and trace correction

All 500 render-core and 236 dependent cases passed with ten
ignored. There were 182 individual bypass failures. Two routes
require additional evidence. The typed receipt passed without
a trace of rc_receipt_part. The data archive in Cargo's shared
target predates the patch. The seeded model-limit test stopped in
mesh before constructing a renderer. The two rows were returned to zero pending
explicit witnesses in a fresh integration target.

## Synchronization differential

The first replay failed LSR1003 when reading the inline IDs during
an edit. Binding them before the call fixed it. Seven tests replay
608 rows on native and Wasm. All 25 directed edits and 158 of 160
sampled edits were refused. The two equivalent cases are documented.
The standalone packed page comparison regressed against shipping
Rust. See sync/research.md for memory and uncertainty.

## Device accounting and pass differential

The first device root run passed the program tests and failed
readback accounting at the assertion on the GPU count. It matched
19 names across binaries against 13 suite cases. Five belong to
the dependent and one to a unit test. The rerun scopes the list to
the suite and checks exact names before checking pixel output.

The pass differential compares 712 rows across ten tests on
all native arms and Wasm. It rejected 21 directed and 180 of 181
sampled edits. See passes/research.md for the two additional
regression checks, the equivalent survivor and the timing loss.

## Frame differential

Verification initially failed on the modulo index, widened sum
and constructor order in BLOCKERS.md. The first Rust check then
reported E0308, expected &RcStamp, found RcStamp. Passing a borrow
fixed the check. The frame group now passes all 30 tests on all
three arms and Wasm, comparing 2,708 rows, rejecting 25 directed
changes and 127 of 129 sampled changes. Both survivors affect the
unreachable modulo guard. See frame/research.md for paired timings.

## Supplemental trace audit

The seven track_text cases passed. Successful calls showed four
renderer routes and three validator-only routes. The generated key
harness now runs the latter three exact strings against the original
and K assembly and scanner, and all three agree. The five million
generated checks also passed again. The registration test is a
host-only check on Bun source paths. The pipeline-size unit test
checks Rust object layout. Neither supplies an input to the renderer.

## Device and arrival rerun

The device accounting correction passed on the combined arrival
run. All 13 GPU, nine frame-buffer and 25 schedule2 cases were
rerun for device output. The default 500 render-core and 236
exact-game-2d tests passed. The extra six-event arrival law checked
3,266,103 full frame/report pairs, 19,596,618 paired events and
56,458,680 invariants. Sprite and tile arrival checked 28,561
words and 114,244 events. There were 208 failed early returns.
The receipt and model-limit routes still await a clean build.

## Fresh integration target

The combined sync check passed the two default suites, both
shelf laws and 227 separately suppressed K entries. A fresh target
reached rc_receipt_part from the typed receipt case. Both model_limit
cases reached gmsh_limit, the seeded case reaching that entry alone.
The mesh guard was copied unchanged from the provider. The two
coverage rows held back after the earlier trace now have evidence.

## Combined frame performance

The profile, baseline and release-gate experiment passed equal-output
checks. The joined frame regressed by 47.30% against shipping Rust
(95% paired interval +46.51% to +51.60%). Median process peaks were
3,604,480 and 3,506,176 bytes respectively. Moving the constant
release gate to the caller changed time by −2.02% [−6.99%, +1.29%].
Keep the original checked adapter for experiments and keep Rust in
production. The [study](research.md#full-frame-timing-and-gate-experiment)
has the separate optimized Rust control and all repeated sections.

## Model switch negative control

An early return at gmsh_limit made the positive model-limit test
fail. The seeded test still passed, since its outer catch_unwind
accepts any panic. The first attempt at a focused control hit
FileNotFoundError when creating the Rust binding directory. Creating
its parent before preparing the scratch tree fixed that. In a
second build with just the K fault switch removed, the seeded
test failed on its expected catch_unwind assertion and the
positive test passed with device output. See the
[per-command results](oracle/adapter/model-mutation.json).

## Import and source audit

The release build with RUST_TREE set to a nonexistent path passed.
The 98 imported layouts cover 484 fields. All 64 vendored K files
match their providers and the base text table matches snapshot 006.
The independent mutation ledger contains 2,574 edits in 69
executable units. All original fragments still match their sites.
The replay checks rejected 2,479. The other 95 have per-site
equivalence notes. The frozen types and prelude have no executable
mutation sites.

## Pass integration

The pass root check rejected 245 early returns through the unchanged
test programs. The suite included 23 direct pass cases, 15 attachment
cases and eight round3 cases. Both signed-depth unit tests passed.
The two Draw calls first appear in the following frame integration.

## Mesh readback count correction

The first frame run passed the default suites, delivery and shelf
tests, then stopped at the mesh readback name assertion. Cargo matched
both mesh:: and round2_mesh:: for a substring filter. It ran all
eleven successfully while the check expected the first six. The
corrected call uses the exact names from each suite group and
continues to require both the full name list and real device output.

## Diagnostic text and positive tests

After the exact mesh rerun, the binding audit stopped with
`AssertionError: ['rc_layout', 'rc_refusal_name']`. The traces
came only from tests expecting panics. An unexpected early return
could also satisfy those tests. The direct probe now checks the
length and every byte of six layout names and four refusal names
against the Rust rows. Its first run reported `left: 5, right: 67`
because the reader skipped a length word absent from the values
format. Reading the tag first fixed the probe. Every runtime call
referenced in the overlay has a positive test or a direct probe.
The direct set also checks the K constant used to generate SCHEDULE.

The ledger audit before publishing frame evidence stopped at
`assert set(joined['group_checks']) == set(groups) - {'schedule'}`.
That evidence was still for the previous pass integration. The
audit requires one combined run with all groups present.

## Repository check after f871cbfb9

The offline npm run check passed the budgets, 22 regression cases,
issue format and 1,707 references across 271 LLP documents. There
were no errors or unchecked references.

## Update 6 registration and displayed time

Merged the local integration branch at b6a8643bd and checked the
compiler pin 335a4d45. SEAMS.tsv reached the branch in 627dc909d.
It counts 108 dependencies across 43 partial files and 16,078
lines. The initial 24 Registered consumers have 10,196 lines in
common with that inventory. Each weight counts all consumers at the start of the work.

The shared registration API is in fd39b67f1. The sibling builds
passed three tests across the three native arms and Wasm. The
joined library built on both targets with 1,794 of 2,302 sites
approved and 508 residual checks on each. Four displayed-time cases
passed in a focused build. The positive test refused five bypasses
and five substituted answers. In the new sample 93 of 94 faults
failed. Changing the strict zero comparison to include both signs
of zero had the same result through the saturating conversion.

The first Wasm join failed with “Wasm Arena, Pool and Handle values
must stay inside a call”. Keeping the helper internal when flattening
fixed it. The failed Rust adapter drafts, the unsuccessful arena
loan and the widened guards are recorded in research.md and
BLOCKERS.md. The original runner stopped with an unexpected EOF
while looking for a closing quote. The lead edited the bench arm
of the script while Bash was reading it. The twelve group checks
had passed and written joined.json. After comparing the unchanged
tail, the lead resumed at the schedule check with that exact build
and ran the rest including publication. The next runs use isolated
copies so the active driver remains fixed.


The complete time.rs row now covers 53 lines. The shared writer
replaces time::Uniform across five consumers totaling 2,316 lines.
Eleven source rows totaling 2,225 lines are complete. The 42 partial
rows total 16,025 lines. Test credit is unchanged. Each remaining
host dependency is recorded in SEAMS.tsv, NEEDS.md and BLOCKERS.md.
The 241 group differentials, including schedule, exercised
14,082 recorded input rows and refused 471 directed faults. The
header counts and direct calls are in evidence.json. The device epoch run below refreshed both supplemental checks.
The ordinary frame regression was 59.54% with a 95% interval of
21.09% to 192.07%. The timed frame comparison is unresolved.
See research.md for costs, samples and memory.

### Producer subscriptions

Producer has 7,260 waiting lines at the baseline. K replaces both
stored hooks and the deadline Vec. The adopted Deadline seam
touches 1,947 lines and Pending touches 2,311, with overlap. No
further file completes because the implementations of until and
sync still accept arbitrary producer state. The original deadline
test rejected four additional wrong results. See the grouped API
in LEAD-NOTES.md and the paired dispatch data in research.md.

### Store and payloads

The Store boundary covers 7,051 waiting lines, with Payloads
covering 2,410 overlapping lines. K owns the payload lease,
generation checks, lowest free slot and prefix trimming. Typed user
maps, scope loans and observer callbacks still prevent completion.
Three wrong lease answers caused the original payload test to
reject a stale id or report generation exhaustion. This join was
built on 335a4d45. The installation changed during the later
schedule checks. The final combined run repeats those checks
under one pin.

### Renderer slot lookup

The Slot boundary covers 6,892 waiting lines. The adopted
producer_of index touches 1,974 overlapping lines in four original
consumers. K now stores the dense cursor, external-arrival flag and
ordered look routes. Returning a missing producer for a registered
look prevented the original test producer from syncing. Each slot
still holds external producers, Store users and device resources.
The audit that started on 335a4d45 finished using the archived
compiler for its schedule and adapter work.

### Device epoch

The Gpu boundary covers 6,288 lines in the starting inventory.
K now owns the current and high-water generation, handle cursor
reset and format admission. A wrong answer refused the legal
transition from generation 2 to 3 in the original pipeline test.
Rust still owns the device resources, maps and typed command stream.
The first attempt stopped when the compiler changed during storage
checks. The complete rerun used 3214567e, including the added
cross-file array test. The 64 provider files match the merged tree
at e8e8008207 byte for byte.

The next dependency is game/core Owner, with 6,010 lines across
13 files. Writer needs a retained typed command stream. Seat needs
a simulation loan and restoration on callback unwind. The
[remaining owners](BLOCKERS.md#remaining-owners-after-the-shared-changes)
and the per-file coverage notes identify what each row still needs.

### Repeated checks after each shared change

The first four joins used 335a4d45. The device epoch join used
3214567e. The default runs each passed 500
render-core and 236 2D cases plus the separate post case. Each run
also included all eight ignored render-core cases. The supplemental
2D checks are counted separately. No GPU readback in the combined
checks was skipped. Counts for successful test witnesses and direct
binding probes may overlap. Each row reports both targets. The
shared tests are in addition to the per-group differential runs.
The cumulative source mutation ledger retains prior samples for
unchanged units.

| Change | Functions | Lean sites | Residual | Sibling tests | Bypasses in original tests | Direct probes | Replacements | Mutations rejected / tried |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Registered and Uniform | 351 | 1,794 / 2,302 | 508 | 3 | 267 | 11 | 5 | 2,534 / 2,628 |
| Producer subscriptions | 359 | 1,813 / 2,307 | 494 | 5 | 272 | 14 | 9 | 2,574 / 2,668 |
| Store and payloads | 361 | 1,814 / 2,309 | 495 | 7 | 276 | 14 | 12 | 2,603 / 2,698 |
| Slot lookup | 363 | 1,825 / 2,330 | 505 | 8 | 280 | 19 | 13 | 2,641 / 2,738 |
| Device epoch | 366 | 1,826 / 2,330 | 504 | 11 | 283 | 19 | 14 | 2,662 / 2,760 |

## Group contract checks

At 03cc742837 the provider published canonical instance keys. The
[contract suite](shared/contracts/results.json) passed four cases
on each native arm and Wasm. All 119 sampled edits were refused
after adding an expired-key check. The writer and seat publications
cover 5,580 and 5,427 overlapping baseline lines. The common Owner
stays open pending entity and live pool support. This handoff leaves
the integrated coverage totals unchanged.

The next eight published interfaces cover pipeline declarations,
registrars, indexed geometry and its identity, post and layer hooks,
frame plans and checked batches. Their weights overlap. The contract
suite now passes nine cases per target and rejects 239 sampled edits.
The frozen schema has a single import path under shared/contracts.
The handoff table in LEAD-NOTES.md identifies the remaining host
work for every open group.

Five more shared contracts cover multisample rows (2,870 waiting
lines), array declarations (2,831), depth attachments and record
loans (2,718 each), and pixel hooks (2,715). Each weight counts
all consumers at the original inventory. The standalone suite passed
14 tests on three native builds and Wasm, rejecting 359 sampled
edits in total. This publication advances no integrated file status.

## Zero-base resource experiment

The combined run exercised all eleven zero-base entries and moved
the 141-line file to complete. The group passed
26 device tests per target and rejected 38 directed faults. The
unchanged default suites passed 736 cases. The supplemental GPU
comparison matched six packets totaling 64,236 bytes. The model
mutation also failed in the expected case. Keep Rust for the
[measured regression](research.md#zero-base-instance-fallback-on-3214567e).

The first recorder invocation stopped at a missing rc_case_zero_trace.
After adding the consumer, a mixed shift and comparison returned LSR0010.
Explicit grouping fixed it. The first independent sample refused 36
of 40 faults. Tests for the last aligned page and for excess padding
caught all 40 on repeat. The first stock benchmark stopped with
`the view has no camera`. Both arms now supply the same camera.

## Instance and row handoffs

The shared slot, range, look, record and cursor contracts independently
rejected 80 sampled edits. The first slot test failed with LSR0109
because the range constructor fields were out of declaration order.
The first row Wasm probe returned `no replay exports` because it lacked
the runner's test_rc_ prefix. The corrected entry points passed on all
four arms. No consumer earned source credit from publication alone.

## External contracts

All ten original upstream requests now have frozen providers. The
[provider run](shared/providers.json) passed 32 tests per arm.
The first GPU harness returned LSR0202 for unused command imports.
The provider's own driver generates wrappers for all commands. Its
consumer passed unchanged. The separate snapshot has no effect on
integrated coverage until those loans cross each consumer boundary.

## Batch emitter experiment

The pinned emitter supplied 256 additional command traces. The device
group passed 31 tests per target and rejected 49 directed faults.
The first test command passed an unsupported `--lean` to `laser test`.
Verification and builds now take that option separately. The first
sample caught 39 of 40 changes. A checked invalid-mask sentinel and
a direct test of it raised that to 40 of 40. A focused run of the
unmodified zero-base test rejected each of three substituted batch,
cursor and draw decisions. The combined check exercised all ten emitter
entries and moved the 215-line file to complete. Each of 21 wrong
answers failed in the expected original test.

## View-buffer and sample-cache experiments

The revised archive passed the combined suite. Its contract check
and audit replace the earlier emitter comparison. The two 3D
lighting tests passed. Substituting a wrong pose cache result in
`clusters::lights_admit_only_a_changed_endpoint` failed with
`right: [[0, 1], [0, 1]]`. The original tests did not witness
`rc_view_forget` on the no-writer path. The direct probe checked
that invalidation separately and rejected its bypass. All 28
wrong-answer substitutions failed in the expected tests.

The expanded device oracle includes 40
pose reader and 128 retirement traces. The [section and frame
experiments](research.md#view-buffers-and-multisampling-on-3214567e)
used the same joined source and archive as the new run.

The first isolated suite invocation passed 414 of 415. Its registration
test could not see the sibling binaries. A direct probe with incomplete
traces also missed emitter calls. Building all test targets and running
the render, 2D and 3D traces gave 415 suite successes, six screen
cases and the retained-pose lighting test. The direct probe then
rejected 25 bypasses. The combined check includes the sibling builds.

The first multisampling run crashed in the tracing harness with
SIGSEGV on the clear-only retirement case. Its local mode shadowed
the mutable parameter. After reserving the tracing names, nine of
33 cases failed. The device reported `ungranted SampleCountTwo`.
Passing the Four enum discriminant had requested two samples.
Explicit physical counts fixed all 33 cases. Three incorrect answers
independently failed the visit and final retirement tests.

The first resource index sweep rejected 28 of 40 changes. Removing
redundant guards and checking malformed input raised that to 38.
An exhausted backing loan still concealed the free-slot guard.
Exercising a detached slot with room available caught the final two.
The 32 sample-mode results needed a header before aggregation. The
ledger now includes the first mutation and matches the raw run.
The replay initially returned LSR0010 twice on mixed bitwise and
comparison operators. Explicit grouping fixed it.

The repository gate reported `Gate exceeded its 60-second budget`
after the budgets passed. The cap tests timed out and the remaining
checks inherited the expired timer. No timeout was changed.

The four constituent checks passed individually. All seven budgets
and 22 cap tests passed, as did issue formatting. The reference
checker verified 2,372 references in 337 LLP documents across
66,498 files with zero errors and zero unchecked references.

The expanded device group passed 42 tests per arm and rejected all
80 directed faults. The archived benchmark, profile and combined
run share source 10244761ed66 and archive 009086f96723.

The first strict baked-shader run for the buffer changes failed
with `error: unused import: crate::rc_native as k` at buffers.rs
line 7. The adapter generator had already qualified each function.
The buffer bridge now uses fully qualified calls throughout.
Two attempts to reuse the scratch directory stopped at
`FileExistsError` for overlay and baked-deps. I moved those prior
build products aside and restarted the schedule and integration checks.

The first blended revision test rejected a misindented block. The
spatial observer replay hit LSR0107 on a record prefix and LSR0102
on a zero-length array. Passing the used count explicitly fixed the
empty-prefix test. All seven additional callback and order tests
passed on four configurations and refused all 80 sampled changes.
The seven interfaces are published for adoption.

The mid-run audit stopped at `buffers.rs, device/view_buffers.lsrk`.
The emitter archive predates this new source. Auditing the same
published contracts on their recorded 2ecfcde0ae production baseline
passed with 43 published, seven adopted and 58 open interfaces.
The newer device code needs its own completed run before promotion.

Seven more interfaces cover target loans, multisampling callbacks,
payload identity, selection order and the two pose banks. The
generation-one reallocation case caught the sole initial survivor.
The final three samples rejected 120 of 120 changes.

## Named target tests

The first adapter compile reported a missing borrow on a pipeline
index. Correcting it allowed the 49 focused tests to pass. The
original retirement call had moved behind another K export. To keep
its direct runtime check, the new scan reports which view matched
and rc_named_retire consumes that result. The two trials approved
1,919 of 2,505 sites and 1,918 of 2,504 respectively, each with
586 residuals. Removing the unused OrderedMap import also keeps
the strict shader build clean.

All 47 device tests passed per arm, including 128 original ordered
map traces. All 92 directed faults failed. Of 80 new sampled
mutations 78 failed. Two changes to the prefix length comparison
are equivalent after the preceding equality checks. Both are
listed in the survivor ledger.

## Frame queues and waits

The first layer sample rejected 39 changes. Changing the strict
row limit to an inclusive one made no difference because the
next check rejected every positive advance at the boundary.
The revised check uses one widened end position. The first
callback test failed with `invalid assignment target` on a
field inside a mutable slice. Clearing the callback in a local
row and storing it back passed the native tests.
Both revised modules passed on all four configurations and
rejected all 80 sampled edits.

The combined named-target run rejected all ten new bypasses
and all three new wrong answers. The joined archive ba0acf462306
matched the profile and paired runs. All six GPU packets matched.
Removing the seeded model-limit branch still failed the negative
case while the positive case passed.

The change reader first failed with LSR0002 on the reserved
name `out`. Calling the returned row `selected` fixed it.
The first sample caught 34 of 35 edits. Rejecting a start at the
end of the slice was redundant because no element is addressable
there. The helper now checks the entire loan with a widened sum.
The pipeline table sample caught 31 of 38 changes. Six edits
altered preconditions that callers satisfied in the tests. One
missed the first contiguous insertion. Explicit guards now validate
the full range before reading or writing. The new test inserts
at the current count and rejects an oversized table with a
valid first element.

The revised producer, pipeline table, spatial and GPU resource
handoffs passed nine tests on all four configurations. The final
samples rejected all 153 changes. The combined audit passed.

The first report loan test failed with LSR0203 for RcPosed
and RcPlaced. Importing both return types directly from the
frozen schema resolved the layout check.
The first registration sample caught 38 of 40 mutations. The
test only registered a lit post producer with arrival support.
An unlit post producer without that support exercises both
negative options on successful insertion.
The shelf sample caught 39 of 40 changes. A zero-id check
mutated to reject one. The new test accepts a live id of one
and independently rejects the zero id with a nonempty count.

The first selection sample caught 39 of 40 changes. The lower
word in the test was on the shorter side, so the length fallback
masked a missing comparison. The new test puts the smaller word
on the longer side.

The three batches of shared interfaces added 17 tests per
configuration. The revised samples rejected all 229 changes,
including the earlier missed flag and ordering changes.

The run-hook constructor hit LSR0013 on the reserved field
`give`. Its release entry is now called `release_id`.
An edit slice of chunk records returned LSR1003 for a boolean
field. The two stored flags now use numeric words.
The first order-cache sample rejected 39 changes. The tests
searched a partly used vector. The revised test also searches
through the final cell when the vector is completely full.

The final eleven interfaces added 11 tests per target and
199 rejected mutations. All 108 shared interfaces now have
published definitions. Adoption is tracked separately.

The repository check passed its budget scan but exceeded the
60-second limit. The last lines reported

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.08s.
```

The four checks passed independently. The budget scan passed,
all 22 cap tests passed and issue format passed. The reference
checker verified 2,372 references across 66,618 files and 337
LLP documents with zero errors and zero unchecked references.

## Pipeline and allocation tests

The lazy pipeline replay first stopped at LSR0002 for a reserved
identifier and LSR0107 on a mutable subrange of record rows. The first
allocation reference failed with Rust E0433 for the producer module.
Re-exporting the extracted original module fixed it. The first cursor
test returned LSR0109 on pitch, offset and length. The replay now
uses declaration order.

A deliberately wrong pipeline selection passed the visit counter
test. A colour-only multisampled pass caught the depth mismatch.
The first mip and retirement substitutions passed their selected
tests too. The recorded-frame replay caught the wrong texture byte
layout. The shared-depth test caught the missing destruction.

The first isolated samples caught 33 of 40 presentation mutations
and 32 of 40 preparation mutations. One presentation comparison
at equality was redundant. The revised sum checks wrap and then
the table limit. A 3 by 5 image test checks both sides down to 1
and the arena cursor. The capacity tests exercise exact fits,
replacement of only one range and the largest representable product.
All 80 sampled changes failed on the revised files.

The full group run passed 64 tests in each configuration and
rejected all 142 directed edits. The expanded sample caught 199
of 200 mutations. Changing the extent comparison from strict to
inclusive returned the same high water mark at equality. The
survivor ledger retains it. The focused Rust suite passed 107
cases and caught all nine final wrong answers.

The host paused the starts of new executables between approximately
20:09 and 20:17 Pacific during the device, buffer and named-target
checks. The same jobs resumed. No missing evidence was inferred
from the interruption.

Before the merge the wider pipeline and allocation run passed
284 differential tests with 14,902 rows. It rejected 584 directed
edits, 359 skipped calls and 40 successful but incorrect answers.
The next run was interrupted in storage. It supplies no evidence.

The adapter now asks K to select the producer and order of hint
passes, restore device policy and test the debug fault mask. A probe
that reversed all hints also enabled an unrelated producer. It
failed first at lazy_pipelines.rs line 78. The revised probe only
reverses a nonempty request. The combined run rejected both the wrong reset policy and the
reversed order. All 66 device tests passed and the group rejected
147 directed faults. The new lifecycle sweep refused all 31
changes. The repeated lazy sweep refused all 40.

## Combined handoff checks

The first combined attempt passed 26 values tests and 25 keys
tests on each target. The keys audit then reported

```
AssertionError: review mutation receipts for ../oracle/join.py
```

I stopped that failed attempt during the storage replay. A diff
against the pinned join showed two changes, one to accept both
line conventions and one to collect the nested evidence path.
Both now live in oracle/aggregate.py. The pinned group and join
drivers match their original hashes. A new run started from the
merged sources in a fresh build directory.

The isolated keys rerun passed all 25 tests per target, two
additional boundary tests per target and the sibling import check.
All 41 directed faults were caught. The 40 pinned inputs match,
including both shared drivers. The fresh receipt records 453 refused
mutations in 460 and the ten files total 2,403 physical lines.
The combined source, native archive and Wasm binary are byte-for-byte
identical to those used in the paired measurements.

After the repair the repository check passed the budget, 22 cap tests
and issue format before timing out.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

The same four commands passed individually. The reference check
read 337 LLP documents and 2,476 references in 74,736 files, with
zero errors and zero unchecked references.

The upstream provider recheck at 31a620780c passed 35 tests on
each target. Six files changed relative to the prior provider
snapshot. These cover field offsets, sort failures, handle
transitions and shader key tests. The 101 production units and
the generated adapter inputs are unchanged. The published provider
tests are separate from the combined counts.

The full branch diff check found two trailing blank lines in the
unchanged provider copies. Both match the upstream Git blobs.
The command `git diff --check origin/port/exact3..HEAD -- .` returned
the following output.

```
examples/exact3/game/render-core/shared/vendor/game/data/shared/fields.lsrk:170: new blank line at EOF.
examples/exact3/game/render-core/shared/vendor/game/data/shared/shapes.lsrk:1578: new blank line at EOF.
```

The same check excluding shared/vendor passes. Removing either
blank line would break the provider identity check.

# Contract types integration

**The driver is the remaining partial file.** All 67 rows have
rung 3 results for the behavior claimed. Of those, 61 are complete,
five are replayed tests and one is partial. The joined application
passed the type, analyzer and lower suites. All twelve independent
groups passed on compiler 3214567e. The lead and groups together
matched 52,285 comparison vectors and passed 8,814 tests, with
1,444 directed mutations rejected. The driver needs general
syntax expansion and hygiene. Keep shipping Rust pending the
driver, ownership checks and performance parity.

| Highest tested rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 67 | 26,723 |
| 4 | 0 | 0 |
| Total | 67 | 26,723 |

## Scope and coordination

Paths are relative to examples/exact3/contract/types. The initial
interface and ownership plan landed in dbd669ef before K bodies.
Commit 5f3292e7 published GROUPS.tsv at 00:57:42 Pacific, within the
first minute of the new assignment. It combined the initial 397 lines
with records (1,238 lines), the open group with the most direct consumers.
All groups can start with the frozen schema. Commit b60484f5f marked
the lead done. See PLAN.md for assembly and LEAD-NOTES.md for merge
decisions. Under WORKAROUNDS R6 each file has one coverage writer.
Root coverage.csv holds the ten lead rows. inventory.tsv retains all
67 paths, kinds and line counts, including all paths outside the first group.
Each group runs its own check.sh before it is marked done.
The root gate runs the joined and lead checks first, then reruns
each group in dependency order in a clean copy. Only the full set
can publish root evidence.

The ten replacements are url, frame, frames, sink, surface_arguments,
literals, shadows, strings, placeholder and records under src/. K owns
the decisions, ordering, storage layouts, index and refusal behavior.
The Rust adapter lends storage, holds typed objects, calls external
inference and materializes results. The unported driver retains the
shape and scope stores. See README.md for the exact boundary. The
scratch driver selects the empty surface loan at the existing capture
site. All tests and the reference checkout remain unchanged.

## Original lead verification on the earlier pins

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser
  2f0700f0c59dbe568fb89bcc0548a577065dcede, rustc 1.100.1 on
  macOS arm64. evidence.json records observed versions, source
  hashes, commands, arm names and counts.
* An earlier `./check.sh build` from outside the checkout without RUST_TREE,
  EXACT3_BASE, KPORT, LANE_ROOT or pre-existing caches produced native
  archives and ABI bindings plus joined native and Wasm builds.
  That lead-only build approved 1,161 sites with 1,020 residual.
  The update 3 run below adds algebra and uses the new compiler.
* Two native consumers imported all 40 unchanged records and read
  153 fields. The 40 schema tests passed on optimized native,
  ASan/UBSan, Pilot and Node Wasm. The schema SHA-256 is
  8e94807c58c8192811cf95c046b166eae329db2149f2319bad72dc5d7ff6051a.
  A scratch-only group exercised group check isolation, source
  ordering and rejection of duplicate definitions and missing calls.
  It also rejected a duplicate claim, a wrong writer and a wrong
  line count. The events additions also use the unchanged Plan
  semantics source for account fields.
* The native base 005 whitespace predicate agrees with pinned Rust
  on all 1,112,064 Unicode scalar values. Both classified 25 as whitespace.
* `./check.sh` reran the lead and algebra checks from a clean archive
  of 37b27dca3 at 04:18 Pacific. The earlier lead-only check also ran
  with a fresh target and cache outside the lane environment. Cargo
  supplied the reference artifact paths through its JSON messages.
  The suite replayed 1,715 Rust vectors in 232 tests per arm on
  optimized native, ASan/UBSan, Pilot and Node Wasm. All 137 directed
  changes failed tests. The record cases include first-match queries,
  compiler records, positional copies, write keys, update conflicts
  and nominal hints.
* The original suites through the K adapter passed 78 contract-types,
  two contract-analyze and 205 contract-lower tests. The three ignored
  lower tests match the pinned baseline. This provides evidence for
  the ten replaced files. All five standalone Rust test files still needed other groups
  at that point. All five have since been replayed at rung 3.
* The separate kmutate audit seeded 400 changes across all ten files.
  Builds or replays refused 391. Two exceeded the Wasm time budget
  and seven had per-change equivalence arguments. See the
  current mutation ledger below for the subsequent runs.
* The clean build ran on macOS arm64. This lane has no independent
  Linux replay. The offline repository check covers file budgets,
  their regression suite, issue formatting and LLP references.

### Seven-file algebra group

[Group evidence](algebra/evidence.json) covers 1,609 vectors in 282
tests per arm and on Node Wasm, 68 rejected directed mutations, 897
approved and 648 residual sites in the native provider. Wasm with
tests approved 2,925 and retained 764. Each of 26 suppressed exports
changed at least one of 1,616 observations or stopped execution.
All 78 type and two analyzer tests passed with only algebra installed.

### Eleven-file events group

The command trial passed 693 observations in 117 tests per arm,
including Wasm, and rejected 27 directed mutations. The full
[events run](events/evidence.json) in the clean root replay matched
2,782 vectors in 470 tests per arm including Wasm. It rejected all
57 directed changes and ten skipped exports. One million selector
calls matched Rust. Native verification approved 943 sites with 444
residual. Wasm with tests had 3,878 approved and 456 residual.
All 78 type tests and both analyzer tests passed.

Independent event checks refused 398 of 400 changes. Two redundant
conditions have equivalence arguments in events/mutation-survivors.tsv.
The last four per-file reruns refused all 160 changes.

The clean root run on f4ae1f56a repeated the algebra and events
suites, then linked all three groups in one library. Native and Wasm
each approved 2,534 sites and retained 1,675. All 41 lead binding
suppressions changed the replay. The joined library passed 78 type,
two analyzer and 205 lower tests with the same three ignored cases
as shipping Rust. See [root evidence](evidence.json).

### Three-file routes group

The route pages module passed 230 Rust comparisons, 39 tests per
arm including Wasm, six directed faults, two binding suppressions,
a million generated cases and all 80 type and analyzer tests.
With the table and guards, the next run matched 1,151 observations
and 195 tests per arm including Wasm. It rejected 22 directed changes
and six skipped exports. All 80 integration tests passed again.
The next replay passed 1,715 observations and 291 tests per arm.
The [complete replacement](routes/evidence.json) matches 2,540
Rust observations, 436 tests per arm including Wasm, and rejects
all 72 directed changes and 14 suppressed exports. The generator
matched a million cases per operation. All 78 type and both analyzer
tests passed. Native verification approved 1,747 sites and retained
1,225. Wasm with tests approved 4,526 and retained 1,246.

Two additional private checks for the detent site and exact output
capacity brought the total to 438 per arm. The additional standalone
run matched all 2,540 vectors and 438 tests including Wasm. Across
the eleven files 437 of 440 independent faults failed and three were
equivalent. See routes/research.md. In an archive with no Rust tree
configured, the joined four-group native and Wasm builds succeeded
with clean caches. The direct Wasm replay matched 1,609 algebra,
2,782 events and 2,540 route observations.

### Follow-up at compiler update 3

* On compiler 2f0700f0, both the native and Wasm combined archives
  passed verification with 1,814 approved and 1,456 residual checks.
  Each of 40 records crossed a sibling module boundary and returned
  with all fields intact on the three native arms and Wasm.
* The combined adapter run passed all 285 active type, analyzer and
  lower tests on the host. Three lower tests were ignored in both runs.
  Skipping any one of 41 runtime lead bindings failed comparison.
* The new seeded generators compared one million cases per URL, literal,
  roster and type display operation. Another million invalid byte inputs
  per URL and literal operation exercised the private transport boundary.
  These are separate from the three-arm vector replay.

## Timings and memory

The update 3 rerun measured 21 rotating triples per workload.
All ten lead workloads regressed against optimized shipping Rust.
The 32-slot, 16-action checker took 43.37% longer for lead alone and
54.33% longer with algebra installed (paired 95% interval +52.59%
to +56.40% for the latter). Requested bytes rose from 166,300 in 1,732
allocations to 241,736 in 2,776. The trace excludes stack and peak
memory. The unported passes still run in Rust. See oracle/bench-update3.txt,
oracle/bench-joined.txt, algebra/oracle/bench-final.txt and the two
research files for controls, raw samples and intervals. Keep Rust.

The [three-group checker](oracle/bench-joined-events.txt) regressed
68.79% (+66.08% to +86.55%) and requested 262,509 bytes in 2,836
allocations. The events-only checker regressed 12.13%. Handler
time increased 461.90%. See events/research.md for the paired
samples and limits. Both joined targets approved 2,534 sites and
retained 1,675 in this build.

The [four-group checker](oracle/bench-joined-routes.txt) regressed
73.68% (+56.23% to +79.36%), with 263,561 bytes in 2,842 requests.
The route-only checker with 16 declarations took 267.69% longer.
Path expansion took 203 times as long as Rust and requested 287,421
bytes per four calls against 1,006. See routes/research.md.

## Blockers

* The latest lane instructions assign unstaffed groups to this lead.
  BLOCKERS.md lists pending work separately from compiler limits.
* Full assembly still needs syntax expansion, hygiene and Plan value
  operations. The lead uses the upstream argument renderer and spelling
  comparisons directly on borrowed inputs. Plan performs shadow-name
  lookup over a K roster checked against every Stdlib::ALL entry.
* Record parameters and returns now work on native and Wasm when both
  modules import the declaration. Keep sums, handles and arenas within
  a single unit. See BLOCKERS.md for the reductions.
* The lane brief excludes reviewers and remote commands. The Astra
  6.3, Fable and Neon seats remain open. Only the coordinator can
  grant rung 4. No adoption or production changes.

## Failures and exceptions

The following earlier failures and the network exception are retained
for the coordinator. Small compiler reproductions are in BLOCKERS.md.

* `12/24 passed` on a URL replay exposed literal escape bytes in two
  diagnostics. Corrected the K literals and retained the Rust answers.
* `[LSR0203] ... argument 1 is neither a scalar nor a slice` led to
  scalar and slice calls with local record projections.
* `Lean cutpoint check failed. Function not proved.` on a field bound
  passed with a named local. `K_ALLOC_IMPORT` reported `the imported
  interface lacks a checked no_alloc bound`. There is no transitive
  allocation certificate for the imported text provider.
* `0/1 passed` and `binary operand type mismatch` on an unresolved
  sibling call required explicit named imports. `invalid assignment
  target` on multiplication assignment required ordinary assignment.
* `ar rcsD failed (exit status: 1)` required LLVM ar. Rust setup
  diagnostics included `E0514` and `Not an int attribute`. Compiling
  from the pinned Rust tree and using the release profile with thin
  LTO resolved the toolchain mismatch.
* ``error[E0446]: crate-private type `pinned::Frame` in public interface``
  required matching the observer's visibility to Frame.
  ``error[E0463]: can't find crate for `contract_types` `` required the
  binding library directory on the transitive dependency path.
* `AssertionError: if need>as_u64(dst.len): return ct_url_result(tag: 7, n: 0)`
  caught an ambiguous mutation anchor. Split it into independent
  roster and diagnostic size mutations.
* The first repository check triggered npm's automatic update notifier.
  Its log shows `http fetch GET 200 https://registry.npmjs.org/npm`.
  This was outside the brief's network restriction. No install ran.
  Subsequent repository checks force offline mode and disable the notifier.
* `LSR0108` required named arguments to base_compare. `LSR0202`
  caught a mutation that removed the only use of base_whitespace.
  Preserving the call and excluding U+205F kept the change semantic.
  A surviving equality change prompted a reverse empty-map case.
* Literal replay gave `32/34` on the wrong currency message and the
  benchmark gave `assertion left == right failed` on an empty surface
  Debug view. Corrected the message and representation. `LSR1013`
  on rebinding a diagnostic slice led to per-branch writers.
* Strings metadata lacked public documentation and the first
  harvester failed `E0451` on private fields. Field initialization
  and public docs were corrected. Explicit local counts resolved Lean
  cutpoints on the string loops. Placeholder code first reported
  `use an explicit return, binding or assignment`. Consuming the
  result and splitting the Wasm test loop resolved both checks.
* `error[E0432]` on the import of `super::RECORD_FIELD_WORK` in
  url.rs exposed reuse of the variable holding the two test blocks.
  The overlay now asserts the original bytes for both. `error[E0433]:
  cannot find ct_ty in the crate root` and `missing documentation for
  a module` were resolved with the correct path and module docs.
  `could not parse bitcode object file` was resolved by Thin LTO.
  The first records Wasm test and unchanged audit copy failed the
  Lean cutpoint check at ct_rc_ctor. Extracting ct_rc_offset fixed it.
* Two early native audit mutations stalled. I stopped the affected
  attempts by PID. The remaining six modules use a bounded Wasm
  audit. The first shadow audit after the Plan change accepted
  malformed component and declaration-kind ranges. Both changes
  now fail the transport tests. See research.md for the separate
  timeout counts and the comparison limits.
* The first syntax join reported `mixed indentation`. The staged
  copy now normalizes leading spaces to tabs. Original syntax files
  are unchanged. The first literal audit after this change accepted
  six faults. The first repair still let `exponent<1023` become
  `false`. Adding 0.5 to the private classifier test closed that gap.
  The latest literal and URL audit samples each refused all 40.
* The six-module algebra check stopped at `AssertionError` on its final
  compiler hash comparison. The pin changed during that run. The next
  full run stopped at `AssertionError: ('finite_member', 'if p[0]==2:
  return 0x200000000')` because the anchor matched a list case too.
  The new selector includes the line ending.
* The partial independent mutation scans reported extra survivors in
  tagged_enums at 120, enums at 47, 56, 68 and 81 and lists at 128.
  Added cursor, type, invalid-loan and maximum-tracking probes. The
  limited scans also reported absent survivors from omitted modules.
* The first joined fault run gave `AssertionError` for ct_frame_prepare,
  ct_placeholder_zero, ct_shadows_declare, ct_shadows_note and
  ct_shapes_record_update_shape. Index publication, string zero, a
  shadowing action and a missing site now distinguish those shortcuts.
* The text generator hit `E0508` moving an expression from an array.
  Clone the sample. Both generators hit `Not an int attribute` linking
  Rust bitcode with the system linker. Enabled thin LTO for each and
  stopped the in-flight group check with the old linker invocation.
  The two standalone generator reruns passed.
* The repository gate found “harvest.rs is 1551 lines, over the cap of
  1500.” Split the list cases into an included Rust file. The replay
  still checks all vectors. All six former mutation survivors named
  above failed on a targeted rerun with the strengthened tests.

* The first events harness reported `FileNotFoundError` for
  events/support.lsrk. Point it at the shared algebra byte writers.
  The first selector mutation unexpectedly passed 32 of 32 tests.
  A longer name isolates the empty value from the minimum input size.
  `AssertionError: ('letter', 'x>=97 and x<=122')` matched both vendor
  and group sources. A longer selector fixes the ambiguity.
* The independent event mutation scans reported surviving changes at
  geometry lines 7 and 28 and commands lines 12, 14, 32 and 155.
  Isolated loan and request tests now reject four. The two remaining
  equivalent changes are in events/mutation-survivors.tsv.
* Formatting ev.rs directly reported `couldn't find file
  oracle/adapter/command_input.rs`. The shared projection is beside
  the adapter in scratch. Format the checked-in modules individually.

* The independent message scan reported changes to floating-point
  formatting and the position of the first period. The next directed
  mutation passed 465 tests unexpectedly when the final argument name
  included a period. Added leading periods, dotted identifiers, one
  double just above one and values outside the single-precision range.

* The first resource audits reported three changes at pages lines
  23, 45 and 50, six at failure lines 16, 27, 31, 32 and 34,
  four at account lines 16, 18 and 26 and nine at mutations lines
  5, 9 and 17. Added tests for unsupported requests, short and odd
  argument lists, empty sets, exact field ends, out-of-range spans,
  collection status and write messages. The Rust cases now include
  record, ID and unit cursors and an unpartitioned collection.

* The initial routes adapter formatting reported “unexpected > after
  inclusive range”. A space separates the range from the match arrow.
  The first independent routes scan accepted seven changes at pages
  lines 26, 34, 42 and 59. Added masking and parent range probes.
  The first check_table vector build reported E0308 at table_cases.rs
  line 37. The span constructor takes a u32 line number.

* Independent route-table mutations survived at lines 4, 11, 43,
  63, 74 and 94. Nine failed on rerun after new width and length
  probes. Only the four-byte equivalent remained. The guard scan
  found five changes to argument and pool length checks at lines
  5, 14, 37 and 55. Added short-loan probes.
* The first query harness reported E0308 on two-element option
  patterns and E0599 on members.push. These options carry a span.
  The members field is an optional single component.
* The first path build reported `routes.function 186 failed Lean
  cutpoint check` for ct_routes_expand_path. The ordinary check
  succeeded with zero diagnostics. Split output from admission.
* The fourth route replay passed
  1,715 observations, 291 tests per arm including Wasm, 32 directed
  mutations and all 80 integration tests.
* Two subsequent path builds still reported `ct_routes_expand_path`
  cutpoint failures. Separating the declaration and route library
  loops resolved them. The first template build reported LSR0002,
  expected parameter name, found `out`. Renamed that parameter.
* The declaration proof returned LEAN_CUTPOINT_FAIL on
  ct_routes_redirect, ct_routes_declarations and ct_routes_declare.
  Splitting out overlap and publication succeeded. The first overlay
  then reported `error: missing documentation for a module` at
  lib.rs:62. Added the routes module comment and both suites passed.
  The combined graph reported `cyclic module dependency at
  routes/graph.lsrk`. Moving enum validation to graph.lsrk fixed it.
* The path benchmark initially stopped on `left: 4, right: 2`.
  The Rust path contains two separate slash pieces, a literal and
  a segment. The corrected benchmark checks four in both arms.
* Subsequent mutation scans found three surviving query changes
  at lines 19 and 25, five call changes at lines 5, 8, 18 and 32,
  eight path changes at lines 26, 55, 86, 90, 94, 154 and 163,
  one template change at line 112 and six table changes at lines
  63, 75, 80 and 100. Added cases for sorted names, path and query
  collisions, mismatched literals, invalid domain lengths, malformed
  UTF-8 and small input and output buffers. Policy changes at 37,
  65, 83 and 101 prompted escape boundary tests. The first test
  build reported LSR0010 on `result>>32!=15`. Parenthesizing the
  shift fixed it. All new private tests passed on Node Wasm.
* A new direct Wasm replay initially reported “measure vector 218”.
  The algebra measurement returns a scalar and writes words rather
  than returning a packed byte count. Added operation-specific calls
  for the scalar, stack and word outputs. All 6,931 comparisons in
  the joined library passed, and changing the expected code in one
  scratch row per group failed each replay.
* The policy and split audit found four changes each. Added parent
  pane and non-split ancestor cases, escaped 9 and malformed escape
  probes, and every short buffer for that suggestion. Six changes
  now fail and two are equivalent. Stopped the obsolete copy of
  the graph audit after the enum helper moved. Its interrupted
  driver reported AssertionError at audit.py:21. The replacement
  graph run accepted five changes at lines 59, 95, 117 and 145.
  Typed redirects and guard inheritance rejected four on rerun.
  The fifth changes the unreachable return following a bounded scan.
* After relocation of the enum helper, the graph and declaration
  scan found one more change at declaration line 19. Flipping the
  disjunction in the detent rule passed. A private check now isolates
  its refusal site from earlier admission. Changing any of the three
  disjunctions on the line failed the rerun.
* The new table sample had three survivors, at lines 13, 99 and 113.
  Added an exact-width row, an empty name and the complete diagnostic
  length alongside the short output tests. Replaying all three faults
  through the K tests failed, including both greater-than comparisons
  on line 99. See routes/oracle/mutation-audit.tsv for final counts.
* A parallel audit on the earlier probe set finished later. It
  reported nine table survivors at lines 13, 63, 75, 80, 99 and 113.
  The strengthened ABI rerun used the identical 40 faults, including
  both width checks and the disjunction at line 99. Six of the nine
  failed there and the remaining three failed with the exact-size
  probes above. Neither run had a timeout.

## Collections in progress

The count and window slice initially stopped with
`[LSR0102] unknown K function base_digits`. Including the base
fields and number modules repaired the build. The 424 observations
passed 72 tests per arm. Row shape and field checks raised these to
694 and 117, including the row width on either side of the limit.

Binding validation passed 175 native tests then reported
`wasm32 Lean certify gate failed (291/571 sites Lean-certified)`
and `Lean cutpoint check failed` for loops 1146, 1147 and 1159.
The release build for the suppression check also failed. Moving
the lookup into a helper still failed at 301/572 on 1146 and 1147.
Extracting the section scan passed with 1,082 observations and
183 tests per arm including Wasm. The audit accepted five changes
at lines 20, 22, 38 and 42. Empty names at the pool boundary and
out-of-order section storage now reject all 40. The count and shape
files rejected 22 and 40 respectively.

The first full run stopped in the reference extractor with
`ValueError: substring not found`. Matching a newline in the Rust
source fixed it. One million generated count and window cases passed.
All six suppressed exports through lookup differed from the original
over 4,466 observations. Independent sampling reported
`lookup.lsrk 40 seeded 1 survived 0 timeouts`. The surviving shortcut
at line 52 is equivalent for positive owner IDs. Its proof is in
collections/mutation-survivors.tsv.

The first integrated snapshot passed 750 tests per arm and Wasm,
one million generated pairs per count and message entry, all 78
type tests and both analyzer tests. The bindings file reached rung
3. Registration, window placement and writes still have Rust bodies.

The window audit accepted two changes at lines 19 and 41. Extra
declarations with the wrong source or name caught line 19. Adding
unrelated spans still left `kind==3` changing to `kind!=3` at line
41. A private check of direct children before visiting the loop now
rejects it. All 40 changes failed. The first registration audit
reported `the command does not pass on the unchanged copy` and
`[LSR0105] argument dst ... expected MutSlice[u8], found Slice[u8]`.
Using take_mut on the probe buffer fixed it. All 40 registration
changes failed. Every suppressed export differed in 5,217 observations.

Wasm replay of registration stopped at test 1428 with `RuntimeError:
memory access out of bounds`. The two local 4,096-word arrays
exceeded the available stack in a nested test call. Replaying the
same 879 tests with 256 words per array passed. The generator now
takes the per-operation maximum from the fixture rows. Production
workspace is caller-sized and a short buffer yields a retry.

The write harvester reported E0271 on an inferred i32 span offset.
Making that parameter u32 allowed replay. Observation 2369 returned
4026531842 instead of 8. Both record field checking and the collection
checker use type-write-add-key. The first message asks to omit a key,
while the second refuses a positional base. The harvester now verifies
delegated answers independently against records::infer_fields.
All 5,606 observations and 945 tests per arm including Wasm passed.
All 40 seeded write changes were refused. The 78 type and two analyzer
tests passed, then `assert ctx.sha(Path(ctx.laser))==report["compiler_sha256"]`
failed when 9d7587d8 replaced 2f0700f0. No evidence was accepted
for this run. A version query also returned `unknown subcommand
--version`. Use the pin file and binary SHA.

The placement helper first failed at K line 1600 with `expected a
function name and return type`. It now selects a numeric slot that
the caller fills. All 11 suppressed exports were detected in 5,813
observations. The full run on the new compiler is pending.

On compiler 9d7587d8 the full collection run passed all 5,813
observations in 982 tests on each arm and Wasm. All 74 directed
faults failed. The check detected every suppressed export, ran all
30 origin cases as part of the 78 type tests and passed both analyzer
tests. Native Lean approvals moved from 518 to 516 with 687 residual
sites. The total stayed 1,203 and checked accesses remain enabled.
The follow-up generator exercises lookup and write as well as count
and window messages. It passed one million generated cases per entry.
The expanded private probes are running in the complete gate now.

Independent sampling initially found 14 accepted changes in repeats,
ten in locations and three in placements. Additional fixtures for
the repeat state now reject all 40, including reversed route names,
the shadowed stack function and list identifiers outside the read set.
See the collection research for timing and memory. Retain Rust.

The follow-up location audit rejected the four nonequivalent
changes. Two extra checks for an empty read set and an invalid
event before list close caught the two remaining placement faults.
There were 374 refusals in 382 independent mutations and no timeout.
The eight equivalent changes are listed in the group directory.

The previous root run at 64df59ca7 passed algebra and events. Routes
reached 438 Wasm tests, 14 suppressed exports and the 78 plus two
integrated tests, then failed the compiler SHA assertion on the pin
change. Discarded that run. The five-group native and Wasm graphs
now build on 9d7587d8 with 4,360 approvals and 3,114 residuals.
The joined Wasm exports matched 12,744 observations. A complete
root run will replace the older aggregate artifact after the merge.

The complete repeat run passed 985 tests on each of the three arms
and Wasm, 5,813 observations, 74 directed changes, all 11 suppressed
exports, a million generated cases for each of four entries and
78 plus two original tests. See collections/evidence.json. The joined
collection workload regressed 95.37% and requested 409,860 bytes
per four checks against 190,452 for Rust. The previous root SHA
failure has a fresh rerun underway at e3988bcb8 on 9d7587d8.

## Static data in progress

The first fixture insertion emitted a literal backslash and rustc
reported "unknown start of token". Correcting the insertion harvested
834 JSON observations. The data group is the only row marked lead.

Static JSON compilation reported LSR0002 on the reserved name out,
then LSR0105, LSR1003 and LSR0107 on the read-only cursor and
hash scratch parameters. Renaming the local and repeating edit
on each parameter fixed these. Observation 472 returned the
short-output sentinel 4294967295 instead of depth code 3. The
test now lends 2,048 bytes for the partial value and the error.
Production retries with both loans enlarged. A missing empty input
array in a private probe caused LSR0102 and LSR0107. Declaring it
fixed the probe. The partial parser gate passed 834 vectors, 142
tests on each arm and Wasm, the suppressed export test, one million
generated comparisons and the original type and analyzer suites.

The first seeded parser runs found 15 survivors in 240 edits across
six files. After five extra Unicode fixtures and short-buffer probes,
reruns of the affected files killed the remaining ten meaningful
edits, including all 40 path edits. The five equivalent changes are
explained in data/mutation-survivors.tsv. The initial audit exited with
an assertion on its unclassified survivor set. No timeouts occurred.

The first evaluator build reported LSR0010 on the high-word comparison.
Explicit parentheses fixed it. A fixture edit failed with a Python
SyntaxError and the unchanged harness produced 1,243 rows. After the
edit it produced 1,301. The first suppression build failed with rustc
E0432 (unresolved import Ty) because the test relied on imports in the
removed source. Explicit imports fixed it. All 1,301 observations
agreed, as did 42 whole-API observations. Suppressing each of the four
exports changed the API run. One million cases per export passed in
the generated check. The first seeded validator samples found four
binding and five refinement survivors, including a missed sibling
after a nested container. The tests now cover that case, exact
workspace size, enum arity and field-specific refinement pointers.

The first benchmark build failed on the documentation lint for its
temporary public entry. The scratch installer now documents this
entry. The source resolver and type spelling provider remain the
original crate's calls in the standalone data run. The combined
build installs the algebra providers for those operations too.

The first complete data overlay passed 1,326 vectors, 232 tests per
arm and Wasm, 88 directed faults, 42 additional API observations,
four export suppressions, one million inputs per export, all 78 type
tests and both analyzer tests. The initial independent validator
samples failed the survivor assertion for unclassified mutations.
Ten changes in variant handling survived because paths in the first
cases were at the root or the inactive variant had no nested enum.
Three changes to record handling, three to diagnostics and three to
the evaluation entry also needed follow-up. Nested list, empty enum,
spelling, argument, optional and prior-value cases extend the replay.
An inner timeout in the new binding sample is the unconditional
wrapper transition at line 13, which loops on a scalar. It is counted
separately from result mismatches. No timed-out run counts as parity.

Independent sampling initially exited with assertion failures on
unexpected survivors. Rerunning survivors after adding probes and
resampling changed K files leaves 665 refusals, four inner Wasm
timeouts and eleven equivalent edits in 680 attempts. The declaration
loop timed out when "and" became "or". Two changes to the walk left
the current frame in place. The extra source-selection probe refused
the last changed refinement offset. See data/oracle/mutation-audit.tsv
and data/mutation-survivors.tsv for counts and explanations.

The paired section measurements on 9d7587d8 show +45.76% for
JSON, +93.97% for text and +81.38% for inline data. The whole checker
with just this adapter regressed 64.79% on JSON and 75.41% on inline
values. Keep Rust. Raw samples and memory requests are in
data/oracle/bench.txt. See data/research.md for uncertainty and limits.

Joined data replay matched 14,079 observations across the five direct
Wasm suites. On 9d7587d8 both targets approved 5,004 sites and kept
3,749 runtime checks. The whole checker on JSON and inline data took
175.08% and 180.91% longer than shipping Rust respectively. See
oracle/bench-joined-data.txt and research.md. No adoption.

## Static data at rung 3

Compiler 9d7587d8 passed 1,335 Rust observations and
241 tests on each of native release, sanitizer, Pilot and Wasm.
It rejected all 88 directed edits. All 42 extra declaration
checks matched the original. Each of 4 suppressed exports changed
the application run. The generator checked 1,000,000 cases per
entry point. The scratch overlay replaces all of static_data.rs.
The original and adapted suites matched for 78 type tests and
2 analyzer tests. The K-only release build passed.
Native proof approved 861 sites and retained 831 checks.
See [the results](data/evidence.json) and [the study](data/research.md).

## Checks in progress

The first harness tried `File.root` (E0609). Its fixture now uses
`components[0]`. `ct_ck_hint` failed the Lean cutpoint check at
394 of 872 approved sites. A helper scans one spelling pass at a time.
Wasm roster case 933 failed `1 !== 0` when a three-byte spec passed
a prefix test. The length check now precedes that test. All 1,352
observations then matched, including the 18 bounded list comparisons.
Suppressing each of five exports changed the running adapter's answers.

The MIDI generator overflowed a u8 endpoint (`0..256`), now inclusive
through 255. First build reported an invalid Slice[u8] constant and
then LSR0105 (value function can fall through). Use byte escapes for
non-ASCII constants and retain blank lines internal to a borrowed
function. The selector had truncated num_inverse before its final
return. Wasm now matches Rust on all 1,057 MIDI observations.

## Five groups together

The clean archive at e3988bcb8 passed the full root check on
9d7587d8. Native and Wasm each approved 4,360 sites and kept 3,114
checks. The joined overlay passed all 78 type tests, 2 analyzer tests
and 205 lowering tests, with the same three ignored lowering tests
as Rust. The rerun through static data is separate and still in progress.

The first picker implementation failed LSR1013, a rebindable
usage slice. Pass the selected text into a shared checker.
The first constructor probe returned `type-unknown-function`
because the fixture installed the fields without declaring the
shape. The fixture now populates both tables. Wasm, then the
scratch adapter, matched 3,622 observations through sounds.
All six export suppressions changed the results. Earlier native,
sanitizer and Pilot tests passed 488 per build through MIDI.

The first 160 sampled mutations left 8 survivors. Workspace
boundary tests and all primitive names rejected the live changes.
Two equivalent changes are explained in checks/mutation-survivors.tsv.
Three MIDI changes initially survived, including a missing inference
request. Wasm now executes both the incremental request sequence
and the all-answers call. A private test exercises short buffers
and nonliteral list items. The repeat refused all three.
The graph harness then added 468 comparisons for the two cycle
checks. All 4,090 observations passed Wasm.

## Checks and scope overlay

All seven implementation files now have replacements. The gate was
still running at this checkpoint. The K-only native build approved 1,154 sites and kept
1,101 checks. Wasm matched 5,042 vectors. The scratch application
matched 5,414 observations and detected every one of 11 suppressed
exports. One million generated iterations compared each entry with
Rust. View and state observations include final slots, arm lookup,
region depth and ordered diagnostics.

The initial sample for files, observe, scroll, simple commands and
argument helpers left 1, 12, 2, 1 and 6 mutations respectively.
A misplaced named save argument, observation calls with primitive
or constructed values, incremental replies and exact workspace
limits now reject the live changes. Haptic left 5 changes before
capacity tests. Two number-display guards and three spelling checks
are equivalent on the pinned vocabulary and output contract. All
unexplained mutations in those files failed in the repeat.

Independent sampling initially left five graph changes, one short
edit-distance row change, three command-provider changes, nine
attribute changes and five value changes. Two of the value edits
cannot affect any Rust type pair. The private protocol tests now
inspect stack reuse, exact capacities and outstanding provider
requests. The initial literal run ended with `AssertionError` after
`terms.lsrk: 0 possible faults, trying 0`. The audit now requires
all eleven lines to be static usage strings and tests a suffix edit
in every one. The ordinary gate separately tests a prefix edit.

The first standalone command benchmark failed to compile with
`` error[E0382]: use of moved value: `args` `` at bench.rs:62. The
closure macro captured the owned argument list. Defining the
borrow before the macro lets both arms share the same input.

## Checks at rung 3

The checks overlay replaced seven source files and retained the
Rust test file. Compiler 9d7587d8 passed 5,042 observations and
856 tests on each native, sanitizer, Pilot and Wasm run. All
94 directed faults failed a comparison. Native proof approved
1,154 sites and kept 1,101 checks. One million generated
iterations compared eleven exports, and the adapter detected every
suppression. The original and adapted builds agreed on 78 type tests
and two analyzer tests. Of 760 independent sampled mutations,
744 failed checks, 7 timed out in Wasm and 9 were equivalent.
See [evidence](checks/evidence.json), [audit](checks/oracle/mutation-audit.tsv)
and [measurements](checks/research.md).

On 9d7587d8 the standalone adapter took 1,221% longer for a valid
MIDI message and 595% longer for an invalid message. The checker
with 16 actions and checks alone replaced took 71.91% longer
(95% paired interval +69.19 to +84.89%) and requested 59,124
additional bytes per invocation. The lane keeps Rust in place.

The first offline repository gate for checks passed budgets, 22
caps tests and issue format. It stopped with `LLP references and
metadata: spawnSync python3 ETIMEDOUT` and `Gate exceeded its
60-second budget` after 60.07 seconds.
A second run stopped at the same step after 60.01 seconds.
The seven-group [joined comparison](research.md) completed all
five workloads. The combined command workload was 175.31% slower
(95% paired interval +171.94 to +239.07%).
Standalone ref-check passed 299 LLP documents and 1,889 references with zero errors or unchecked references.
The full offline repository check then passed in 55.47 seconds, including 22 cap tests and reference validation.

## Calls development

The first schedule build failed with `LSR1013` on a rebindable
slice named `fix`. Each gate suggestion now directly emits its
own immutable template.

The two schedule exports matched 88 observations. Both suppressed
exports were detected. Three of 40 sampled changes survived at the
four-byte selector boundary. A private probe now tries 3 and 4
available bytes and the propagated failure sentinel. The first
play build reported `LSR0010` on `bits>>63==0`. The shift is
parenthesized now.
The initial request overlay failed with `E0428` because it kept
the Rust definition of `starts_from_request` alongside the new
adapter. The installer now replaces both task modules in full.
The selector probe refused all three replays. Shape validation
refused 40 of 40 sampled mutations. Playback refused 39 of 40.
The remaining `n<0` to `n<=0` change cannot affect a nonempty
number display or its negative refusal.

After replacing both modules the original and adapted runs matched
all 566 observations. Each of four export suppressions changed the
results. All 96 task tests passed on each optimized native, sanitizer,
Pilot and Wasm build. All 38 directed faults failed. The pre-audit
and the remaining calls group work are in progress.
The post projection had E0502 on an index borrowed during mutation. It now saves the row offset before writing the statement count.

Two sampled request capacity changes survived before the private
probe. The call name build first reported `unexpected token in K`
for a doubly escaped quote. With quotes corrected, `calls.function
85 failed Lean cutpoint check` and so did caller 86. The function
contained two constant table scans and two scope loops.
Moving both constant scans to a shared function fixed the
verification failure. The post audit left four changes at the
scratch bound, eight-byte header limit and failed write path.
New private tests cover all three.
The long-name fixture failed with E0277 on extending a string slice vector with String references. The fixture now passes slices.
The post build passed 913 comparisons and 154 tests per arm.
All 53 directed edits were rejected. A Node process running
fault51 stayed asleep for over two minutes. It was signaled
after the failure and the whole run exited successfully. An
independent repeat of that exact command failed with
`AssertionError [ERR_ASSERTION]: posts vector 570`. All six
previously surviving post and request changes failed on replay.
The next Wasm run compared 3,805 results and the nine suppression
probes all changed the adapted result.

## Six groups through data

The clean archive of 04f10db56 passed the root check on 9d7587d8.
Each component gate passed. The combined native and Wasm builds
approved 5,004 sites and retained 3,749 checks. All 14,079 direct
Wasm observations passed. Both the lead and joined overlays passed
78 type, two analyzer and 205 lower tests. The same three lower
tests were ignored. One million URL inputs and one million literal
inputs agreed with Rust. Suppressing any of 41 lead bindings
changed the application observations. The seven-group run on
378e7caff is in progress.
The parameter and name slice passed 638 tests in each of native
release, ASan/UBSan and Pilot, including the new capacity probes.
The partial dispatch build approved 586 sites and retained 698
checks. Rust still runs action and full call inference in this
checkpoint.

The first inference overlay failed after 44 passing unit tests.
`scope_tests::derive_dependencies_exclude_call_heads_and_local_bindings`
reported `ca.rs:8:74: called Result::unwrap() on an Err value:
BoundsTrap`. The parameter scanner compared three-byte delimiters
with one or two bytes left. Each compare now checks the remaining
length first.
The new Wasm run found `error vector 4899`, 51 bytes instead
of 34. The observer assigned the local action `go` the parameter
of the standard router function named `go`. The observer now records
the action's actual bool parameter, binder and enum note. The
underlying Rust verdict is unchanged.
The guarded delimiter scanner passed 4,961 observations, all 78
type and two analyzer tests and detected 13 missing exports.
The parameters audit had one Wasm timeout and no survivors.
Names had six survivors. With the starter vocabulary `fo` has
several possible completions. The first short-name probe therefore
missed the minimum length check. The next probe uses `zx` with
a single eligible completion. The binding overlay passed the
Rust suites but its extra application probe found `range start
index 1 out of range for slice of length 0` in ca_bind.rs:88.
An empty curried window can start beyond the slice. K now omits
that window before lending the arguments.

The new application run detected 16 suppressions in 5,030
observations. Four invocation mutations survived at the last
alternative, range policy, deferred lookup and binding suffix.
The second name and invocation replay rejected every remaining
unexplained change. Three equivalent changes have recorded reasons,
including a checked proof by enumeration of disjoint standard and
status spelling neighborhoods. The first alias retry also found
that the prefix failure guard propagates the same short-write
sentinel without the guard.

The refinement overlay passed 78 type tests and two analyzer
tests. Wasm matched 6,481 observations and the adapter detected
all 18 suppressions in 5,135 application observations. The K
build approved 684 sites with 807 residual checks.

All 1,088 call tests passed on the three native test arms and Wasm.
All 99 directed changes were detected. Four binding mutations and
four traversal mutations initially survived. Added exact-capacity
frames, short refresh workspace, pending provider, call-marker and
truncated-window probes. Replaying the eight edits rejected all eight.

Action development caught `LSR1002 … second-class view without
exactly one project root` on a label helper, `E0603 … site is private`
in the harvester and `LSR0105 … expected MutSlice[u32], found Slice[u32]`
in the publication test. Offsets into the fixed role table, crate
visibility for the test constructor and a separate small workspace
fixed the three builds. Declaration mutations all failed. Two
span-order mutations survived until the tied-position test was
added. Disabling the empty-later fast path was equivalent on valid
inputs. The action overlay approved 764 sites with 953 residual
checks, passed 78 type tests and two analyzer tests and detected
all 26 suppressed exports over 5,303 application observations.
The additional 39 directed edits were all detected separately.

The initial generated check stopped at `iteration=0 seed=2609300570
skipped ["ct_calls_error", "ct_calls_assign"]`. A failed identifier
lookup can preempt assignment and roster arity uses the sibling
diagnostic. Every iteration now includes an unconditional assignment
and a wrong-type argument. The rerun reached all 26 exports one
million times each. The isolated action fixture took 75.22% longer
than Rust. With eight groups installed it took 214.48% longer in
a separate paired run. Keep Rust in production.

The offline repository gate passed in 41.15 s. A compiler update
during the 378e7caff root check stopped the collections fault
build with `wasm32 Lean certify gate failed (639/1451 sites
Lean-certified)`. The simultaneous calls check passed 1,283 tests
per arm then failed its first directed build with `799/2186 sites
Lean-certified`. Both point to base_scale10 on 91ed8193. A clean
two-function extraction plus caller reproduces it on both targets.
See BLOCKERS.md. Neither run supplies final evidence.

The new compiler was installed at 09:17 and the updated Lean checker
at 09:19. The unchanged base reproducer passed native and Wasm
after both were installed, with nine approvals out of fourteen.
An experimental local scaling helper passed 93 integer probes and
the previously failing collection mutation. I removed it and stopped
its mutation, joined benchmark and group jobs (exit 143) to rerun
the original snapshot under the matched tools. No measurements or
hashes from that experimental helper count toward the port.

The unchanged collections code passed all 5,813 Wasm observations
and refused the literal-height change on the matched update 5 tools.

The update 5 joined run passed 26,751 direct Wasm comparisons.
Native and Wasm each approved 6,305 sites and kept 5,162 checks.
The new measurements put the action fixture 77.48% behind Rust
in isolation and 217.91% behind Rust with all eight groups installed.
Allocation counts held at 2,928 and 5,038 respectively against
1,488 for Rust. See the [joined study](research.md#eight-groups-on-compiler-update-5).

## Calls at rung 3

Compiler 91ed8193 passed 7,630 observations and
1,283 tests on each native, sanitizer, Pilot and Wasm run. All
138 directed faults failed a comparison. Native proof approved
764 sites and kept 953 checks. One million generated
iterations compared 26 exports. The application detected all 26
suppressions over 5,303 observations. The original and adapted
builds agreed on 78 type tests and two analyzer tests. Of 560
sampled mutations, 553 failed checks, 2 timed out in Wasm and
5 were equivalent. See [evidence](calls/evidence.json),
[audit](calls/oracle/mutation-audit.tsv) and [measurements](calls/research.md).

The joined build with RUST_TREE pointing to a nonexistent directory
passed both targets on 91ed8193. This is the eight-group graph.
Next is the crate replay on a clean archive and the patterns group.

The first offline repository rerun with the new calls evidence
staged stopped with “LLP references and metadata: spawnSync python3
ETIMEDOUT” and “2 check(s) failed in 60.01s.” Retrying the same gate.
The identical retry hit the same reference timeout in 60.07 s.
Running the reference command separately as well. The earlier
repository check passed and the group gate itself is green.

The standalone reference validation completed all 299 LLP documents,
2,028 references and 45,968 files with zero errors and zero unchecked.

## Patterns development

The first three K providers compiled with 142 approvals and 127
retained checks. Patterns is the only group claimed by the lead.

The compiler update 5 [isolated measurements](measurements-update5.md)
now include all seven preceding groups. No workload establishes parity.

The initial resource replay failed 4 of 280 tests on native,
sanitizers and Pilot. Wasm reported “each vector 157 ... 53 !== 205”.
Four nested-option expressions fail during inference. The recorder
had attributed their inference diagnostics to a subsequent bool check
that was never called. Retain those inputs and errors in the whole
adapter comparison. Record a direct gate vector only for successful
inference. The new 1,671 observations pass on Wasm and all 279 tests
pass on each native and interpreter arm. Initial overlay passed 78
crate and 2 dependent tests.

The first directed duplicate-state edit replaced break with
continue. Lean rejected fault22_ct_pa_settings at its loop
cutpoints (308/682 certified in that batch). Exercise the same
duplicate selection by ending the search only at index zero.

All 41 resource edits produced assertion mismatches in the corrected
directed run. The sampled audit initially missed a component-presence
check and four placement edits (row count, stride, addition and name
length). Added an absent-generation test and a nonmatching declaration
ahead of a match. The initial property build reported “LSR1002 ...
ct_pa_name ... without exactly one project root parameter”. Keep
the three subviews local. The four files verify together with 171
approvals and 180 retained checks. All 1,897 observations and 318
tests passed on the direct Wasm and native/sanitizer/Pilot runs.

All five initial survivors now fail on replay. The property fault
runner reported “ValueError: not enough values to unpack” because
one selection crossed a function boundary. Narrowed it to the
same return expression inside its function. All 26 directed property
faults failed by assertion. Overlay passed 78 and 2 tests again.

The first four files matched across 2,420 whole-application observations
and the probe detected all five suppressed exports. With match arms
the totals reached 4,946 Wasm observations, 827 tests per native
and interpreter arm, 118 directed changes caught, 7,907 whole-application
observations and nine suppressions detected. The crate and analyzer
again passed 78 and 2 tests. A sampled change in subjects.lsrk removing
the short-prefix guard initially survived. It fails a new short-buffer
test. The sampled arm run had one Wasm timeout, counted separately.

The first provider build reported “K line 1029: expected a function
name and return type”. The arena helpers now return a success flag
that callers propagate on short output. The initial Rust observer
failed E0753 (“expected outer doc comment”) with an import before the
module comment. Moving it below the comment exposed “no entry found
for key” in the recorder on the first slot fill. That copied scope
has a new address. The reference observer now carries its original
loan number across the clone. None of this instrumentation is in
the Rust comparison binary. The initial 5,002 vectors matched in
Wasm. Native, sanitizer and Pilot passed 837 tests each. The Rust
comparison matched 7,976 observations and caught all 11 suppressions.
An early generator run failed “iteration=24 seed=3930180298 skipped
[ct_patterns_supply]” when action binding refused before compatibility.
A list visit now precedes the same rejecting input. All 11 entries
were observed on every one of a million iterations.

The provider audit initially missed edits to the intern chain, cached
component depth, the exact depth limit and a short arena. Added a
two-component cycle and private tests for the cache and arena.

The traversal audit also missed two arena capacity paths, the
empty wrapper and a match without arms. The private dispatch
probe now distinguishes all four. All eight previously surviving
provider and traversal edits failed on replay. The initial benchmark
build reported “unknown start of token” at bench.rs line 1 due
to a literal line escape in the import. Corrected it and compiled
the same harness. The [standalone paired timings](patterns/research.md)
show +11.69% on the public checker. Keep shipping Rust.

Native and Wasm builds of all nine groups now verify with 6,659
approvals and 5,569 residual checks each. The combined Wasm replay
matched 31,759 observations across the eight sibling groups.

The build with RUST_TREE pointing at an
absent directory passed native and Wasm with the same counts.

Repository check after 7dd51d89a passed budgets, all 22 cap tests
and issue format. It then reported “LLP references and metadata:
spawnSync python3 ETIMEDOUT” and “2 check(s) failed in 60.01s.”
Running the validator independently and retrying the unchanged gate.

## Patterns at rung 3

Compiler 91ed8193 passed 5,008 observations and
842 tests on each native, sanitizer, Pilot and Wasm run. All
151 directed faults failed a comparison. Native proof approved
453 sites and kept 478 checks. One million generated
iterations compared 11 exports. The application detected all 11
suppressions over 7,982 observations. The original and adapted
builds agreed on 78 type tests and two analyzer tests. Of 360
sampled mutations, 359 failed checks, 1 timed out in Wasm and
0 were equivalent. See [evidence](patterns/evidence.json),
[audit](patterns/oracle/mutation-audit.tsv) and [measurements](patterns/research.md).

The standalone reference command passed 299 LLP documents and
2,028 references in 46,020 files with zero errors and zero unchecked.
Merged 513a16a27 and started the root check with patterns included.

The repository check with staged patterns evidence reached the
same timeout (“2 check(s) failed in 60.02s”). The standalone
validator passed on that tree before the merge.

## Components development

Components is the only group assigned to the lead. Start with the
eligibility, call-site and graph checks in closed.rs.

## Component selection in progress

The first overlay and harvest failed with E0599 on `Anatomy::len`.
The projection now uses `is_empty`, the actual source fact. The next
overlay verified 185 sites with 445 residual checks, passed 78 type
and two analyzer tests, and 2,758 Rust observations matched in Wasm.
The first sampled changes exposed two gaps in button and link coverage
and six in graph traversal. Added native and unlabelled descendants,
missing targets, ordinary attributes and back edges. A scratch retry
pointed at the wrong parent and raised `IndexError` before running
its control. Retried against the crate parent. The extra lookup at
reach line 90 cannot change the decision, as detailed in the ledger.

The closed-selection checkpoint passed 3,188 vectors across 532 tests per
arm including Wasm. All 53 directed edits failed on differing observations.
This is a differential checkpoint. The group check still needs the other
three modules and the generated comparison.

## Derive dependency checkpoint

The combined selection and derive replay passed 4,692 observations,
785 tests on each of optimized native, ASan/UBSan, Pilot and Wasm, and
rejected all 80 directed mutations. The scratch subset command failed
with `sed: bad flag in substitute command`, so it ran all edits instead.
The earlier 4,608-vector build with these same K bodies passed 78 type
tests and two analyzer tests with 229 approved and 629 residual sites.
All observable selection survivors now fail on the added cases. Removing
the early exit in an unchanged depth round adds only empty rounds.
The first dependency sample had two workspace boundary survivors and
one timeout. Added private scratch and result shortage checks.

## Use-site checks in progress

An early Wasm build rejected the reassignable remedy string with
LSR1013. The K now uses an immutable prefix of a single diagnostic
hint. The first 6,030-vector direct Wasm run then agreed. The 15-export
adapter passed 1,264 observations and detected every suppression.
Sampled derive changes exposed stale-scope, limit and propagation
coverage gaps. The use-site samples compile their module and its
dependencies and replay the corresponding committed operations.
The final group check still uses the full module graph and vector file.

The use-site checkpoint passed 6,228 observations, 1,044 tests per
arm including Wasm, with 58 more directed edits rejected. Two header
tie and leading-marker fixtures then expanded the file to 6,293
observations. The ten implementation files have 400 sampled edits.
396 were refused, three were equivalent and one timed out. The binding
cases now read the derived actions in a child's view, so resolution
actually follows their bodies. The view comparison includes both
ordinary checks and the lenient handler pass.

## Component checker integration

The initial capture graph failed the Lean cutpoint check in
`ct_cp_share` and `ct_components_captures`. Splitting known captures
alone left both errors. Extracting the earlier-parameter search and
the handoff loop fixed them. The full build passed with 550 approved
sites and 1,131 residual checks, all 78 type tests, both analyzer
tests and the original four inline cases included in those counts.
The observer initially put a use before Rust module documentation
(E0753) and supplied a string for an enum vector (E0277).
Fixing both produced 7,789 matching observations in Wasm.

The expanded component harness collected 8,005 observations across 31
exports. Direct Wasm replay matched, including the probes for competing
initializer categories and bound controls. The first seeded runs left
uncaught edits to frame capacity, action arity, initializer precedence
and handler branches. Keep the group at rung 2 pending each replay and
the group gate. The Rust adapter stores types at the absolute slots K
selects in shared frames.

## Eight-group aggregate retry on update 5

The clean archive of 40f8ad4b7 passed every group through calls,
both joined builds (6,305 approved and 5,162 residual), the joined
Wasm observations and the 40-record, 153-field schema probe. The
reference stage then stopped at `oracle/run.py` with
`AssertionError: ('exact_num', PosixPath('$CARGO_TARGET_DIR/release/libexact_num.rlib'))`.
The archive was present on inspection. Repeating the same offline,
locked release build produced one exact_num archive. Two builds
had shared Cargo's publication directory, so a relink is a possible
explanation. The runner now locks the build and copies each archive
Cargo names to a private directory before releasing the lock. No
archive search or cached result substitutes for Cargo's selection.
This failed run produced no aggregate evidence. The nine-group
archive was already running with the earlier harness.

The 11:15 merge reported `packfile ... index unavailable` during
the local fetch and merge. Git completed the merge and the compiler
tree comparison passed. The components generator compared one
million iterations and verified all 31 entry bits on every iteration.
The suppression run detected 31 skips in 1,936 observations. Further
scope and constraint observations brought the Wasm replay to 8,135.
Two substitutions in the same handler guard escaped the first
replay. A test for an annotated list constraint now distinguishes
those two substitutions. The directed edit changing the bounded
list tag from 9 to 10 escaped that vector set (`unexpected exit 0`).
The next fixture borrows a bounded list from an enclosing scope,
both directly and inside an option.

## Component verification and timing

All 720 sampled edits have outcomes. After the added probes, 712
failed checks, one timed out in Wasm and seven preserve behavior
as documented. The new bounded-list fixture killed the previously
undetected state tag substitution. The final 8,153 vectors produced
1,375 tests per native, sanitizer and Pilot arm. See the
[component research](components/research.md) and
[ten-group comparison](research.md#ten-groups-through-components).
Keep Rust on all eight public workloads.

The coverage validator now checks test versus implementation rows,
rung, completeness and membership in the actual production manifest
of each completed group. It rejected six independent in-memory
edits to checks/coverage.csv, including a duplicate, a missing row,
the wrong kind, another group's source, a lowered rung and a test
marked complete. The unchanged inventory passed.

The ten-group build with RUST_TREE set to a nonexistent directory
passed native and Wasm on 91ed8193. Both recorded 7,115 approved
and 6,538 residual checks. Direct replay against that Wasm build
matched all 8,153 component observations. The standalone component
check rejected all 255 directed changes with vector mismatches.

The offline repository check at 11:35 reported ETIMEDOUT in
budgets, caps tests, issues and LLP references. The first step
exhausted the common time budget. The runner ended with
`5 check(s) failed in 60.13s.` Checking each command separately
preserves the individual results without changing the runner.

Every underlying repository command passed individually on the same
checkout. Budgets passed all seven categories, the caps tests passed
22/22, issue format passed, and ref-check reported 310 LLP documents,
2,120 references in 49,096 files, zero errors and zero unchecked.
The standalone budget scan took 87 seconds and reference validation
took 165 seconds on this shared host.

After isolating the release archives, rerunning oracle/combined.py
on the eight-group archive with only the archive fix passed native
and Wasm, the million generated inputs, 41 suppressed lead exports
and the contract-types, contract-analyze and contract-lower suites.
All test identities and results matched Rust (78, 2 and 205 passed,
respectively, with the same three ignores in lower). This targeted
rerun does not replace the last full aggregate evidence.

## Components at rung 3

Compiler 91ed8193 passed 8,153 observations and
1,375 tests on each native, sanitizer, Pilot and Wasm run. All
255 directed faults failed a comparison. Native proof approved
550 sites and kept 1,131 checks. One million generated
iterations compared 31 exports. The application detected all 31
suppressions over 1,949 observations. The original and adapted
builds agreed on 78 type tests and two analyzer tests. Of 720
sampled mutations, 712 failed checks, 1 timed out in Wasm and
7 were equivalent. See [evidence](components/evidence.json),
[audit](components/oracle/mutation-audit.tsv) and [measurements](components/research.md).

Two concurrent invocations of the repaired Cargo reference step each
selected six private archives. Their SHA-256 digests agreed byte for byte.

## Refinement domain

Claimed facts at 3b154389b after both dependencies reached rung 3.
The initial attempt to select the formatter requested num_ascii
from writer.lsrk. The vendored declaration is in text.lsrk.
The first interval verification failed LSR0010 on the combined
shift and comparison. Both targets accepted the explicit parentheses.
Wasm then failed interval vector 285. Multiplication of [-2, 4] by
negative zero gave two positive zeros instead of opposite bounds.
The minimum now preserves negative zero on ties and the maximum
preserves positive zero. All 3,324 initial vectors matched.
A review found two cases outside that first set. Scalar steps must
preserve the NaN class. Negating a contradictory guard's inverted
range must preserve its inversion. The new fixture includes both.

The post-component npm check also exceeded its shared budget
(4 checks reported failed in 60.15 seconds). The successful
individual commands above used the same production code.

The nine-group root rerun from a5df3e452 passed the data tests
(78 types and 2 analyzer) before the shared compiler changed.
It stopped at data/oracle/check.py line 206 with
`assert ctx.sha(Path(ctx.laser))==report["compiler_sha256"]`
and `AssertionError`. Discarded the partial aggregate. Merged
b6a8643bd and started another ten-group run from fccff79f0
on 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.

For facts, the first capacity test tried to lend `take(3)` for
writing and failed with LSR0105 and LSR1003. Two fixed arrays
now test one byte short and an exact fit. A guard first returned
numeric action 17 for a string literal (vector 3461 expected 0).
The literal now leaves the numeric fact alone. The 5,399 cases
passed 902 tests per native, sanitizer and Pilot arm before the
directed mutation checker reported `AssertionError: member-name`.
The table now includes the byte string prefix. Direct Wasm passed
6,281 vectors and the domain and evaluator overlay passed 78+2
tests. A test build that also included the verdict renderer
failed with LSR1013 on `var label`. Each label now has its own
format call.

The corrected evaluator check passed 6,281 vectors, 1,049 tests
per arm including Wasm and 78 directed faults. Domain and eval
are at rung 2 until the complete group bypass and generator run.

The first ten-group archive a8384ce8a stopped in algebra on the same
compiler equality assertion after 78+2 tests. Its build straddled
update 6. Keep the new archive separate.

In facts, the first checker fixture failed to compile with E0271
and E0308. The span inputs now use u32 and the graph key borrows
str. Ingress vectors 6659 and 6661 expected four bytes but K
returned sixteen. The sink keeps one error per ID and span. Rerunning
the Rust reference with each reported target removed recovers all
four selectors. Both a direct replay and the adapted executable
matched the corrected 6,685 lines. An earlier bypass comparison
caught a harness edit during compilation at lines 6659 and 6661.
The first generated suite stopped at iteration 3, reporting
`["ct_facts_narrow"]`. Every iteration now also compares a second
bound in an ordered test. A scratch mutation subset omitted a private
retry probe because the following helper required another module.
Rerun survivors on the whole suite.

The next probe failed to compile with `LSR0002 expected binding
name; found out`. Renaming the local to `buffer` made the full
control pass. Replaying the two evaluator edits refused both faulty
programs. A continuation byte of 0x80 distinguishes the UTF-16
counting rule. A 17-byte serialized list with a 16-byte scratch
loan distinguishes a retry from an imprecise fallback.

The first million-case pass used eleven exports. The ownership
pass moved the ordered environment and function summary table
to K. Both get and replace operate on a sorted image. All twelve
exports ran in each of another million comparisons, with no
mismatch. The revised direct Wasm replay passed 6,854 vectors.

The first complete facts gate detected an accepted directed change
in `ct_facts_merge` (`fault104_`, unexpected exit 0). Case generation
had introduced an absent branch before the second finite input.
Top hid the difference between join and minimum. Added disjoint
finite pairs and both zero signs before introducing absent values.

The new finite-pair comparison rejects the earlier merge fault at
vector 6658. Its 6,857-case run passed 1,152 tests in each of
native, sanitized native, Pilot and Wasm. All 113 directed faults
and all twelve suppression probes changed the result. K now also
schedules expression and view scopes from a preorder projection.
Direct Wasm matched 6,867 vectors with that thirteenth export.
The expanded gate is running separately.

During pre-audit the generated comparison loop printed its configured
upper bound after reaching the end. It now increments a counter after
each successful output and export comparison and prints that count.
The CLI program check also counts raw test declarations in the pinned
file independently of the program splitter.

The first complete pass with K scheduling syntax visited 6,867
observations. Native, sanitized native, Pilot and Wasm passed 1,155
tests each. All 122 directed faults failed. Each of thirteen export
suppressions changed at least one result. The program comparison
agreed with stock on two successes and sixteen refusals. The unchanged
type and analyzer tests passed 78 and 2. That snapshot still indexed
refinements and tracked local names in Rust. Both now publish into
the K store. Handles point back to borrowed declarations.

The first metadata-only preflight guessed a release/deps directory
and failed with `E0463: can't find crate for contract_syntax`. Replaying
Cargo's actual dependency directories from the earlier evidence
compiled both the revised generator and the suppression harness.

The sampler initially accepted eight ingress edits, ten target edits
and six verdict edits. The added cases exercise exact and insufficient
workspace, duplicate descriptions, dirty scratch words, all three
argument namespaces and a diagnostic short in either half. Two
verdict comparisons at an exact prefix length are equivalent because
the second fragment is mandatory and nonempty. The visitor sample
rejected all forty edits.

The strengthened diagnostic probes took the K suite to 1,156 tests
per arm. Native, sanitizer, Pilot and Wasm passed. All 122 directed
faults were rejected. Replaying each unresolved edit against the
expanded private cases left no unexplained survivors. Four ingress
mutants timed out in Wasm. The audit table counts them separately.

The generated suite now enumerates all 256 tags as a top-level
value, a list item and the prefix of a maximal declared length.
It also varies embedded NULs and repeated declarations. Those inputs
were added to the source and the replay copy before the generator
build. Its evidence records the two source hashes.


The ten-group archive passed algebra and events under update 6
and is running routes. It retains the previous group-first order.
Two earlier archives crossed a pin change before reaching the joined
checker. Starting with the eleven-group archive, run the joined
build, direct Wasm and the lead and combined suites before repeating
the individual group gates. This exposes integration failures sooner.
No check is dropped. A pin change or an incomplete group still denies
the entire run its evidence.

The revised generator completed one million iterations with every
export observed each time. The suppression builds detected all
thirteen missing calls. All 18 CLI program comparisons passed in the
isolated and joined checkers. See [the joined samples](oracle/bench-joined-facts.txt)
and [the isolated samples](facts/oracle/bench.txt). The joined
refinement checker took 165.97% longer and requested 251,401 bytes
per call against 66,742 for stock Rust. Keep shipping Rust.

The offline repository check on the eleven-group changes reported
`budgets: spawnSync …/bin/node ETIMEDOUT`. The caps tests and
issue check also reported `ETIMEDOUT` for Node. The reference
check reported `spawnSync python3 ETIMEDOUT`. The wrapper printed
`Gate exceeded its 60-second budget` and `5 check(s) failed in 60.40s`.
Running the four commands individually under the same offline settings.

## Facts at rung 3

Compiler 335a4d45 passed 6,867 observations and
1,156 tests on each native, sanitizer, Pilot and Wasm run. All
122 directed faults failed a comparison. Native proof approved
671 sites and kept 468 checks. One million generated
iterations compared 13 exports. The application detected all 13
suppressions over 6,867 observations. The original and adapted
builds agreed on 78 type tests and two analyzer tests. Of 480
sampled mutations, 470 failed checks, 4 timed out in Wasm and
6 were equivalent. See [evidence](facts/evidence.json),
[audit](facts/oracle/mutation-audit.tsv) and [measurements](facts/research.md).

## Holes and verification syntax

Claimed holes after the merge and start of the eleven-group root
gate at 631bb77b0. The two source files contain 2,466 lines. Start
with structured diagnostics, candidate visibility and expectations.
Check the authored and expanded views in order, then the child,
action, assertion and preview checks. Driver stays open.

All four checks from the timed-out repository gate passed
individually. The caps suite passed 22/22. Issue format passed.
Reference validation reported 328 LLP documents and 2,169
references in 49,186 files with zero errors or unchecked references.
The eleven-group archive also built both targets from a scratch
checkout with every Rust file removed and Rust tree variables unset.
Both targets reported 7,576 approved and 6,805 residual.

The first hole projection matched 378 formatting and parsing
observations on direct Wasm. Both accepted formatter variants
preserve the short-header sentinel as explained in the survivor
table. The next Rust harvest stopped with E0277, `Vec<String>:
From<&str>`. The enum fixture now supplies the variant strings.

The first four K entries passed 108 tests on each build over 624
observations and rejected all 47 directed faults. The first span
merge used `width*=2` and stopped at `K line 786: invalid assignment
target`. Explicit reassignment verified on Wasm. Direct replay now
agrees on 2,111 vectors, including 738 attributes, 300 call arguments
and 133 expression expectations. The initial audit accepted an
exact two-underscore name and a missing last-run clamp. Added that
name and a five-row workspace probe. These need mutation replay.

## Typed holes and vNext in progress

The author and expansion walk, name and binding requests, resource
restrictions, verification phases, typed actions and expression
expectations build on pin 335a4d45. Native verification approved 337
sites and kept 332 checks. The first integrated harness stopped at
`missing documentation` on six public items. Added docs and compared
2,317 observations. A metadata probe needed `--crate-type=lib` after
E0601 and a match range needed whitespace before `=>`. A scratch
comparison without LTO failed with `ld: multiple errors: could not
parse bitcode object file`. Using the reference flags fixed it.
The first extended fixture used `boxed` before its declaration
(E0425). It now constructs the callback body at the use.

Before moving file and component visits into the K plan, the two
Rust applications matched 2,795 observations. One million generated
comparisons reached all 16 exports per iteration. The final check
also tests inserted byte values, invalid UTF-8 and deep nesting.
The earlier `__`, incomplete merge and empty suppression mutations
all failed with the new probes. The first action and call audit let
six further edits through. A second parameter, an accepted argument,
an unknown field, a bounded list and nested map receivers rejected
all six on replay. The first visit plan failed native verification
and a Wasm fault build with `ct_holes_plan ... Lean cutpoint check
failed`. The split loop builds again on both targets.

The joined root run from 631bb77b0 passed the unmodified and
adapted type (78), analyzer (2) and lowering (205, three ignored)
suites. It also rejected 41 lead binding suppressions. The isolated
group reruns are pending.

The first full check passed 482 tests per native, sanitizer and
Pilot arm, then stopped at directed edit 75 with `[LSR0106] call to
ct_ag_msg has 6 argument(s), expected 7`. The replacement had lost
the code argument when its match was narrowed. Restored that
argument so the mutation changes just the separator. Each of the
remaining 88 variants compiled and failed by output comparison in
a focused Wasm replay.

The resource audit then exposed three gaps. A non-route keep flag
and a derive reading a parameter before a state read now reject all
three changes. The 626 sampled edits yielded 612 refusals, two
Wasm timeouts and 12 equivalents after replay. The first audit
subsets exited with `AssertionError` on their survivor sets. The
[audit](holes/oracle/mutation-audit.tsv) separates timeouts, and
[the ledger](holes/mutation-survivors.tsv) gives each equivalence
argument. With the final phase ordering the scratch harness matched
2,825 observations and a million generated comparisons, including
every inserted byte and deeply nested fields. The final replay follows.

## Holes at rung 3

Compiler 335a4d45 passed 2,825 observations and
487 tests on each native, sanitizer, Pilot and Wasm run. All
160 directed faults failed a comparison. Native proof approved
337 sites and kept 332 checks. One million generated
iterations compared 16 exports. The application detected all 16
suppressions over 2,825 observations. The original and adapted
builds agreed on 78 type tests and two analyzer tests. Of 626
sampled mutations, 612 failed checks, 2 timed out in Wasm and
12 were equivalent. See [evidence](holes/evidence.json),
[audit](holes/oracle/mutation-audit.tsv) and [measurements](holes/research.md).

The twelve-group native and Wasm links each approved 7,819 sites
and retained 7,069 checks. Direct Wasm matched 49,604 observations.
The public refinement exercise accepted two and refused sixteen.
The shadowed scope pass improved by 17.61% in isolation. Parsing
regressed by 153.22%, the isolated checker by 25.09% and the joined
checker by 188.80%. Retain shipping Rust.

The offline repository gate before 8fbe11457 passed its budgets
check. It then logged `caps tests: spawnSync ... ETIMEDOUT`,
`issues: spawnSync ... ETIMEDOUT` and `LLP references and metadata:
spawnSync python3 ETIMEDOUT`, followed by `4 check(s) failed in
60.04s`. Individual checks pending. The lead now owns the driver.

The four checks from the timed-out gate passed separately. The
budget suite inspected seven categories and the caps tests passed
22/22. Issue format passed. Reference validation checked 328 LLP
documents and 2,169 references across 49,242 files, with zero errors
or unchecked references. A twelve-group archive with all Rust files
removed built native and Wasm, both with 7,819 approved sites and
7,069 retained checks.

## Driver scope

The first two driver exports build on both targets. Native proof
approved 121 sites and retained 111 checks. The Rust scope harness
matched 966 observations through the adapter, including repeated
write sites, empty regions and rebasing item and bound references.
The next work covers signatures, type predicates and inference.

## Update 6 and shared ownership

The earlier combined runs ended when the lane was redirected.
`ct-root12.log` ends at `Running group calls` after checks passed.
`ct-root13.log` records 78 types, 2 analyze and 205 lower passes
(3 ignored), then `Running group events`. `ct-root14.log` ends at
`literals` after `diagnostics Wasm 12`. None is evidence for all
groups on the current pin. The 30 lines of surface arguments, 50
of frames and 59 of the sink were reopened for retained Rust state.
Counts by seam overlap. See [the register](SEAMS.tsv).

On 335a4d45 the joined native and Wasm builds include the driver.
Each approved 7,885 sites and retained 7,142 checks. Joined Wasm
replayed 50,570 vectors. All four sibling type tests passed on
native O3, ASan/UBSan, Pilot and Wasm. A million generated surface
payloads matched the original module, alongside a million generated
URL and literal cases. The direct public application comparison
caught 42 skipped calls. The mixed diagnostic workload regressed
by 629.83%. See [research.md](research.md) for intervals and memory.
A second application run detected all 42 skips and replacement of
a correct one-row answer with a valid but wrong unit type. The
refinement probe produced the same two accepted and sixteen refused
programs as stock.

The offline repository check reported `caps tests: spawnSync ...
ETIMEDOUT`, `issues: spawnSync ... ETIMEDOUT`, `LLP references
and metadata: spawnSync python3 ETIMEDOUT` and `4 check(s) failed
in 60.02s.` Seven budget categories passed before the deadline.
Separately the caps tests passed 22/22 and issue format passed.

The standalone reference check validated 328 LLP documents and
2,169 references in 49,251 files, with no errors or unchecked
references. [The direct reader](oracle/surface.js) called the
joined Wasm library on all 27 visits from the private Rust trace.
All 337 cumulative results over 22 sites reproduced the first
agreed argument bytes or the absence of a value after conflict.
The script encodes projected rows and compares the entire byte
sequence for each answer. It never parses the input payload.

The driver generator exercised both scope exports on every one of
1,000,000 branches. Rust and K agreed on lookups, captured write
sites, action flags, region depth and the component name. The frame
prototype initially failed verification on a projected edit
(LSR0105 and LSR1003). With distinct metadata and type loans the
single binding test passed on O3, ASan/UBSan and Pilot in scratch.
This does not promote the frame row.

## Downstream requirements on 335a4d45

When the lane switched to the lower and CLI requests, the earlier
root run had passed strings and reached `rejected tagged` under
placeholder. The benchmark had replayed through data and the joined
gate had built native. No completed result is claimed for those
interrupted runs. The first type-row sweep rejected 34 of 40 changes,
the surface sweep 33 of 40, with no timeouts. The added exact-end
and malformed-store cases rejected fourteen directed variants,
including both possible comparison edits on a single line. The two
unmodified controls passed. Three equivalent changes remain in the
[survivor table](mutation-survivors.tsv). The first inferred-type
fixture triggered LSR1003 by changing its input after lending the
empty prefix. Initializing before borrowing resolved it.

The new inferred type store passed both native tests under optimization,
sanitizers and Pilot and both tests on Wasm. The Wasm build approved
42 sites and retained 28 checks. The request covers eight lower files
with 5,790 lines. Their adoption is the lower lead's decision.

`shared/lexical.lsrk` and the enlarged type tests each passed three
tests under native O3, ASan/UBSan, Pilot and Wasm. Wasm approved
47 of 90 sites for lexical scopes and 44 of 72 for inferred types.
The initial inferred sweep left eight changes in the checks for
capacity, invalid tags, generations and incomplete edges. The
additional test supplies each case.

The updated inference tests rejected all 40 seeded changes on
335a4d45 without timeouts. The first checked-file tests passed twice
per target (two tests on each native arm and two on Wasm). The Wasm
build approved 87 sites and retained 41. These are publication and
lifetime tests, independent of the unfinished checker driver.

The checked shape test passed all three native arms and Wasm, with
137 sites approved and 83 retained on Wasm. A malformed parent
that referred to itself produced two nonterminating lexical mutants
in the first sweep. One relaxed the descending check and the next
removed it. I stopped those cases and the first sweep at case 12
(exit 143). Neither is a passing rejection. The reader now bounds
the walk by the number of frames as well as checking each parent.
The published signature and layouts are unchanged.

For `08b8819ec6`, `./check.sh joined` passed. On both targets Lean
approved 7,919 sites and kept 7,170 checks. Direct Wasm replay
covered 50,570 group vectors plus 337 surface answers. The paired
applications matched one million generated cases per entry, two
accepted and sixteen refused refinement programs, 78 types tests,
two analyzer tests and 205 lower tests with three ignored. The
check detected 42 suppressed bindings and a substituted type, and
rejected all fourteen boundary variants. This result covers the
joined application. The separate all-group run was interrupted.

The ternary recorder passed two sibling tests on native O3,
ASan/UBSan, Pilot and Wasm (44 sites approved and 40 retained on
Wasm). The five entries in the downstream request list count 13
distinct consumer files. No consumer adoption is claimed.

The [joined results](oracle/shared-results.json) link each tested
revision to its input hashes, compiler, target checks, replay totals
and Cargo results. On `16ea288451` and `02ba75201f`, the scope
and checked-file revisions passed the same joined comparisons as
`08b8819ec6`. Each passed 285 tests with three ignored. The first
approved 7,962 sites and kept 7,212 on each target. The second
approved 8,049 and kept 7,253. All three checks detected every
skipped lead call and the wrong type substitution.

The current surface reader also passed the 136 diagnostic and surface
vectors independently under native O3, sanitizers, Pilot and Wasm.
It holds no input `Vec<Ty>`. Every lookup uses the K index and a
first successful read projects K's bytes into the immutable public
slice. These results close `surface_arguments.rs` at rung 3. They
do not close `frame.rs` or `sink.rs`.

The first checked-file, field and ternary sweeps respectively
reported 32, 29 and 32 refusals in 40 seeded changes, with no timeouts.
After bounding the lexical walk, 37 changes were refused. The
remaining three exposed gaps in directory consistency tests. With
those tests the rerun refused 40 of 40. The current tests for
scopes (4), checked expressions (3), ordered fields (2), ternaries
(4) and the [combined consumer](shared/test_handoff.lsrk) (1)
passed on O3, ASan/UBSan, Pilot and Wasm. The handoff build approved
260 sites and retained 193 on Wasm.

On `64aa8c1785` the ordered field addition passed the same joined
gate. Lean approved 8,102 sites and kept 7,295 checks on each target.
The revised checks refused all 40 checked-file mutations and 39
of the 40 shape mutations. The remaining change weakens the input
contract for `ct_shape_edit` on an undersized loan.

I matched the [test names](driver/oracle/test-replay.json) in the
stock and joined logs for `08b8819ec6`, `16ea288451` and
`02ba75201f` and compared each test file byte for byte. Both files
ran unchanged, with 29 scope and three page successes in each
application. These 32 cases are included in the 78 types tests.
The joined and driver checks now require each case to pass exactly
once on each side. The test files count as replayed. The remaining
Rust implementation in `lib.rs` stays partial.

The frame scratch trial passed 176 vectors in 25 tests per arm,
25 on Wasm, 17 directed changes and a native graph with 185 sites
approved and 164 retained. Its separate `rustc --test` invocation
reported `environment variable CARGO_MANIFEST_DIR not defined at
compile time`. Supplying that value revealed `requires panic
strategy abort which is incompatible with this crate's strategy of
unwind` on fifteen dependencies. These attempts do not count as
scope test results for the new frame.

## Driver replay on 335a4d45

[Driver evidence](driver/evidence.json) records 966 scope and stack
vectors, 161 tests per native arm, 161 Wasm tests, 28 rejected
changes and one million generated cases per entry. Skipping either
binding changed the observations. The native graph approved 121
sites and retained 111. The Wasm test graph approved 1,103 and
retained 115. The standalone driver ran 78 types and two analyzer
tests unchanged and checked the two original test files again.
This advances the partial driver to rung 3 for the scope and stack
operations only. Rust still performs inference, declaration checks
and publication of the final application.

On `fc50e3f4b4` the ternary revision completed the fifth joined
check. Both targets approved 8,177 sites and retained 7,304. The
[per-commit results](oracle/shared-results.json) cover the five
requested publications in order. The last one still matched 50,570
group vectors, 337 surface answers, one million cases per generated
entry and all 285 active Cargo tests. Three lower tests were ignored.
The updated ternary sweep refused all 40 changes. The surface
payload reader on its own refused 37 of 40.

To distinguish a contract from an in-body check, a separate negative
test calls `ct_shape_edit` with a two-word directory. The first
fixture failed with LSR0107 and LSR0109 because I supplied three
named arguments out of declaration order. In order, the clean call
trapped on the precondition on all three native arms. Weakening the
contract let the call return normally. The same negative test for
`ct_type_find` now requires a precondition failure before any row
read. Both clean probes passed their trap checks. Neither is a
positive K test.

The isolated frame run with Cargo's unwind-compatible dependencies
passed all 29 unmodified scope cases, with 16 other tests filtered
out. The new refusal and hole projections each passed their first
test on all three arms and Wasm. The diagnostics scratch copy first
reported `FileNotFoundError: vendor/num/decimal.lsrk`. Copying the
complete vendor inputs restored the diagnostics tests, which
passed under all three arms and on Wasm.

## Frame and consumer verification

The [frame run](oracle/frame-joined.json) at `482d99ca8e` passed
on both targets with 8,194 sites approved and 7,321 retained. The
million-case comparison includes initial and edited bindings and a
retained clone. All 44 suppressed calls and two substituted types
were detected. The joined application passed 78 types, two analyzer
and 205 lower tests with three ignored. The 29 scope cases and three
page cases are included. Frame ownership is complete at rung 3.

The surface sweep refused all 40 changes. The first frame sweep
refused 37 of 40. Two remaining conditions follow from the earlier
capacity and length checks. A new test isolates a malformed frame
header from a malformed payload. The five downstream files now
refuse [all 200 seeded changes](oracle/shared-mutations.json),
including the weaker shape precondition. No change timed out in
those five final sweeps.

The offline repository gate at `4900e63137` reported `caps tests:
spawnSync node ETIMEDOUT`, `issues: spawnSync node ETIMEDOUT`,
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`4 check(s) failed in 60.10s`. Its budget check finished. A separate
sink build produced LSR0203 for omitted direct imports of
`CtRefusalRow` and `CtHoleEntry`. The concatenated replay did
not expose that error. Both imports have been restored.

After restoring both direct record imports, the standalone sink
built five modules at O3. Lean approved 182 of 302 sites. Both
projection tests passed on each native arm and Wasm, as did the
136 diagnostic and surface vectors.

The driver benchmark found a median paired slowdown of 159.75%
per branch and 5.25% per full component check. The K adapter used
34 allocations and 3,564 bytes per branch against 15 and 992 in
Rust. See [research.md](research.md) for both allocation results,
paired intervals and the observed warmup and sampling procedure.
Keep shipping Rust.

The standalone repository checks passed after the aggregate timeout.
All seven budget categories were within cap, all 22 budget tests
passed, issue format passed and ref-check found zero errors and
zero unchecked references in 328 documents, 2,233 references and
54,247 files.

The type-row rerun refused 38 of 40 mutations, including the
weakened row precondition. The two remaining edits follow from
the reader's established loop bounds. The frame rerun also refused
38 of 40. The [survivor reasons](mutation-survivors.tsv) cover
both. The initial sink rerun refused 36 of 40. A new test checks
invalid keep state, a long candidate, a four-word empty hole
payload and each coordinate in a lower-bound hit. The revised
diagnostic replay passed on all three arms and Wasm.

The catalog's public function parameter initially failed with
`LSR0105 function parameters require a private function`, followed
by LSR0102 and LSR0203 in the reader. The standard style operation
now selects a private named K predicate. Its test passed once per
native arm and once on Wasm with 93 sites approved and 23 retained.

## Persistent diagnostic stores and shared data

On `e9cec2c9c1` the [joined sink](oracle/sink-joined.json) passed.
Lean approved 8,295 sites and retained 7,378 on both targets. The
generated comparison covered one million inputs each for the prior
entries, the cloned frame and the diagnostic stores. It caught all
49 skipped bindings and both substituted type outputs. The 78 types,
two analyzer and 205 active lower tests passed with the same three
ignores. The original test files matched again. This closes
`sink.rs` at rung 3. Only `lib.rs` remains partial.

The initial catalog sweep refused 35 changes. An empty directory
added coverage of exact-fit loans and the rerun refused all 40.
The first signature sweep refused 37 of 40. A changed early range,
a corrupt arity and the empty map are now exercised. Refusals and
holes first refused 32 and 38 of 40. The first sink rerun still
accepted the invalid keep state change because the candidate itself
was malformed. A valid candidate now isolates that check.

Local merge `27b10b0607` brought in `3dfd1fda9d`. Compiler Update
6 remains at 335a4d45. The syntax document and occurrence modules
were copied byte for byte. The existing syntax schema, Plan source
predicates and route table, API and runner still match the providers.
See [NEEDS.md](NEEDS.md) for the remaining cross-crate inputs.

The first joined catalog check at `0688b4e4c9` reached 78 types,
2 analyze and 205 lower tests with 3 ignored. It ended at
`oracle/run.py:206` with `assert sha(Path(laser))==report["compiler_sha256"]`
and `AssertionError` during the compiler rollout from `335a4d45` to
`3214567e`. The runner discarded the mixed result.
The first full run at `04caa89941` stopped before compilation with
`ValueError: duplicate CtSignature in shared.lsrk and shared/signatures.lsrk`.
The single-file assembler now qualifies the row returned by the
reader. Both published module names and field lists stay intact.

## Current mutation ledger

[The audit](oracle/mutation-audit.tsv) covers ten lead files and
ten shared modules. Of 800 seeded changes, 786 were refused, two
exceeded the Wasm time limit and 12 have
[equivalence arguments](mutation-survivors.tsv). A timeout earns
no refusal. All 200 changes across the five requested downstream
modules were refused. The strengthened sink and signature probes
now reject 40 of 40 each. The hole store rejected 39, and the
refusal buffer rejected 38. The three changes left in these two
files write back the same data or exercise an unreachable failure.

The unchanged frames, literals, placeholder, records, shadows,
strings and URL results are retained from `378c10b8`. The changed
frame, surface, payload, five downstream modules and catalog
ran on `335a4d45`. Sink and hole storage straddled the rollout
from `335a4d45` to `3214567e`. Refusals and signatures ran on
`3214567e`. The mutation suite measures test sensitivity. The
joined and full checks separately require a single compiler hash.
The ledger was reconstructed from the final per-file TSVs and
checked against every survivor key by `oracle/audit.py`.

## Clean K build on 3214567e

At `128b5efba4` the build used a fresh archive with every Rust file
removed. With `RUST_TREE`, `EXACT3_BASE`, `LANE_ROOT` and `KPORT`
unset, `./check.sh build` produced the standalone libraries and
the joined native and Wasm artifacts. Lean approved 8,446 sites and
retained 7,432 checks on each joined target. The matching replay
passed 50,570 Wasm vectors, 337 surface answers and 33 shared tests on
each of native O3, sanitizers, Pilot and Wasm. It rejected short
loans, 14 type-boundary faults and checked 40 schema records with
153 fields. Test inputs include distinct original occurrences at
the same coordinates with a common expanded body.

## Compiler update 7

Merged `e8e8008207` locally at `f4f4daf10c` and read Update 7.
The pin is `3214567e49a7c269f30b969994aa3e2fde1541a2`.
Each of 27 test call sites in the lead and group runners names
exactly one file. The shared runner now checks the version 2 report
against that path, the complete entry, all individual test states
and counts, exit status and `ok`. A timeout, rejected entry or
missing test cannot satisfy a negative test. Native runs can take
up to an hour on this host. The archived `128b5efba4` runs started
before this additional validation, on the same compiler.

An independent exercise of the new report checks passed the document
test and recognized the two intended short-loan failures and all
14 type-boundary faults. It rejected seven bad reports covering a
missing entry, an invalidation, a wrong path, a skipped test, a
rejected entry, an entry error and an unexpected pass.

A local array of two imported `CtComponentTypes` records survived
cross-module editing on O3, sanitizers and Pilot. The first Wasm
probe failed with `Error: no test exports` because its name lacked
the `test_ct_` prefix the Node runner selects. Using that prefix,
one test passed on each arm and Wasm. Lean approved four of four
sites on both targets. No production K source changed in that probe.

The [catalog rerun](oracle/catalog-joined.json) at `0688b4e4c9`
passed on a single Update 7 compiler. Lean approved 8,395 sites
and retained 7,392 on both targets. The runner checked 50,570
Wasm vectors, 337 surface answers, 14 directed type faults and
one million generated inputs per entry. Every one of 49 skipped
calls and both substituted types changed the result. The Cargo
suites passed 78 types, two analyzer and 205 lower cases, with
the same three lower ignores. The replay ledger includes 29
scope and three page cases.

## Checked declarations and end-to-end measurements

The [joined run](oracle/signatures-joined.json) at `128b5efba4`
passed on `3214567e`. All 33 shared tests passed on each target
and 50,570 vector results and 337 surface answers matched in
Wasm. The generated comparisons covered a million inputs per
entry for URLs, literals, surface arguments, frames and diagnostics.
The checker matched two accepted and 16 refused refinement programs.
All 49 skipped calls and both wrong type projections were caught.
All 78 types, two analyzer and 205 active lower tests passed, including
29 scope and three page cases. Three lower tests stayed ignored.

The updated [paired lead run](oracle/bench-lead-update7.txt)
showed a slowdown on every primary workload. The median changes
were +71.29% for a prepared frame query, +184.95% for diagnostics
and +82.26% for the 32-state, 16-action checker with ten lead replacements.
Requested bytes on that checker rose from 166,300 to 250,456.
See [research.md](research.md) for the ten confidence intervals,
allocation counts, measurement boundaries and reasons to keep Rust.

The offline repository gate at `f36d82c248` passed all seven budget
categories, then printed `caps tests: spawnSync node ETIMEDOUT`,
`issues: spawnSync node ETIMEDOUT` and `LLP references and metadata:
spawnSync python3 ETIMEDOUT`. The final output was `Gate exceeded
its 60-second budget.` and `4 check(s) failed in 60.10s.`

The individual commands in that repository gate subsequently
passed. All seven budget categories were within cap, 22 of 22
budget tests passed and the issue format was valid. Reference
checking found no errors or unchecked references across 337 LLP
documents, 2,288 references and 58,272 files.

The [joined performance run](oracle/bench-joined-update7.txt)
compared all installed groups at once. The 32-state, 16-action checker was
211.16% slower, with a paired 95% interval of +207.70% to +330.38%.
The hole checker was 193.68% slower (+189.54% to +199.77%).
The counts of requested allocation bytes for actions were 166,300
in Rust and 675,061 through K. For four hole checks they were
189,864 and 842,860. These comparisons do not support adoption.

## Consumer handoff verification

The [vendor table](EXPORTS.md) lists the five requests in the
order received, with both files for lower's checked shape reader.
The [seam inventory](SEAMS.tsv) matches the requested counts using
the consumers' own file ledgers. The 13 distinct original paths
account for 11,145 lines by that convention. Counting newline
characters plus one as in the types inventory gives 11,149.
Neither count measures adoption. Both consumers have since added
paths to their own inventories.

A fresh directory with just the five published modules and their
six test files passed all 17 tests on O3, sanitizers, Pilot and
Wasm. Each module hash matched the joined signature evidence.
The three type, four lexical, three checked expression, two ordered
shape and four ternary tests exercise the individual readers. The
last test uses all five modules on one generation.

The full run from `128b5efba4` also passed 1,715 lead vectors
in 238 tests on each arm and Wasm, all 137 directed changes and
the Unicode whitespace comparison over 1,112,064 scalar values.
The lead alone and all groups joined each passed the same 285
active Cargo cases, with three lower tests ignored. The independent
group builds are a separate part of the full check.

## Publishing actual checked files

The first standalone Rust link failed with `Not an int attribute`
when the platform linker read LLVM 23 bitcode with LLVM 21.
Using the reference runner's `-Clto=thin` resolved it. A test
borrowed `b` for an empty slice while editing `b`, giving LSR1003
on lines 34 and 39. Giving the empty input its own loan fixed it.
The producer passed three tests per native arm and Wasm. The host
linked to shipping `check_all` and `check_all_expanded` produced
four successes, 14 expression rows, one impure expression,
two external calls with failed direct inference and one refusal.
The expanded case included state lifted from a child. The adapter
does not replace the Rust expansion and driver. `lib.rs` remains
partial while those services are required.

### Scope and advice publication

The requested interfaces now have entries in [EXPORTS.md](EXPORTS.md)
and [SEAMS.tsv](SEAMS.tsv). Their 5,542 CLI, 4,242 lower and 721
analyzer lines are downstream inventory. They do not count toward
the 26,723 lines here. The [CLI run](oracle/publish-joined.json)
matched the checker and the joined projection, detected all four
single-operation skips, passed 50,570 Wasm comparisons and 337
surface answers, and passed 78 type, two analyzer and 205 lower
cases. Three lower cases were ignored. A 38/40 first mutation
run accepted a reset on invalid input and excess metadata. The
retest rejected all 40 after checking both conditions.

The extended standalone fixture checks 24 expression rows across
four accepted files, two impure occurrences, two external calls,
two failed direct inferences and the source site of a refusal.
A separate expanded loop adds 13 sites. The receiver and field
display as `ResultRow` and `number`. The first loop assertion
reported `left (0, 1), right (2, 1)` because the raw item name
had been renamed. Reading the expanded binder fixed the oracle.
The first advice build reported LSR0002 on the reserved parameter
`out`. Renaming it to `answer` fixed compilation. Three scope
tests and two advice tests passed on native O3, ASan/UBSan,
Pilot and Wasm. Six undersized loans failed at the expected
operation on all three native test arms. The first component
mutation pass caught 28 of 40. The follow-up checks include
short loans, overflowing counts, declaration collisions,
conflicting types, invalid names and the absence of partial edits.

The [lower run](oracle/component-joined.json) passed 38 shared
tests per target. Native and Wasm Lean each approved 8,558 sites
and retained 7,495 checks. The checker projections matched in
both builds. Removing any of nine publication operations changed
the observable result. The 285 unmodified Cargo cases agreed with
stock, with three ignored lower tests. This run predates the
additional tests for short buffers and computed misses. The
second mutation pass caught 39 of 40. A named lookup would
catch a stale frame later, masking a weakened guard. Four new
probes exercise absent computed operands, which have no fallback
name to resolve.

### Component scope in the joined checker

The [advice run](oracle/advice-joined.json) at `8e9a05b564` used
the K directory in the checker's `Types::component_scope` method.
All 285 unmodified Cargo tests passed, with three ignored lower
cases. Native and Wasm Lean each approved 8,601 sites and retained
7,515 checks. The run passed 41 shared tests per target, 50,570
Wasm observations and 337 surface answers. Both producers gave
identical output for the live expansion and shadowing cases,
including the loop and computed receiver. The gate detected all
13 producer skips, 54 suppressed lead calls and three substituted
rows, including a slot changed to a derive. The first advice
mutation sweep caught 33 of 40. Added tests cover minimal loans,
a missing declaration type, counts beyond the display buffer,
a missing display row and a valid result ending at capacity.
All three advice tests then passed on native O3, ASan/UBSan,
Pilot and Wasm. The third component sweep rejected 40 of 40.

The independent run of `128b5efba4` passed algebra, events, routes
and collections. A Node invocation testing a data fault slept for
about ten minutes after producing a refusal. Repeating that exact
Wasm file produced `AssertionError [ERR_ASSERTION]: json vector
559` with `73 !== 71`. Stopping the stuck process let its parent
continue. Treat this run as historical. The new runner retries a
timed-out negative Wasm probe once and requires the expected
assertion and vector. A second timeout fails the check.

### Driver baseline at c39ad7fc89

The [paired measurements](oracle/bench-producer-update7.txt) include
the checker continuation, operand rules and component directory.
Each arm ran 64 checks per sample for 21 samples. The table gives
median microseconds per check and the median of the paired changes
with a 95% bootstrap interval. The allocation pass counts requested
bytes per check.

| Program | Stock | Stock control | Joined | Paired change | Stock allocations / bytes | Joined allocations / bytes |
|---|---:|---:|---:|---:|---:|---:|
| 32 states, 16 actions | 45.93 | 45.99 | 193.49 | +350.88% [+318.03, +460.40] | 1,732 / 166,300 | 7,655 / 686,651 |
| 13 published expressions | 20.95 | 21.48 | 67.49 | +221.86% [+218.27, +246.78] | 709 / 44,230 | 2,545 / 207,970 |

The independent data replay also passed on update 7 with 1,335
vectors and 88 refused directed faults. The advice rerun rejected
39 of 40. Changing `>` to `>=` at the exact end of the display loan
gives the same answer for both zero and positive lengths. See
[the survivor ledger](mutation-survivors.tsv) for that case and
the redundant assignment at the end of selective expansion.

The [seeded audit](oracle/mutation-audit.tsv) now covers 25 lead
and shared modules. Of 1,000 seeded changes 984 failed a check,
14 have equivalent behavior and two exceeded the execution budget.
The operator tests refused 40 of 40. The checker tests refused
39 of 40. The timeout cases in placeholder and records still carry
no credit.

### Declaration and value services

The initial value run at `cae5a78748` passed the K builds and
Wasm replay. Rust then reported `error: missing documentation for
a method` twice and `error: missing documentation for a function`
in `ct_value_services.rs` on `is_string`, `is_complete` and
`ascribe`. Added the public method documentation and the
declaration service documentation. The missing-docs lint stays on.
The first declaration test used Rust integer suffixes. K reported
`K line 17: a number cannot touch a name`. Explicit `as_u64`
conversions passed. All four value and three declaration tests
passed native O3, ASan/UBSan, Pilot and Wasm. The new checks cover
64 declaration count combinations, 24 collision outcomes, every
type tag and all short message loans. The corresponding seeded
runs rejected 40 and 39 changes. The remaining change is equivalent
at the publication cursor. Checks also passed separately on update
7 with 5,042 vectors and 94 rejected faults.

The benchmark archive at `e0e89d9387` also preceded the documentation
fix. Rust reported `error: missing documentation for a method` twice
and `error: missing documentation for a function` twice, including
`check_declarations`. That run produced no samples. The adapter
documentation landed in `648342fefb`.

The two expression tests and three name and member tests passed
on native O3, ASan/UBSan, Pilot and Wasm. The expression matrix
covers 24 syntax tags, 13 child types and both list tracking modes.
The expression suite rejected 40 of 40 seeded changes. The
independent calls run passed 7,630 vectors and 138 directed faults.
The superseded full run of `128b5efba4` was stopped during patterns.
Its `faults36.wasm` Node probe had spent over six minutes sleeping.
Only the seven groups with a completed check count from that run.

The isolated retry of the patterns probe returned `AssertionError
[ERR_ASSERTION]: property vector 1706`, `8 !== 0`. This is a fault
rejection only. Both source signature tests passed native O3,
ASan/UBSan, Pilot and Wasm. The name lookup sweep refused 39 of 40.
At exactly the size of the suffix, no prefix can fit even with an
empty name. Both programs return the same refusal before writing.

The [declaration integration](oracle/decl-joined.json) at `648342fefb`
passed 53 shared tests per target and the 50,570 joined Wasm
observations. Lean approved 8,662 sites with 7,533 retained on
both targets. Stock and joined Cargo passed the same 78 type,
two analyzer and 205 lower tests, with three lower tests ignored.
The suite detected 66 suppressed calls, five substituted results,
13 publication skips and all 14 type boundary changes. Refinement
agreed on two successes and 16 refusals. All 29 scope and three
page tests were matched by case name and outcome.

The first source use audit refused 38 changes. A signed flag on
`base_digits` is inert because the count was widened from u32 to
u64. A stricter capacity comparison did change the answer for an
empty source name. The added test asks for exactly enough bytes
to display the two arities and no bytes for a name.

### Driver through source signatures

Commit `782c1f8dc1` adds the exact-capacity source probe to
`d6d4547cef`. All three tests passed on native O3, ASan/UBSan,
Pilot and Wasm. They now refuse the stricter capacity check. The
signed digit switch is the only equivalent change in this file.
The [latest audit](oracle/mutation-audit.tsv) across all 30 lead
and shared modules refused 1,181 of 1,200 changes, including a
fresh sweep of the operand writer after it became public. There
are 17 [equivalent changes](mutation-survivors.tsv). The two older
over-budget runs still count as inconclusive.

The full run at `c39ad7fc89` passed the lead and joined Cargo
comparisons, the one-million-input checks and all 64 suppression
and substitution probes. I stopped its duplicate group rerun after
that point. A build of `d6d4547cef` was restarted before replay so
the full run would include the exact-capacity test. Neither of these
runs supplied root evidence.

The [driver benchmark](oracle/bench-driver-update7.txt) at
`d6d4547cef` includes all production changes. The historical
workload name `joined-checker-actions-32` counts 32 state slots,
with 16 actions writing two slots each. The table shows median
microseconds, paired changes with 95% bootstrap intervals, and
separate allocation passes.

| Program | Stock | Stock control | Joined | Paired change | Stock allocations / bytes | Joined allocations / bytes |
|---|---:|---:|---:|---:|---:|---:|
| 32 states, 16 actions | 46.69 | 46.61 | 213.42 | +306.72% [+259.78, +320.09] | 1,732 / 166,300 | 7,662 / 687,559 |
| 13 published expressions | 21.40 | 21.53 | 68.11 | +225.34% [+215.23, +238.05] | 709 / 44,230 | 2,552 / 208,121 |

The duplicate Rust arms changed by −0.30% [−2.73, +29.18] and
−0.36% [−0.74, +0.56]. Even with this machine's contention the
paired results rule out parity. Keep shipping Rust.

### Allocation experiment

The [profile](oracle/driver-allocations.txt) reproduced the measured
heap totals. Early profiler builds reported `error[E0463]: can't
find crate for contract_syntax`, `exact_plan` and `exact_route`.
The tool now asks offline Cargo for the dependency paths and
checks the six archives against the ones used by the benchmark.
The [stack trial](oracle/driver-stack-trial.txt) reduced requested
bytes by 38.41% for checking and 28.16% for publication. Compared
with the existing adapter the timing changes were −4.94% [−11.81,
+4.75] and −2.95% [−11.48, −1.19]. Both still regress against
Rust. Keep the alternative in the experiment only. The 512 bytes
of initial local buffers per request need a stack-depth study.

### Joined driver at 782c1f8dc1

Both Lean builds approved 8,714 sites and retained 7,562 checks.
The [clean K build](oracle/driver-build.json) used no Rust source
files or existing compiler cache. The assembled K source, Wasm
module, native archive and generated bindings matched the full
run byte for byte. This demonstrates a reproducible K build.
The integrated checker still needs Rust objects and services.

The driver passed 61 shared tests per target. The Wasm replay
matched 50,570 group observations and 337 surface answers.
The two Cargo overlays each agreed with stock on 78 type cases,
two analyzer cases and 205 lower cases, with three ignored.
The joined run matched the 29 scope and three page cases. It
detected 74 suppressed calls, five substituted results and 13
producer skips. Refinements matched on two successes and 16
refusals. The generated probes ran one million inputs per entry.
The independent group rerun follows the joined checks.

### Plan, route and expansion inputs

The [joined provider run](inputs/providers-evidence.json) at
ce0eb1f97e matched 50,570 Wasm observations. Lean approved 8,813
sites per target and retained 7,595 checks. The Rust and K overlays
agreed on 78 type, two analyzer and 205 lower tests with three
ignored. This includes all 29 scope and three page cases. All
80 suppressed calls, five substituted answers and 13 skipped
publication steps changed the result. Two refinement programs
passed and 16 were refused. Generated probes ran a million cases
per entry. The first overlay build rejected `for &entry` with
`expected Stdlib, found &_`. The array yields owned values.

The [direct tests](inputs/input-evidence.json) at b773d47d20
passed 67 cases on optimized native, sanitizers, Pilot and Wasm,
including all 63 signatures. Each target approved 1,283 sites
and retained 268 checks. An inline loop with an inline if failed
with `use an explicit return, binding or assignment`. Splitting
the statements fixed it. The first fixture failed on signature
30 because formatNumber's currency type uses 199 bytes. A
256-byte fixture now checks exact and one-byte-short outputs.

The [syntax checks](inputs/expansion-evidence.json) at d249d33951
passed 15 tests on the same targets. The entry module approved
16 sites and retained seven. Eight cases compare successful
expansion facts. Three require an unpublished unsupported result
for unknown, recursive and stateful uses. The four remaining tests
cover invalid modes, empty selection and capacity. The first
Rust link failed with `could not parse bitcode object file` until
the oracle used the workspace's thin LTO setting. The initial K
imports failed LSR0203. Repeated child cases 5–7 returned 2 during
normalization with a 2,048-word loan. The 4,096-word version and
the stack and Lean failures are documented in BLOCKERS.md.

This is supplemental evidence. The Rust checker still holds
recursive objects, syntax and scope loans. General expansion,
refusal recovery and hygiene remain open. The provider comparisons
do not change the coverage totals or justify replacing Rust.

### Checker continuation and input audit

The provider experiment now includes the K stack for
`infer_recording_ternaries`. On the stock and joined binaries all
40 observations agreed, including entries left absent by a child
error, an explicit failure on the current node, scope shadowing
and a tree with 129 recorded results. The first build rejected the
included public function for missing documentation. The follow-up
attached the comment to the function.

Of [143 seeded changes](inputs/audit.tsv), 127 failed completed
test runs and 10 were rejected by the compiler before execution.
Six [equivalent changes](inputs/mutation-survivors.tsv) survived.
An earlier route test passed a route name to an invalid namespace.
The mutation still missed that name. Using a declared parameter
exposed the difference. The repeated route audit caught it. The
separate lead and shared audit accounts for another 1,200 changes.

The Rust-free [input build](inputs/build.json) matched the joined
source, native archive, Wasm image and ABI bindings. The
[paired comparison](oracle/bench-branches-update7.txt) regressed
by 185.54% on 128 nested ternaries, 329.39% on checker actions
and 331.53% on publication. The intervals, allocation costs and
scope of the tests are in research.md. Retain Rust.

The final [provider gate](inputs/providers-evidence.json) at
04ec24d992 supersedes the earlier Plan and route run. It detected
81 suppressed bindings and five substitutions, matched the same
50,570 Wasm observations, 13 producer omissions and 18 refinement
cases, and passed all 285 active Cargo cases with three ignored.
Lean approved 8,827 sites per target and retained 7,597 checks.
The [direct gate](inputs/input-evidence.json) at a6ccf95e96 now
passes 68 tests per target, including private stack transitions,
with 1,320 approved and 273 retained sites. The root check invokes
these gates and expansion before the original full run. They were
run separately here while the original group rerun was in flight.


### Independent rerun completed at 20:03 Pacific

The [full gate](evidence.json) on 782c1f8dc1 finished with exit
zero. All 12 independent groups passed in order. Their 50,570
vectors, 8,576 tests and 1,307 directed mutations combine with
1,715 vectors, 238 tests and 137 mutations from the lead. The
61 shared tests and supplemental provider tests are separate.
The joined Wasm observations reuse the same group vectors. Each
Cargo overlay matched 285 active tests with three ignored. No
test count here sums repeated runs of those tests.

The aggregate evidence and 12 group files matched the compiler
binary, pin, Rust inputs, production K hashes, group scripts,
coverage hashes and recorded inventory. The 20:03 local sync
still reported aa4e82d684. The owner of contract-syntax marks
`types_expansion` partial for the 1,497 lines of lib.rs. This
is the only unfinished row. It remains with the driver. There
are no unclaimed groups. The other 12 are done.

The full and supplemental gates recorded snapshot 006. Snapshot
007 changes only the TOML implementation among K modules. All
nine vendored copies here also match 007. The new content check
accepted all nine in a repository and an isolated archive, then
rejected a one-byte change to the scratch text module. No K or
Rust implementation changed in this refresh.

### Audit input verification

The [mutation manifest](inputs/audit-inputs.json) identifies the
compiler pin and binary, full provider files, fixed comparison
vectors, runner and exact assembled test programs. The default
check verifies them and reruns a changed input. The older
1,200-change audit is historical and is not reused by this cache.
Two interrupted trials in the refreshed input sweep needed an
individual replay. The route position comparison was invalidated
after 398 seconds. The harness summary stopped on its missing
survivor. Replaying the same `>=` to `>` change passed all 68
tests, consistent with the provider's own bounds check. Forcing
the stale-lease condition to true timed out at 600 seconds and
the summary rejected that result. Replaying the exact change
failed all 15 expansion tests. The manifest preserves both original
statuses and both replay hashes. Its four entries matched the
independent audit counts and rechecked without a fresh mutation.

### Joined build and import check on December 15

The [import probe](oracle/imports.json) passed 53 record definitions
with 237 fields in two sibling consumers per set. There are 52
distinct names because two modules each declare CtSignature.
All records passed native O3, ASan/UBSan, Pilot and Wasm. The
root gate now includes both sets. The 23 shared interfaces are
published and there are no requests in group NOTES.md files.

The first timing command tried to assign zsh's read-only `status`
before invoking the compiler. The corrected wrapper uses `ret`.
At 613b033643 the expanded graph compiled natively but Wasm
reported `ct.ct_input_ambiguous: Wasm Arena, Pool and Handle values
must stay inside a call`. See BLOCKERS.md for the two-line
reproduction. Staging the two arena services as internal
functions in the flat root fixed the export. No original record,
K function or test vector changed. The four supplemental audit
keys verified without repeating a sweep.

A cold archive of 4082f0746b passed `./check.sh build` in 144.49
seconds. Its 13 groups plus Plan, route, branch and expansion
inputs produced the native library and Wasm module. Lean approved
8,828 sites per target and retained 7,597 checks. This measures
compilation only. The driver coverage and adoption blockers stand.

### Clean integration build on December 15

A new local clone of `port/exact3` at `aa4e82d684f` passed
`./check.sh build` in **181.29 seconds**. The 20:55 Pacific
fetch and merge confirmed the same integration head. Git status
was empty before and after the run. The command started at
20:54:17 Pacific with load averages of 38.41, 42.36 and 53.11.
The timer excludes the checkout and the status checks. The
20-minute limit applies to the build command.

| Source | Seconds | Maximum RSS in bytes | Lean approved per target | Checks retained per target |
|---|---:|---:|---:|---:|
| Integration clone aa4e82d684f | 181.29 | 441,450,496 | 8,601 | 7,515 |
| Lane archive 4082f0746b | 144.49 | 414,793,728 | 8,828 | 7,597 |

Both runs used fresh caches and exited zero. Each built nine
native providers and joined all 13 groups in dependency order
on native and wasm32. Neither run executed tests or built Rust.
The [build record](oracle/fleet-build.json) gives the pins, times,
script and artifact hashes. After timing, `ar -t` read both
libraries and `WebAssembly.validate` accepted both Wasm modules.
The lane graph includes the additional checker inputs described
above. These single runs establish the build budget for each
revision. They do not measure a change in checker performance.

### Repository checks on December 15

The offline `npm run check` with the staged changes in 2e8da6157e
and its retry after the commit both reached the common time limit.
The two runs reported `caps tests: spawnSync …/node ETIMEDOUT`,
`issues: spawnSync …/node ETIMEDOUT` and `LLP references and
metadata: spawnSync python3 ETIMEDOUT`. The last lines were
`Gate exceeded its 60-second budget.` and `4 check(s) failed in
60.04s.` on the first run and `4 check(s) failed in 60.07s.` on
the retry.

All four commands exited zero when run individually. Seven budget
categories passed in 29.48 seconds. All 22 budget tests passed in
23.08 seconds. Issue format passed in 0.12 seconds. Reference
validation took 150.80 seconds for 337 LLP documents and 2,372
references in 66,407 files, with zero errors and zero unchecked.
The repository timer remains a failure. The crate build has its
own 20-minute limit and passed.

### Joined rerun with both import sets

`./check.sh joined` on 7434f78df5 exited zero at 21:07 Pacific.
The 215 production inputs, 12 independent group scripts and their
coverage tables matched the earlier full run. The new runner
checked 40 schema records and 13 service records. Both sets
matched [the standalone import results](oracle/imports.json).
The original joined comparison approved 8,714 sites per target and
retained 7,562 checks. Use the build table above for the larger
graph that includes all four new checker inputs.

The 61 shared tests passed across 22 files. Wasm matched 50,570
group observations and 337 answers over 27 surface visits. The
check rejected 12 short loans, 14 type faults, 13 omitted producer
operations, 74 skipped bindings and five substituted results. It
compared one million cases per generated entry and exercised two
successful refinements and 16 refusals.

Cargo passed 78 contract-types, two contract-analyze and 205
contract-lower tests with three ignored in lower. The driver
replayed 29 scope and three page tests. The four input audit
keys verified again. No production K or fixed vectors changed.
The scratch `joined-evidence.json` has SHA-256
`f18cfb229e3e5f3d88b2dab6ffe8e90185968a78300003a48f39ccc35b4a1eff`.

### Driver audit after the 21:10 Pacific instruction

The instruction names update 4 (9d7587d8). The environment and
compiler-pin both select 3214567e, and Git confirms that update 4
is an ancestor. The local integration head remained aa4e82d684f.
No group was open. Twelve were done and the driver was already
assigned to this lane. The group file assignments are unchanged.
The current checkout matched snapshot 007 on all nine base copies,
including the three entries flagged by the older STALE-BASE list.

The new per-method control for the driver detected all 14 returns
of the original Rust answer by checking which K calls disappeared.
The first index probe failed at one with `invalid frame` instead
of the Rust bounds panic. At 4,294,967,296 the adapter succeeded
and put the binding in frame zero. See [the reproducer](BLOCKERS.md#driver-frame-index-conversion-on-a-64-bit-host-resolved).
The corrected adapter matched the valid case and all five panics.
The driver generator now reports the number of completed comparisons.

I stopped the pre-fix check of 9dfb3af0f6 during the provider step
(`Terminated: 15`, exit 143) and stopped the old provider timing
at the same point. The already completed lead-only comparison uses
the ten lead replacements and does not install the driver. The
earlier driver timings are excluded from the new comparison.

The corrected [driver check](driver/evidence.json) passed 966
vectors, 161 tests per arm and Wasm, 28 rejected directed changes,
two suppressed exports, 14 method substitutions covering 1,066 K
calls and 1,000,000 generated branches. It matched 78 type tests
and two analyzer tests, including all 29 scope and three page cases
in the type suite. No driver K or fixed comparison vector changed.

### New contract-syntax publication and root rerun

The merge at 950aadd1fb included 9103dc16d5. The subsequent
31a620780c merge changed no contract-types file. The first
`./check.sh` at 950aadd1fb reached the provider comparison and
failed after 774.63 seconds with the following output.

```
AssertionError: ['ct_admit_url_scheme timeout', 'ct_component_types_surface_arguments timeout', 'ct_currency_code timeout', 'ct_decl_name timeout', 'ct_decl_next timeout', 'ct_decl_text timeout', 'ct_frame_new timeout', 'ct_frame_push_name timeout', 'ct_frame_retype timeout', 'ct_frame_space timeout', 'ct_operand_error timeout', 'ct_plan_arity timeout']
```

The twelve timed-out substitutions all changed the observed
result or caused the expected candidate failure on replay against
the same control. Their reruns took 0.037–0.191 seconds apiece.
The combined probe now allows 120 seconds per process and still
rejects any timeout. The full command runs unmodified suites before
any new audit work. All four input audit results are mandatory
before it writes evidence.

The first scratch trial of the updated syntax test returned
`expected an existing source file: probe.lsrk`. The generator
returned its count before writing the native probe. Moving the
return after both writes fixed the harness.
The [new expansion evidence](inputs/expansion-evidence.json)
passed 17 tests on native O3, ASan/UBSan, Pilot and Wasm.
Lean approved 34 sites and retained 13 per target. Twelve successful
expansions matched Rust, including five ordered errors across four
cases. One stateful case still requires status 4 with no sealed
result. Four requests cover invalid modes and short storage.
This is an independent source comparison. Rust still expands syntax
in the Cargo checker. No coverage row was promoted.

### New paired timings

All [five timing commands](oracle/bench-driver-audit.txt) completed.
They recorded 27 sets of 21 triples. Recomputing both paired
medians and their bootstrap intervals from every triple matched
the printed summaries. The branch regressed by 107.52% and the
two source expansion cases by 300.81% and 282.24%. The action
checker with only the driver was inconclusive. The full joined
checker regressed on every measured workload. [Research](research.md)
records method, memory, noise and adoption limits. Keep shipping Rust.

### Clean build with checked expansion

A clean archive of dbec54172a passed `./check.sh build` in 181.99
seconds with peak RSS of 415,825,920 bytes. It built nine providers
and joined all 13 groups using empty caches without the Rust tree.
Native and Wasm each approved 8,828 sites and retained 7,597 checks.
The [build record](oracle/fleet-build.json) includes the artifact
hashes under `checked_expansion`. The assembled source matched the
earlier staged build byte for byte. The archive index was readable
and Node validated the Wasm module.

### Refreshed mutation results with checked expansion

The [40 new faults](inputs/expansion-faults.tsv) produced 37 test
failures and one compiler rejection (LSR0105 at line 9 when the
u32 maximum became 4,294,967,296). No fault timed out. The two
[survivors](inputs/mutation-survivors.tsv) preserved the invalid mode
refusal and the provider's generation check. Both ran through the
full set of test arms. The fast Wasm stage or the rejection check
caught all 38 other changes. The old expansion timeout and replay
remain in the history of the manifest at 6b40a7bfbb.

The three other staged programs and fingerprints matched their
existing audit entries. The verified [four-file audit](inputs/audit.tsv)
now accounts for 143 changes, with 127 test failures, ten compiler
rejections and six equivalent changes. These are independent of
the directed mutation counts above.

### Repository checks after the driver changes

At 6b40a7bfbb the offline `npm run check` passed the budgets
and stopped on the same shared time limit.

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.04s.
```

All four commands passed independently. The seven budget categories
took 57.21 seconds and all 22 budget tests took 37.70 seconds.
Issue format passed in 0.38 seconds. The reference checker took
168.31 seconds for 337 LLP documents and 2,475 references in
74,416 files with zero errors or unchecked references. The aggregate
time limit remains unmet.

### Provider rerun on the corrected probe

The first three stages of the full rerun passed. The
[input evidence](inputs/input-evidence.json) covers 68 cases
per arm. The [expansion evidence](inputs/expansion-evidence.json)
matched the earlier 17 cases byte for byte. The joined
[provider check](inputs/providers-evidence.json) approved 8,827
sites and kept 7,597 checks per target. It caught all 81 skipped
bindings, five substituted results and 13 publication omissions.
The three unmodified suites passed 78, two and 205 active tests
respectively. Three lower tests were ignored. The nine base
copies matched snapshot 007.

### Full run completed December 16 at 00:19 Pacific

`./check.sh` exited zero after 9,391.03 seconds with a maximum
resident set of 1,368,883,200 bytes. The run started at dbec54172a
on December 15 at 21:42 Pacific on compiler 3214567e. Only reports,
measurement records, the audit ledger and refreshed evidence changed
while it ran. The [root evidence](evidence.json) includes all four
verified audit results and the hashes of the twelve fresh group
reports. Every group hash matched the corresponding file, check
script and coverage table. The driver evidence matched byte for byte.

| Scope | Tests per arm | Vectors | Directed changes rejected |
|---|---:|---:|---:|
| Ten lead files | 238 | 1,715 | 137 |
| Twelve independent groups | 8,576 | 50,570 | 1,307 |
| Total | 8,814 | 52,285 | 1,444 |

Three initial Wasm attempts expired. The group logs printed
`Timed out, repeating Wasm probe` for `ct_patterns_persist`
(fault 28), `ct_patterns_property` (44) and `ct_holes_describe`
(24). All three reruns completed with the required vector mismatch
after a successful unchanged control in the same module. The
[patterns](patterns/evidence.json) and [holes](holes/evidence.json)
records retain the invalid attempts. Only completed mismatches count.

The joined checker approved 8,714 sites and retained 7,562 checks
per target. No prior approval count fell. The 22 shared files passed
61 tests, and 53 record definitions with 237 fields passed the
sibling checks. The Wasm surface returned 337 answers on 27 visits.
The probes rejected 12 short loans, 14 boundary changes, 13 omitted
producer operations, 74 skipped bindings and five substituted
results. The refinement probe matched two successes and 16 refusals.
Generated entries ran one million cases each.

The lead adapter and the joined adapter each passed 78 type tests,
two analyzer tests and 205 lower tests, with three ignored in lower.
These include all 29 scope tests and three page tests. Repeated
suite executions do not add cases to the totals. All 67 inventory
paths appear exactly once across the coverage tables. Twelve groups
are done. The driver still has one partial row for the
[expansion and ownership blockers](BLOCKERS.md#checked-expansion-at-9103dc16d5).
Keep shipping Rust.

### Unused child action on December 16

The local merge remained at 31a620780c. The compiler, production
sources, ordinary tests and benchmark inputs are unchanged from the
full run above. The new [standalone reproducer](BLOCKERS.md#file-wide-action-cycle-in-an-unused-child)
distinguishes an unused child's recursive action from a valid write.
Rust catches the cycle before child checking. The K action service
refuses a draft and sees only the root after publication. This keeps
the same driver row partial. No group assignments changed.

The first scratch build returned `LSR0203` for the missing imports
`CsAstLease`, `CsExpandedView`, `CsOwnerView` and `CsSourceReply`.
A scratch retry looked for `./cycle` in the wrong work directory
and failed with `FileNotFoundError`. With all four types imported
and the executable in the same work directory, both inputs reproduced
the expected difference on native O3, ASan/UBSan, Pilot and Wasm.
Lean approved two sites and retained two checks per target in this
probe.

With the new reproducer staged, `npm run check` passed all seven
budget categories, then repeated the three `ETIMEDOUT` messages
recorded above and ended with `4 check(s) failed in 60.05s.`
The three affected commands passed separately. All 22 budget tests
took 8.48 seconds and issue format passed in 0.16 seconds.
`ref-check` took 68.80 seconds with 337 LLP documents and 2,475
references in 74,419 files, zero errors and zero unchecked.
The four mutation input records verified without a new sweep.

## K checked output and scoped receivers at 2eb275736a

The [producer](shared/live/producer.lsrk) and
[computed inference](shared/live/computed.lsrk) serve the 5,542
CLI lines and 720 analyzer lines listed in [EXPORTS.md](EXPORTS.md).
Neither number is a coverage addition. The existing checks of the
joined driver and Rust bridge still describe the rung 3 claim.
The separate K graph handles state and derive initializers, ordinary
computed subtrees and individual checker events. The caller supplies
the checked declarations, contextual results and checker diagnostics.
The remaining general checker and syntax boundaries stay in Rust.

`./check.sh live` generated six answers with stock
`check_all_expanded` and `infer`. The test compares each source
with the committed vectors before running the K reader, normalizer,
checked expansion tables and action roots. The CLI retention and
symbol readers under [oracle/consumers/cli](oracle/consumers/cli)
are byte copies of the corresponding files at 2eb275736a. They are
test inputs only. The syntax snapshot was generated by the owner's
`source-vendor.py` and `action-vendor.py` with `occurrences.lsrk`.
The older 9103dc16d5 probe keeps its own historical snapshot.

| Input | Observations |
|---|---|
| State and derive | A nested `performanceNow()` makes the numeric sum impure. The CLI sees its type and rejects the stale generation. |
| Unknown and recursive components | The surviving view retains two ordered expansion sites. The CLI refuses the file. |
| `ResultRow(score=x + 1).score` | Both the precise option payload and advisory Unknown give a number. The receiver displays as ResultRow only in the matching frame. A short binding loan leaves both counts unchanged. |
| Stateful child | Instance 1 owns the lifted state. Its read resolves to state index zero. |
| Unknown call | Failed type and external pages tag match the Rust call classifier. A checker event preserves the supplied code and message handles and authored site. |
| Root action cycle | The action service adds a refusal at the original source location. |

The refusal oracle checks line, column, end column and source ID.
It also checks equality of raw expansion handles with the live
SyntaxError rows and checks opaque checker handles 600 and 601
against the event. It does not equate expansion text with the final
prioritized checker message. The Rust purity oracle follows the CLI
expression walk. General context-dependent calls and the rest of
file checking are outside this sample.

All six passed on native O3, ASan/UBSan, Pilot and Wasm. Lean
approved 23 sites and retained 44 checks in the test entry on each
target. The production-only import graph verified on both targets
with 81 approved and 69 residual. No test or input has been added
to the earlier joined totals. All four earlier supplemental mutation
records passed `python3 oracle/input_audit.py --verify`.

The [unused child](oracle/action_cycle.py) probe reproduced the
file-wide gap on both targets, including all three native arms.
That observation is excluded from the passing case count. The
first scratch version passed `errors` first and got `LSR0109`
and alias errors. Reordering arguments to match the owner resolved
that. With a second 1,024-word scratch array the Wasm reproducer
raised `RuntimeError: memory access out of bounds`. Reusing the
parser's now idle stack for the action call passed. Initial live
fixture attempts also saw `LSR0202` for unused imports and
`ct_live_result (function 1) failed Lean cutpoint check`. The final
fixture uses the imports and checks the refusal loop in its own
function.

[Raw benchmark samples](oracle/live-bench.txt) for
`./check.sh bench-live` use 21 paired rounds of 64 fresh source
checks after three warmups. The median elapsed times per file were
21.87 µs Rust, 21.84 µs Rust repeat and 27.99 µs K. The paired
median slowdown was 27.49% with a 95% bootstrap interval of 26.50%
to 29.95%. The repeat moved −1.42% [−3.00%, +0.90%]. Peak process
RSS was 5,423,104 bytes for each Rust arm and 3,489,792 bytes for K.
The Rust allocator recorded 675 requests for 59,681 bytes per
Rust file. Its zero for K excludes the native arenas and stack
loans, including 32 KiB of normalization scratch. RSS includes
the runtime. These are diagnostic costs. Rust checks the entire
file and infers both receiver contexts, while K runs the full
consumer probe with its negative controls and only the supported
inference path. This comparison cannot show parity.

The root `npm run check` passed all seven budget categories, then
reported `caps tests: spawnSync … ETIMEDOUT`, `issues: spawnSync …
ETIMEDOUT` and `LLP references and metadata: spawnSync python3
ETIMEDOUT`. It ended with `4 check(s) failed in 60.01s.` Separately
the 22 tests passed in 141.03 seconds, issue format in 2.80 seconds
and `ref-check` in 34.90 seconds. It found 337 LLP documents and
2,550 references in 83,005 files, zero errors and zero unchecked.

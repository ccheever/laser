# Contract difftest integration

The port remains blocked at rung 2. Keep shipping Rust. All ten
[groups](GROUPS.tsv) have code, ledgers and checks. The eight solo
claims kept the original paths and dependency order. The lead retained
compare and the initial five files. No group is open. The
[aggregate](aggregate.csv) lists 41 Rust files and 16,113 physical lines
exactly once. Each row's K paths are relative to its owning table.

| Highest evidence | Files | Physical Rust lines |
|---|---:|---:|
| 0 | 3 | 1,394 |
| 1 | 0 | 0 |
| 2 | 38 | 14,719 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Rung 2 includes seven complete sources (1,076 lines), 27 partial sources
(13,367 lines) and four replayed test files (276 lines). A partial
file counts at its full original size. The complete sources are rng,
state_path, census, mirror, shrink, gen/reads and gen/nav. Replayed files are refusal_tests,
both generator test files and recorded_gate. The other test files are
observe_tests, suggest_tests and a2_tests. Those run under Cargo, but
full independent K replays are missing.

## Shared ownership under Update 6

[SEAMS.tsv](SEAMS.tsv) covers 94 dependencies across the original 29
partial sources. These comprise 47 payloads, 15 objects, 12 maps,
11 storage types and nine callbacks. All have tested K interfaces.
Of those, 92 are published and two are adopted. Counts for each
dependency overlap. Their individual line totals measure the size of
affected files. The read tracker became complete in Update 6.

The largest dependency was ordered string storage, used by 27 files
covering 13,431 lines. The new implementation carries the full
117-line `gen/reads.rs` through K, including the nested read map,
branch unions, stale checks, replacement and snapshot emission.
The reference compares a million scans, a million stateful sequences
and 5,668 whole generated programs. The checks detect skipped calls
to all eight original generator operations.

The new [public surface](shared/interface.tsv) has 59 layouts and
263 functions. The [historical log](shared/checks.tsv) records
the joined builds and isolated tests while widening. The final linked
shared and provider probe has 101 tests per build, separate from the
group totals below. It has 459 approved and 338 residual sites. Rebuilding
[all 15 modules](shared/probes.tsv) separately ran 100 of these tests
per target. The remaining test imports the providers. Comparison with the publishing commits confirmed
the 92 recorded source hashes, the adopted string module, all new
signatures and the 42 original record layouts. The
[group handoffs](LEAD-NOTES.md) cover 283 pairs of seams and files.
[Provider requests](NEEDS.md) separate local adoption work from
compilation, live execution, evaluation and emission owned elsewhere.

## Update 7 navigation

The [navigation generator](generate/nav.lsrk) replaces the 139-line
Rust module. K renders the route table and derives, keeps the verb
and argument state and requests literals and expressions from the
surrounding generator. The [adapter](generate/oracle/nav.rs) forwards
those requests and converts returned spans and type tags. The test
suite compares a million live statements, including the final RNG
state and saved snapshots. All four new binding omissions were caught.
Both original generator tests passed in a focused Cargo run and
reached all twelve generator bindings. The initial mutation sample
caught 37 of 40 changes. Adding short-write and exact-fit probes
caught [the same 40 changes](generate/oracle/nav-mutations.tsv)
with no timeouts.

The compiler selected by the lane is 3214567e. It includes the
corrections described for 9d7587d8 in the steering file. The
[report reader](oracle/test_report.py) verifies the path, entry
status and individual outcomes for each file passed to Laser.
All nine unfinished groups were already in the lead's assignment.
The group-specific blockers and reproduction commands remain in
the lane's BLOCKERS.md.

## Lowering category boundaries

After merging aa4e82d684 the only differing vendor file was the Exact
Num record file. The refreshed copy includes NumAction. The first
joined checks used the prior lowering code. I stopped both before
validation and restarted them after changing the K implementation.

The [new category parser](validation/verdict.lsrk) processes long
inputs in two passes over bounded chunks. K retains 64-bit offsets,
quoted regions and partial opcode pairs. It preserves the first
separator even when it crosses a chunk boundary. Both input paths
matched the pinned Rust function on a million generated lines.
The replay uses one-byte loans and a simulated offset crossing
4 GiB. The initial mutation sample rejected 36 of 40 changes.
Two additional vectors and a Wasm check for each loan raised that
to [39 of 40](validation/oracle/category-mutations.tsv) with no timeouts.
The remaining change retains a seventh tag byte. Only exact lengths
of four or six can affect the result. See [the boundary tests and
survivor analysis](validation/research.md).

## Production build

The new `./check.sh build` compiles the joined K with Lean for native
and wasm32. It skips tests and Rust. Both clean-clone runs took 12
seconds each. The integration clone used aa4e82d684f with only the
two-file build patch. The lane clone used 3fa04f96f6. Each produced
the same source hash as its own joined check. The [study](research.md)
records the separate counts, cache setup and failure controls.
No group requested a shared layout change.

## Direct checks

Run `./check.sh` after sourcing the port environment. The check regenerates
the vectors in scratch and compares them with the committed bytes. The
[combined result](combined.json) records the source order, hash and exit
codes. Each group links to its evidence with the actual pins, host and
commands. The test count is per optimized native, sanitizer, Pilot and
Wasm build. Faults and skipped adapter calls count expected failures.

| Group | Tests per build | Selected faults refused | Adapter skips detected |
|---|---:|---:|---:|
| [Lead](evidence.json) | 131 | 46 | 16 |
| [Generate](generate/evidence.json) | 78 | 28 | 12 |
| [Driver](driver/evidence.json) | 73 | 34 | 4 |
| [Scripts](scripts/evidence.json) | 41 | 15 | 5 |
| [Properties](properties/evidence.json) | 32 | 11 | 6 |
| [Semantics](semantics/evidence.json) | 37 | 14 | 10 |
| [Compare](compare/evidence.json) | 469 | 149 | 50 |
| [Validation](validation/evidence.json) | 46 | 20 | 5 |
| [Verification](verification/evidence.json) | 83 | 14 | 6 |
| [Commands](commands/evidence.json) | 86 | 40 | 12 |
| **Total** | **1,076** | **371** | **126** |

The [fixed sweeps](oracle/seeded) record the first failed Wasm test
for each of the 371 faults. Each ordinary run verifies the inputs
and results by hash and executes the original tests again. The
[negative controls](oracle/test_sweeps.py) cover changed code,
imports, scripts, vectors, pins, fault order and results.

The separate record probe exercises all 42 layouts and 194 fields on
four builds. Four RNG guard checks also passed. The joined native and
Wasm libraries each have 2,324 sites approved by Lean and 1,671 residual
checks. The command parsers account for 24 new approvals and 11
remaining checks on arithmetic, bounds and prefix length. The
[review](commands/research.md) covers every new site. All vendored
base files match snapshot 007. The Plan, Core,
Contract, Origin State and Exact Num sources match the integration
tree byte for byte. Core now publishes its journal stamps separately.
The joined build includes the journal and style files ahead of the
Core types.
A separate Contract probe replays five checked documents and two request
traces on four builds. Its Wasm proof has 1,104 approved and 230
residual sites. A [new provider probe](oracle/contract_driver_tests.lsrk)
exercises four Contract sequences and three Core Plan due decisions
on four builds, with 509 approved and 355 residual sites in Wasm.
The protocol tests supply synthetic replies. Live compilation, checked
documents and session execution still require Rust.
The toolchain is identified by the pin printed in the evidence.
No recorded group or provider approval count decreased from Update 6.

The harness rejected 126 skipped calls and detected 126 altered replies,
including one changed projection of a property step.
The substitution checks cover all 126 selected entries. For groups
with a direct Rust counterpart, the probe substitutes the stock
result after K finishes. The [12 generator](generate/research.md)
and [50 comparison](compare/research.md) entries include internal
helpers. Where Rust has no such entry the control replaces the
enclosing operation’s answer or uses its original Rust expression.
Those tests observe the caller’s result.

The Lean writer, lowering categories and hex adapter split large inputs.
The [gate writer](compare/research.md) now streams UTF-8 fragments
through K. A million generated records matched both writers. The
original Rust expression matched all 27 combinations of column
lengths from zero through two. The adapter no longer
packs the whole record into one loan. The new [digest implementation](compare/digest_piece.lsrk) also
streams module bytes and ordered file frames. The packed path and
comparison tables retain [single-loan limits](research.md).
The [separate gate sample](compare/oracle/record-stream.tsv) rejected
38 of 40 changes with no timeouts. Both survivors extend a negative
check to include zero. That cursor is unreachable before a packed
value. A zero-byte streaming step already leaves its job unchanged.

Million-input comparisons run on the native ABI. For example, the
generation harness checked 3,213,761 choices across 5,668 programs
and a million additional navigation statements. Separately,
the verification probe checked one million cases each for file order,
readable observations, receipt names, command quoting and walk choices.
The gate encoder reproduced 60,909 bytes for 17 programs and 24 cases.
[Research](research.md) records the separate mutation samples,
counterexamples, equivalent changes, test doubles and host boundaries.

The [Update 6 mutation sweep](oracle/update6-mutations.tsv) sampled
only changed K implementations. Of 882 changes, 844 were rejected,
[37 survived](mutation-survivors.tsv) and one timed out. Changing
`dot+=1` to `dot+=0` stops the path scan from making progress. The
timeout is excluded from the rejection count.

The [timing sample](oracle/bench.txt) has nine pairs after warmup. One
million bounded draws took a median 2.11 ms in Rust and 4.01 ms in K.
Both peaked at 1,536 KiB. The measurement includes one ABI call per draw.
[Repeating the sample](oracle/bench7.txt) at 3214567e during the full
checks gave 4.83 ms in Rust and 6.42 ms in K, with the same checksums
and peak memory. The ranges overlap on this shared machine.

The [driver](driver/research.md) streams observation fields and
source hashes. The Rust probe checked a million values, quotes
and numbers each and two million hashes. One new test catches a
failed closing write that the outer renderer masked. The [repeat
sample](driver/oracle/printer-stream.tsv) rejected 39 of 40 changes
with no timeouts. The remaining change toggles uppercase for a hex
digit that can only be 0 or 1. Simulated cursors cross 2^32 without
allocating multi-gigabyte inputs.

After merging 31a620780c the [full check](combined.json) and
[portable check](portable.json) passed all 16 stages and verified all
19 fixed sweep records. The portable check ran the joined build,
five mutation samples and all ten groups with RUST_TREE,
EXACT3_BASE and LANE_ROOT unset. Its joined source hash, test arms and proof counts
match the standalone run.
The repository check passed 22 tests, issue formatting and validation
of 2,475 references across 337 LLP documents. Six tests of saved
sweeps and two tests of production build behavior also passed.

## Gate hashing

The adapter previously collected every file frame into one buffer.
It now feeds K one frame or header and body fragments at a time.
One million generated hashes, headers and equalities each matched
Rust. K and the original sha2 implementation also produced identical
digests over 4,295,032,832 bytes using 65,537 varying chunks.
The [digest sample](compare/oracle/digest-stream.tsv) rejected 40
changes with no timeouts. Its [receipt](compare/oracle/digest-stream.json)
covers the staged Base implementation as well as the local code.
The [review](compare/research.md) accounts for 17 additional Lean
approvals and 15 residual checks.

The first staging attempt mixed two-space and tab indentation.
The isolated and joined builds now append the helper to a scratch
copy of the unmodified Base digest source. A test binding named
out produced LSR0002 and was renamed to output.

## Argument parsing

The [command parser](commands/trials.lsrk) now handles random,
lowering, numbers, arith, types, expansion, show and quick revisions.
K owns numeric parsing, option precedence, defaults and refusals.
Rust holds selected paths and revisions, formats diagnostics and
calls the remaining providers. The native harness compares a million
inputs for each of the 12 command entries. An additional million
count and batch conversions matched Rust's u32 results. All 289
prior vectors are unchanged. The [expanded replay](commands/oracle/vectors.txt)
adds 296 vectors. The first independent sample caught 39 changes.
Adding a narrow lone-plus case caught the boundary error missed in
that run. The [repeated sample](commands/oracle/trials-stream.tsv)
rejected all 40 with no timeouts. See [the command study](commands/research.md)
for the 32-bit overflow case and mutation checks.

## Environment and test harness

The first command harvest reached the replay before the new file
existed and reported FileNotFoundError for trial_replay.lsrk.
The shared probes rejected a stale joined hash when the 32-bit
overflow fix changed the assembled source. Fresh runs used the
completed command replay and the updated joined source.

The first incremental writer replay used take on mutable prefixes,
which gave LSR0105 followed by LSR1003. The tests now use take_mut.
The first check of the new mutation sample found the old survivor
list. The [original seven entries](compare/oracle/record-retest-survivors.tsv)
are archived with their earlier sample. The current check requires
the two explanations for the current source and rejects any missing
survivor. The four sweep and two build control tests passed.

The earlier portable run stopped after one corpus mutation produced
`native-asan-ubsan: missing native test row`. The report marked the
entry invalidated with zero passed or failed tests. It earned no
refusal. The full retry completed the native mutation run for all 29
corpus changes. The new Wasm sweep also caught all 29. The initial
generator sweep stopped at ambiguous matches for `length > 40` and
`dot]!=46`. Each now names enough source to leave the tests unchanged.

The first substitution run for the batch worker failed at
`assertion failed: ok` because its alteration stayed active during
the replacement range call. The control now ends that scope before
it executes Rust tickets. The original alteration still fails.

The validation control for streaming hex initially reported
`left: "ff"` and `right: "0a3ac0ff"`. The control had retained
only the final part of the input. It now saves the incoming slice
before invoking the adapter.

An initial Update 7 run failed the new controls. Action extraction
reported `start byte index 4294967295 is out of bounds` and literal
selection reached `internal error: entered unreachable code`. Neither
panic established a comparison. The replacement controls produce
valid but wrong answers, which now fail the equality assertions.

The first Update 6 portable run stopped on the vendored Base marker
when the integration tree moved from snapshot 006 to 007. All eight
source files matched 007 byte for byte. The marker was updated and
the portable run restarted with the provider check intact.

The compiler changed during a check. An intermediate build failed
with `Lean certify gate failed on number`. With the updated checker the
same source passed in a fresh cache and again with the original cache.
Both runs spanning the change were stopped and restarted. Another run
reported `clang failed (exit status: 1)` on a property companion mutation,
then `OSError: [Errno 28] No space left on device` copying the base
number module. Only the first warnings were visible for the Clang
failure, so its exact cause is unknown. That run was stopped and
repeated. Neither error counted as a rejected mutation.

The focused run found two harness issues. Cargo ran two binary tests
twice when it discovered both source trees, yielding 103 passes. The
scratch manifest now selects only the explicit binary. Also, the
suggestion precision timer differed by 32 microseconds. The CLI
comparison retains all four wall times separately and compares every
other field. No candidate count or diagnostic text is excluded.

## Integrated checks

The first Update 7 run exited 1 on the two invalid controls described
above. The lead stage passed the comparison with stock Rust. Its
[raw outcomes](evidence.json) include one default failure and five
opt-in failures in each implementation. Four controls for each suite
confirmed that missing cases, incomplete runs, different failures or
different exit codes break the comparison. The corrected `./check.sh` exited 0.
The joined build and all ten groups passed. The two suite comparisons
matched by name and the integration log reports `suites_green: false`.
Rung 3 remains blocked.

* Both default suites ran the same 112 names with identical test name
  hashes. Each had 101 passes, one failure and ten ignored tests.
  The adapted suite called 85 distinct K bindings. Both that suite
  and the fresh Lean derivation called dt_gate_piece and dt_gate_header.
  Every required binding was observed across the runs.
* The opt-in suites had matching test names and results, five passes
  and five failures each. The live state-path comparison and modified
  record refusal passed separately as well. The original recorded gate
  and a fresh Lean derivation agreed on 17 programs and 24 cases.
* All 14 tests passed in the real development dependent,
  exact-core-difftest. Its fixture uses the two local file packages
  copied in scratch in place of an installer.
* All seven RNG operations ran through the public Cargo API and matched
  2,004 Rust streams byte for byte. The two binaries agreed on the
  seeded runner-only verification, overflow, absent proof argument,
  unknown option and help. They also agreed on invalid arguments
  for all eight added parsers and the program and events printed
  for show +7 with an extra argument. Of 14 invocations, three
  exited successfully and eleven returned the usage error code 2.
  The command log uses the target directory variable in place of
  local executable paths.

## Integration blockers

The pinned stock and adapted default suites both report

    suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
    suggest_tests.rs:211:25
    not suggested without existing block: caltrain: chooseScheme writes only none

The four opt-in lowering checks report the same discrepancy

    OPCODES the plan's table differs from Vm.opcodes
    OPCODES plan has 61, lean 54

The opt-in test of a press waiting for due work after refused batches
reports the following failure at observe_tests.rs:722

    assertion `left == right` failed
      left: 2
     right: 0

No assertion, expectation, recording or digest was refreshed. The first
check during implementation also reached scripts while that directory
was incomplete. The subsequent focused check passed its group stage.
The lane's BLOCKERS.md has commands and diagnostics for each group.

## Replacement blockers by group

* Generate needs Contract compilation for send-twice retries. Recursive
  emission and environment state remain Rust.
* Driver needs live candidate collection and execution for
  Session::due and run_due. K can choose among supplied candidates.
  Host answers, storage, transcripts and timing remain Rust.
* Scripts needs that driver for settlement, Contract for authored tests,
  and Bun and JSON for launch facts.
* Properties needs Contract property parsing and checking. Evaluation,
  writer histories and final suggestions remain Rust. The Caltrain
  assertion also blocks the full integrated suite.
* Semantics needs Contract type checking and checked Lean emission.
  Rust still handles AST traversal, arithmetic expectations, Lean
  modules, processes and caching.
* Compare needs compiler, runner, property, script and Lean providers.
  Rust still supplies OS calls, typed backing and gate JSON decoding
  and validation.
* Validation needs the compiler and module emission for both sides.
  The four opcode disagreements also block opt-in lowering checks.
* Verification needs the mapped compiler, live driver, property checker
  and Lean embedding. Rust retains prefix state, identity and proofs.
* Commands needs those complete execution paths. Corpus and explore
  file handling, git, sorting, scheduling and reporting remain Rust.

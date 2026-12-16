# Layout corpus lead report

[All sixteen groups](GROUPS.tsv) have implementations. Frames and generator
have complete file coverage at rung 2. The lead is working on inline.
The coordinator controls the thirteen open assignments. Captures,
computed and ledger landed updated implementations in 9103dc16d5.
All fourteen unfinished groups have ports, coverage and documented blockers.

**The clean combined build passes on this lane. The full gate exits 1.**
The captures and ledger checks need changes in their group directories.
[LEAD-NOTES.md](LEAD-NOTES.md) gives the exact errors and tested fixes.
The pinned corpus fails the paragraph checks in stock Rust and with K.
That failure prevents rung 3. The tables below track the highest passing
evidence for each file.
The record declarations were frozen in 5f1f9f83f before the plan in
2ef4aadb8. No published path has moved.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 1 | 12 |
| 1 | 0 | 0 |
| 2 | 101 | 29,930 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 102 | 29,942 |

Coverage by status includes 22 complete (5,065 lines), 78 partial (24,577 lines), 2 replayed (300 lines).

Each source or test appears in one group only. The root coverage table
contains frames. Every other table is under the named directory. Rung 2
on a partial row applies to the described behavior only.

## Group results

All 16 groups reached differential testing. Integration is blocked
across the crate. For each partial file the coverage note identifies
the tested behavior and the part still in Rust. The incomplete named
solver-removal target stays at rung 0. The other 77 partial files have
rung 2 for the stated subset. No release change is proposed.

### Shared interfaces and completed rows

All 27 interfaces are published. [SEAMS.tsv](SEAMS.tsv) orders them by
the remaining Rust lines that depend on each. The original inventory in
508ab9185 covered 82 distinct waiting files and 25,792 lines. Eighteen interfaces now
have production callers. The newest users include captures, computed
and ledger. For observations, the lead also published a separate paged
node and property writer. Its sibling tests exercise global indices
above a single arena’s byte capacity.
Inline also uses the shared digest selector for two partially ported files.
The host lends the inputs. K chooses the page and key before hashing.

| Completed source | Rust lines | K output | Evidence |
|---|---:|---|---|
| `controls/scroll_flex.rs` | 94 | Property payloads, family, 52 ordered names and full trees | [Flex](flex/evidence.json) |
| `controls/viewport_direction.rs` | 56 | Case and name arenas, family, 24 ordered names and full trees | [Blocks](blocks/evidence.json) |
| `controls/margins.rs` | 144 | Two families, 138 ordered names and full trees | [Blocks](blocks/evidence.json) |
| `generate.rs` | 870 | Family labels, all 19,000 trees and 84 distinct-key counts | [Generator](generator/evidence.json) |
| `main.rs` | 63 | Command order, arity and process status | [Ledger](ledger/evidence.json) |

The adapters decode K output. Omitted calls and substituted answers
fail the checks. These five changes move 1,227 lines to complete at rung 2.
The 77 partial files with 24,565 lines still use at least one Rust boundary.
A file can depend on several interfaces. Their waiting counts overlap.
The separate 12-line solver removal test needs upstream source repairs.

[EXPORTS.md](EXPORTS.md) lists the original 28 records, six additional
records and 84 public operations. [LEAD-NOTES.md](LEAD-NOTES.md) maps
imports to each group's remaining Rust work. [NEEDS.md](NEEDS.md) lists
the APIs required from other owners. The [publication log](shared/gates.tsv)
records each module's sibling tests and both joined library builds.
The [latest joined check](shared/joined.json) includes all sixteen groups
and all twenty-seven shared modules.
The paired Rust suites run separately as part of the full crate command.

Two [layout API tests](providers.json) exercise acceptance and refusal
after an ordered pair of shaping replies. The consumer uses the owner's
four unchanged modules. The provider replies are scripted. Live solver
registration and exact raw fragment positions remain open in engine.rs.

### Fleet build from a clean integration clone

The [first failed merge](research.md#first-broken-integration-merge)
was 6b25f51216. Captures change 4c2f00fd7a exposed missing shared
functions in the root build. Ledger merge 4be39f6400 added the use
of LcCounts that produced the first diagnostic at 9103dc16d5.
Applying only the check.sh and oracle/aggregate.py changes to that
snapshot passed in 30.51 seconds. No K or group file changed in this
control. Both Lean targets built all 189 portable sources.

The integration branch at 31a620780c still failed in 0.51 seconds.
The coordinator owns that branch. With only those same two files
patched, a fresh clone passed in 32.92 seconds. A clean clone of a local
integration copy fast-forwarded to 0376e23f04 passed in 28.69 seconds
without a Rust tree. This version includes the additional shared page writer.
The [offline check](oracle/verify_build.py) verified all three builds and
rejected all nine deliberately damaged copies. The clean local integration
checkout at 8089894bc7 rebuilt in 28.19 seconds. Its manifest, source
and Wasm matched the 0376e23f04 run byte for byte.

A further [clean local integration check](research.md#checking-the-contents-of-every-joined-source)
at 0189ea2d7a passed in 47.67 seconds. The offline verifier now checks
each source body and its position. All 14 negative controls were rejected.
The 23:25 fetch still showed 31a620780c on the coordinator's branch.

The native and Wasm targets compiled the same 190 portable sources.
Both approved 11,120 of 15,154 sites and retained 4,034 runtime checks.
The source, Wasm binary, module list and counts matched the independent
`./check.sh joined` run. Three more builds checked LcMeasurements on
native and the geometry and ranges imports. No test or Rust command ran.
The separate shared-module suite passed 50 tests on each target.
The 34 records retained all 195 fields. A native owner could directly
import all 159 fields of the 28 frozen records. The other six publishers
combine record declarations with functions. All 26 base files matched
snapshot 007.

### Earlier clean builds

The stock `./check.sh build` at aa4e82d684f passed in 19.64 seconds. It
built the Rust adapter's smaller K library. Inline and several shared
modules were absent. I fast-forwarded a clean local clone of the integration
branch to e2fed9d722 and repeated the command with a fresh output directory
and no Rust checkout. It passed in 25.86 seconds and left the clone clean.
The integration branch itself remains under coordinator control.

All five commands were Lean-checked K builds. The two portable targets
used the same 153 sources across all 16 groups and 26 shared modules.
The other builds covered the native measurements owner and the geometry
and ranges imports. The joined source and Wasm binary were byte-identical
to those produced by `./check.sh joined`. The command ran no tests and
built no Rust. In disposable copies, an invalid new group and a failing
Wasm compiler each returned exit 1 and left no successful build report.
Only the launcher, aggregation code and documentation changed. The K
inputs and vectors were unchanged, so no new mutation sweep was due.

The 21:06 integration fetch was current at aa4e82d684f. In a disposable
copy I found that a new source omitted from inline/join.txt could escape
the build. Commit d0dd113b23 checks the list against the production files
before compiling. The clean clone passed in 19.24 seconds. Its source,
build manifest and Wasm binary matched the previous run byte for byte.
Both a missing entry and a listed file with an undefined call failed.
The reproduction is in [research.md](research.md#source-list-completeness).

### Local integration results

The [190-source run](combined.json) finished at 22:29 Pacific on
December 15. The joined source and Wasm matched the clean build. The
aggregate, adapter, provider and shared evidence matched the 21:59 run
byte for byte. All 15 group scripts ran and 13 passed. The exit was 1.
Captures and ledger exited 1. Both library targets built after those
failures. The passing scripts plus frames, shared and provider tests
account for 9,779 checks per K arm and 9,777 on Wasm. Those totals
exclude both affected groups, including the separate ledger probe.
The lead's paired Rust suites retained status 3 because of the pinned paragraph mismatch. The parity consumer
passed 161 tests and ignored 39 on both paths. Both release corpus
runs passed 304, failed one and ignored 130. Both debug inline runs
passed 30, failed two and ignored 13.

* **Captures** passed 441 checks on each arm and Wasm before its cache
  rejected changed drivers and four changed units. Those results cannot
  stand in for a passing group gate.
* **Ledger** could not run its isolated replay. The compiler rejected
  the input because LC_CAPTURES_SAMPLE and LC_CAPTURES_ROTATIONS were
  undefined. Joining captures/paths.lsrk first in scratch passed all 504
  cases per K arm and Wasm. Its connected build also needs messages.lsrk.
  That separate fix passed on both library targets. Three archived
  sweep records have different compiler binary and input hashes.
* **Computed** passed 1,071 cases on each arm and Wasm. It detected
  36 targeted changes and excluded stale historical samples.

The local repository check passed 22 caps tests, issue validation and
2,475 reference checks across 74,412 files. No reference was unchecked.

### Earlier crate check

Before the three group updates, the full `./check.sh` passed on 3214567e at 21:20 Pacific on December 15.
The run used the manifest check in d0dd113b23 and reproduced the evidence
from 061e9739e5 without a diff. The paired suite status remains 3.
The earlier 19:29 run also recorded exit 3 for the paragraph failures.
The paired gate compares the stock and K failure names, counts, exit codes
and diagnostics. Strict mode preserves exit 3 for a matched stock failure.
[All fifteen group scripts](combined.json) returned zero. The frames replay passed, including both native owner checks.
The joined libraries and the two job protocol tests passed. The [paired Rust suites](evidence.json) reported identical
failures in stock Rust and the K adapter. These also occurred in the
first full property run on 33fccc41a4. No fixture was changed.

One development run built both libraries and then failed in its launcher.
I edited the script while Bash was reading it. At 20:00 Pacific it reported
`./check.sh: line 31: on3: command not found` and exited 1. The evidence
audit passed separately. I reran the complete command with the scripts
held fixed from 20:01 to 20:13. It exited 0 and reproduced the committed
evidence without a diff.

| Suite | Stock passed / failed / ignored | K adapter passed / failed / ignored |
|---|---:|---:|
| Release corpus | 304 / 1 / 130 | 304 / 1 / 130 |
| Release parity consumer | 161 / 0 / 39 | 161 / 0 / 39 |
| Debug inline controls | 30 / 2 / 13 | 30 / 2 / 13 |

At that earlier checkpoint the joined library included 153 distinct portable
sources. Both targets verified 8,773 of 11,666 sites with Lean and kept
2,893 runtime checks. The expanded import probe checks all 195 fields of
34 records on both targets. The [native owner check](shared/owner-imports.json)
reads 159 fields across all 28 frozen records on two independent owner
instances. The six modules mixing records with operations still need a
separate caller or a scratch join in native owners. All 24 vendored base files match snapshot
007. The Exact3 oracle is fa6a2bcc.

The failing tests and diagnostics agree across both columns. The K page
writer ran 50 times in corpus and three times in parity. The debug
measurement test passed all twelve work observations. All four skip
checks and 19 original-answer substitutions were detected. The latter
cover the 15 case producers, span, harness and two digest entry points.
Run `python3 -B oracle/results.py` after the root check to require a consistent full run.

The earlier repository check passed all 22 caps tests, issue validation and
LLP validation. It checked 2,371 references in 66,342 files, with no
errors or unchecked references. That run verified 9,989 checks per K arm
and 9,987 on Wasm before the three new group implementations.

### Inventory of published results

These totals add the owner reports at their individual publication
revisions. They include Linux results for the three new groups. They
do not establish a passing combined run on this Mac. The three K arms
are optimized native, native with sanitizers and Pilot. Two private
measurements checks require the native owner. The fault column counts
targeted changes, including three [selector probes](inline/oracle/selector.json).
The last two columns are historical samples across revisions and compiler
builds. The [source index](mutation-pins.tsv) covers 179 production files.
The [17 surviving changes](mutation-survivors.tsv) have recorded domain
arguments. The separate nonterminating search mutation was stopped and
earns no credit. See [research.md](research.md#three-group-integration)
and the [focused inputs](shared/audit/inputs.json).

| Group | Per K arm | Wasm | Targeted faults caught | Sample caught | Sample tried |
|---|---:|---:|---:|---:|---:|
| frames | 790 | 788 | 26 | 198 | 200 |
| styles | 556 | 556 | 11 | 31 | 32 |
| generator | 277 | 277 | 15 | 49 | 50 |
| engine | 1102 | 1102 | 12 | 20 | 20 |
| captures | 441 | 441 | 44 | 51 | 52 |
| computed | 1071 | 1071 | 36 | 46 | 48 |
| ledger | 504 | 504 | 60 | 155 | 162 |
| controls | 541 | 541 | 11 | 14 | 14 |
| inline | 558 | 558 | 37 | 209 | 209 |
| blocks | 452 | 452 | 47 | 31 | 31 |
| columns | 368 | 368 | 10 | 16 | 16 |
| grid | 490 | 490 | 9 | 15 | 16 |
| flex | 897 | 897 | 12 | 26 | 26 |
| position | 1322 | 1322 | 8 | 6 | 6 |
| replaced | 668 | 668 | 10 | 16 | 16 |
| equivalence | 635 | 635 | 11 | 8 | 8 |
| shared | 50 | 50 | 0 | 81 | 83 |
| layout API borrower | 2 | 2 | 0 | 0 | 0 |
| Total | 10,724 | 10,722 | 359 | 972 | 989 |

### Equivalence

All 635 vectors passed on optimized native, sanitizer, Pilot and Wasm.
The native sweep checked 244 templates and three offline cases. Changing
the terminal bound failed eleven tests. Bypassing any of eleven selectors,
four tree builders or four rewrite operations also failed the check.
The independent rule comparison visited 96,294 nodes in 11,692 documents.
For 11,577 documents it compared all four solver outcomes, including each
refusal. The other 115 checked boundary inputs without invoking the solver.
Malformed maps produced matching panics. Rust retains the typed tree
construction outside the four builders, rule dispatch and engine reads.

### Replaced elements

The ten families provide 640 complete Node or Control trees. Each
of the 668 checks passed on optimized native, sanitizer, Pilot and
Wasm. The standalone native run compared all trees, ran 20 offline
checks and detected omissions of each of 14 selectors and ten
constructors. The terminal-bound trial failed all 17 affected tests
and the gate refused ten additional faults. The shared adapter now
recognizes test-only SVGs with and without a view box.

### Position controls

The 28,323 recorded rows yield 1,322 passing checks per build and on
Wasm. The K constructors supply 944 complete trees and the expander
supplies 138 patterns. One million generated patterns matched Rust in
six modes. The native differential compared 19,188 ordered entries,
including repeated family calls, and ran six offline checks. All 29
stream omissions, three tree omissions and both pattern omissions
were detected. The gate refused all eight targeted faults and all
163 tests of mutated stream bounds failed as expected.

### Flex and drawn paragraphs

The 7,205 recorded rows yield 897 passing checks on each K build and
Wasm. Native comparisons cover 6,198 templates and 20 offline tests.
All 43 sweep omissions, three tree omissions and three draw omissions
were detected. All twelve separate faults and all terminal-bound mutations
were refused. Paragraph generation matched 492,973 successful results,
289,724 underflows, 132,524 unclosed stacks and 84,779 invalid modes.
The stored comparison covers 29,125 paragraphs and 19,408 flex draws.
The [additional removal checks](flex/removals.json) supply a missing
pinned clamp fixture in the nested workspace. All 12 draw removals
passed. The other target stops after two matching removals at the
stale static-baseline rule. Twelve source patterns have no match.
Run `./flex/check.sh removals` to reproduce exit 1. The nested Cargo target exits 101.
A [separate run by rule name](flex/named.json) reached all 54 controls.
It reproduced 1,990 edges for 33 flex rules and 56 edges for nine
grid rules. All twelve other rules failed on the missing source text.
Both `./flex/check.sh named` and the original integration test remain red.

### Grid

K published 382 grid trees and calculated rectangle-only alignment for
448 rounding cases. The harness ran 490 tests on each build and Wasm,
compared 4,538 ordered entries, ran 15 active Rust tests and rejected
all 34 bypasses. See [grid research](grid/research.md) for which templates
remain in Rust.

### Columns

The K column generators selected 53 parameter sweeps and built 300
complete trees in ten families. All 368 replay tests, 28 original offline
release cases and the comparison of 1,530 ordered entries passed.
All 63 adapter bypasses were refused. See [column research](columns/research.md)
for the remaining Rust templates and the difference between loop inputs
and published trees.

### Blocks

The offline harness compared 1,810 entries and ran 42 original release
test bodies. K publishes 162 trees and their names across 24 viewport,
78 minimum-height and 60 scroll-margin cases. All 452 checks passed
on each target. The suite caught all 47 targeted faults and rejected
32 adapter bypasses. K also selects writing modes and handles special
calculated displacements. Most typed control
templates still use Rust. See [block research](blocks/research.md).

### Controls

K produced identical pages and counts for 3,746 controls, including
13,326 measured boxes. All six active tests in the controls group passed.
The million JSON values included 378,105 invalid units and 197,632 rows
with the wrong arity. The browser process and solver remain host operations.
See [control research](controls/research.md).

### Ledger

[Ledger](ledger/research.md) reports 504 checks per arm. K controls
command completion, outcome and summary counters, candidate selection,
representative HTML events and digest verdicts. The adapter retains live
solver calls, file locks and child I/O. Three offline reduction cases
ran. The fourth needs the pinned browser and font.

### Computed values

[Computed](computed/research.md) reports 1,071 checks per arm and 36
targeted refusals. K builds both projection banks, the name offsets,
declaration index and linked observations. Typed fields, line height,
inverse percentage conversion and child I/O still require providers.
Eighteen live cases need Chrome and Ahem.

### Captures

[Captures](captures/research.md) reports 441 checks per arm and 44
targeted refusals. Six offline capture cases passed. A scripted peer
exercised the unchanged rotation case with 608 documents in 30 batches.
This does not establish live browser parity. The shared digest writer
now accepts 32-byte spans. The group still needs to adopt that path for
held-out data. Rust retains child and file operations.

### Engine

The recorder collected 892 projections, 105 calls to recover omitted line
ranges and 96 direct checks of direction, rounding, axis extent, controls
and source characters. The native adapter runs all nine original engine
cases. The million-input checks for both control scanning and matching
include 71,424 malformed byte strings. All seven metrics are compared
by bit pattern for 65,536 sizes. The projected frame buffer and credit
state are K-owned. The live job and emitting tree still use Rust. See
[engine research](engine/research.md) for the split.

### Generator

All 19,000 seeded documents across 19 families agree with the reference,
including property order, track and text bytes, child depths, strata and
refusal keys. The adapter calls K for all eight generator entry points,
including the test-only population function. K selects the range,
generates each tree, produces HTML and both ledger projections, and
stores distinct keys. Rust lends disposable buffers and decodes results.
Native and Wasm matched all three totals for both sets of every corpus.
The checks reject skipped generation, missing labels, omitted population
work and replacement counts. See [generator coverage](generator/coverage.csv)
and [generator evidence](generator/evidence.json).

### Styles and generated readers

The first three groups now cover HTML, CSS, frame comparisons and inline
production. K matches Rust on 57,000 renderings of the 19,000 seeds and
948,740 property operations including reverse-order insert and replacement.
The release suite with the renderer substituted gave 304 passes, one failure
and 130 ignored. The failure is the same eight-row discrepancy detailed below.
The new generated tests compare a million inputs each for page rows, gutters,
corpus names, inline row counts, field matching and kept differences. They
found and corrected a missing-field classification on an inline row
containing just the expected name. The combined gate on 0dfda1d9f returned 3 for the same stock failure.
All 33 portable sources linked on both targets. The extra styles cases
then brought the separate suite to 556 passing tests and 11 faults refused.

### Earlier frames and inline evidence

* Native and Wasm portable builds each had 636 of 1,038 sites approved
  by Lean, leaving 402 checks. The native measurement owner had 9 of 21
  approved and 12 remaining. Independent native imports of shared.lsrk
  built for geometry and ranges.
* The four frames vector files regenerated byte for byte. They hold 130 geometry
  calls, 291 mixed records including all 19,000 seeds, 1,681 bar rounds
  and 899 policy trees. Testing used 102 geometry, 76 range, 118 page,
  492 scroll and two private measurement checks. All 790 passed on optimized
  native, sanitizer and Pilot builds. Node ran all 788 portable checks.
* One owner lifecycle test passed. The original debug-only work law passed
  for 12 block, flex and grid configurations. All six scripted child cases
  matched the stock read path, including errors.
* The frames gate rejected all 26 individual behavioral mutations. Every
  targeted change caused a runnable test to fail.
* The separate kmutate sample rejected 198 of 200 changes across five
  implementation files. The two survivors are equivalent. Their reasons
  are in mutation-survivors.tsv and all outcomes are in
  oracle/mutation-sample.tsv.
* The parity consumer passed 161 tests, ignored 39, and called the K page
  writer three times. It exercises only the page writer.
* The isolated stock and K-backed release suites each passed 304 tests,
  failed one and ignored 130. The adapter made 50 calls to the K page
  writer. Both failures named the same test and all eight rows matched.
  The original assertions and data are unchanged.
* Debug inline controls had 30 passes, two failures and 13 ignored
  tests in both the reference and the adapter. The four bypass trials failed as expected when the
  adapter skipped generation, digest, comparison or job execution.
  These negative checks ran only on temporary copies.
* K generated all 1,783 recorded trees in order and published the
  shared columns for each. Eight more direct calls exercised mixed
  LTR. The job traces included 62 jobs, 128 polls and 191 tickets.
  Seven omissions supplied 3,208 comparisons, 149 candidates and
  114 ordered witness rows. The final inline kmutate sample caught
  all 204 changes across 17 production files.
* All 555 inline checks passed on the three K test arms and Wasm.
  All 34 named inline changes produced failing tests. The two lead
  groups together passed 1,345 checks on each native and Pilot build
  and 1,343 on Wasm. The separate owner tests account for the gap.
* The 29-source joined library built on native and Wasm, each with
  1,878 Lean approvals and 890 runtime checks. The standalone inline
  native library had 1,242 approvals and 488 runtime checks.

At that checkpoint the gate wrote evidence.json and exited 3 to preserve
the reference failure. The first stock run and the final isolated rerun agree. During
development, sharing a Cargo target with the recorder caused 174 spurious
failures. The gate now rejects the recorder in either suite. The corrected
run is the one in evidence.json.

The numbers in the earlier frames and inline section refer to the first
two-group builds. The latest joined build and per-group exit codes are in
[combined.json](combined.json).

## Blockers

The [group failures](#local-integration-results) above block the full
gate. The following limits independently prevent a rung 3 claim.

1. `controls::paragraph_edges::paragraph_edges_match_the_browser` fails in
   the unchanged reference. Eight nested RTL BreakSpaces rows appear
   in the computed differences but are absent from the kept list, at
   levels 2 and 3 and widths 30, 40, 50 and 80 pixels. The complete diagnostic is in evidence.json and the
   lane's BLOCKERS.md. The debug-only seeded_block_rule_paragraph_edges
   check reports those same rows gone in kept-space-prefix-level.tsv,
   since the fully applied control already differs. No list was refreshed.
2. The live probe reports `error: Set EXACT_CORPUS_CHROME to the pinned browser`.
   No browser was installed. Stored digests and local child traces do not
   establish live Chrome parity.
3. The integrated adapter retains the external job and solver, typed
   style lowering, parts of the control templates, host file and child
   operations and some ledger and observation code. The group tables
   name the residual behavior per file. The lane blocker log gives
   reproducers for the missing dependencies and live tests.
4. The nested solver-removal workspace omits
   `layout/parity/replaced-clamp-contexts.tsv`. Supplying that unchanged
   pin file allows all 12 draw removals to pass. The control test then
   stops on a stale source pattern. It looks for
   `AlignItems::Baseline => AlignItems::Start,` in `layout.rs`, where
   there are no matches. See [the original targets](flex/removals.json)
   and the reproducer in the lane's BLOCKERS.md.

## Performance

Nine alternating blocks of 12,000 comparisons gave medians of 13.19 ms
for stock Rust, 14.72 ms for the Rust repeat, 93.55 ms for K with packed
inputs and 121.01 ms including adapter packing. All checksums matched.
The median process peaks were 2,310,144 bytes for the K adapter and
2,260,992 bytes for stock Rust. The wide timing range on the shared host limits the
precision of the comparison. See [bench.json](bench.json) and
[research.md](research.md). Keep shipping Rust.

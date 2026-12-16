# Grid integration report

Keep shipping Rust. The experimental solver passes the original
grid and enabled block suites with all 16 source modules replaced.
Sizing remains partial and the track share still differs from Rust
under mixed overflow settings. Performance parity remains unproven.

The [combined inventory](oracle/groups.py) counts newlines in each
assigned file at Exact3 fa6a2bcc. The original assignment counted an
extra final line in each of the 22 files.

| Highest published rung | Source files | Test files |
|---|---|---|
| 4 | 0 | 0 |
| 3 | 15 complete, 11,656 lines and 1 partial, 1,015 lines | 6 replayed, 3,033 lines |
| 2 | 0 | 0 |
| 1 or 0 | 0 | 0 |

The [sizing ledger](sizing/coverage.csv) keeps a partial row at rung 3.
The [tracks ledger](tracks/coverage.csv) publishes complete, including
tracks.rs (679 lines). Its separate arithmetic failure below still
prevents a correctness claim for all compiler settings.

## Overflow checks and caught panics

The [arithmetic run](oracle/arithmetic.json) exited 1 with
`published diverged in 2/4 modes. See oracle/arithmetic.json.`
The [driver](oracle/arithmetic.rs) keeps both slices alive across
unwinding and compares the caller's rows on equal replies. Each
mode uses the same 4,096 generated inputs.

| Debug assertions | Overflow checks | Sizing panics on each side | Rust share | K share |
|---|---|---:|---|---|
| Off | Off | 0 | −2 | −2 |
| Off | On | 2,295 | panic | −2 |
| On | Off | 0 | −2 | panic |
| On | On | 2,295 | panic | panic |

Sizing matched all 16,384 replies, all caller-visible rows and all four
positioned edges. The [earlier run](oracle/arithmetic-before-sizing.json)
exited 1 with three differing modes. It found 2,165 unequal row sets
after equal checked panics and 2,295 unequal replies in each mixed
mode. The new sizing owner and adapter resolve those differences.
The outstanding probe is `share(2, i128::MAX, 1)`. Passing the actual
overflow setting to tracks in scratch matched Rust in all four modes.
The [lead notes](LEAD-NOTES.md) request that change from the writer.

## Three shared interfaces

The [inventory](SEAMS.tsv) counts six unique consumer files with
5,325 lines. Each interface touches lib.rs, so their individual
counts overlap. After the first inventory the sizing group reopened
one source row. The [place](place/coverage.csv) and [sizing](sizing/coverage.csv)
publications now share the K placement owner. The ledger still
qualifies the 1,015-line sizing row. The [lead notes](LEAD-NOTES.md) record the
changes and how to consume the interfaces in other groups.

| K interface | Consumer files | Lines | Ownership check |
|---|---:|---:|---|
| [Placement coverage](oracle/seam-runs/coverage.json) | 3 | 3,014 | Sizing reads the live K endpoints. All 2,924 retirement prefixes matched. |
| [Stored child walk](oracle/seam-runs/walk.json) | 2 | 2,655 | K selects the layout API cursor. All 63 traversal steps matched. |
| [Shared baselines](oracle/seam-runs/baseline.json) | 3 | 2,502 | Four K arenas matched 16,416 Rust map replies, including reuse. |

Each interface passed the native and Wasm tests and a separate
joined build. Each combined run passed 65 grid and 192 enabled
block tests. The checks caught omitted operations and changed
answers. See [the exports](EXPORTS.md) and [the layout API
requests](NEEDS.md) for the lifetime of each loan.

The [native overlay](oracle/handoffs.json) runs unmodified tests through
K decisions and a Rust job carrier. Rust presents the solver trait,
keeps the typed pending payloads and performs API storage, tree, child
and fragment calls. K chooses the operation and owns the work cursors,
queue order, storage plan, publication and release decisions. The
adapter is substantial. [Scaffolding counts](README.md) exclude it from
ported K. No crate-wide independent review or adoption is claimed.

## Layout job calls after aa4e82d684

The six [layout API modules](NEEDS.md) now provide all seven requested
operations. I copied 29 files from the API without changing their
contents, including its frame and solver modules. The [job check](oracle/job-loans.json)
joins them with the original grid and layout declarations. The 14
upstream cases, a two-page child walk and a grid frame case passed
on optimized native, sanitized native, Pilot and Wasm. Eight seeded
faults failed their specific tests on all three native and Pilot arms.
These 16 checks are additional to the combined replay count.

The [frame case](oracle/provider_turns.lsrk) uses both constructors
and a real API call ticket. It tests cold eligibility, a zero-credit
yield, a charged resumption and a stale reply after cancellation.
It stops at the initialize action. The full provider still needs the
caller's actual storage for the resulting work. The integrated
grid and block runs use the typed Rust job carrier.

## Compile-only build

The steering baseline 9103dc16d5 and integration head 31a620780c
contain the identical grid tree `1745d7b445`. I checked both in a
clean clone on 3214567e with no Rust source directory and recorded
every attempted call to rustc, Cargo or Node. The same clone then
fast-forwarded locally to the lead commit.

| Revision | Exit | Seconds | Observed result |
|---|---:|---:|---|
| 9103dc16d5 | 1 | 67.08 | GdNames tried to run rustc for binding metadata |
| 31a620780c | 1 | 56.20 | Same Rust call |
| 16c6d333ef | 0 | 51.77 | Two Laser builds with Lean, zero host tool calls |

Both failures printed `native K build: Rust binding failed to compile:`.
With Rust available the older driver also schedules record and job
tests. The lead driver keeps binding generation and tests in the full
suite. Its [capture](oracle/build.json) matched byte for byte. The
[four driver tests](oracle/test_build.py) and audit passed in the clean
clone, which stayed clean. The coordinator still needs to merge the lead
branch for this behavior to reach integration.

### Previous driver and build measurements

The same build at df61003789 took 101.86 seconds
in a clean local clone with the group updates from 9103dc16d5 and the
lead changes. It had no Rust source directory. Guards rejected calls to
rustc, Cargo and Node. No guard fired. Exactly two Laser calls compiled
the same joined source including seven owners. Each target reported
4,122 approvals and 2,205 residual sites. The native archive contained
138,344 bytes and the Wasm module 122,435. The capture matched exactly.
A separate check found the same 210 function names in both artifacts,
including all 205 explicit ABI functions.

I also checked a clean local clone of origin/port/exact3 at 31a620780c.
The guarded command exited 1 after 1.53 seconds with
`native K build: Rust binding failed to compile:`. Its GdNames owner
invoked `rustc --emit=metadata`. A local fast-forward to 256a57e4a8
passed in 10.94 seconds with the same restrictions. All four build
tests passed there and the clone stayed clean. The coordinator owns
the integration branch. These local commits still need to land there.

On a clean checkout of the integration revision aa4e82d684, the
ordinary build can pass when Rust is installed. Blocking Rust exposed
a call to `rustc --emit=metadata` for GdNames. The command exited 1
with `native K build: Rust binding failed to compile:`. That revision
also schedules the shared record tests in build mode. The coordinator
still owns the integration ref.

After a local fast-forward to 7deda19347, the same guarded command
passed in 12.61 seconds. It made no calls to rustc, Cargo or Node.
The [four build tests](oracle/test_build.py) and evidence audit
passed separately and the checkout stayed clean. All 466 group files
matched that earlier combined run. No K or vectors changed then.

The earlier build capture recorded exactly two calls to
Laser. Both compile the same production K source with Lean. A clean
local clone of port/exact3 at aa4e82d684, fast-forwarded locally to
a294c7b232, ran `./check.sh build` in 10 seconds. Cargo, rustc and
Node were unavailable and the Rust tree was absent. A cold run of
the driver took 12 seconds. With those same tools blocked, a repeat on
a7a57627e6 took 127 seconds including a process startup delay. It
reproduced the build capture byte for byte. The clone stayed clean
and passed the audit.

The earlier native and Wasm builds also exposed 210 functions.
Each target reported 4,107 approved and 2,200 residual sites across
the join including seven owners. The first Wasm build failed at
gd_baseline_store because an arena cannot cross that ABI. The join
keeps both arena operations internal. A later attempt still invoked
rustc from the native binding generator and failed when it was
blocked. The [current recipe](PLAN.md) leaves session binding generation,
job tests and record round trips in the full check. The [study](research.md)
records 16 negative controls and the two compiler diagnostics.

## Verification

The [combined check](evidence.json) passed from a clean grid archive
at df61003789 in 49 minutes 24 seconds. The 20-minute limit applies
to the compile-only build. All 11 group scripts and the lead checks
ran with two group workers. The separate shared interface comparison
matched the integrated results. The [audit](oracle/audit.py) and all
11 [mutation-driver tests](oracle/test_sweeps.py) passed. All 470 group
files retained their contents and modification times in both the
archive and the checkout.

Optimized native, sanitized native and Pilot each passed 4,232 replay
tests. The 16 layout API checks ran separately. Of 591 rejected fixed
edits, 147 were newly checked, 435 matched ten unchanged groups and
nine matched independent placement controls. Five edits are pending.
The [historical sample](oracle/mutation-sample.tsv) is separate.

The [independent run](oracle/seam-runs/adopted.json) exercised 315 K
exports on macOS arm64. It passed all 65 grid tests including ignored
cases, 192 enabled block tests and 2,396 support rows. Block skipped
21 cases in the stock suite. The [additional checks](oracle/handoffs.json)
covered 56 pool loans and 35 release traces. The separate cancellation
test passed on both implementations. Both failed the incremental reuse
test on uncached seed 1 with identical tree output.

The default placement retirement capture left rung3 empty. The first
audit stopped at `assert integrated['rung3'] == run['rung3']`.
Running `python3 oracle/stock/retire.py --integrate` from the staged
placement group produced an independent capture with both suites.
That result passed the unchanged check.

The repository gate passed in 35.97 seconds. It checked seven budget
categories, 22 validation cases, issue formatting and 2,475 references
in 337 LLP documents across 74,418 files. It reported zero errors and
zero unchecked references. The local link check resolved 760 links.

### Clean repeat at 16c6d333ef

The full check passed again in 29 minutes 54 seconds, with all 470
group files unchanged. The audit matched 4,232 tests on each replay
build, 65 grid tests, 192 enabled block tests and 2,396 support rows.
All twelve groups reused 591 verified fixed results. Five sizing
edits remained pending. No new mutation sweep ran.

The comparison initially found a different hash for place.rs in the
sizing capture. Each raw hash matched its generated file. The only
difference in the files was the scratch directory in the third line,
a compiler command comment. Replacing just that directory with
`$WORK` in memory gave the same bytes. The placement K input, both
archives and cells.rs were identical. All other fields matched after
accounting for reuse counts and placement timing and temporary paths.
The committed capture retains the original hashes and fresh results.

While the combined run was active, two runs of `npm run check` passed
budgets, all 22 validation cases and issue formatting, then exited 1
with `LLP references and metadata: spawnSync python3 ETIMEDOUT` at
60.02 and 60.01 seconds. A repeat after the combined run also timed
out at that step after 60.01 seconds. All stages passed separately.
The reference scan checked 2,475 references across 337 documents and
reported no errors or unchecked entries.

At b8397c3cba the clean lead clone repeated the guarded build in
10.87 seconds. The audit passed. Only the report and lead notes had
changed since the full run. The repository gate passed all seven
budgets, then reported `ETIMEDOUT` for the caps tests, issues and
references and exited 1 after 60.06 seconds. Run separately, all 22
tests, issue formatting and the same 2,475 references passed.

### Earlier integration checks

The archived run at 42c0827ad8 finished in 39 minutes 21 seconds.
It passed the suite and audit with 4,205 tests per arm, 585 verified
fixed refusals and 466 unchanged group files. Its output matched the
stored capture apart from alternate scratch paths and placement times.
The sizing and placement updates arrived during that run.

The previous combined capture came from a clean archive of
2c51b72a2c. The full suite and its audit took 31 minutes 58 seconds,
including the delay starting tools. The 20-minute build budget applies
to the two production compiles above. Two workers ran all 11 group
scripts, then the lead checked the shared interfaces, named lines
and integrated solver.
All 65 grid tests and 192 enabled block tests passed. The combined
run included the same two production build commands and source as the
isolated build. Subsequent changes separated host bindings from
`build` and added inventory and result checks. The audit rejected
seven alterations to the recorded commands, owners, source hash,
artifact sizes and Lean counts.

Apart from the two new commands and their results, only placement
timing and temporary paths changed. The geometry, job loan and name
stress captures matched byte for byte. In both the archive and
checkout, all 466 group files retained their contents and modification
times. The 585 fixed rejections were verified from stored results.

The [compile-only tests](oracle/test_build.py) passed the two-call
case and rejected 14 failed compiler outcomes and two invalid joins.
All eight [mutation driver tests](oracle/test_sweeps.py) passed. No
new mutation sweep ran. During a host delay on a7a57627e6 the budgets
passed, then `npm run check` reported ETIMEDOUT in the caps tests,
issues and references and exited 1 at 60.07 seconds. The standalone
reference check passed for 337 documents, 2,371 references and 66,380
files, with zero errors or unchecked entries.

The clean clone at 82479d1b50 reproduced the compile-only capture
in 15 seconds. The audit and three build tests passed there. After
the combined suite finished, `npm run check` passed seven budget
categories, all 22 validation tests and issue formatting, then hit
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and exited
1 at 60.02 seconds. The separate reference scan passed again with
the same counts in 70 seconds. A retry on f528197831 passed
the same first three stages and timed out in references at 60.01
seconds. During a second checkout, a844c526f3 passed budgets and
timed out in the caps tests, issues and references at 60.03 seconds.

On 54562dc7d0, running the four stages separately passed all seven
budgets, 22 validation cases, issue formatting and 2,371 references
in 337 documents across 66,380 files. There were no errors or
unchecked references. The reference scan alone took 178 seconds.
The unchanged `npm run check` passed budgets, then reported
`ETIMEDOUT` for the caps tests, issues and references and exited 1
after 60.04 seconds. The repository time limit remains unresolved.

The earlier combined check ran from a clean archive of
c22aa7543e with Laser 3214567e, Lean and rustc 1.100.1. The
[comparison manifest](oracle/baselines/grid-seams/adoptcost.json)
records the same tree and tool hashes. All 466 group files retained
their contents and modification times. The lead records a separate
[geometry result](oracle/geometry-run.json). Each group keeps its own
standalone evidence.

I repeated the combined check in an archive of 3893bac253 with two
group workers. The fresh audit passed. The joined result, provider
hashes, geometry capture and name stress data matched the committed
capture. Only the placement fixture duration and temporary command
paths changed. The archive and the source checkout each kept all 466
group files unchanged. The additional job checks landed during this
run. They passed separately and in the earlier build mode, which
needed no Rust checkout but still checked generated bindings with rustc.

An earlier combined run used an archive of d95723054c
with the lead's fixed result checks staged before commit 733998ebfe.
Both workers ran on 3214567e. It took 18 minutes 5 seconds. The joined
solver, all 16 substitutions, replays, native comparisons and stock
results matched the full run. This run also exercised the 16 layout job
cases and their eight controls. All 466 group files kept their contents
and modification times in both trees.

The [fixed input manifest](oracle/fixed-inputs.json) identifies the
measured tree, inputs, compiler and outcomes. All 585 refusals matched
the earlier run, including 68 in the geometry capture. The combined
check reused them. No production K or vector changed, so no new
random sample ran. Both [sample commands](oracle/sweep.py) passed
on the original inputs for all 14 lead paths using seven distinct
fallback checks. The [change index](oracle/sweep-inputs.json) gives
no new measurement credit for the historical samples.

The first audit stopped at `placement_snapshot(run) == placement_snapshot(recorded)`.
The current command reads K_PIN. The macOS capture also used
GRID_COMPILER_COMMIT. Both yielded the same 40-digit revision.
The audit now compares that revision and accepts either command spelling.
It rejected three altered revisions, three unknown commands and three
omissions. [Four tests](oracle/test_sweeps.py) also checked invalidation,
outcome integrity, caps and explanations for survivors. The audit passed
in the staged tree, checkout and a clean archive of fa443aaa8a.

Four repository checks across fa443aaa8a and a6e1d8e3d7 passed 22 of
22 validation cases and the issue format check, then reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` at the
60-second gate limit. Running `python3 ref-check` separately passed
with 337 documents and 2,371 references in 66,377 files. There were
zero errors and zero unchecked references.

The follow-up [fixed driver](oracle/fixed.py) separates a stale input
from a changed mutation target. A pin or script change alone starts
no automatic sweeps. If only some files in a fixed group are eligible,
the run stops before sweeping unchanged files. The provider needs
matching evidence or the coordinated freeze. All 585 faults map to
68 files. The highest count on one file was 27. The eight driver
tests passed. Five sets of unchanged witnesses passed the new native
probe. These tests added no refusal claims. The old build mode on
c13671638f passed with the same 30 imports and 16 job cases.

The repeat from a clean archive of 3ac7c20ba1 passed in about
17 minutes, including 65 grid tests, 192 enabled block tests,
2,396 support rows and 4,205 tests per arm. The only capture differences
were placement elapsed time and temporary paths. The 466 group files
kept their contents and modification times. The guard landed while
that run was in progress. Repeating the staging step on c13671638f
matched all 287 provider files checked and the named-line outcomes.

On eed1f992f3 the first repository gate reported ETIMEDOUT in caps
tests, issues and references. The second timed out in references.
Running all four commands separately passed seven budget categories,
22 validation cases, issue formatting and 2,371 references across
337 documents in 66,378 files. The reference scan reported zero
errors and zero unchecked entries. With the combined run finished,
the unchanged `npm run check` on fbe2497af3 passed in 40.61 seconds.
It reported the same counts.

The individual interface captures remain on 335a4d45. The
[post-merge run](oracle/seam-runs/adopted.json) and the combined
suite on 3214567e used the same joined libraries. Both exercised
the native and Wasm checks, omitted operations and wrong answers.
Each JSON test command must report every requested entry as complete.
The [validator](oracle/test_entries.py) rejected all 26 altered
reports, including timeouts, entry errors and inconsistent counts.

A fresh seam run verified that the installed names, tracks and sizing
bodies match the published adapters, allowing for binding paths and
the original names tests. It reproduced 65 grid and 192 enabled block
passes and 2,396 support rows. All 466 group files retained their
contents and modification times. The only difference in the capture
was the command reading K_PIN directly. Both pin variables gave the
same compiler. In scratch the [audit](oracle/audit.py) rejected six
edits to the supplemental captures, including a false arithmetic pass
and a missing named-line control.

In the first Update 7 run the root harvester stopped with
`error[E0463]: can't find crate for exact_layout_grid`. The concurrent
sizing benchmark disabled LTO and replaced a library in the shared
Cargo directory. The root now builds the Rust reference under a private
target. The sizing benchmark has a separate target as well.

The [base check](oracle/base_snapshot.py) verifies three files from
snapshot 007. All three have the same bytes as in 006. The first
inventory check failed on a reference to the old directory. I fixed
the ledger and reran it. The first full sizing mutation run stopped
with LSR0102 because its isolated indefinite-space test lacked
gd_sz_free_after. The lead temporarily staged the missing helper
with that test.
Sizing has since moved it into the extracted test block. The compiler
error earned no mutation credit. Both publications now transfer the
coverage loan. The [staged runner](oracle/groups.py) checks the frame
changes installed by placement before executing sizing's fault tests.

An earlier placement run failed to find oracle/arena_replay.py
in scratch. A later audit found stale placement stress results after
an owner change. The staged check now includes the arena module and
Node driver, and the stress capture covers 4,096 trees on the same
compiler as the current run.

The repository gate timed out with `spawnSync python3 ETIMEDOUT`
after passing all 22 validation cases and the issue format check.
Running the reference validator alone passed with 337 LLP documents,
2,305 references and no errors or unchecked references. After the
group checks finished, the unchanged `npm run check` passed in
34.27 seconds. Its reference scan counted 60,879 files, 337 LLP
documents, 2,305 references and zero errors or unchecked references.

During the repeat, two attempts timed out in the caps tests. The
issue and reference checks also reported ETIMEDOUT. A third reached
the reference scan and timed out there. The standalone scan passed.
The unchanged gate then passed in 47.88 seconds with all 22 validation
cases, issue format and 2,371 references across 337 LLP documents.
It reported zero errors and zero unchecked references.

## Current checks by group

There are 596 fixed edits across 68 files, at most 31 per file.
The [stage record](oracle/refusal-stages.tsv) lists 40 placement and
107 sizing edits. The fast stage caught 143. The provider test caught
the remaining four, involving initial distribution, a prefix boundary,
a saturated product and a reversed span. The [input manifest](oracle/fixed-inputs.json)
keeps ten unchanged groups separate from the nine reused placement
controls. Five sizing edits have changed dependencies but unchanged
targets and vectors. They remain pending with no refusal credit.

Each row counts the same cases on optimized native, sanitized native
and Pilot. Each Wasm count describes that group's own cases. Some
overlap with the other builds.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 2,360 | 68 | 10,384 helper results and 46,454 calls |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 594 | 49 | 594 tests including 488 arena cases, plus 227 probes |
| sizing | 115 | 107 | 64 axes each with arenas and bounded storage |
| position | 64 | 21 | 1,198 rows |
| lanes | 100 | 14 | 100 arena tests and 2,111 rows |
| support | 111 | 48 | 111 arena tests and 2,452 rows |
| lane_updates | 159 | 50 | 2,437 rows |
| patch | 66 | 45 | 476 rows and 12 guards |
| simple | 40 | 32 | 290 rows and 7 guards |
| frame | 330 | 67 | 6,266 rows |
| shared | 11 | 0 | 11 shared interface tests |

The separate provider checks passed 239 track replays and 124 native
owner cases, plus 130 sizing replays and 96 native owner cases. The
name owner also passed 64 cycles and 21 adapter probes. The
[placement check](oracle/placement-macos/stress.json) matched 478,914 steps
on 4,096 trees including 459 refusals.

### Native integration and fault sampling

* The [named-line check](oracle/name-controls.json) compared all 13
  public functions with Rust. All responded to a changed K reply or
  a withheld write. All 13 separate builds that discarded the result
  and returned the Rust answer were rejected. The separate arithmetic check remains open for tracks.
* All 65 grid tests passed, including normally ignored cases. Block
  passed 192 enabled tests with 21 ignored. The adapter reproduced
  2,396 support calls, 56 pool cases and 35 release traces.
* Two normally ignored block cases ran separately on each implementation.
  Cancellation passed. Incremental reuse failed on uncached seed 1 in
  both builds with [identical tree output](tracks/oracle/uncached-seed-1.txt).
  The [handoff results](oracle/handoffs.json) include the test name
  and output hash.
* All 30 shared records and 198 fields passed in both directions on
  optimized native, sanitizer, Pilot and Wasm. The core library
  without the seven owners had 3,981 Lean approvals and 2,143 sites
  retaining runtime checks.
  The complete build passed with a missing Rust source directory.
  Geometry, placement and frame passed that check separately in
  earlier runs.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 315
  native K exports for duplicate definitions.
* [Geometry](oracle/geometry-run.json) reproduced 3,058 targeted Rust
  rows and 46,454 full calls. The second capture checked 27 operations
  and detected all 27 omitted calls even when supplied correct answers.
* Sizing matched 25 release owner cases and 108 public edge probes
  per profile. All four settings compared one million finalizations
  and one million axes each, including 226,291 axes with saturated
  factors. The two checked runs each caught 563,327 finalization
  panics and 82,296 axis panics. The two wrapping runs each caught
  zero and 59,748 respectively. The checks rejected ten skipped
  methods, a discarded finalizer and
  altered results. The original grid suite failed for a skipped
  lookup, a substituted reply and a query for the next line.
  The owner refused a retry on a failed draft.
* [Placement on macOS](oracle/placement-macos/evidence.json) and
  [Linux](place/evidence.json) agreed on all 594 tests. The adapter
  checked 59 cases and detected 26 skipped calls including retirement
  and release, plus a forced zero delta. Cancellation originally left the wrong queue length on
  190 sparse and 180 dense prefixes. After the fix all
  [2,924 prefixes](oracle/placement-macos/retirement.json) matched,
  including those original schedules. Dropping any of the five cleanup
  batches failed the comparison. Four boundary mutations had matching stored
  refusals. One tests a private K presence flag outside the Rust API.
* [Frame](frame/evidence.json) replayed 6,266 distinct cases, including
  the observed phase changes and 64 seeded FIFO and baseline traces.
  All 330 tests passed on each of three builds and all 67 fixed mutations
  were rejected. [Native name stress](oracle/stress.json) matched
  23,800 comparisons. The [mixed lane check](oracle/mixed.json)
  matched 512 trees at two budgets.
* The historical sample covered 77 implementation files. The checks rejected
  1,404 of 1,444 edits after follow-up. The [sizing inputs](oracle/sizing-sample-42c0827ad8.json.gz)
  preserve the changed files from 42c0827ad8. The audit checks those
  edits against their original lines. Of 240 earlier sizing edits, 221
  failed immediately and [14 more](oracle/provider-mutation-sample.tsv)
  failed the added checks. The [shared sample](oracle/shared-sample.tsv)
  rejected 110 of 112 edits. [Lead explanations](mutation-survivors.tsv)
  and [tracks explanations](tracks/mutation-survivors.tsv) account for
  all 40 equivalent changes.

## Costs and remaining limits

The [updated comparison](oracle/baselines/grid-seams/README.md)
uses the same 150 pairs of workloads, iteration counts and checksums
as the earlier run. Median time and median peak RSS favored Rust
on all ten integrated workloads. In the 16-child solve the median
time increased by 261.91% and ranks 4 and 12 were +257.37% and
+305.35%. The Rust repeat was −0.98%. Median process peaks were
3,883,008 bytes for Rust and 4,276,224 for K with the host adapter.
These are measurements under concurrent load. The ordinary solve
remains a clear regression.

Two 11-pair runs of fractional sizing with identical binaries gave
+50.83% and +3.22% median time. The second Rust arm moved +30.31% and
−12.70%. Median peaks in the repeat were 3,768,320 bytes for Rust and
3,735,552 for K. Section parity is unresolved.

The [earlier comparison](oracle/baselines/grid-seams/README.md)
records 150 integrated pairs and two sets of 11 paired measurements
for sizing and placement. The 16-child solve took 265.54% longer
than shipping Rust at the median. Ranks 4 and 12 were +255.69% and
+284.77%. Median process peaks were 3,866,624 bytes for Rust and
4,276,224 for the overlay. The first section median was −53.30% with a
+25.46% Rust repeat. After the group checks ended, the same binaries
gave +16.07% with a +1.07% Rust repeat. Parity remains unresolved. The [study](research.md) describes the
controls and sources of noise.

The earlier [geometry allocation experiment](oracle/baselines/capacity/README.md)
kept the same inputs and K code. The median ordinary solve took
45.06% less time than the default overlay in six alternating rounds.
The trial's separate Rust comparison was still 133.15% slower at the
median. It remains a scratch variant with narrower test coverage.

Shared record edits, boolean fields, nested records and a generated
owner importing declarations passed the earlier reproductions on
335a4d45. Generated owners still need executable code in the entry
file. The lane picker copies a bounded depth prefix because an
Arena[i64] cannot lend it as a slice. The root adapts the tracks Wasm
harness in scratch. Separate K sessions still cannot lend one another
their arenas. Placement returns an optional signed delta. Sizing
reconstructs the tag and K handles the absent line. A reversed span
fails earlier than in Rust. Other panic messages, direct access to
tracks and gap, and the axis cap of 2,147,483,646 remain differences. Rust still supplies typed
layout loans. The lane's BLOCKERS.md records the group requests
and reproducers.

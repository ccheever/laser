# Grid integration report

Keep shipping Rust. The experimental solver passes the original
grid and enabled block suites with all 16 source modules replaced.
The ordinary solve takes 3.66 times as long as Rust at the median.
All ten integrated comparisons favor Rust. A separate arithmetic
check found two correctness issues in the published solver. Tracks
and sizing choose the wrong arithmetic mode when the Rust flags
differ. Sizing also loses caller-visible changes when a panic is caught.

The [combined inventory](oracle/groups.py) counts newlines in each
assigned file at Exact3 fa6a2bcc. The original assignment counted an
extra final line in each of the 22 files.

| Highest published rung | Source files | Test files |
|---|---|---|
| 4 | 0 | 0 |
| 3 | 16 complete, 12,671 lines | 6 replayed, 3,033 lines |
| 2 | 0 | 0 |
| 1 or 0 | 0 | 0 |

The published ledgers still count tracks.rs and sizing.rs at rung 3.
The new failures affect those two rows (1,694 lines). That leaves
14 source rows (10,977 lines) outside this finding. The group writers
own corrections to those files and their ledgers.

## Overflow checks and caught panics

The [arithmetic run](oracle/arithmetic.json) exited 1 with
`published diverged in 3/4 modes. See oracle/arithmetic.json.`
The [driver](oracle/arithmetic.rs) keeps both slices alive across
unwinding and compares the caller's rows on equal replies. Each
mode uses the same 4,096 generated inputs.

| Debug assertions | Overflow checks | Rust panics | Published panics | Unequal replies | Different rows on equal replies |
|---|---|---:|---:|---:|---:|
| Off | Off | 0 | 0 | 0 | 0 |
| Off | On | 2,295 | 0 | 2,295 | 0 |
| On | Off | 0 | 2,295 | 2,295 | 0 |
| On | On | 2,295 | 2,295 | 0 | 2,165 |

Both mixed modes also disagreed on one multiplication and one line
offset. Passing the overflow mode explicitly and restoring the rows
before raising the panic still left three differences per checked
mode. Moving the minimum-weight guard after the freeze in the scratch
owner closed all three. The proposal matched all 16,384 case runs
and eight direct probes. The [requested fixes](LEAD-NOTES.md) remain
with the group writers. The ordinary suite uses the published build.

## Three shared interfaces

The [inventory](SEAMS.tsv) counts six unique consumer files with
5,325 lines. Each interface touches lib.rs, so their individual
counts overlap. After the first inventory the sizing group reopened
one source row. The [place](place/coverage.csv) and [sizing](sizing/coverage.csv)
publications now share the K placement owner. This closes the
1,015-line sizing row. The [lead notes](LEAD-NOTES.md) record the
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
These 16 checks are additional to the 4,205 in the combined capture.

The [frame case](oracle/provider_turns.lsrk) uses both constructors
and a real API call ticket. It tests cold eligibility, a zero-credit
yield, a charged resumption and a stale reply after cancellation.
It stops at the initialize action. The full provider still needs the
caller's actual storage for the resulting work. The integrated
grid and block runs use the typed Rust job carrier.

## Compile-only build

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
still match the combined run below. No K or vectors changed.

The [build capture](oracle/build.json) records exactly two calls to
Laser. Both compile the same production K source with Lean. A clean
local clone of port/exact3 at aa4e82d684, fast-forwarded locally to
a294c7b232, ran `./check.sh build` in 10 seconds. Cargo, rustc and
Node were unavailable and the Rust tree was absent. A cold run of
the driver took 12 seconds. With those same tools blocked, a repeat on
a7a57627e6 took 127 seconds including a process startup delay. It
reproduced the build capture byte for byte. The clone stayed clean
and passed the audit.

The native archive and wasm32 module expose the same 210 functions.
Each target reported 4,107 approved and 2,200 residual sites across
the join including seven owners. The first Wasm build failed at
gd_baseline_store because an arena cannot cross that ABI. The join
keeps both arena operations internal. A later attempt still invoked
rustc from the native binding generator and failed when it was
blocked. The [current recipe](PLAN.md) leaves session binding generation,
job tests and record round trips in the full check. The [study](research.md)
records 16 negative controls and the two compiler diagnostics.

## Verification

The [combined capture](evidence.json) comes from a clean archive of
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

Each of the optimized native, sanitizer and Pilot runs passed 4,205
tests. The earlier run rejected all 585 fixed mutations. Wasm counts describe
different inputs and sometimes overlap the same cases.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 2,360 | 68 | 10,384 helper results and 46,454 calls |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 578 | 45 | 578 tests including 472 arena cases, plus 227 probes |
| sizing | 104 | 105 | 64 axes each with arenas and bounded storage |
| position | 64 | 21 | 1,198 rows |
| lanes | 100 | 14 | 100 arena tests and 2,111 rows |
| support | 111 | 48 | 111 arena tests and 2,452 rows |
| lane_updates | 159 | 50 | 2,437 rows |
| patch | 66 | 45 | 476 rows and 12 guards |
| simple | 40 | 32 | 290 rows and 7 guards |
| frame | 330 | 67 | 6,266 rows |
| shared | 11 | 0 | 11 shared interface tests |

The separate provider checks passed 239 track replays and 124 native
owner cases, plus 119 sizing replays and 96 native owner cases. The
name owner also passed 64 cycles and 21 adapter probes. The
[placement check](oracle/placement-macos/stress.json) matched 478,914 steps
on 4,096 trees including 459 refusals.

### Native integration and fault sampling

* The [named-line check](oracle/name-controls.json) compared all 13
  public functions with Rust. All responded to a changed K reply or
  a withheld write. All 13 separate builds that discarded the result
  and returned the Rust answer were rejected. The arithmetic comparison
  reproduced its findings byte for byte on a second run.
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
  without the seven owners had 3,970 Lean approvals and 2,140 sites
  retaining runtime checks.
  The complete build passed with a missing Rust source directory.
  Geometry, placement and frame passed that check separately in
  earlier runs.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 313
  native K exports for duplicate definitions.
* [Geometry](oracle/geometry-run.json) reproduced 3,058 targeted Rust
  rows and 46,454 full calls. The second capture checked 27 operations
  and detected all 27 omitted calls even when supplied correct answers.
* Sizing matched 25 release owner cases and 91 public edge probes
  in each profile. Debug and release each compared one million
  finalizations and one million axes, including 226,291 axes with
  saturated factors. The
  checks rejected ten skipped methods, a discarded finalizer and
  altered results. The original grid suite failed for a skipped
  lookup, a substituted reply and a query for the next line.
  The owner refused a retry on a failed draft.
* [Placement on macOS](oracle/placement-macos/evidence.json) and
  [Linux](place/evidence.json) agreed on all 578 tests. The adapter
  checked 59 cases and detected 24 skipped calls, a forced zero
  delta and skipped retirement and release. Cancellation originally left the wrong queue length on
  190 sparse and 180 dense prefixes. After the fix all
  [2,924 prefixes](oracle/placement-macos/retirement.json) matched,
  including those original schedules. Dropping any of the five cleanup
  batches failed the comparison. Four new boundary mutations were
  rejected. One tests a private K presence flag outside the Rust API.
* [Frame](frame/evidence.json) replayed 6,266 distinct cases, including
  the observed phase changes and 64 seeded FIFO and baseline traces.
  All 330 tests passed on each of three builds and all 67 fixed mutations
  were rejected. [Native name stress](oracle/stress.json) matched
  23,800 comparisons. The [mixed lane check](oracle/mixed.json)
  matched 512 trees at two budgets.
* The sample covered 77 implementation files. The checks rejected
  1,404 of 1,444 edits after follow-up. Of 240 sizing edits, 221
  failed immediately and [14 more](oracle/provider-mutation-sample.tsv)
  failed the added checks. The [shared sample](oracle/shared-sample.tsv)
  rejected 110 of 112 edits. [Lead explanations](mutation-survivors.tsv)
  and [tracks explanations](tracks/mutation-survivors.tsv) account for
  all 40 equivalent changes.

## Costs and remaining limits

The [latest comparison](oracle/baselines/grid-seams/README.md)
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
their arenas. Placement returns an optional signed delta. The sizing
adapter translates absence to zero. K rejects empty or reversed spans
and limits an axis to 2,147,483,646 tracks. Rust still supplies typed
layout loans. The lane's BLOCKERS.md records the group requests
and reproducers.

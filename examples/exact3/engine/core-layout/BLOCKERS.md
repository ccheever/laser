# Core layout

## Pinned oracle fails before K

cargo test --offline --locked -p exact-core-layout, growth target,
engine/core-layout/tests/growth/table.rs:661

    assertion `left == right` failed: layout/api/src/style.rs:800
      left: Some("}")
     right: Some("let end = (self.offset + TEXT_PART_BYTES).min(text.len());")

The text appears at line 864. Rung 3 requires the unchanged crate tests.
The coordinator needs a corrected oracle pin. No source or test changed.
Trying exact-core-link also failed while building the stock product_grid
example with E0063, missing field `clipboard` in initializer of `Links`
at engine/core-link/examples/../tests/fixtures/products/grid.expr:1:1.
The complete exact-core-cost package passes as a dependent.

## Other pinned failures

The stock --no-fail-fast run completed 146 passed, 3 failed, 34 ignored.
Two additional failures in turns were

    tests/turns.rs:576 assertion left == right failed: 65544-byte allocations
      left: 2
     right: 3
    tests/turns/census.rs:311
    LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs

Stock exact-core-plan passed 457 and failed 1 (tests/census.rs:344)

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    tests/census.rs:355 called Result::unwrap() on an Err value: Any { .. }

No ledger or allocation expectation was updated.

Stock exact-core-http and its adapter run each passed 6 and failed 1

    extra_linear_row_work, engine/core-http/tests/cost_controls.rs:385:21
    assertion left == right failed
      left: (2, 4, 0, 1)
     right: (2, 10, 0, 1)

The first adapter build gave E0463, can't find crate for exact_core_layout
in engine/core-link/src/grid.rs. Passing -Ldependency for the generated
rlib to downstream crates fixed this build failure.

## Remaining implementation boundaries at 3214567e

K now owns the template directory, select protocol, reservation versions,
tagged undo records and edit protocol. There is no remaining compiler
block on representing those payloads, callbacks or loans.

The 12 other files still need the live driver and its job loans. Each
row gives one required operation, the Rust call site and the upstream implementation or trait
declaration. Paths starting with api refer to layout/api and core to
engine/core. The ranges count physical Rust lines with corresponding
K work. The fraction is the rest of the file divided by its full size
at the pin. It includes comments, embedded tests and surrounding Rust
glue. This is an upper bound for unfinished scope. Some of that work
could proceed independently of the missing operation.

| Source and probe | K ranges | Still outside K | Integration still required |
|---|---|---:|---|
| [convert.rs](repro/convert.lsrk) | 97–100, 137–151 | 370/389 (95.1%) | L31 must intern a linear length in this turn. See api/src/incremental.rs:349. |
| [flush.rs](repro/flush.lsrk) | 29, 216–239 | 224/249 (90.0%) | L103 must resume root validation and return the receipt batch. See api/src/incremental/revalidate.rs:11. |
| [inline.rs](repro/inline.lsrk) | 97–98, 110–111, 341–357, 612–622, 799–814, 861, 868–870, 923 | 964/1017 (94.8%) | L661 must install text style and invalidate a paragraph transactionally. See api/src/incremental.rs:730. |
| [leaf.rs](repro/leaf.lsrk) | 522–531, 559–573, 582, 754–806 | 1400/1479 (94.7%) | L682 must replace a measured leaf and invalidate the old contract. See api/src/incremental.rs:699. |
| [lib.rs](repro/lib.lsrk) | 277–279, 370–378, 382, 405–413, 422–424, 561–562 | 1419/1446 (98.1%) | L359 must transfer a live job to a bounded release queue. See api/src/retirement.rs:123. |
| [math.rs](repro/math.lsrk) | 349–371 | 846/869 (97.4%) | L736 must intern nonlinear calculation nodes with rollback. See api/src/incremental.rs:363. |
| [modal.rs](repro/modal.lsrk) | 356–389 | 399/433 (92.1%) | L148 must replace a shared style with turn rollback. See api/src/incremental.rs:655. |
| [observations.rs](repro/observations.lsrk) | 185, 192, 344–350 | 590/599 (98.5%) | L47 must retrieve the committed fragment for an observed owner. See api/src/incremental.rs:1218. |
| [state.rs](repro/state.lsrk) | 40–41, 134, 185–186 | 197/202 (97.5%) | L148 must serialize accepted job state for rollback comparison. See api/src/incremental/state.rs:22. |
| [table.rs](repro/table.lsrk) | 39–46, 276–297, 653–799, 1275–1295 | 1116/1314 (84.9%) | L840 must reparent an ordered child with journal and invalidation. See api/src/incremental.rs:780. |
| [terminal.rs](repro/terminal.lsrk) | 16–130 | 163/278 (58.6%) | L276 must forward a synchronous flush into a K layout driver. See core/src/layout_seam/driver.rs:336. |
| [unmount.rs](repro/unmount.lsrk) | 7–8, 84 | 157/160 (98.1%) | L70 must step job removal with the undo journal and orphan progress. See api/src/incremental.rs:873. |

Run `python3 repro/check.py` with RUST_TREE and the compiler environment.
The check also runs inside `./check.sh`. The refresh to 49a000de2
supersedes the original 12 missing-symbol probes. Eleven typed calls
now compile against the 111-file layout/api join. Only the terminal
flush_sync probe still produces LSR0102. See
[repro/diagnostics.txt](repro/diagnostics.txt). The probes verify the
signatures and Rust source sites. They earn no coverage.

The integration gap is now the owner of the live loans. For convert and
math, the K calculation table must share the job's allocation and
rollback point. For leaf, inline, modal, table and unmount, a mutation
needs the live LaTxnState, tree and heap, dirty set, journal and
where applicable the crossed-node set. Calling the helper on a copy
would miss solver and cache effects. Flush must drive the revalidation
boundary to completion with those effects. Observations and state need
the resulting accepted rows, questions, owner order and fragment
lifetimes. Retirement needs the owning release queue and a live job
slot. The layout transaction ledger still leaves typed mutation
payloads and live solver and cache effects in Rust. The existing mixed
driver owns the Rust job. The harness uses the dependency's orphan
step on a loaned replay window and makes no wider integration claim.

The engine/core snapshot supplies CoreRoot, CoreText, measurements
and deltas. Its layout_seam/session.rs is
untouched. Its driver.rs supplies data with delegation still in Rust.
A shaper or emitter can answer an explicit request, but the driver
must still own the running job, its accepted results and the order of
publication. The current adapter keeps those duties in Rust. Calling
that adapter from a K request loop would leave the work there.

The other 32 test files still need complete replay of live driver,
allocation, census, drop or generated case inputs. Passing a test
through the mixed adapter does not show that every case ran in K.

## Test scopes still lacking complete replay

The 32 rows below account for 17,776 physical lines. The count is
the scope without a complete case replay, including fixtures. It does
not measure lines of missing K. For inline_tests.rs all 12 cases supply
inputs to the K routing or line-store tests. None has a complete
independent glyph and solver replay. Rust tests stay in Rust.

Each row names one dependency or fixture issue and links to the smallest
probe shared by tests that need that operation. A positive signature
check does not create the live job. The two source assertions and the
envelope metadata are Rust fixture issues. They do not imply a compiler
defect. Run `python3 repro/tests/check.py` after the source checks.

| File | Lines | Probe | Remaining dependency |
|---|---:|---|---|
| `src/inline_tests.rs` | 1498 | [tests/shape](repro/tests/shape.lsrk) | A live shaped run must reach EXGL and final glyph geometry after routing. |
| `src/text_edit/tests.rs` | 486 | [tests/measure](repro/tests/measure.lsrk) | The styled summary needs a real TextSource reply attached to the measured leaf. |
| `tests/bounded_runs.rs` | 604 | [flush](repro/flush.lsrk) | A resumable core turn must charge each real root poll. |
| `tests/bounded_runs/held.rs` | 181 | [lib](repro/lib.lsrk) | A held release owner must retire its job in bounded steps. |
| `tests/bounded_runs/product.rs` | 609 | [flush](repro/flush.lsrk) | A product host reply must resume the pending publication. |
| `tests/delegated_seam.rs` | 284 | [flush](repro/flush.lsrk) | A delegated block job must publish changed row geometry. |
| `tests/fit.rs` | 106 | [tests/measure](repro/tests/measure.lsrk) | Intrinsic fit needs the measured reply from the solver's current width offer. |
| `tests/fresh.rs` | 261 | [state](repro/state.lsrk) | Each generated turn needs an independent accepted state for the fresh comparison. |
| `tests/generated/mod.rs` | 1235 | [state](repro/state.lsrk) | The generator must be able to read a complete published tree from K. |
| `tests/generated/revalidate.rs` | 15 | [flush](repro/flush.lsrk) | The roots future must resume against the same checkpoint and budget. |
| `tests/growth.rs` | 912 | [flush](repro/flush.lsrk) | Retired instructions must cover the complete live poll at every size. |
| `tests/growth/defects.rs` | 504 | [tests/shape](repro/tests/shape.lsrk) | A late shape reply must be delivered to the paused comparison. |
| `tests/growth/driver.rs` | 373 | [terminal](repro/terminal.lsrk) | The synchronous reading needs the same core driver and text source. |
| `tests/growth/envelopes.rs` | 97 | [tests/envelope](repro/tests/envelope.lsrk) | Rust-only limit metadata has no driver invocation to capture. The reduced check covers queued writes only. |
| `tests/growth/fallback.rs` | 61 | [tests/shape](repro/tests/shape.lsrk) | Fallback ranges need the live run and original scalar offsets. |
| `tests/growth/scripts.rs` | 1121 | [flush](repro/flush.lsrk) | Solver scripts must advance the job and supply actual charge counters. |
| `tests/growth/sites.rs` | 828 | [inline](repro/inline.lsrk) | A resumed style change must reach the live line interner. |
| `tests/growth/table.rs` | 1006 | [tests/source](repro/tests/source.lsrk) | The pinned source citation fails on stock Rust at style.rs line 800. |
| `tests/growth/worlds.rs` | 608 | [tests/measure](repro/tests/measure.lsrk) | The world builder must register measured leaves on a real session. |
| `tests/incremental_boundary.rs` | 796 | [flush](repro/flush.lsrk) | Incremental root validation must return solver work and accepted geometry. |
| `tests/laws.rs` | 588 | [lib](repro/lib.lsrk) | The live turn must retain job lifetime and release accounting. |
| `tests/reviewed.rs` | 1143 | [flush](repro/flush.lsrk) | Overlay and root positioning need the final solver deltas. |
| `tests/rollback.rs` | 798 | [state](repro/state.lsrk) | The full job state must be observable after rollback of each prefix. |
| `tests/rollback/columns.rs` | 509 | [table](repro/table.lsrk) | Column edits need journalled child moves on the live tree. |
| `tests/rollback/columns/lists.rs` | 178 | [observations](repro/observations.lsrk) | Virtual lists require committed fragments across resumed columns. |
| `tests/turns.rs` | 639 | [tests/shape](repro/tests/shape.lsrk) | The live grapheme table must expose the allocation events counted at line 576. Stock differs. |
| `tests/turns/census.rs` | 340 | [tests/source](repro/tests/source.lsrk) | The pinned public-method ledger has no txn_set_text_style entry. |
| `tests/turns/drops.rs` | 856 | [lib](repro/lib.lsrk) | Dropping an unfinished shape or release needs observable reclamation. |
| `tests/turns/lists.rs` | 373 | [lib](repro/lib.lsrk) | List destruction must expose retained fragments on the release owner. |
| `tests/turns/page.rs` | 278 | [tests/shape](repro/tests/shape.lsrk) | A page job needs a live ticket to deliver shaping and resume. |
| `tests/turns/shapes.rs` | 300 | [flush](repro/flush.lsrk) | A single layout must be comparable under whole and partitioned polling. |
| `tests/turns/stage.rs` | 189 | [flush](repro/flush.lsrk) | A staged viewport needs the same root receipts across repetitions. |

## Friction

* The new native owners accept an imported public record and all
  executable methods in the entry file. The combined replay flattens
  these modules and checks duplicate names. A combined build with
  several selected owners and the ordinary exports would avoid joining
  generated Rust modules.
* The table replay tried `s.as_slice().take(n)` for fixed record rows
  and `s.as_slice()` for arena rows. Both gave LSR0107 on this pin.
  The production operation accepts a checked count and a typed slice.
  One test leaves a valid group just beyond the count. Uniform slice
  operations on typed rows would remove that argument.


K uses fixed word slices in place of Track::MinMax(Breadth, Breadth).
I would use a payload variant with a typed borrowed sequence if available.
Nested layout records and floating fields still need a fixed source join.

* The first private undo payload experiment used a payload sum and the
  first text holder stored a Slice. Both were rejected. Eight words
  plus a stable metadata index now encode each undo item. Text uses
  checked byte offsets for the life of one version. Typed payload
  constructors with an explicit transfer of a handle would simplify
  validation and make invalid combinations harder to represent.
* A function-typed emitter was rejected. K now returns actions and
  consumes typed results through explicit stages. A checked request
  enum with a payload type per reply would reduce manual tag checks.
* A joined library could previously compile with missing names. The
  checker now rejects a deliberate missing call and the harness scans
  joined names for duplicates. I would like duplicate diagnostics on
  the joined source, with both original file locations.
* A first direct public probe with LaCalcTerm also got LSR0105,
  “nested outcome has no checked foreign mirror”. A private function
  can use the shared type. The cross-language data uses scalar words
  and slices. A checked nested mirror would reduce manual conversion.
* The f32 comparison uses typed zero and signed-zero fixtures.
  Mutation testing needed explicit malformed input and scratch
  canaries to detect a write past a zero-length result. I would like
  compile-time diagnostics on inline floating expressions that infer
  an unintended precision.
* The first full tree fixture trapped on WebAssembly with “RuntimeError:
  memory access out of bounds”. Keep a window of 64 child rows and
  request a 1 MiB stack. A sliced poll result failed the Lean cutpoint
  check. The loop uses four words and separate tests exercise exact
  three-word results. A per-function stack estimate and a smaller
  cutpoint counterexample would help diagnose both cases.
* The first adapter and rustdoc links failed with E0463. Downstream
  compiles and rustdoc now receive the generated rlib search path.
  A generated Cargo link manifest would simplify this step.
* The combined small and windowed copy replay passed native execution
  but failed the Wasm Lean cutpoint check. Separating the byte and
  histogram trace from the wide replay gave both loops a provable
  boundary. The interior test similarly needed a small helper for the
  native edge cases. A diagnostic naming the failing invariant would
  help distinguish a loan bound from an oversized proof.

## Update 6 baseline before ownership changes

The unmodified mixed driver had one additional cost failure on the
first full run. Stock passed all 35 active cost cases. The mixed run
passed 34, failed one and ignored 17. The test is
an_equal_leaf_receipt_keeps_the_next_tail_edit_local at
engine/core-cost/tests/column_edits.rs:306.

    tail receipt after a size-preserving text edit: 4172389 instructions, untouched 2035863

The original bound is twice the untouched count. Three isolated
repeats and a full unchanged mixed cost rerun passed. The initial failure remains
unexplained. The test, limit and same-host comparison are unchanged.

## Update 6 verification incidents

The first post-edit comparison reused a Cargo artifact from a scratch
copy whose inline methods printed trace rows. The evidence was
`!policy` lines in stock output, including 33,442 in the plan log.
The layout reposting test saw 65,536 against zero. The plan sibling
loop saw 1,937 against 1,934. The cost tail test read 3,285,323
against 1,610,086 untouched. The entire stock comparison from this
run is invalid. These are distinct from the pre-edit baseline above.

The test harness now sends the package builds to a separate
`package-target` directory. Capture refuses to share that directory.
Both package runs reject inline trace markers. No Rust oracle file,
expectation or allocation bound was changed.

The first post-edit line map sweep had 31 refusals and nine timeouts.
The check rejected that sweep. A separate retry under the same
60-second per-fault limit refused all 40. The first two attempts at
the repository-wide npm check also exceeded their shared 60-second
budget after the initial budget scan succeeded.

A third npm run passed budgets, caps tests and issues, then timed
out during reference checking at 60.02 seconds. Running the four
commands in scripts/check.mjs individually completed. There were
22 passing caps tests, no issue errors and no bad or unchecked
references among 2,233 references in 54,199 files.

The discarded mixed run also reported E0433 from rustdoc at the
two generated session fields in inline.rs and leaf.rs. A static
library search path alone did not supply `cl_abi` to rustdoc. Passing
the same rlib with `--extern` fixed both references. In the clean
comparison, all 13 core-layout targets including doc tests matched
and the output contained no capture markers or compiler errors.
The four stock and mixed packages matched by target count, failures,
ignored tests and passes. The original five failing tests remain.

The final unchanged `npm run check` passed all four checks together
in 32.94 seconds, within the original 60-second budget.


## Update 7 verification incidents

The first replay with report version 2 completed every test, then the
Python 3.9 harness rejected a missing zero count. It compared a Counter
with no failed items against a Counter with an explicit zero. Removing
zero entries before comparing the counters fixed the harness. The
entry must still be complete and every named test must run. The first
targeted run stopped at the new duplicate reservation condition. The
two text comparisons now have distinct mutation sites.

The first four data challenges for short edits, viewport keys, text
work and undo transfer provoked unrelated panics in the recorder.
They are invalid as data evidence. The new challenges preserve an
existing previous value for the edit, change the viewport only in the
root metadata probe, alter the summary decision and perturb a payload
in the typed undo trace. Every changed-answer run must exit normally.
The old bridge passed the independent width override. The revised
bridge reported `AssertionError: ('ignored K answer', 'cl_select_measure')`
on the same scratch substitution.

The local table accessor initially failed with E0599 for begin, mount
and rollback because LayoutDriver was outside its scope. Importing the
trait in the recorder fixed those three compile errors. The two table
decisions use existing scalar ABI values. The solver operation at
table.rs line 840 still needs a live transactional job.

The legal page count follows from the 64-bit key split. The string
loans were exercised across many small, deliberately misaligned slices.
No 4 GiB string or billion-node map was allocated on the shared host.
The probes cannot establish allocator behavior at those sizes.

The local kmutate executable changed at 18:55 Pacific. This invalidated
the previous local fingerprints. The coordinator then capped sweeps
at two jobs. I stopped this lane's sweep scheduler before it could
increase concurrency. The containing command ended with
`oracle/sweep.py died with <Signals.SIGTERM: 15>`. Its independent
package comparisons and 262 targeted tests finished. I restarted
the gate with the two-job limit. It requires a complete local log
for every resumed file. A clean checkout starts without those logs.

The combined repository check exceeded its 60-second limit five times.
The last two runs passed budgets, caps and issue format and ended with

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

Running the same commands separately on the merged checkout passed
all seven budget categories, all 22 caps tests, issue format and
2,371 references in 337 LLP documents across 66,341 files. There
were zero errors and zero unchecked references. The time limit and
repository checks are unchanged.

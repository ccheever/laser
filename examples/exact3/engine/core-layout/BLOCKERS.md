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

## Remaining implementation boundaries at 9d7587d8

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
| [flush.rs](repro/flush.lsrk) | 216–239 | 225/249 (90.4%) | L103 must resume root validation and return the receipt batch. See api/src/incremental/revalidate.rs:11. |
| [inline.rs](repro/inline.lsrk) | 341–357 | 1000/1017 (98.3%) | L661 must install text style and invalidate a paragraph transactionally. See api/src/incremental.rs:730. |
| [leaf.rs](repro/leaf.lsrk) | 522–531, 559–573 | 1454/1479 (98.3%) | L682 must replace a measured leaf and invalidate the old contract. See api/src/incremental.rs:699. |
| [lib.rs](repro/lib.lsrk) | 370–378, 405–413 | 1428/1446 (98.8%) | L359 must transfer a live job to a bounded release queue. See api/src/retirement.rs:123. |
| [math.rs](repro/math.lsrk) | 349–371 | 846/869 (97.4%) | L736 must intern nonlinear calculation nodes with rollback. See api/src/incremental.rs:363. |
| [modal.rs](repro/modal.lsrk) | 356–389 | 399/433 (92.1%) | L148 must replace a shared style with turn rollback. See api/src/incremental.rs:655. |
| [observations.rs](repro/observations.lsrk) | 185, 192, 344–350 | 590/599 (98.5%) | L47 must retrieve the committed fragment for an observed owner. See api/src/incremental.rs:1218. |
| [state.rs](repro/state.lsrk) | 185–186 | 200/202 (99.0%) | L148 must serialize accepted job state for rollback comparison. See api/src/incremental/state.rs:22. |
| [table.rs](repro/table.lsrk) | 715–799, 1275–1295 | 1208/1314 (91.9%) | L840 must reparent an ordered child with journal and invalidation. See api/src/incremental.rs:780. |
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

## Friction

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
repeats of the same mixed test passed. The initial failure remains
unexplained. The test, limit and same-host comparison are unchanged.

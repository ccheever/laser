# Geometry lane report

The group covers the 11 assigned files at the Exact3 pin. Rung 3
remains blocked. The integration command exited successfully on the
stock comparison. Its stored rung3_passed value is false.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 0 | 0 | None |
| 1 | 10 | 2,969 | Two partial production files and eight replayed test files |
| 2 | 1 | 88 | Complete mass.rs |
| 3 | 0 | 0 | Full original suite has two failures |
| 4 | 0 | 0 | Coordinator only |
| Total | 11 | 3,057 | 952 production lines and 2,105 test lines |

## Results

* The 1,696 Rust observations matched native optimized, sanitizer,
  Pilot, Wasm and the native adapter. Lean approved 2,537 sites with
  978 residual on each target. The extra shared-record replay passed
  the same 1,696 inputs.
* All 215 seeded edits were refused. A separate bounded sweep refused
  52 of 52 across 18 files. It sampled ten edits per changed file and
  two per other file. The native controls caught 33 of 33 method
  bypasses. Six query bypasses failed original tests as expected.
  The stream oracle compared 1,000,000 inputs.
* Every accepted table (387,038) also round-tripped through the new
  retained owner. The directory passed four three-arm tests. Lean
  approved 40 of 41 sites there on each target and 29 of 99 in the
  native owner. Another sweep refused 19 of 20 changes. The survivor
  compares equal capacities and returns the same value either way.
* All 42 selected native method controls detected a changed K result.
  The extra 402 special-value comparisons passed on this x86-64 host.
  No file was promoted. The owner replaces both retained Rust lists
  in mod.rs. The coverage table names the remaining Rust work.
* The additional query replay passed 1,696 Wasm cases and 654 cases
  on the three test builds. All ten sampled changes to the delivery
  path were refused. Across 1,000,000 generated query frames, K
  delivered 849,934 results and rejected 150,066 nonfinite casts.
  There were 921,483 unequal binary64 words where both values were
  NaNs. The check counts those under the R4 NaN exception. Every
  other word agreed, including the signs of zero. The six additional
  delivery controls each failed at least two original query tests.
  Lean approved 3,928 sites and left 1,781 residual on each target
  for the exact integrated source linked into Cargo.
* With ignored cases included, the 15 library cases, four query cases
  and five physics-hulls dependent cases passed. The library cases
  include the 4,536 generated pairs. These counts overlap the general
  suite. The full 3D run passed 459, failed two and ignored 165.
* The new shared placement replay matched 1,696 Wasm cases and
  1,372 three-arm cases. All eight active result substitutions
  changed the observer output or exit. The first mutation sweep
  missed two edits. Generation and empty-rank checks brought the
  refusal count to eight of eight for seams/accepted.lsrk.
* The query visitor replay matched 1,696 Wasm cases and 1,372
  three-arm cases. A full first packet with space for additional
  end offsets and an ordinary visit with a nonfinite coordinate
  caught the two survivors. All eight sampled changes to
  seams/visits.lsrk were refused on the rerun. The placement
  and visit replays share observations with the base suite.
* The earlier 14-group build-joined gate passed on native and Wasm.
  Those earlier results predate the new imports. The lead's
  shared checks passed 71 tests in 23 modules, five import tests and
  104 contact limit calls. The current partition check covered 111 crate files.
* Baseline mixed primitive mass medians over 11 runs of 200,000 calls were
  3.46 ms Rust, 5.18 ms through K and 3.51 ms for the repeated Rust
  control. The shared process peaked at 12,492,800 bytes.

## Blockers

Both targets below exited 101 on the original Rust pin. The control
passed four, failed two and ignored six. Full normalized assertion
output matches the projected run. The input fixtures are unchanged.

* the_earlier_builds_hull_save_continues_each_tick at durable_save.rs
  line 132 failed with “this build writes the earlier bytes”. Sizes
  were 5,318 and 5,733, first difference at byte 1,788.
* saved_worlds_continue_with_the_pinned_observations at observe.rs line
  553 failed with “generated-4: loaded boundary”. Sizes were 5,143 and
  5,544, first difference at byte 882.

The 755-line mod.rs now retains the sealed tables in a K session.
It still borrows World components, typed projected objects and the
versioned game/data Cursor. Snapshot clones share an opaque handle.
The ABI still accepts one u32-length span per input or result.
The Rust Debug projection shows counts and omits the nested shape dump.
The new K entry uses the working rotation for placement and resolves
the root pose for support. K reduces ranks and bounds and owns clip
growth. The caller still supplies the grant and witness closures.
P3ProxyRow lacks relative pose and collider offset. Source ghost
triangles need the transient layout. Patch keys are local to a pair.

The 109-line query_shapes.rs now resolves accepted poses, walks the
tree, orders visits and builds complete packed convex results in K.
A selected store has a local ordinal of zero. There is no persistent
link from this borrow back to its containing World table. The adapter
still requires authored World lookups, access to the private physics-core
Convex fields and capturing Rust visitors.
The separate stock-core observer still uses intermediate loans and
the original mesh absolute value helper. The integrated projection
clears the sign of negative zero in the query extent calculation.
LSR0105 rejects an exported function parameter. K returns batches and
the next position. Rust holds the closure and drains the results.
The standard geometry join omits the retained placement and directory
providers listed in NOTES.md. The extended Cargo check links them.
Full scenes ran through the native projection. The three-arm vectors
cover geometry operations within those scenes, which limits the
test file claims to rung 1.

See coverage.csv for individual scope, integration.json for both failure
logs, evidence.json for checks and pins, and research.md for controls,
timings and interrupted or failed experiments.

## Repository gate

The npm run check gate exceeded the 60-second budget on the latest
run (60.05 seconds) and four earlier attempts (65.72, 60.63, 60.14
and 60.04 seconds). Each component passed separately
without altering the gate. All seven budget categories were within
limits, all 22 budget tests passed, issue format passed and ref-check
reported 337 LLP docs, 2,475 references, zero errors and zero unchecked.
See repository-checks.txt for the command output.

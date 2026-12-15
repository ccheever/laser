# Contract lower parameters

The five assigned Rust files total 3,721 physical lines. Each has a
partial K replacement. No complete source or standalone test file
is claimed. The lead's newline-split count is 3,726. See coverage.csv
for the five source rows and README.md for the interface and ownership.

## Coverage by highest rung

| Rung | Files | Rust lines in partial files | Credited evidence |
|---|---:|---:|---|
| 3 | 2 | 2,056 | params.rs identities and tokens, var_tokens.rs fallback warning |
| 2 | 3 | 1,665 | motion.rs, params/rewrite.rs and scale.rs projections |
| 0, 1 and 4 | 0 | 0 | None |

Line totals describe the files containing replacements. They do not
measure how much code was replaced. The lower suite reached all five
files. Only the two rows reached by the passing dependent receive rung 3.

## Final base 005 check

The required suites and all differential checks passed. The overall
`./check.sh` exited 1 because the additional CLI returned 101.
Both the pinned Rust CLI and the final adapter reported 1,793 passes,
83 failures and 1 ignored case. Both aborted the integration target
on stack overflow. All reported outcomes and the six failing targets
matched. See oracle/cli-current.json. The Notes check measured
34,292,681 instructions, 428,279 above the control and 529,823 above
its ceiling. The separate preflight lock error did not recur.

## Checks

* The production module builds with the pinned compiler and Lean.
  Of 1,805 sites 1,088 were certified. The 717 residual checks remain.
* All 534 reference vectors agree across 84 tests on native optimized,
  ASan/UBSan and Pilot. All 84 pass in Wasm. Its joined test module has
  1,769 certified and 800 residual sites. The 37 behavior mutations
  failed the tests. The separate kmutate sample rejected 51 of 52
  changes. See mutation-survivors.tsv for the redundant private guard.
* The generated ABI adapter ran 205 contract-lower tests successfully
  with 3 ignored and all 25 exact-core-eval tests successfully. Traces
  show 27 lower entry points across the five files. The evaluator
  reached component identities, token construction and fallback warnings.
* The unchanged lead aggregation failed on 13 locations outside params.
  In scratch, including the ten dependency files listed in NOTES.md
  produced a verified 76-file static library. After the base 005
  merge the lead assembly hit a duplicate-path assertion. Deduplicating
  the inputs in scratch yielded a verified 118-file release library.
  The shared files are unchanged.
* The optimized naming benchmark has nine pairs. Median times per
  20,000 calls were 4.346 ms Rust and 3.287 ms K. Peak process RSS
  was 2,128 KiB for the two arms together. See baseline.txt.

## Remaining work by file

* params.rs needs the checked Forma design, package merge, token layout
  and fold probes, plus materialization of diagnostic maps and spans.
* params/rewrite.rs needs the syntax and component visitor, ownership
  graph, scope policy and publication of the rewritten tree.
* motion.rs needs the merged fold and mutable expression, argument,
  keyframe and style visits that create and publish motion sites.
* var_tokens.rs needs checked row kinds and roles, syntax traversal,
  carried spans, file caching and final row deletion and diagnostics.
* scale.rs needs the kernel expression and shadow codecs, column
  refusal checks and the declaration list in the lowering context.

See the lane BLOCKERS.md for producer paths and the quotient and editable
parameter examples. The readiness claims apply to synchronous projections.
Rust owns the full lowering job and unported operations. The separate
integration and reference failures below remain open.

## Failures and recovery

* The first link reported E0463 for contract_lower, then the Apple
  linker reported "Not an int attribute". Adding Cargo dependency
  directories and matching workspace thin LTO fixed the standalone link.
  The locked dependency fetch and earlier scanner results are recorded
  in research.md.
* The first CLI scrub check used 145.63825 ms of the allowed 100 ms.
  Restricting trace I/O to once per site and process fixed that check.
  The initial unindexed adapter failed the 1,500-line design time budget
  and the 5,000-line case did not finish before an abort. A gallery path
  check failed under a temporary directory containing target. The K
  resolver now builds an index and fixtures use the control's directory.
* The first entry and expansion build reported "Lean cutpoint check
  failed. Function not proved." Local loop bounds now verify. Two
  intermediate mutations picked up an unresolved K function, and the
  new resolver initially failed the Rust missing documentation lint.
  The final build uses a frozen replay template and documented methods.
  More intermediate output and the exact minimal example are in
  research.md and the lane BLOCKERS.md.
* The Notes instruction check failed at 34,174,854 and 34,341,581 in
  earlier attempts. The base 004 adapter measured 34,220,438 versus
  33,864,402 for the pinned Rust control. Both exceed 33,762,858.

## CLI control and base 004 adapter

`./check.sh` exited 1 after the extra CLI's Cargo exit 101. The two
required lower and evaluator suites passed. The broad command was
`cargo test --offline --locked -p contract --no-fail-fast` with two
test threads in each tree. The integration executable aborted with
`fatal runtime error: stack overflow, aborting` in both. The numbers
below count observed results only. No aborted remainder is counted.

| Run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Pinned Rust | 1,793 | 83 | 1 |
| K adapter | 1,792 | 84 | 1 |
| Focused Rust | 126 | 3 | 0 |
| Focused K adapter | 126 | 3 | 0 |

The two broad runs failed compile_cost, it, llp1248_wave1, pages,
ported and vnext. All 83 Rust failures were also seen on the adapter.
The only extra failure was preflight's
`regressions::distinct_plans_contend_for_each_shared_bundle_file`.
At regressions.rs line 837, `lock.try_lock().unwrap()` reported
`called Result::unwrap() on an Err value: "WouldBlock"`.
All three large indexed parameter cases and the gallery case passed
on the new adapter.

The 129 focused CLI cases have identical outcomes. Both runs failed
the no-design message assertion at forma_var.rs line 149. The pinned
test looks for "forma import css" and the actual fallback diagnostic
omits that phrase. Both failed the motion_feel preference test with
`left: Null` and `right: true` and the reduced-motion update test
with ``reduced: the app chose `none` ``. The two comparison JSON files
in oracle list exact names and results. The lane retains the original
stdout and stderr under scratch/reference-cli, scratch/reference-focus,
scratch/cli7 and scratch/target/cl_params/focus.log. The refreshed CLI
log is scratch/target/cl_params/contract.log.

The complete preflight target passed all 77 tests on an immediate rerun
using the same overlay, two test threads and unchanged assertions. The
initial lock error is retained above and in oracle/cli-comparison.json.

The additional explore-engine adapter run observed 94 passes, 6 failures
and 1 ignored test. An unchanged Rust census rerun reproduced all six
failures. They concern a missing viewport mapping and fixture parsing.
The doc target also failed to find exact_core_engine during an overlapping
build. See oracle/supplement.json, scratch/ref-census and
scratch/target/cl_params/explore.log. No rung is based on this suite.

The separate exploration documentation retry passed its one compile-fail
test after the rebuild finished. The census failures remain.

## Compiler refresh and repository checks

The full evidence uses 378c10b8. The deployed binary changed to 2f0700f0
after the run. The new pin verified the same 1,088 sites, passed all 84
three-engine tests and all 84 Wasm tests, and produced a byte-identical
native archive and Rust binding. See oracle/pin-check.json. The 37
mutation tests and Cargo tests were run on the original pin. The final
repository check passed all seven budget categories, all 22 regression
tests, issue format and reference validation.

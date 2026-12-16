# Component cases

The assignment covers seven Rust test files and 4,017 physical lines.
All seven rows have partial rung 2 evidence. No row has rung 3 or
independent review. See [coverage.csv](coverage.csv) for each file's
ownership limit and [evidence.json](evidence.json) for the commands.

| Rung reached | Files | Lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 only | 0 | 0 |
| 2 partial | 7 | 4,017 |
| 3 or 4 | 0 | 0 |

## Audit steps

1. The active Update 7 pin is `3214567e`. Rust reported 1.100.1.
   The compiler revision also matches the binding header. Lean approved
   195 sites and kept 167 checks in the native join. The Wasm joins
   approved 1,398 and 391 sites and kept 168 and 450 checks. These
   totals include overlapping imports. The native locations cost
   build approved 146 sites and kept 98 checks.
2. The archive used revision `27ae5cdacd`, fresh caches and a fresh
   target directory on macOS arm64. Reports and logs go to scratch.
   The full check exited 0. A hash of paths, contents, link targets
   and modification times matched before and after across 68,788
   archive entries. Execution on Linux x86-64 remains unverified.
3. With RUST_TREE unset the [replay](oracle/replay.json) passed 92
   tests on optimized native, forced ASan/UBSan, Pilot and wasm32.
   These include 78 component tests, four mapped cost queries and
   ten cost limit and refusal checks.
4. The adapter calls K at run time for compile scheduling, diagnostic
   publication and code cost queries. The Rust callbacks described
   below still prevent rung 3.
5. All seven physical line counts match `wc -l`. Each path occurs
   once across Exact3 coverage tables. All rows remain partial because
   no file has every case running end to end in K.
6. The seeded oracle compared one million refusal ID pairs. All 28
   alias outcomes matched Rust across the two overflow settings,
   including the zero-link panic with checks enabled. Counter tests
   cover invalid slots, rollback and overflow.
7. The [sweeps](oracle/sweep.json) rejected 168 of 170 edits with
   no timeouts. [Two equivalent edits](mutation-survivors.tsv)
   survived. The growth test and its ten results were unchanged.
   The four refreshed sweeps used up to two jobs and 40 faults each.
   A separate strict growth fault was rejected.

## Integration and measurement

* The original test binaries and the capture harness each passed 76
  and failed five of 81 assigned cases. A second comparison exercised
  639 inputs and matched 1,087 length-framed results byte for byte.
  All five adapter bypasses and five return substitutions were detected.
* The [benchmark](oracle/baseline.txt) records ten paired samples and
  peak process RSS for the growth predicate. It gives no integrated
  performance result. Peak RSS in the [joined run](oracle/joined-baseline.txt)
  was 1,654,784 bytes for the Rust and K process together.
* The final [stock](oracle/stock.log.gz) and [adapted](oracle/adapted.log.gz)
  Cargo runs both exited 101. Stock had 2,271 passes and 120 failures.
  The adapted suite had 2,272 passes and 119 failures. Both recorded
  two ignored tests and one stack abort, with 517 cases recovered per
  run. The test inventories matched. All 19 exact-agent-mcp tests
  passed on each side.
* Both runs failed compile_cost. Only stock failed
  resource_clock_advice_grows_with_derives, at 10.3 times the measured
  cost against a limit of 6. That test calls Rust analysis directly.
  The adapter added no failure. No speedup is inferred.
* `npm run check` passed including 22 of 22 size checks and 2,373
  references with zero errors and zero unchecked references.

## Blockers

* The driver group has no K compiler body at this revision. The
  compile turn is real, but the requested passes remain Rust. This
  blocks end-to-end ownership on every row. Map and CLI production,
  path context, component admission and runner observations are
  itemized in [NOTES.md](NOTES.md).
* Stock Rust fails four child-state cases and the composition wording
  assertion. [Research](research.md) describes each difference. Their
  post-failure steps have no passing stock trace.
* The full integration target aborts in the small-stack test
  deep_whens_fit_a_small_stack. Recovery executes unreported cases
  separately. The compile_cost result varied in earlier runs.
  See [initial cost output](oracle/initial-cost.txt). The shipping
  Rust tests and thresholds are unchanged.
* A single alias output and each packed cost column must fit one
  u32 loan. Larger payloads remain unsupported. See the
  [boundary checks](README.md) and the [audit study](research.md).

## Next integration step

Join the driver's compiler and mapped path entry points when they land.
Replace the remaining Rust production callbacks, connect the runner and
repeat the unmodified suite and dependent checks. Keep the five assigned
failures visible until the reference behavior is resolved.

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

## Results

* 78 K tests passed on optimized native, forced ASan/UBSan and Pilot,
  and 78 ran successfully on wasm32. The four cost tests use the
  mapped Shop, Notes, Hello and repeated-filter plans. The other 74
  group individual vector checks and private controls.
* The K build with Lean approved 184 sites and kept 167 checks. The
  Wasm test builds approved 1,343 and 171 sites and kept 167 and 410
  checks respectively. These totals include imports and overlap.
* The sampled sweep rejected 145 of 148 mutations with no timeouts.
  [Three equivalent edits](mutation-survivors.tsv) survived. The
  additional strict growth check was refused.
* The original test binaries and the capture harness each passed 76
  and failed five of 81 assigned cases. A second comparison exercised
  639 inputs and matched 1,087 length-framed results byte for byte.
  All five adapter bypasses and five return substitutions were detected.
* The [benchmark](oracle/baseline.txt) records ten paired samples and
  peak process RSS for the growth predicate. It gives no integrated
  performance result. Peak RSS in the [joined run](oracle/joined-baseline.txt)
  was 1,654,784 bytes for the Rust and K process together.
* The final [stock](oracle/stock.log.gz) and [adapted](oracle/adapted.log.gz)
  Cargo runs both exited 101. Each recorded 2,271 contract passes,
  120 failures including compile_cost, two ignored tests and one
  stack abort after accounting for 517 recovered cases. Their failure
  lists match exactly. All 19 exact-agent-mcp tests passed on each side.
* The outer zsh command used its read-only status variable to save the
  check exit code. I verified the final assertions separately against
  the recorded cost bytes, assigned verdicts, failures and aborts.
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


## Next integration step

Join the driver's compiler and mapped path entry points when they land.
Replace the remaining Rust production callbacks, connect the runner and
repeat the unmodified suite and dependent checks. Keep the five assigned
failures visible until the reference behavior is resolved.

# Core plan styles

Branch `lane/engine-core-plan-g-styles` contains only the styles group.
The seven source rows total 2,828 physical Rust lines. All seven are
partial at rung 1, with zero files at rungs 0, 2, 3 and 4. There are no
assigned test files. The parent ledger accepts the seven paths. The
joined check passed with zero diagnostics.

## Checks

* The production native Lean build approved 752 sites with 623 residual.
  The separate callback bridge adds one residual site. The wasm32 test
  build approved 3,072 with 631 residual.
* The replay passed 348 vectors and 12 internal tests across the optimized,
  sanitizer and Pilot arms, and all 360 on wasm32. The release harness
  matched 1,000,000 generated colour inputs and a million generated input
  sets across the other predicates. All 23 explicit faults triggered test
  failures. The initial kmutate samples found six survivors in 110 tries.
  Tests now refuse all six. Four repeated samples refused eight of eight.
* The stock plan, initial overlay and expanded overlay each passed 457
  tests and failed app_and_declared_fixture_plans. The stock and K census
  bytes match. All three cost runs passed 35 with 17 ignored. The first
  attempted dependent, exact-core-link, cannot build product_branch at
  the pin. See BLOCKERS.md for the diagnostics.
* Passing Rust tests detected 25 early returns from the 36 adapter
  entries. The other 11 passed direct ABI probes and each rejected its
  bypass. The probes are separate from integrated coverage. The tests
  ran in phases using the original stock control for both overlays. The
  second overlay rebuilt in the first overlay's isolated target.
  The committed default command builds the phases in fresh scratch.
* The measured colour lookup median time ratio was 10.71 K/Rust.
  Median peak RSS was 1,824 KiB each. The sample excludes packing.

## Limits

The pinned test at engine/core-plan/tests/census.rs:344 reports
"census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before
updating the ledger". The reference expects 81 apps and 101 plans,
and the run produces 83 and 103. Both have 16 fixtures. Rung 3 is
blocked independently of any remaining implementation work.

BLOCKERS.md describes the public callback diagnostic, retained
declarations and typed turn providers, static ColumnLink storage,
mounted font and command state, saved pane and route map, theme tree
loans and remaining plan and StyleIr lowering. These require shared
providers and publication sites outside this assignment. The overlay
assumes single-slice pools. Fixture harvesting, mutation coverage and
original-answer bypass testing remain partial. These are experimental
results and do not establish a complete K replacement.

## Repository gate

The final staged `npm run check` passed in 24.56 seconds, including
all seven budget categories, 22 caps tests, issue formatting and the
337-document LLP reference scan (2,309 references, 60,952 files,
zero errors, zero unchecked). Three earlier runs on the shared host
expired. The first also timed out during caps tests and issues. The
later two reached the reference scan. The final retry used the same
gate without a change to its timeout.

```text
caps tests: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.26s.
2 check(s) failed in 60.04s.
2 check(s) failed in 60.00s.
```

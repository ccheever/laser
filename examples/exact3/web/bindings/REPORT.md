# Static web bindings lane

Experimental port on lane/web-g-bindings, pinned Exact3 fa6a2bcc and
Laser 9d7587d8, rustc 1.100.1. Shipping Rust remains. The latest local
integration branch merge saw 49a000de2. All ten paths agree with
GROUPS.tsv and with the source tree's line counts.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 289 | root_height.rs lacks the historical main hashes |
| 1 | 0 | 0 | |
| 2 | 9 | 3344 | Six partial sources (3156) and three replayed test files (188) |
| 3 | 0 | 0 | Linked suites failed |
| 4 | 0 | 0 | No independent review |
| Total | 10 | 3633 | No complete source file |

The line totals count entire Rust files at each status. They do not
measure the amount of logic replaced. See coverage.csv, README.md and
research.md under examples/exact3/web/bindings for the boundaries and
allocation owners.

## Checks

* Native64 and wasm32 each verified with 597 Lean-approved sites and
  304 residual checks. K also builds with the Rust tree unset.
* 244 byte results and 1,748 query rows matched the original private
  bodies. All 715 tests passed on optimized native, sanitizer and
  Pilot builds. Wasm matched 3,328 calls. All 34 deliberate mutations
  were refused. Of 320 kmutate seeds across eight implementation
  files, 309 were refused on their initial sweeps. The follow-up
  refused nine more. The two equivalent changes are explained in
  mutation-survivors.tsv.
* The original adapter at c54e9d211 ran the whole web suite, with
  1,038 passes, 46 failures and 250 ignored. Its routes dependent
  had 85 passes, six failures and 21 ignored. Each exited 101.
* The extended K and adapter at 12c135fde ran all library, dimensions
  and root height tests, with 477 passes, two publication hash
  failures and 118 ignored. This includes all 455 active library
  cases and four active root height cases. The dependent had 83
  passes, eight failures and 21 ignored. Its two additional ledger
  writes passed when rerun on the same linked executable with the
  scratch target directory present. That harness fix is included.
  The full web run predates the extended adapter.
* The shared assembler passed with embed, facts and bindings, with
  1,234 approvals and 641 residual sites per target plus 189 Wasm
  calls. All landed groups together failed as detailed below.
* npm run check passed all budgets, 22 cap tests, issue format and
  LLP metadata and reference validation.
* Nine alternating pairs per workload gave median K/Rust ratios
  0.979 (central seven 0.526 to 2.016) for rollback and 2.437
  (1.056 to 3.704) for DOM patching. See baseline.json and
  dom-baseline.json for peak RSS, capacity and Rust controls.
  DOM regressed and rollback parity is unresolved.

The stock control reran all 46 failed web tests and all six failed
dependent tests in the restored workspace. All 52 failed again at
the same panic locations. Both focused dimension assertions also
reported identical actual and expected SHA-256 maps on stock Rust.
This comparison only covers the observed failures. stock.json records
the commands and oracle/stock-*.txt records the outputs.

## Blockers

The six sources require the absent derives and windows groups, shared
plan and evaluator state, contract symbols and source spans, projection
and expression lowering, membership and row payloads, and active,
resource, shape and region owners. See BLOCKERS.md and the group's
NOTES.md for each file, proposed interfaces and reproductions.
The ignored root height comparison requires EXACT_ROOT_HEIGHT_MAIN.
The all-group build has a JSON vendor conflict in records, followed
by an unresolved CtUrlRefusal import in sanitize when records is
removed. The linked failures include network restrictions, publication
digest and budget assertions and fixture errors. No test was weakened.
The lane brief prohibited reviewers. All three panel seats stayed open.

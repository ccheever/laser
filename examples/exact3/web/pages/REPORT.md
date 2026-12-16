# Web pages handoff

**Partial port. The clean differential passed. Full comparison exited 1.**
The linked web suite had an extra mechanism matrix failure on both
attempts. The stock binary also exhibited the same class of failure in
isolation. Rung 3 remains blocked. This round addresses the second
independent audit on compiler 3214567e.

| Evidence rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 1 | 158 |
| 2 | 7 | 4,062 |
| 3 or 4 | 0 | 0 |
| Total | 8 | 4,220 |

The three partial source files account for 1,746 Rust lines. Five
replayed test files account for 2,474. These totals measure file sizes.
No production file is a complete replacement. The four active pages.rs
cases use a separate native K location overlay, so that file receives
only rung 1. root-static.rs gets differential credit for reproducing
the reference failure.

## Changes and verification

The check compiles 26 decisions from the assigned Rust sources with
fixture providers, checks drift in all vendored K groups and reuses
mutation outcomes only with matching inputs. The new location sources
feed the separate overlay and the linked route library. Long keys are
ranked in fragments, publication rows are sent in bounded batches, and
unrelated file bodies stay outside the routes.json update. Tiny fragment
budgets exercise Unicode boundaries, equality, order, redirects, limits
and publication bytes. No physical 4 GiB allocation was tested.

Both targets verified with 679 Lean approvals and 254 residual checks.
The native location overlay verified with 2,685 approvals and 325 residual
checks, up from 2,609 and 322 before the refresh. It passed the same four
active tests with the same total of 6,671 calls.
The Rust comparisons passed on 1,000,000 generated ids and 1,062,500
grammar iterations. The latter include 1,000,000 publication inputs
and 62,500 malformed UTF-8 inputs. There were 779,235 successful map
comparisons and 220,765 matching refusals. Diagnostic escaping matched
Rust on 1,112,064 Unicode scalar values. All 33 native bypass probes
were detected. The decision comparators made 21,779 calls. The three provider examples passed.

All 348 tests passed on native-o3, ASan/UBSan, Pilot and Wasm.
The replay refused 62 export changes, 62 default returns, nine audit
changes and the root control. The current-pin mutation records comprise
40 edits per implementation file. Of the 320 edits, 316 were refused
and four were equivalent. Half the records reuse the unchanged sweeps
from the first round on this pin. See [the audit response](AUDIT-RESPONSE.md)
for the individual findings and the [equivalence ledger](mutation-survivors.tsv)
for boundary arguments.

## Rust integration

| Run | Passed | Failed | Ignored | Linked calls |
|---|---:|---:|---:|---:|
| Assigned targets with stock observer | 29 | 1 | 1 | — |
| Assigned targets linked | 29 | 1 | 1 | 746 |
| Native location overlay | 4 | 0 | 1 | 6,671 |
| First paint linked separately | 1 | 0 | 0 | 21 |
| Stock dependent | 85 | 6 | 21 | — |
| Linked dependent | 85 | 6 | 21 | 1,007 |
| Stock web | 1,034 | 50 | 250 | — |
| Linked web | 1,033 | 51 | 250 | 12,695 |

The assigned and dependent results match by binary and failure name.
The full web comparison differs in mechanism_matrix.rs.
All eight head and native-route module tests passed on both sides.
The observer collected 4,663 calls and regenerated 170 distinct rows.
The assigned linked tests reached 50 distinct pages and dependency exports.
The prior count was 51. An empty prefix now needs no prepend call in
seeded_mixed_static_pages_and_interactive_counter_keeps_articles_zero_js.
The separate differential tests still exercise nonempty prefixes, reversed
batches and UTF-8 field fragments against the original single-call output.
All 96 helper observations matched. Skipping the helper changed one
result despite a passing Cargo test. The other seven integrated bypasses
failed their selected tests. First paint and the location overlay repeat
assigned cases. Traces count one return per entry per test thread except
in the location overlay where each call is counted.

The first full comparison exited 1 with one extra failure in the linked
mechanism matrix. Two design-mode combinations reported BadColor.
Running the same two matrix binaries separately gave ten passes each
and identical records for all 2,701 cases. The variation remains
unexplained. See [the failed comparison](oracle/failures/comparison-before-retry.json)
and [paired retries](research.md#update-7-matrix-variation).

The stock run and `./check.sh compare` shared a scratch directory.
The full retry also exited 1. It reported BadColor with native-range
and owned-delayed-state. The earlier pairings were native-range and
native-checkbox. In a separate run with normal output capture, stock
failed for head and the linked binary passed. No matrix exceptions or
retry allowances were added to the gate. Six synthetic regressions
also failed the gate as expected. The [evidence](evidence.json) records
regression_free and complete as false. The compiler was 3214567e with Rust 1.100.1
at Exact3 fa6a2bcc. The Rust trees and all test files stayed unchanged
outside the disposable builds.

A [clean differential run](oracle/clean-differential.json) used an archive
of 2be2df69e3 with its required sibling files, a new target directory and
no lane-specific PAGES_ENV or PYTHONPATH. The source hash and replay
counts matched. All 320 mutation results were verified from the cache.
The repository gate timed out at the reference check on the first attempt.
The standalone reference check passed. Retrying `npm run check` passed
in 53.89 seconds. The final run after adding invalidation tests passed
in 52.25 seconds with 22 budget tests and 2,475 references across 337
LLP documents. See [the command output](oracle/failures/repository.txt)
and [the second-round misses](oracle/failures/round2.txt).

## Remaining work

* head.rs needs engine boots, effective views and address validation.
  Rust still handles large JSON values, one typed error, memory for
  committed state and assembly of segmented fields.
* native_route.rs needs the settled evaluator Scope and source-map and
  view services. Rust retains proof sequencing and typed reason storage.
* static_pages.rs needs live and settled markup, original deferred
  diagnostics, census updates and region selection. The typed Rust
  router handles requests too large for the route library's single slice.
* The reference and linked suites must pass for rung 3. Both builds report
  `index.html.brotli=3055/3054` at root-static.rs line 251. Other
  failures include missing esbuild, offline server startup, fixture
  differences and size assertions. See oracle/failures for excerpts.

See BLOCKERS.md, NOTES.md and AUDIT-RESPONSE.md for details.

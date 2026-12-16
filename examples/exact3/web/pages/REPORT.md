# Web pages handoff

**Partial port. The Update 7 comparison passed with no new failures.**
Neither source row could be promoted. Rust services still supply parts
of both implementations, and the original test suites have failures.
The head and static changes are committed separately as 34655cbb30
and 1125f1be9b on lane/web-g-pages.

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

The head bridge calls K to decode entries and route arrays and apply
statuses to the shared WebFile map. The static bridge projects plan fields
for the K route writer, uses the route owner's K canonical and path
requests, and obtains messages and diagnostics from K and records.

Both targets verified with 679 Lean approvals and 254 residual checks.
The Rust comparisons passed on 1,000,000 generated ids and 1,062,500
grammar iterations. The latter include 1,000,000 publication inputs
and 62,500 malformed UTF-8 inputs. There were 779,235 successful map
comparisons and 220,765 matching refusals. Diagnostic escaping matched
Rust on 1,112,064 Unicode scalar values. All seven native bypass probes
were detected. The three provider examples passed.

All 343 tests passed on native-o3, ASan/UBSan, Pilot and Wasm.
The replay refused 62 export changes, nine audit changes and the root
control. Of 160 fresh mutations in the four changed files, 159 were
refused. The other edit changes a flag overwritten before its first
read. The four unchanged files retain 19 refusals and one equivalent
edit. All four active location tests passed and skipping loc_call failed.

## Rust integration

| Run | Passed | Failed | Ignored | Linked calls |
|---|---:|---:|---:|---:|
| Assigned targets with stock observer | 29 | 1 | 1 | — |
| Assigned targets linked | 29 | 1 | 1 | 747 |
| Native location overlay | 4 | 0 | 1 | 6,671 |
| First paint linked separately | 1 | 0 | 0 | 21 |
| Stock dependent | 85 | 6 | 21 | — |
| Linked dependent | 85 | 6 | 21 | 1,013 |
| Stock web | 1,034 | 50 | 250 | — |
| Linked web | 1,034 | 50 | 250 | 12,671 |

Web, the dependent and the assigned targets match by binary and failure
name. All eight head and native-route module tests passed on both sides.
The observer collected 4,663 calls and regenerated 170 distinct rows.
The linked tests reached 51 different pages and dependency exports.
All 96 helper observations matched. Skipping the helper changed one
result despite a passing Cargo test. The other seven integrated bypasses
failed their selected tests. First paint and the location overlay repeat
assigned cases. Traces count one return per entry per test thread except
in the location overlay where each call is counted.

The stock run and `./check.sh compare` shared a scratch directory.
The comparison exited 0. Six synthetic regressions failed the gate as
expected. The [evidence](evidence.json) records regression_free as true
and complete as false. The compiler was 3214567e with Rust 1.100.1
at Exact3 fa6a2bcc. The Rust trees and all test files stayed unchanged
outside the disposable builds.

The final `npm run check` passed in 32.25 seconds, including 22 budget
tests and 2,305 references across 337 LLP documents. Three earlier
attempts exceeded 60 seconds. All four components also passed separately. See
[the command output](oracle/failures/repository.txt) and
[the initial mutation misses](oracle/failures/initial-sweep.txt).

## Remaining work

* head.rs needs engine boots, effective views, address validation and a
  segmented file and URL transport beyond u32. Rust still supplies one
  typed JSON error.
* native_route.rs needs the settled evaluator Scope and source-map and
  view services. Rust retains proof sequencing and typed reason storage.
* static_pages.rs needs live and settled markup, original deferred
  diagnostics, census updates and region selection.
* The reference and linked suites must pass for rung 3. Both builds report
  `index.html.brotli=3055/3054` at root-static.rs line 251. Other
  failures include missing esbuild, offline server startup, fixture
  differences and size assertions. See oracle/failures for excerpts.

See BLOCKERS.md, NOTES.md and AUDIT-RESPONSE.md for details.

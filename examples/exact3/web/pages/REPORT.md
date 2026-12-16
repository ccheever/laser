# Web pages handoff

**Partial port. Update 7 verification in progress.** No source row
has been promoted. The new work is committed on lane/web-g-pages.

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

The dependent and assigned targets match by binary and failure name.
The observer collected 4,663 calls and regenerated 170 distinct rows.
The linked tests reached 51 different pages and dependency exports.
All 96 helper observations matched. Skipping the helper changed one
result despite a passing Cargo test. The other seven integrated bypasses
failed their selected tests. First paint and the location overlay repeat
assigned cases. Traces count one return per entry per test thread except
in the location overlay where each call is counted.

The full linked web run is pending. Evidence will be replaced on exit.

The repository command exceeded its 60-second limit three times. Its four
component commands passed separately, including 22 budget tests and
2,305 references across 337 LLP documents. See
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
* The reference and linked suites must pass for rung 3. Previous blockers
  included the root-static Brotli budget, missing esbuild, server startup
  under offline execution and fixture differences.

See BLOCKERS.md, NOTES.md and AUDIT-RESPONSE.md for details.

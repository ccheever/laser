# Web pages handoff

**Partial port. The differential comparison passed. Rung 3 remains blocked.**
The unchanged whole check ran first on compiler 3214567e.
Subsequent full comparisons reused those stock logs in the same scratch
directory with `./check.sh compare`. The suites still have stock failures.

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

K now groups shell sources and publication targets in a WebRouteRecord arena, requests missing proofs in source order and writes all 15 reason variants through base JSON. No source row was promoted.

Both targets verified. Native had 795 Lean approvals and 299
residual checks. Wasm had 795 and 299. All 352 tests passed
on native-o3, ASan/UBSan and Pilot, with 352 passes on Wasm.

Rust comparisons covered 1,000,000 generated ids, 1,000,000 valid
grammar cases and 62,500 malformed UTF-8 inputs. The same stream
exercised 1,062,500 reason packets and 1,062,500 route batches.
Map comparisons returned 779,235 successes and 220,765 matching refusals.
Diagnostic escaping matched 1,112,064 Unicode scalars. The extracted
decision comparators made 21,779 comparisons across 26 entries.

The check rejected 64 targeted export changes, 64 default returns,
9 audit changes and 1 root change. It detected 35 native skips
in the Rust comparators. All 64 generated scalar bindings rejected a
skip and a Rust substitution under a changed native return. The latter
test covers the binding boundary. Cargo exercises selected higher-level
callers separately. The mutation records cover 400 edits on 10 files,
with 395 refused and 5 documented equivalents.
See [the ledger](mutation-survivors.tsv) and [the audit](AUDIT-RESPONSE.md).

## Rust integration

| Run | Passed | Failed | Ignored | Linked calls |
|---|---:|---:|---:|---:|
| Assigned stock | 29 | 1 | 1 | — |
| Assigned linked | 29 | 1 | 1 | 686 |
| Location overlay | 4 | 0 | 1 | 6,671 |
| First paint linked | 1 | 0 | 0 | 18 |
| Stock dependent | 85 | 6 | 21 | — |
| Linked dependent | 85 | 6 | 21 | 911 |
| Stock web | 1,033 | 51 | 250 | — |
| Linked web | 1,033 | 51 | 250 | 10,982 |

The stock observer recorded 4,663 calls and 170 distinct vectors.
Assigned tests reached 48 distinct entries. Native route and head
module tests passed 8 on stock and 8 on linked.
The helper comparison checked 96 outputs. All 9 integrated
pages controls and the separate location control detected bypasses.
The gate rejected 6 synthetic regressions. The [evidence](evidence.json)
records failure names per binary, including the intermittent
[mechanism matrix failure](research.md#update-7-matrix-variation).
No fixture, byte ceiling or failure allowance was changed. We exercised
segmented UTF-8 at small budgets. Physical 4 GiB allocations remain untested.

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

# Web pages handoff

**Partial port. The integrated check exits 1.** Branch `lane/web-g-pages`
contains all eight assigned rows under `examples/exact3/web/pages`.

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

K now schedules cold document visits, rejects late completions, orders
rows and looks up status keys. It reads binary static segments, encodes
and decodes route requests and uses the routespec K URL analyzer. It
also orders navigation probes, chooses shell destinations and resolves
the final reason per filename. K owns both sort tables, the proof
stack and cycle markers. It writes the new rows from URL spans without
a Rust list of drafts. The original interface and retained Rust
work are itemized in README.md and coverage.csv.

## Verification

The compiler pin was `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`, with
`rustc 1.100.1 (20ddd0171 2026-11-25)`. Lean approved 443 sites on each of native64
and wasm32 and left 183 runtime checks on each. The optimized
native, ASan/UBSan, Pilot and Wasm runs passed 325 tests each.
There were 397 root vectors, 96 fragment vectors, 170 distinct
observations and 60 admission transitions. Native checks covered
1,000,000 root inputs, 1,062,500 URL inputs and 1,062,500 static plan
packets. The latter two sets share a generator.

The suite detected 56 targeted export faults, one additional
root fault and five integration bypasses. Of 30 kmutate edits, 28 were
refused. The equivalent prefix and filename length edits remain marked
SURVIVED in evidence.json and are explained in mutation-survivors.tsv. Three separate
provider examples passed on all three native/Pilot arms. The 11 paired
fragment samples had median times of 1,901,209 ns for Rust and 894,500 ns
through K per 300,000 calls, with checksum 175,000 and 2,129,920 bytes
combined peak RSS.

## Original Rust suites

| Run | Passed | Failed | Ignored | K trace records |
|---|---:|---:|---:|---:|
| Linked five assigned targets | 29 | 1 | 1 | 738 |
| Separate location overlay | 4 | 0 | 1 | 6,671 |
| Linked first paint alone | 1 | 0 | 0 | 21 |
| Stock exact-static-web | 1,033 | 51 | 250 | 0 |
| Linked exact-static-web | 1,034 | 50 | 250 | 12,657 |
| Stock exact-web-routes-check | 85 | 6 | 21 | 0 |
| Linked exact-web-routes-check | 85 | 6 | 21 | 1,007 |

The location and first-paint rows repeat assigned cases. The pages
trace counts each entry once per thread. The location overlay logs every successful call.
No new failing names appeared in the linked runs. The stock
mechanism matrix failed on `head+design-mode` with a BadColor
diagnostic. The same stock binary passed when the matrix ran alone.
The linked suite passed the matrix. Both [the stock failure](oracle/failures/stock-web.txt)
and [the isolated rerun](oracle/stock-matrix-repeat.txt) are retained.
The reason for the variation is unknown. All eight head and native
module tests passed on both sides. Both assigned runs
reported `index.html.brotli=3055/3054` at web/tests/root-static.rs:251.
The 26 cases across four targets each have observer inputs and linked
K calls. Individual traces are in evidence.json under rung3.by_test. The four active pages.rs cases are
under rung3.location. The ignored publication passed explicitly on both sides.

The stock reference and `./check.sh compare` shared a scratch directory.
The reference was rerun in parallel with the K checks. The
comparison waited for its final Cargo summary before installing the
linked adapter. The same invocation generated the replay, mutation
and integration evidence. Use `./check.sh` for a sequential run.
Repository checks passed including the 22 budget regression tests.

## Remaining work

* head.rs needs engine boot and effective view traversal.
* native_route.rs needs settled Scope execution and slot effects.
* static_pages.rs needs site content and deferred markup diagnostics.
* The full stock runs fail on recorded outputs, byte budgets, missing
  esbuild and denied server startup among other assertions. The test
  files and ceilings are unchanged. See oracle/failures for excerpts.

BLOCKERS.md gives the affected source ranges and repro/ exercises the
three service boundaries. Rust still owns substantial storage, typed
JSON, diagnostics and publication. Connect the providers and remove
that bridge work before seeking integrated credit.

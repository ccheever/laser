# Web pages handoff

**Partial port. The integrated gate failed.** All eight assigned files
are accounted for. The branch is lane/web-g-pages. The group directory
is examples/exact3/web/pages under the Laser checkout.

| Evidence rung | Files | Rust lines |
|---|---:|---:|
| 0 | 1 | 158 |
| 1 | 0 | 0 |
| 2 | 7 | 4,062 |
| 3 or 4 | 0 | 0 |
| Total | 8 | 4,220 |

The three partial source rows cover 1,746 lines. K owns the static
path, JSON row and head writers, URL admission, order and continuity,
effect propagation and expression proof over packed facts. The four
replayed test rows cover 2,316 lines. Rung 2 counts differential
evidence, including the same failure on both sides for root-static.
These line totals describe files, not a claim of line-for-line replacement.

## Verification

The pinned compiler approved 308 of 463 sites per target. 155 checks
remain on each. Native optimized, ASan/UBSan, Pilot and Wasm each passed
312 tests. There were 397 id vectors, 96 fragment vectors, 170 distinct
observations and 60 admission transitions. Two native million-case
comparisons passed. All 47 export faults, one additional root fault,
six kmutate seeds and three linked bypass controls were detected. The
fragment baseline has 11 paired samples with checksum 175,000 and
2,113,536 bytes peak process RSS.

## Original Rust suites

| Run | Passed | Failed | Ignored | K entry traces |
|---|---:|---:|---:|---:|
| Linked five assigned targets | 29 | 1 | 1 | 634 |
| Linked ignored first paint alone | 1 | 0 | 0 | 19 |
| Stock exact-static-web | 1,034 | 50 | 250 | 0 |
| Linked exact-static-web | 1,034 | 50 | 250 | 11,048 |
| Stock exact-web-routes-check | 85 | 6 | 21 | 0 |
| Linked exact-web-routes-check | 85 | 6 | 21 | 905 |

Stock and linked full runs have the same failing test names. All eight
head and native module tests passed in both. The assigned runs both
failed web/tests/root-static.rs line 251 with
`index.html.brotli=3055/3054`. All 26 tests across four targets have
both observer vectors and runtime K hits. The active pages.rs cases
only exercise engine and location. Its separately requested ignored
publication test passed in both builds.

The full gate was run in parts. The stock run and `./check.sh compare`
shared a scratch directory. A fresh `./check.sh differential` checked
the expanded owner and fault tests against the same source hash and
pins. The committed evidence joins those results and reads parent
test summaries from both full logs. Use `./check.sh` for a clean run.
The check must return nonzero while integrated failures remain.
Repository checks passed, including the 22 budget regression tests.

## Blockers and next work

The bridge still drives engine boot and traversal, scoped URL and
opcode reads, navigation probes, typed plan and JSON conversion,
allocation, some diagnostics and publication. Integrate the facts
snapshot and routespec URL reader when available, then transfer queue
and proof scheduling and retained data to K. Four engine/location tests
need those owners. The stock suites also encounter missing esbuild,
network-denied local servers, recorded output and byte disagreements
and other fixture assertions. No tests or ceilings were changed.

The group contains coverage.csv, evidence.json, README.md, research.md,
BLOCKERS.md and oracle/failures with the actual failure excerpts.

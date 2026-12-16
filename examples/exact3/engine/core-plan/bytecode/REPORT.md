# Core plan bytecode group

Both assigned files pass the differential check at rung 2. The
unmodified census fails on the pinned Rust tree and the K overlay,
so the full check exits 1.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 2 | 1,209 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

K owns the code.rs scanner, guard flow, clipboard predicates, value
domains and ordering (1,000 lines), and the queries.rs command,
scheduling, source and resource queries (209 lines). orders.lsrk
implements DependencyOrder locally. The Rust adapter supplies plan
columns, buffers and callbacks and constructs Rust return values.
No Rust test files belong to this group. The independent audit
confirmed both claims. No assigned file remains partial or untouched.

## Evidence from the follow-up audit

The full check ran from a clean archive of 4f0036e740 with Update 7
compiler 3214567e49, Rust 1.100.1 and Exact3 fa6a2bcc. The native
archive passed with 597 of 1,600 Lean sites approved and 1,003 runtime
checks retained. Standalone verification passed. A separate build
with both Rust tree variables unset compiled the two K modules from
an empty cache. The base text copy matches snapshot 007.

- Rust reproduced all 3,416 results. They include 3,123 operations
  on 438 plan projections, 149 scan and literal cases, 104 guard
  calls and 40 flow cases. The vectors sample fixtures and boundaries.
  The Rust tests also exercise the adapter separately.
- The main suite passed 495/495 and the expanded suite passed 499/499
  on optimized native, ASan/UBSan with forced checks, Pilot and wasm32.
  The default run recorded rung2_exit 0. Run `./check.sh rung2` for
  the independent differential exit.
- All 14 generated comparisons passed on one million inputs each.
  Some share streams. The check also covered 427 malformed or
  out-of-range cases, three deep local stacks and reversed resource
  sets up to 6,000 names. No tested K call trapped where Rust answered.
- The new tests check canonical resource IDs around powers of two,
  minimum depth at a control-flow join and the high bit of the Call
  byte. All 29 named faults, seven supplemental faults and 119 exact
  wasm32 edits were rejected. The separate kmutate sample detected
  24/24 changes across the two files with new vectors. The other
  eight files retain their sweep under 91ed8193. Samples overlap.
- All 42 adapter entries matched Rust and reached the expected K
  operation on their probe inputs. All 42 stock substitutions, the
  additional needs_dialogs body substitution and six ABI bypasses
  were detected. The bounded retry and trap probes passed. A broken
  ABI contract still fails loudly at the infallible Rust interface.
- Seven release scan pairs matched checksums. K took 1.414 times
  the Rust time at the median paired ratio, with a 12,304-byte
  result loan and 2,048,000 bytes combined peak RSS.
- All 27 shared build checks across 11 groups passed in a separate
  scratch archive, including the final native link.
- The four repository checks passed, including 22/22 budget tests
  and 2,288 references with zero errors or unchecked references.

## Rung 3 blocker

The stock and K-backed Cargo suites each exited 101. exact-core-plan
had 457 passes and one failure. The dependent exact-core-cost had 35
passes and 17 ignored tests. Every test name and outcome matched.
Both census files were byte-identical. The ledger expects 81 apps and
101 plans. Both candidates contain 83 apps and 103 plans, including
frame and web-fixture/routes/appearance. The sole failing test is
app_and_declared_fixture_plans at tests/census.rs:344.

```
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
```

The next integration run needs a consistent upstream fixture ledger.
The pinned Rust sources and expectations remain unchanged.

The bytecode directory contains AUDIT-RESPONSE.md for the findings,
evidence.json for the full run, baseline-verified.txt for scan timings,
coverage.csv for the claims and research.md for methods and limits.

# exact-text lead

At ff3c572c6 the lead owns core and flow. Nine fixed groups cover all
37 files and 16,967 Rust lines. The other seven groups have no delivered
module in this checkout. All can start with the published declarations.
Shipping Rust remains in place.

| Rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 19 | 10896 | 11 | 3984 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 230 |
| 3 | 5 | 1791 | 1 | 66 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12687 | 13 | 4280 |

Two source files are complete. Work, items and whitespace have partial
integrated evidence. The two normal-collapse tests are replayed. The
Unicode conformance file has only subset evidence. Test helpers and
lib.rs depend on the remaining groups. See [coverage](coverage.csv).

The latest full check used K 378c10b8 and rustc 1.100.1. Core passed
1,927 vector cases and 47 tests per arm. Flow passed 724 cases and 200
tests per arm. The suites refused 64 and 44 seeded changes respectively.
The paired Rust runs passed 81 normal engine tests, three additional
release tests, three balance and twelve typeset tests. Four external
Unicode suites remain unavailable. Native imports passed for all 78
records and 380 fields, including a linked aggregate check. The old
arena-budget and system archive problems are resolved.

The index and layout publication checks are in progress. The timing
and memory regressions are detailed in [research](research.md).
The remaining typed payloads, generic drop and queue ownership, explicit
target joins, missing groups, Unicode inputs and review constraints
are tracked in [BLOCKERS.md](BLOCKERS.md). The brief prohibits the
three independent reviewers. No review credit or adoption is claimed.

# Web sanitizer

The implementation is complete at rung 2. K owns all sanitizer
operations in 315 lines plus unchanged base and contract URL imports.
The Rust shell marshals loans, allocates returned strings and maps
refusal tags. Tests and the rest of the publisher stay in Rust.

| Rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 0 | 2 | 2,619 | sanitize_tests.rs and llp1184_regressions.rs |
| 1 | 0 | 0 | |
| 2 | 2 | 1,328 | sanitize.rs and llp1184_web_p1.rs |
| 3 | 0 | 0 | |
| Total | 4 | 3,947 | |

## Checks on compiler update 4

The full `./check.sh` run used the compiler from the lane environment
and Rust 1.100.1. The source hash, pins, commands, results and failure
paths are recorded in evidence.json. Both native64 and wasm32 passed
Lean. Each has 122 approved and 42 residual sites in the owner, with
494 approved and 279 residual in the full graph. The residual checks
remain active.

All 1,685 vectors and four direct K cases passed in 25 tests on
optimized native, forced ASan/UBSan and Pilot, with matching Wasm
replay. A separate K-only run passed with RUST_TREE unset. The native
driver matched 16 million generated requests and rejected 15,625
malformed input batches. The two shared Unicode predicates matched
Rust on all 1,112,064 scalar values. All 23 targeted faults and 18
adapter bypasses were detected. The full mutation sweep rejected 678
of 702 faults, with zero timeouts. The 24 survivors have individual
equivalence arguments in mutation-survivors.tsv.

The eight paired samples for 2,000 script escapes gave median times of
6.47 ms for Rust and 33.61 ms for K. Each requested 7,296,000 bytes
in 4,000 allocations per sample. These shared-host results cover one
workload.

## Integration and blockers

| Package | Passed | Failed | Ignored | Sanitizer calls |
|---|---:|---:|---:|---:|
| exact-static-web | 1,034 | 50 | 250 | 2,026,203 |
| exact-session-verify | 114 | 6 | 16 | 8 |
| exact-session-web | 7 | 73 | 1 | 15,814 |

All 129 failures reproduced on stock Rust at the same panic locations.
The command exits 1. Rung 3 remains blocked by upstream fixture and
publication assertions, a retired Contract operator, an engine static
inventory and browser servers that require sockets unavailable in the
offline lane. The verifier's publication witness passed through both
K escapers.

Of the assigned tests, 27 of 28 passed and 26 called the adapter.
All 800 distinct requests were present in the stock capture. The
publisher lint scans Rust sources. The style regression fails in Bun
on the unprocessed host-dev.js template. Neither calls the sanitizer,
so their files stay at rung 0. No partial K implementation remains.

See BLOCKERS.md and the group files in examples/exact3/web/sanitize,
especially research.md, evidence.json, repro and oracle/failures.
The next integration attempt depends on resolution of the upstream
failures and the test environment.

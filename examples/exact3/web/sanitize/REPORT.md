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

## Checks

Both native64 and wasm32 passed Lean. Each has 122 approved and 43
residual sites in the owner and 494 approved and 280 residual in the
full graph. All 1,675 vectors and three K boundary cases passed in 24
tests on optimized native, forced ASan/UBSan and Pilot, with a matching
Wasm replay. The native run matched 16 million generated requests and
rejected 15,625 malformed input batches. All 22 deliberate mutations and
18 adapter bypasses were refused. The audit refused 679 of 703 faults,
with individual equivalence arguments for the 24 survivors.

The eight paired samples for 2,000 script escapes gave median times of
5.97 ms for Rust and 32.45 ms for K. Each requested 7,296,000 bytes
in 4,000 allocations per sample. These shared-host results cover one
workload. The repository gate passed all four checks.

## Integration and blockers

I ran the checks in stages. Before removing two redundant script
length guards, the full web run passed 1,034 tests, failed 50 and
ignored 250. Session web passed 6, failed 74 and ignored 1. Stock
Rust reproduced all 124 failures at matching panic sites. To limit
shared disk use I reran the assigned suites and the dependents on
the final K source. All 28 assigned outcomes and call counts matched.
The final run passed 27, including all seven P1 tests. The publisher
lint scans Rust sources. The style regression fails when Bun evaluates
the unprocessed host-dev.js template. Neither enters K. These two
test files stay at rung 0.

With shorter IPC paths, session web passed 7, failed 73 and ignored
1. Session verify passed 114, failed 6 and ignored 16. The web witness
passed through the K escapers eight times. The initial long verifier
path gave 81 passes, 39 failures and 16 ignored. All failure sets
matched stock by name and panic location. The offline lane cannot
run browser servers. Other failures include fixture expectations,
publication budgets, retired syntax and an engine static inventory.
Rung 3 requires clean upstream tests. The next step is a coordinated
rerun after the baseline and environment blockers are resolved.

See BLOCKERS.md and the group files under examples/exact3/web/sanitize,
especially research.md, evidence.json and oracle/failures. Changes
are committed locally on lane/web-g-sanitize.

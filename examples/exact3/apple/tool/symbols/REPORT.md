# Apple tool symbols report

This group covers 3 files and 1,326 Rust lines. The highest verified
rung is 2 for each row. Rungs 0, 1, 3 and 4 have no rows as their
highest result. K owns the two implementation files (909 Rust lines).
The 417-line original test file stays in Rust and is replayed in full.
The implementation has 1,482 K lines before vendored base code and tests.

| Check | Result |
| --- | --- |
| Production Lean build | 586 approved, 338 residual checks retained |
| Rust harness | 24 passed including all 19 ledger tests |
| K replay | 561 oracle vectors and 10 private checks passed on each of optimized native, forced-check sanitizers, Pilot and Wasm |
| Wasm test build | 1,218 approved, 347 residual checks retained |
| Generated differential | 1,000,000 seeded inputs per check for the 16 comparisons in evidence.json |
| Failure injection | 24 directed changes and 14 adapter bypasses rejected |
| Automatic sweep | 134 of 136 rejected, two equivalent changes in mutation-survivors.tsv |
| Adapter probe | 20 passed including real bundle traversal |
| Original ledger suite over K | 19 passed, no failures or ignored cases |
| Full exact-macos dependent | 128 passed, 77 ignored |
| Joined library | 104 sources across four groups, 3,462 Lean approvals and 1,837 residual checks |
| Repository gate | Passed, including 22 budget regression tests |

## Compiler audit

The rerun used K 9d7587d8 and Rust 1.100.1 on macOS arm64. Both base
files matched snapshot 006. The native replay passed all 571 tests
from a separate archive with no Rust tree. Two previously undetected
mutations now fail on a false v0 prefix and a full byte arena. The
generated comparison now includes end-to-end bundle and product reads.

## Rung 3 blockers

Both library runs passed 423 tests, failed one, ignored 43 and filtered
one. The unmodified baseline and K overlay failed the same test,
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.
The reported reason was “Swift has 23066 lines, ceiling 23000; reduce
its source”. The lane cannot edit those sources or the ceiling.

The filtered test `terminating_an_exited_process_is_done_and_a_refused_signal_is_not`
sends a termination signal to PID 1. The brief permits signals only to
processes started by this lane. No change to that test was made.

[Integration output](integration.json) records both failures. The integration
command exits nonzero. [Evidence](evidence.json) separately reports the
passing differential checks. [Research](research.md) records timings,
host effects, remaining costs and earlier failed attempts. The median
crate-name workload of 1,080,000 calls took 38.196 ms in K and 12.098 ms
in Rust. Median peak process RSS was 1,900,544 bytes for each. Keep the shipping Rust.

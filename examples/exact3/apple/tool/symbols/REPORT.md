# Apple tool symbols report

This group covers 3 files and 1,326 Rust lines. The highest verified
rung is 2 for each row. Rungs 0, 1, 3 and 4 have no rows as their
highest result. K owns the two implementation files (909 Rust lines).
The 417-line original test file stays in Rust and is replayed in full.
The implementation has 1,500 K lines before vendored base code and tests.

| Check | Result |
| --- | --- |
| Production Lean build | 589 approved, 342 residual checks retained |
| Rust harness | 27 passed including all 19 ledger tests |
| K replay | 605 oracle vectors and 15 private checks passed on each of optimized native, forced-check sanitizers, Pilot and Wasm |
| Wasm test build | 1,297 approved, 352 residual checks retained |
| Generated differential | 1,000,000 seeded inputs per check for the 16 comparisons in evidence.json |
| Failure injection | 42 directed changes and 14 adapter bypasses rejected |
| Automatic sweep | 134 of 136 rejected, two equivalent changes in mutation-survivors.tsv |
| Adapter probe | 20 passed including real bundle traversal |
| Original ledger suite over K | 19 passed, no failures or ignored cases |
| Four Apple tool integration targets | 12 passed, 9 ignored |
| Full exact-macos dependent | 128 passed, 77 ignored |
| Joined library | 128 sources across four groups, 4,601 Lean approvals and 2,539 residual checks |
| Repository gate | Passed, including 22 budget regression tests |

## Compiler audit

The rerun used K 9d7587d8 and Rust 1.100.1 on macOS arm64. Both base
files matched snapshot 006. The native replay passed all 620 tests
from a separate archive with no Rust tree. The audit's checked-addition and byte-padding
faults failed the independent replay at vectors 533 and 413. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the four findings and checks.
The generated comparison covers overflow, custom Unicode table entries
and end-to-end bundle and product reads.

The first default check finished the behavioural gates while the dependent
suite was still running. It exited 1 with `RuntimeError: stale evidence
integration.json`. The combined result requires the same K source hash
for the default check, the sweep and integration. Once integration wrote
the matching summary, the complete default rerun passed and refreshed
evidence.json.

## Rung 3 blockers

The K overlay passed 423 library tests and failed one. The original Rust
library passed 422 and failed two. Each ignored 43 and filtered one.
Both failed
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.
The Swift tree has 23,066 lines against a ceiling of 23,000. The lane
cannot edit those sources or the ceiling.

The baseline also failed `launch::tests::any_refused_launch_is_one_refusal_with_its_fix`
at the held case. It reported a missing launch mark instead of an
unfinished launch. Rerunning that test alone with `--exact` on each of
the two original test binaries passed once on each. The full K run
also passed it. The baseline failure remains in integration.json.

The filtered test `terminating_an_exited_process_is_done_and_a_refused_signal_is_not`
sends a termination signal to PID 1. The brief permits signals only to
processes started by this lane. No change to that test was made.

[Integration output](integration.json) records the failing runs. The integration
command exits nonzero. [Evidence](evidence.json) separately reports the
passing differential checks. [Research](research.md) records timings,
host effects, remaining costs and earlier failed attempts. The median
crate-name workload of 1,080,000 calls took 44.360 ms in K and 13.719 ms
in Rust. Median peak process RSS was 2,113,536 bytes for each. Keep the shipping Rust.

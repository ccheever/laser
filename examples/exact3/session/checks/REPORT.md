# Session checks

The experimental branch is lane/session-g-checks. Shipping Rust stays.

| Rung | Rust files | Lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 3 | 732 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Neither partial row advanced. Two partial sources cover 586 Rust
lines and one replayed test covers 146. In test_faults.rs, K now
totals header lengths, stores the rendered word, retires payloads,
orders unmet diagnostics and manages both halves of the delivery.
The host retains the mutex, Work and Reply and calls state.test_delivery
once. See the retained-arena reproducer in BLOCKERS.md. The earlier
six shared interfaces remain in use. In request_json.rs K now
encodes public fields, including binary64 keys, and chooses UTF-8
display windows. Rust still projects and visits the public enums.
Single u32 storage limits remain for the parser, tape and packet.
Both rows have minimal K files under repro/.

Lean approved 408 sites with 379 residual on both targets. K passed
300 cases on each of native O3, ASan plus UBSan, Pilot and Wasm.
Rust reproduced 276 vectors. The differential matched one million
inputs at each of three request entry points, all 1,112,064 Unicode
scalars in two positions, a million fault tables and a million
binary64 patterns. There were 999,510 finite public numbers. Each of 27
bindings had a skip, overwritten return and stock-answer control.
All were refused. The current 80 sampled mutations include 75
refusals and five documented equivalents. This includes the 56
earlier samples. The 44 targeted results retain their original
graph and compiler pin. The separate selection regression also
refused both mutations.

The seven-group build through jobs passed both targets with 3,537
approved and 2,365 residual sites. All 49 shared records passed
portable and Rust binding tests. The 17-group join stopped at
editing's stale copy of forma/edit/packet.lsrk. The earlier join
at aa4e82d684 stopped in origin. One early scratch symlink directed
a result to the lead's joined.json. I restored the original bytes,
checked them against Git and removed the scratch link. The new
oracle/join.py links only named inputs. The interrupted integration
merge was recovered from Git's merge tree and checked against the
working files before proceeding. A subsequent fetch and merge at
31a620780c brought no further session changes.

Median paired K costs rose 31% for messages, 77% for parse and match
and 32% for delivery over optimized Rust. See bench.json and research.md
for dispersion and peak memory. No panel or independent review ran
under the lane restrictions.

## Unfiltered controls

The pre-edit comparison had three additional linked failures. Those
three passed together in a filtered rerun. The fresh full check with
one parent test thread matched stock on all three unfiltered suites.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-session | 427 | 16 | 76 |
| exact-session-verify | 114 | 6 | 16 |
| exact-session-host-engine | 14 | 0 | 0 |

All four assigned fault cases and 18 driver cases passed with K.
The same 22 tests failed with each implementation. The session child
runs added one pass and one failure on each side, counted separately.
The comparison passed. Raw session and verifier runs exited 101.
Rung 3 stays blocked. Missing Playwright Core, selection ambiguity,
Notes and record fixture expectations and the static inventory are
among the stock failures. Neither the tests nor upstream dependencies
were changed to make them pass.

The repository check exceeded 60 seconds during reference validation.
The seven budgets, 22 cap tests and issue formatting passed. The separate
reference command checked 2,475 references across 337 LLP documents
and 74,465 files with zero errors or unchecked references.
The remaining work is with the owners named in NOTES.md and the stock
test and dependency owners. No change to shipping code is proposed.

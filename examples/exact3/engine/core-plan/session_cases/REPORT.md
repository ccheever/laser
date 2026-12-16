# Session cases audit response

The independent audit confirmed the original coverage claims. Its six
findings and the 13 fault checks are in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).
The route-font case now exercises the styles and admission selectors,
which raises tests/routes.rs from partial to replayed.

## Coverage

| Highest rung | Files | Physical lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 replayed | 10 | 3,661 |
| 2 partial | 1 | 1,379 |
| 3 or 4 | 0 | 0 |

All eleven assigned rows are tests. Of the 86 cases, 83 produced
5,011 ordered session calls, one ran against core-route, one ran four
route-font variants and one checks only the private Rust layout. The
alias and allocation-free due-item cases project only mount decisions
in portable replay. The actual Rust graph and allocator assertions run
in the native comparison. Rust supplies parsed declarations to the
route-font selectors. No production line is claimed.

## Seven checks

1. The compiler reported 3214567e and Rust reported 1.100.1 against Exact3 fa6a2bcc.
2. The clean archive of 0e41744e03 ran on macOS arm64. All 89 group files retained their hashes. Linux x86-64 remains unverified.
3. With RUST_TREE unset, 107 tests passed on three K arms and Wasm. The native write and regions libraries and the timer, live and session owners built.
4. The native comparison detected 15 omitted entries, 15 altered returns, three adapter faults and one direct write bypass.
5. The ledger validated all 115 paths. All eleven assigned counts, source paths and owners match. The evidence records the toolchain identities from the run.
6. Rust and K agreed on the 398 new edge inputs, 18 boot and nine action inputs, one million generated writes and three length boundaries.
7. All 48 deliberate edits failed completed tests, including M1 to M13. The capped kmutate sweeps tried 89 changes and refused 68. All 21 survivors are documented and none timed out.

## Package checks and blockers

The original 86 assigned Rust tests passed on both sides. Stock and
mounted exact-core-plan each passed 457 tests. The only failure was
app_and_declared_fixture_plans. Its diagnostic was
"census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger".
Both candidates have identical bytes. The comparison preserves both
Cargo exits of 101 and records rung_3_passed as false.

Both exact-core-cost runs passed 35 with 17 ignored. Stock held
149,552 bytes for one row. The mounted build held 154,800 bytes,
200 below the original limit of 155,000. Both reported 8,153 bytes
per additional row. The earlier
session-only overlay failed at 155,024 bytes for one row. The original
failure and serial checks are recorded in heap-regression.json.

The sole partial row is src/state_work_tests.rs. Its remaining test
measures Rust object sizes for MountedRegion and Prepared. The K
records use provider handles and cannot check those host layouts.

Nine paired clock samples each measured 700,000 calls. Checksums
matched. The median paired K/Rust time ratio was 1.164 and both median
peak resident sizes were 1,654,784 bytes. This benchmark covers
stateless advance only.

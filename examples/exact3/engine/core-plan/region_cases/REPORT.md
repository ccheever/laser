# Region cases after independent review

All 73 assigned tests passed in both trees. The full check exited 1
with five extra allocation failures outside this group. The native
observer streams matched. See AUDIT-RESPONSE.md for each finding,
its fix and the check. BLOCKERS.md records the remaining diagnostics.

## Verification

1. Ran Laser `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)` against Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`.
2. SHA-256 manifests matched across all 76,867 paths in the git archive of c4783ede15. The run used macOS arm64. Linux x86-64 remains unverified.
3. With RUST_TREE unset all providers built and 39/39 portable tests passed on native O3, ASan and UBSan, Pilot and wasm32. Across four suites Lean reported 801 approved and 913 residual sites per target.
4. Runtime K receipts appeared in 72 cases. The other checks the ROLES constant. All 112 early returns and 112 post-call changes failed their selected tests. The Rust one_nan substitution survived the changed K answer, which the gate detects.
5. The seven replayed rows total 3703 physical lines at rung 1. Rungs 0, 2, 3 and 4 each have zero files and lines. The parent ledger validated all 115 paths.
6. A million generated wires agreed with Rust, including 802863 refused lowerings. Another comparison forced small pages on 8192 of those inputs. Tests cover cross-page jumps and wide counters. No multi-gigabyte input was allocated.
7. All 12 seeded provider faults failed. Three changed sweeps rejected 118 of 120 faults. The retained NaN sample adds four rejections. Two equivalent survivors are documented in mutation-survivors.tsv.

## Cargo results

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Stock plan | 457 | 1 | 0 |
| Stock cost | 35 | 0 | 17 |
| Linked plan | 453 | 5 | 0 |
| Linked cost | 34 | 1 | 17 |

Both census candidates contain 83 apps against 81 in the pinned
ledger. Only the linked graph fails one-cell and keyed membership
work, unchanged child string bytes, tab allocation counts and the
dependent's first-revision limit. It held 155048 bytes against 155000.
No test or budget changed. Rust still supplies host and scope loans,
contract compilation, inspection, parts of session orchestration,
matching and rendering. This group owns tests and fixtures only.

The native run logged 2,486 distinct test and entry pairs. All
287 row runs and 669245 evaluator observations matched. Retained-bit
timing medians over nine pairs were 1522500 ns in Rust and 1164709 ns
in K, using 1048576 buffer bytes per arm. The ordering varied between
runs. No speed claim follows. npm run check passed 22 regression tests,
issue formatting, seven budget categories and 2475 references.

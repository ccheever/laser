# Expression group report

Five source files and the unmodified operand-limit suite reached rung 3
at the group interface. The typed expression visitor remains partial.
This covers the seven assigned paths only. The combined K crate does
not yet lower a whole application independently.

| Rung | Files | Physical Rust lines | Scope |
|---|---:|---:|---|
| 3 | 6 | 1,590 | asserts, shape_types, static_data, stmts and tagged_enums (1,449), plus operand_limits (141) |
| 2 | 1 | 1,352 | expr, with partial typed expression coverage |
| Total | 7 | 2,942 | The lead counts an additional final empty segment per path |

## Audit

1. Compiler `335a4d45`, rustc 1.100.1 and Exact3 `fa6a2bcc` passed 104 tests on native O3, ASan/UBSan and Pilot and 104 on Wasm.
2. A clean Git archive of `fc81f398b` passed `./check.sh` on macOS arm64. The before and after manifests matched across 51,345 files and links. The independent Linux audit used the preceding compiler and stopped during mutation testing.
3. The archive also passed `./check.sh k-only` without RUST_TREE or LANE_ROOT. The release library had 1,981 Lean-certified sites and 966 residual checks.
4. The crate-only executable matched 281 public records, including Plan reference fragments, and rejected 60 individual bypasses. The separate mixed example matched 298 records and rejected 61 bypasses. Cargo passed 205 ordinary contract-lower tests, 3 ignored operand tests run explicitly and 25 exact-core-eval tests.
5. The seven assigned rows match the ownership table and physical counts. The test row is replayed. The open typed visitor stays partial. The evidence records the run's pins, hashes, commands and call sets.
6. The static decoder matched 399,236 accepted and 600,764 refused inputs. New tests reject duplicate matching keys and a missing cached derive ID and check precedence over a short buffer.
7. All 12 targeted changes failed K tests. Across 11 private files, kmutate rejected 477 of 484 trials. The 7 equivalent survivors are documented in mutation-survivors.tsv. Sampling does not exhaust the possible edits.

The new K callback entry builds the instructions around a typed arrow,
selects the opcode and controls local reservations, including partial
reservations on failure. The live plans now include nested maps and a
filter inside sortBy. See research.md for the separate local-count check.

The repository check passed 22 regressions, issue formatting and LLP
validation. The separate combined K build had 15,691 of 25,134 sites certified.
At integration b6a8643bd the shared inventory check failed with
`AssertionError: contract/lower/src/termination.rs`. The term ledger and
its done flag disagreed. The seven expression rows passed a separate
check using the lead's projection. See AUDIT-RESPONSE.md for the seeded
Rust fallback and research.md for other failures.

Seven alternating optimized pairs of 100,000 playSound calls gave median
times of 3.92 ms for Rust and 49.43 ms for K including packing and ABI
overhead. Median peak RSS was 2,228,224 and 2,506,752 bytes respectively.
Raw samples are in oracle/bench-current.csv.

## Remaining dependency

The K entry job needs to resolve an expression occurrence in its live
checked generation and lexical scope, including nested inferred carriers.
The Rust visitor still handles the general walk, shared reads, lexical
lookup, function expansion and typed service calls outside the projected
cases. The direct ternary memo block covers 15 of 1,352 lines (1.11%).
The wider affected visitor spans 1,052 lines (77.81%), overlapping code
already served by K. No fraction of this file counts as complete.
See BLOCKERS.md, repro/checked_scope.lsrk and NOTES.md for the reduced
case and required interface.

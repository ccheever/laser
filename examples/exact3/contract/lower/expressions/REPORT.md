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

1. The full check ran on compiler `91ed8193` with its matching Lean checker, rustc 1.100.1 and Exact3 `fa6a2bcc`. All 99 tests passed on native O3, ASan/UBSan and Pilot and 99 on Wasm. There are no private f32 literals.
2. A clean Git archive of `6a3b965c4` passed `./check.sh` on macOS arm64. The before and after manifests matched across 49,111 files and links. Scratch held all outputs. Linux x86-64 remains untested here.
3. The same archive passed `env -u LANE_ROOT -u RUST_TREE ./check.sh k-only`, including release, Lean, all three parity arms and Wasm. The library had 1,971 certified sites and 955 residual checks.
4. The runtime adapter matched 285 stock records. Bypassing each of 60 entries separately changed output or failed. Cargo passed 205 ordinary contract-lower tests, 3 ignored operand tests run explicitly and 25 exact-core-eval tests.
5. Physical line counts match wc. The test row is replayed. The general expression visitor stays partial. The evidence records the run's pins, rustc version, hashes, commands and call sets.
6. K preserves the full count and public error text, including the missing backticks corrected in the sortBy diagnostic. Tests cover target refusal precedence and short buffers. The seeded static decoder matched 399,236 accepted inputs and 600,764 refusals.
7. All 10 targeted changes failed K tests. Across ten private files, kmutate rejected 433 of 440 trials. The 7 equivalent survivors are documented in mutation-survivors.tsv. The samples do not exhaust the possible edits.

The separate 285-file production join built with 15,572 of 24,931
sites certified. The lead inventory accepted the group ledger. The
repository passed 22 regressions, issue formatting and LLP validation.
See research.md and BLOCKERS.md for earlier failures and corrections.

Seven alternating optimized pairs of 100,000 playSound calls gave median
times of 4.03 ms for Rust and 47.28 ms for K including packing and ABI
overhead. Median peak RSS was 2,228,224 and 2,473,984 bytes respectively.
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

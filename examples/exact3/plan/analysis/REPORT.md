# exact-plan-analysis

The K port is complete at rung 3 on lane/plan-analysis. It covers the
eleven source files and 3,851 Rust lines by the assignment inventory at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler pin is dc92ac9bdf9c69cb80b57c2959c232341494323a.
The repository path is examples/exact3/plan/analysis.

The inventory counts the trailing empty line in each file. The same
11 files contain 3,840 newline characters by wc -l.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 11 | 3,851 |
| 4 | 0 | 0 |

## Checks

The full ./check.sh run passed. The receipt contains the executed commands,
module counts, original test digests and both pins. All ten suites and
both whole-library configurations verified with Lean and built as native
static libraries and Wasm. Production had 1,679 of 2,966 sites
approved with 1,287 residual. The test link had 1,680 of 2,967 approved
with 1,287 residual. Residual checks remain active.

All 10,141 Rust vectors matched under native O3, native ASan/UBSan and
Pilot, in individual Wasm builds and in the joined Wasm library. The
10 vector tests and two private tests passed. All 79 seeded mutations
failed the intended checks, including substitution of the development
link in production. The native Rust adapter regenerated all ten vector
files byte for byte.

All 28 inline analysis tests and nine tests of exact-plan-kernel-helpers
passed unchanged through K. Their names matched the stock offline Cargo
run. A direct activation::wake call passed along with 12 native boundary
comparisons. The crate contains no separate test files. The Laser repository
gate passed, including 22 caps regressions.

| Vector group | Vectors | Rejected mutations |
|---|---:|---:|
| page | 6,570 | 5 |
| reads | 35 | 7 |
| project | 483 | 7 |
| surface | 89 | 9 |
| check | 21 | 5 |
| values | 231 | 9 |
| scans | 49 | 9 |
| delivery | 417 | 9 |
| device | 815 | 9 |
| viewport | 1,431 | 9 |
| Production link | — | 1 |

## Cost and scope

For eleven paired runs of one million page-background checks, the final
median was 1,342,544 ns in Rust and 3,345,559 ns in K. K was 2.49 times
slower on this host. Both scalar paths use no heap. A separate run of the
paired benchmark process peaked at 1,536 KiB RSS. This workload excludes
plan projection and allocation in the adapter.

K owns the scans, collections within caller loans, parsing, comparison,
projection, publication and refusal. Rust supplies types and conversions,
backing buffers and the oracle. Plan row links and string carriers must
be valid. The local plan projection, bounded alias walk, wire-only
placeholder reader and Shape carrier remain. The full Plan arena store
cannot target Wasm on this compiler. The slice reader uses the merged
Plan primitives. See research.md for prior failures and their corrections
and BLOCKERS.md for compiler reproducers.

No file is blocked. Independent rung 4 review remains with the coordinator.
The shipping Rust tree and compiler are unchanged. No push was made.

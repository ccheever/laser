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

## Shared expression services

No row was raised. In expr.rs, K now reads the original function
document and closed expression children, assigns local slots, resolves
names and fields, interns checked types and records scoped ternary
answers. Complete projected bodies use cl_checked_emit and
cl_checked_admit. The general expression walk, expansion of shared
bodies, branch inference and live Plan builder remain in Rust. See
NOTES.md for the required interfaces and BLOCKERS.md for source ranges.

## Verification

* A clean archive of `489e4d79b0` passed `./check.sh` on macOS arm64
  with compiler `3214567e`, rustc 1.100.1 and Exact3 `fa6a2bcc`.
  The before and after manifests matched across 63,252 files and links.
  The seven base files matched snapshot 007. All six imported
  syntax and type modules matched their upstream sources.
* All 117 tests passed on native O3, ASan/UBSan, Pilot and Wasm.
  A separate Rust-free JSON batch completed both entries, 104 and
  13 tests. The standalone K-only build before the last test addition
  passed its 116 tests on all four targets. The 18-module release
  build certified 2,500 sites with 1,534 residual checks.
* The public executable matched 284 records and rejected all 70 bypasses.
  The mixed executable matched 309 records and rejected all 71 bypasses.
  Only the latter includes a direct read control.
* Cargo passed 205 ordinary contract-lower tests, 3 ignored operand
  tests run explicitly and 25 exact-core-eval tests. The decoder matched
  399,236 accepted and 600,764 refused generated values.
* All 12 targeted faults and 44 sampled edits of visits.lsrk were
  rejected. The first exploratory sweep reported three survivors
  before the new test. See research.md for the failures and fixes.
  Results for eleven unchanged files carry forward from `e879b9dfc`
  on compiler `335a4d45` after checking source, vector and test
  hashes. Those samples rejected 477 of 484 edits. See
  mutation-survivors.tsv for the remaining equivalent edits.

The final `npm run check` passed in 32.50 seconds, including all 22
regression cases, issue formatting and 2,305 references in 337 documents
with zero errors and zero unchecked. Two earlier runs reported
`Gate exceeded its 60-second budget.` See research.md for the failures
and the separate checks.

At integration `03cc742837`, the parent inventory covered all 186
paths. The parent assembler collected 553 files and cleared the earlier
color vendor conflict. It still omits visits.lsrk. The separate flat
build of this group with foundation, the shared services and visits.lsrk
passed Lean with 2,599 of 4,147 sites certified.

The release benchmark in oracle/bench-current.csv measured
median times of 23.79 ms for Rust and 181.61 ms for K over seven
alternating pairs of 100,000 playSound calls including ABI packing.
Median peak RSS was 2,228,224 and 2,523,136 bytes respectively.
Other jobs were active. This benchmark does not measure the new document and scope conversions.

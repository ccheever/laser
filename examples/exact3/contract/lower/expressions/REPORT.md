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

## Checked and open expressions

The second review confirmed asserts, shape_types, static_data and
tagged_enums. It credited the statement row from the earlier evidence,
mutant L and the suites, without repeating the line-by-line inspection.
The group interface still relies on expr for open assertion sides,
statement arguments and enum payloads.

No row was raised. The open visitor now uses K for unary operators,
shared derive and local loads, calls, omitted numbers, length and
record-update field reads, status instructions and template fragments.
K admits a complete checked body in one call
through cl_admit_pending. The open typed visitor, action writer and
static derives pass unfinished bytes and patch lists to cl_expr_finish.
Plan's K assembler resolves jump targets and appends Return. Both paths
use the same indexed ranges for deduplication, including bodies that
came from the other writer. The adapter applies K's returned range to
the live Rust builder. The projection reads
all prior bytes and spans on each admission. Replaying 512 distinct
ten-byte bodies required projecting 1,308,160 old bytes and 130,816
spans. This cost is quadratic. See oracle/pool-bench.csv.

The remaining blockers for expr.rs are the expanded and rewritten syntax
with occurrence identities, the shared component and checker scope,
branch inference including failure and unification, and the open visitor
that selects specialized operations and places labels. That visitor needs
access to origin, path, text and write sites and the builder's persistent
string, type and writer stores. See NOTES.md and BLOCKERS.md.

## Verification at integration 31a620780c

* A clean archive at `62448754be` passed `RUSTC=rustc ./check.sh full`.
  All 4,567 file and link entries matched before and after. The check
  used macOS arm64, compiler `3214567e`, rustc 1.100.1 and Exact3
  `fa6a2bcc`. Seven base modules matched snapshot 007. The six syntax
  and type siblings and the full num records matched upstream.
* Both the full run and the separate K-only run with RUST_TREE unset
  passed 104 replay and 16 service tests on native O3, ASan/UBSan,
  Pilot and Wasm. The 24-module build certified 5,110 sites with
  2,386 residual checks. Lean verification passed.
* Rust reproduced all 298 harvested rows. The public comparison
  matched 285 records and rejected 71 global bypasses plus both
  corrupted Code offsets. All 219 records with adapter calls responded
  to a local substitution. Of 1,260 record and binding pairs, 1,115
  showed a visible dependency. The other 145 show routing only.
  A split Rust/K control was distinguished on all 11 share inputs.
  The mixed comparison matched 310 records and rejected 72 bypasses.
* Cargo passed 205 ordinary contract-lower tests, all three ignored
  operand-limit tests run explicitly and 25 exact-core-eval tests.
  The suites reached 56, 28 and 24 public adapter entries respectively.
* The static decoder matched 399,236 accepted and 600,764 refused
  values. All 12 signed f32 threshold comparisons matched Rust.
  All 12 targeted faults were rejected.
* Fresh samples on 3214567e rejected 520 of 528 mutations. None
  timed out. Eight equivalent edits are listed in mutation-survivors.tsv.
  All 24 sample logs matched the committed edit rows. Changing the
  stored compiler or any of seven tested dependency digests made
  the manifest check fail. See AUDIT-RESPONSE.md for findings F1–F6.
* The parent inventory covered 186 paths. Its 636-input source join
  included visits.lsrk. This checks composition only.

## Failures and limits

The original full run stopped at the syntax document assertion.
The wrapper raised FileNotFoundError with bare rustc. Both faults
were reproduced and fixed. The first sequence recorder failed with
E0532 on a shadowed Some. Qualifying Option::Some fixed the build.
The repository gate first timed out at 60.01 seconds. Each component
passed separately, then `npm run check` passed in 48.22 seconds.
All 22 regression cases passed. Reference checking found zero errors
and zero unchecked references out of 2,475.

Projection growth is capped at u32::MAX with three compile-time
boundary checks. Larger projected planes remain outside this ABI.
No multi-billion-element run was attempted. See BLOCKERS.md for
the open visitor and storage requirements.

## Timing

The seven alternating pairs in oracle/bench-current.csv measured
median times of 5.32 ms for Rust and 78.88 ms for K per 100,000
playSound calls including ABI packing. Median peak RSS was 2,228,224
and 2,506,752 bytes respectively. Other jobs were active. The separate
pool timing and the code to reproduce it are in research.md.

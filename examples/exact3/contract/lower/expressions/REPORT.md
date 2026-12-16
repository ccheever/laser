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

## Asm and Code

No row was raised. K now admits a complete checked body in one call
through cl_admit_pending. The open typed visitor, action writer and
static derives pass unfinished bytes and patch lists to cl_expr_finish.
Plan's K assembler resolves jump targets and appends Return. Both paths
use the same indexed ranges for deduplication, including bodies that
came from the other writer. The adapter applies K's returned range to
the live Rust builder. Projecting the pool anew per body can cause
quadratic work over a long series of distinct bodies.

The remaining blockers for expr.rs are the expanded and rewritten syntax
with occurrence identities, the shared component and checker scope,
branch inference including failure and unification, and the open visitor
that selects specialized operations and places labels. That visitor needs
access to origin, path, text and write sites and the builder's persistent
string, type and writer stores. See NOTES.md and BLOCKERS.md.

## Verification

* A clean archive of contract/lower, syntax, shared types and base
  snapshots at `5c5dd6f0b5` passed `./check.sh`. All 4,197 file and link
  entries matched before and after. The check used macOS arm64,
  compiler `3214567e`, rustc 1.100.1 and Exact3 `fa6a2bcc`. Seven base
  modules matched snapshot 007. All six syntax and type siblings matched
  their upstream sources.
* The full and Rust-free runs passed 120 tests each on native O3,
  ASan/UBSan, Pilot and Wasm. The separate Rust-free JSON batch marked
  both entries complete with 104 and 16 passes. The 24-module release
  build certified 5,078 sites and retained 2,377 runtime checks.
* The public comparison matched 285 records and rejected 71 bypasses.
  Two additional runs detected replacements of the offset returned by
  the checked and open body paths. The mixed comparison matched 310
  records and rejected 72 bypasses.
* Cargo passed 205 ordinary contract-lower tests, all three ignored
  operand-limit tests run explicitly and 25 exact-core-eval tests.
  The suites reached 56, 28 and 24 public adapter entries respectively.
* All 12 targeted faults were rejected. The decoder matched 399,236
  accepted and 600,764 refused values.
* The sweep of visits.lsrk rejected 43 of 44 mutations. The lead's
  occurrence API independently rejects the invalid root parent in the
  remaining case. The eleven unchanged samples from `e879b9dfc` on
  compiler `335a4d45` rejected 477 of 484 edits. The driver checked
  source, vector and test hashes before reuse. See mutation-survivors.tsv
  for all eight equivalent changes and research.md for earlier failures.

The first repository check exceeded its 60-second budget. The four
components then passed individually and `npm run check` passed in
36.33 seconds. All 22 regression cases passed. Reference checking
found zero errors and zero unchecked references out of 2,371.

At integration `aa4e82d684`, the parent inventory covered 186 paths.
The parent source join included visits.lsrk in 589 inputs. A separate
release build of this group with the flat shared services, foundation
and Plan admission certified 3,606 of 5,242 sites.

The seven alternating pairs in oracle/bench-current.csv measured
median times of 14.45 ms for Rust and 260.08 ms for K per 100,000
playSound calls with ABI packing. Median peak RSS was 2,228,224 and
2,506,752 bytes respectively. Other jobs were active. This workload
does not measure the new pool conversion.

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

## Verification

The full `./check.sh` used compiler 91ed8193, its matching Lean checker
and Rust 1.100.1 against Exact3 fa6a2bcc. See evidence.json for the host,
full pins, hashes, commands and observed call sets.

* The stock Rust harvest and adapted example agreed on 275 records.
  All 89 tests passed on native O3, ASan/UBSan and Pilot and all 89
  ran on Wasm. The release library had 1,959 Lean-certified sites and
  955 residual checks. The separate 284-file production join built
  with 15,560 of 24,919 sites certified.
* The seeded value comparison matched 399,236 accepted encodings and
  600,764 refusals. It compared both inline and derive operation streams
  and the reference decoder's error text.
* All ten targeted faults failed tests. Of 236 kmutate trials, 233 were
  rejected. Three equivalent changes are explained in mutation-survivors.tsv.
  The trials include four per private file and 40 additional samples per
  completed source. They do not exhaust the mutation space.
* The scratch adapter passed 205 ordinary contract-lower tests, three
  explicitly invoked ignored operand tests and 25 exact-core-eval tests.
  Each of the 58 individually bypassed ABI entries caused an observable
  change or a process failure. This includes direct controls for private
  requests outside the source fixtures. Traces alone never count.
* The lead inventory accepted the seven paths. The repository check
  passed all 22 regressions, issue formatting and LLP validation.
  Earlier failures and the deliberate empty TSV field are recorded in
  research.md and BLOCKERS.md.
* Seven paired optimized samples of 100,000 playSound calls gave median
  times of 4.60 ms for Rust and 61.52 ms for K with packing and ABI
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

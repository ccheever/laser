# Contract lowering collections

The group is partially integrated at Exact3 fa6a2bcc with Laser
2f0700f0 and Rust 1.100.1. The seven paths assigned to this group
contain 3,580 physical lines. A rung describes evidence for the
claimed behavior. A partial row's line count includes the remaining
Rust work.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 | 4 | 1,963 | Work complete, collection and origin partial, row-kind test replayed |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 3 | 1,617 | Other integration suites awaiting full replay |

## Checks

* The reference harness passed 51 tests with 169 parse and format
  calls and 139 distinct sources. Lean verified 1,014 of 1,577 library
  sites. The other 563 sites retain checks.
* The 140-file combined lower build included all seven group files.
  Lean approved 7,551 of 13,120 combined sites with 5,569 residual.
* All 379 Rust vectors and 14 private tests passed on native optimized,
  ASan/UBSan and Pilot builds. Wasm passed 393 of 393. Lean approved
  1,826 of 2,455 Wasm suite sites.
* Two seeded generators passed eight million comparisons. The first
  covered reach lengths, GraphQL names, fetches, field pointers and
  duplicate declarations. The second compared theme measurements,
  direct alias resolution and numeric narrowing. Each group received
  one million inputs. See evidence.json and oracle/theme-evidence.json.
* All 45 explicit mutations caused a named test failure. kmutate
  rejected 63 of 64 faults with zero timeouts. Its 40-fault Work run
  had one equivalent survivor, documented in mutation-survivors.tsv.
  The other six files received four sampled faults each.
* The original contract-lower tests passed 205 with three ignored.
  The dependent exact-engine-origin tests passed 177 with two ignored.
  The eight additional Work replays and three binding tests also
  passed. The two suites recorded 8,649 and 2,145 stage events
  respectively. The Work replays are included in the first total.
  Each of 53 independent binding bypasses caused the selected test
  to fail. The trace confirmed that the bypass ran.
  No upstream test failed. The ignored cases are the upstream full-width
  and session tests.
* Rerunning the four assigned test binaries one case at a time found 40
  of 51 reaching a traced K stage. The other eleven explain the three
  uncredited rows. See oracle/reach.tsv. This counts tests with any
  observed call, including tests with more than one input.
* npm run check passed, including 22 budget tests, issue checks and
  the LLP reference check. The group bench command passed nine pairs
  of 50,000 calls. Median elapsed time was 14.458 ms in Rust and
  32.847 ms through K. Joint peak RSS was 3,840 KiB.

## Ownership and blockers

K owns the Work fixture, scheduling, count decisions, adverse scans,
repeated passes and admission controls. The bridge handles the timer
and forwards dependency requests. Work completion applies to the
helpers in that test module. The dependency decoder and admission
counter still run in Rust.

1. Collection flow requires the checked Lowerer style session. The
   Rust bridge handles scope inference, class expansion, kernel theme
   binding, math and scale calls, dynamic style resolution and diagnostic
   formatting. K now controls alias choice, limits, narrowing and the
   nested-list depth scan. About 456 of 912 lines depend on this session.
2. Origin needs the entry job's shared expression and typed Plan
   builder through runtime admission and encoding. K controls argument
   requests, status result kind, order and frame choice, stable pointer
   validation and the finalizer request. The Rust side still owns typed
   storage, assembly, callback execution and envelope materialization.
   About 347 of 781 lines depend on this boundary.
3. Two cases in origin_lowering.rs need the action parser and type
   checker before lowering. One case in origin_set.rs only formats.
   Seven cases in served_lowering.rs stop in earlier validation and
   one only formats. Their bodies occupy 33 of 478, 4 of 157 and
   77 of 982 lines respectively.

The six missing producer probes in repro/ fail with LSR0102 as
expected. See the lane BLOCKERS.md for ranges and compiler diagnostics.
The parent coverage table at integration 9a723f226 still duplicates
seven group rows. NOTES.md requests their removal by the lead. Only
the group table was edited.

## Earlier failures and recovery

* An initial mutation removing the short-table guard timed out. A
  bound on the collision loop and a duplicate-key case fixed this.
  Oversized counter slices and gap constraints also needed tests.
* The first binding test for malformed field metadata reported
  `left: 4294967295, right: 5`. The path ABI returns CL_NONE for
  malformed rows. The assertion now checks u32::MAX. No upstream
  test or committed reference answer changed to accept that result.
* The first bypass run had 32 test failures and 21 missing calls with
  passing assertions. Ten existing tests distinguished those defaults.
  An additional refusal and output case covers the remaining eleven.
  The current gate requires an actual failure for each bypass.
* The first direct harness link reported
  `error[E0463]: can't find crate for contract_lower`. Cargo artifact
  lookup now includes proc-macro paths. A later attempt to reuse an
  old scratch artifact reported `extern location for contract_lower does not exist`.
  Regenerating the reference through Cargo fixed it.
* One queued reference build was stopped for the carrier expansion.
  It printed `Blocking waiting for file lock on build directory` and
  `unexpected exit -15 for cargo`. An early release build was also
  interrupted. Both the final full check and benchmark exited zero.
* An empty slice in a private test produced
  `[LSR1003] aliasing conflict on rows: cannot acquire Exclusive access while Shared lock (from 31655..31673) is active (Law 1)`.
  The probe reported `the command does not pass on the unchanged copy`.
  Borrowing the empty input from the immutable events fixed it.
* The original joined draft loop reported
  `Lean certify gate failed on collections (337 residual site(s)): function 96 failed Lean cutpoint check`.
  The extracted draft reproducer still reports
  `Lean certify gate failed on draft (25 residual site(s))`.
  The checked-in equality helper avoids the failure.
* The first mutation sample had nine survivors. A changed sample
  exposed two more. The tests now cover exact capacities, malformed
  caches, frames, key lengths and margin guards. oracle/mutations.tsv
  records the final sample.

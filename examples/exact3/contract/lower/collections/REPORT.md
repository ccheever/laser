# Contract lowering collections

Partial integration at Exact3 fa6a2bcc and Laser 2f0700f0. Rust 1.100.1.
The seven assigned paths total 3,580 physical lines. No complete source
file is claimed. The rung is evidence for the named portion of each
path. The line totals include the unported parts of partial rows.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 | 3 | 1,748 | Partial collection and origin plus the row-kind replay |
| 2 | 1 | 215 | Work charge and bound comparisons |
| 1 | 0 | 0 | |
| 0 | 3 | 1,617 | Other integration suites awaiting full replay |

## Checks

* The reference harness passed 51 tests and collected 169 calls with
  139 distinct sources. The final library verified 936 of 1,454 sites
  with Lean. The other 518 sites retain checks.
* All 348 Rust projections and eight additional tests passed on native
  optimized, ASan/UBSan and Pilot builds. Wasm passed 356 of 356 with
  1,550 of 2,121 suite sites approved by Lean.
* All 34 explicit mutations produced a failing named test. kmutate
  refused all 28 final samples, four per implementation file.
* The unmodified contract-lower tests passed 205 with three ignored.
  The exact-engine-origin tests passed 177 with two ignored. No tests
  failed. The five traced stages logged 4,657 and 2,145 events respectively.
  The ignored cases are the upstream full-width and session tests.
* Rerunning the four assigned test binaries one case at a time found 40
  of 51 reaching a traced K call. The other eleven explain the three
  uncredited rows. The trace table reproduced after the dependent run.
  This comparison was added to the main driver while Cargo ran and
  checked separately against the resulting binaries.
* npm run check passed, including 22 budget tests and the issue and
  reference checks. The group bench command passed nine pairs of
  50,000 calls. Median elapsed time was 7.314 ms for Rust and 21.591 ms
  for the K ABI. Joint peak RSS was 3,840 KiB.

## Blocks and handoff

The current join needs producer interfaces for the remaining work.

1. Collection flow still needs scope inference, class expansion and
   kernel theme resolution, including mode tables, scale substitution,
   math folding and dynamic Dimension values. The bridge also formats
   flow messages and visits the Rust tree.
2. Origin still needs the shared expression and typed Plan builders,
   job storage, runtime CollectionPlan admission and envelope encoding.
   The K code selects the frame and order and decides whether to issue
   account finalization. The adapter executes the callback.
3. The work harness cannot independently measure admission until the
   entry job and runtime Plan decoder expose it. The generator and
   negative controls remain in the unmodified Rust work module.
4. Full replay needs the shared entry path and earlier type and
   formatter stages. The entry group is absent at integration 9a723f226.
   Use NOTES.md for the projection order and allocation contracts.
   The lane BLOCKERS.md has the standalone compiler reproducer.

## Earlier failures and recovery

The final gates passed. These were the significant earlier failures.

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
  exposed two more. The added cases and final results are in
  research.md and oracle/mutations.tsv.

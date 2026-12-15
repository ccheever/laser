# Core-plan bytecode audit response

Scope is engine/core-plan/src/code.rs and queries.rs. The reference is
the pinned Rust checkout. The group owns the production K, the harness,
the runtime adapter and the two coverage rows. The compiler and Rust
identities come from the run in [evidence.json](evidence.json).

## Findings in AUDIT.md

1. **F1, arm identity.** The new oracle/plans.rs arm_identity cases
   wrap the optional-display fixture in a region. They compare a
   display, a Prop with ID zero, a different Style and a change to
   written, with both a display and a Prop on the arm. The original
   replay failed on plans 359, 360 and 363 at op 17. domains.lsrk now
   matches kind, ID, expression offset, length and written. Only the
   separate slot test restricts arm rows to displays. The private
   press test had expected IDs 166 and 31 to match. It now checks
   rejection of that pair before checking acceptance of equal IDs.
2. **F2, Call operands.** The same pre-fix run failed the group
   containing Call 63 and 255. The Rust guard reader accepts the
   full byte. flow.lsrk now decodes wire operands with ce_instruction.
   Scan retains its Stdlib validation. The oracle checks 62, 63 and
   255 explicitly, all higher-than-62 operands in the generated
   boundary loop, and arbitrary byte operands in composed programs.
3. **F3, callback locals.** Map and Filter programs now read locals
   1 and 2 on opposite sides of the index limit. A separate case
   drops below the callback floor and rebinds before returning.
   oracle/seeds.tsv changes the two-local increment to one. The
   recheck also changes the floor comparison.
4. **F4, narrowing.** Guard cases include 255, 256, 278, 2^32+22,
   2^64−234 and the maximum u64. The reference uses the low byte.
   The named fault inserts the reviewer's early rejection above
   255 before the conversion. Random u64s exercise this too.
5. **F5, independent exit.** Run `./check.sh rung2` to check the
   archive, fresh Rust vectors, native and wasm replays, generated
   comparisons, adapter probes and mutations. The exit covers those
   checks and the record is rung2.json. The full `./check.sh` runs
   the same checks, records rung2_exit and also enforces both Cargo
   suites. The stock census discrepancy still fails that command.
6. **F6, capacity and failure.** The adapter now limits growth by
   projected row and code sizes, counting shared spans per reference.
   try_invoke checks allocation, capacity exhaustion, traps and
   invalid replies before exposing any output. The live probe tests
   a real short-loan retry and separately injects persistent status
   3 and a trap. The original infallible Rust signatures still fail
   loudly on a broken ABI contract. They cannot express an allocation
   failure or trap as a normal plan answer.

## Earlier findings in AUDIT-2.md

The new region cases cover both directions of the arm mismatch.
The flow reader and tests cover the same Call boundary. For the
resource query, an eligible name now duplicates string ID zero,
which the adapter's conversion back to strings had hidden. The
oracle compares the numeric ID directly. A stable bottom-up merge
of string indices followed by one pass through equal-name groups
replaces the repeated linear canonicalization and insertion sort.
The existing workspace holds two words per pool entry. The ID zero
vector and exact rechecks cover ID zero, stable ties and deduplication.
The generated runner checks reversed names at 500, 1,500, 3,000 and
6,000 rows against Rust and records timings. It also compares one
million generated resource read sets.

The lead removed both copied coverage rows in the merged tree.
The parent retains the inventory. Only bytecode/coverage.csv claims
these two files. The assignment excludes Rust test files.

## Cross-cutting checks

- The group checks the vendored base text file byte for byte against
  published snapshots and requires the newest. It matches 005 and
  006. The checked projection and K instruction tables build without
  the Rust source tree. Cargo artifact paths come from its JSON stream.
- oracle/generated.rs runs one million inputs per reported comparison.
  They share streams where several operations read the same input.
  It compares raw instruction operands, NaN results by class, signed
  zeros by bits, command order and replies, invalid UTF-8, all tag
  bytes in the boundary sweep and local depths 65,535 through 65,537.
  Unvalidated input can panic in Rust. The K entry points use their
  documented malformed status. No panic is treated as a matching
  successful answer.
- oracle/probe.py instruments only the temporary generated bindings.
  The real adapter must call all six K exports. The probe then skips
  each one separately and requires its specific output comparison
  to fail. The integration runs use the untouched bindings. Rust
  lends memory, builds foreign return types and invokes host
  predicates. No serde derive or host service implements a claimed
  decoder.
- The new seed-37 kmutate sweep ran eight edits on each of ten
  implementation files. It caught 72 of 80 with no timeouts.
  [The raw sample](oracle/audit-sweep.tsv) includes every outcome.
  Added tests cover the empty guard, terminal Map target, numeric
  token collision, first route hold, JumpIfNone and a string index
  just past the table. [The equivalence ledger](mutation-survivors.tsv)
  explains the equal-depth store and no-read fast path. It retains
  two earlier equivalent edits. The exact recheck list includes
  mutation sites from the earlier sweeps as well.

## Verification at 5b1959fac

The full check ran from a Git archive using compiler 91ed8193 and
Rust 1.100.1. The reviewer’s native linker issue did not recur.
The main suite passed 476/476 on the three native test arms and
wasm32. The expanded suite passed 480/480 on the same targets.
All 3,387 reference results reproduced. The generated comparisons,
bounded refusal probes and six bypass controls passed.

Removing the binding kind and ID comparison failed five tests.
The callback increment and wide-operand edits each failed one.
The earlier run had missed a separate region guard because the
press test changed two fields at once. The new membership case
keeps the binding identical when it toggles the region flag.
That edit now fails with 479/480. All 29 main faults, seven
supplemental faults and 116 exact wasm edits were detected.

The default command recorded `rung2_exit` 0 and exited 1 for
integration alone. Both Cargo runs had 492 passes, 17 ignored and
one failure at tests/census.rs:344. All named results and the
16,499 census bytes matched. The pinned ledger expects 81 apps
and 101 plans. Both runs find 83 and 103. No ledger or Rust test
was changed. The parent ledger confirms one claim for each file
at rung 2, totaling 1,209 lines. See [REPORT.md](REPORT.md) for
the exact failure and [research.md](research.md) for the earlier
miss and the repeat procedure.
